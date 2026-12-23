use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::{
    winit_030::{winit::event::WindowEvent, EventResult, WinitWindowAccessor},
    CloseRequestResponse, ComponentHandle, Model, Timer, TimerMode, VecModel,
};
use windows::Win32::{
    Foundation::{BOOL, COLORREF, HWND},
    Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
        DWMWA_WINDOW_CORNER_PREFERENCE,
        DWMWCP_ROUND, DWM_WINDOW_CORNER_PREFERENCE,
    },
    UI::WindowsAndMessaging::SetForegroundWindow,
};

use crate::{
    autostart,
    hotkeys::{self, Shortcuts},
    i18n,
    monitors::{MonitorInfo, MonitorKind, VCP_BRIGHTNESS, VCP_CONTRAST, VCP_VOLUME},
    osd::Osd,
    placement,
    settings::Settings,
    theme,
    tray::{self, IconRect, Tray},
    tray_scroll,
    worker::Controller,
    FlyoutWindow, I18n, MonitorEntry, MonitorRow, SettingsWindow, Theme,
};

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn with_app(f: impl FnOnce(&App)) {
    APP.with_borrow(|app| {
        if let Some(app) = app {
            f(app);
        }
    });
}

pub fn dispatch(f: impl FnOnce(&App) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || with_app(f));
}

pub struct App {
    flyout: FlyoutWindow,
    settings: SettingsWindow,
    osd: Osd,
    pub controller: Arc<Controller>,
    pub prefs: Arc<Mutex<Settings>>,
    tray: Tray,
    tray_rect: Cell<Option<IconRect>>,
    flyout_visible: Cell<bool>,
    was_visible_on_press: Cell<bool>,
    flyout_shown_at: Cell<Option<Instant>>,
    shortcuts: RefCell<Shortcuts>,
    recording: Cell<bool>,
    pending_scans: Cell<usize>,
    rows: Rc<VecModel<MonitorRow>>,
    entries: Rc<VecModel<MonitorEntry>>,
    osd_timer: Timer,
    status_timer: Timer,
    rescan_timer: Timer,
    /// Automatic follow-up scans done since the last display event.
    rescan_attempts: Cell<u32>,
}

/// Lets a burst of display events end, and gives a waking monitor time to answer DDC.
const RESCAN_DELAY: Duration = Duration::from_millis(1500);
const MAX_RESCAN_ATTEMPTS: u32 = 3;

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut prefs = Settings::load();
    match autostart::enabled() {
        Ok(enabled) => prefs.autostart = enabled,
        Err(error) => eprintln!("Could not read autostart status: {error}"),
    }
    slint::BackendSelector::new()
        .backend_name("winit-software".into())
        .with_winit_window_attributes_hook(|attributes| attributes.with_active(false))
        .select()?;
    let flyout = FlyoutWindow::new()?;
    let settings = SettingsWindow::new()?;
    let osd = Osd::new()?;
    let mut shortcuts = Shortcuts::new()?;
    if let Err(error) = shortcuts.replace(&prefs) {
        eprintln!("Could not register startup shortcuts: {error}");
        prefs.hotkey_up.clear();
        prefs.hotkey_down.clear();
    }
    let app = App {
        flyout,
        settings,
        osd,
        controller: Arc::new(Controller::new(displays_changed)),
        tray: Tray::new(&prefs)?,
        prefs: Arc::new(Mutex::new(prefs)),
        tray_rect: Cell::default(),
        flyout_visible: Cell::default(),
        was_visible_on_press: Cell::default(),
        flyout_shown_at: Cell::default(),
        shortcuts: RefCell::new(shortcuts),
        recording: Cell::default(),
        pending_scans: Cell::default(),
        rows: Rc::default(),
        entries: Rc::default(),
        osd_timer: Timer::default(),
        status_timer: Timer::default(),
        rescan_timer: Timer::default(),
        rescan_attempts: Cell::default(),
    };
    app.connect_windows();
    app.sync_widgets(&app.prefs.lock().unwrap());
    tray_scroll::set_enabled(app.prefs.lock().unwrap().scroll_enabled);
    APP.with_borrow_mut(|slot| *slot = Some(app));

    tray::install_handlers();
    GlobalHotKeyEvent::set_event_handler(Some(|event: GlobalHotKeyEvent| {
        if event.state == HotKeyState::Pressed {
            dispatch(move |app| {
                let direction = app.shortcuts.borrow().direction(event.id);
                if let Some(direction) = direction {
                    hotkeys::adjust_brightness(app, direction);
                }
            });
        }
    }));
    tray_scroll::install(|delta| dispatch(move |app| hotkeys::adjust_brightness(app, delta)));
    with_app(App::refresh);
    let result = slint::run_event_loop_until_quit();
    APP.with_borrow_mut(|slot| *slot = None);
    Ok(result?)
}

impl App {
    fn connect_windows(&self) {
        self.flyout.set_monitors(self.rows.clone().into());
        self.settings.set_monitors(self.entries.clone().into());
        self.flyout
            .on_set_brightness(|id, value| with_app(|app| app.set_vcp(&id, VCP_BRIGHTNESS, value)));
        self.flyout
            .on_set_contrast(|id, value| with_app(|app| app.set_vcp(&id, VCP_CONTRAST, value)));
        self.flyout
            .on_set_volume(|id, value| with_app(|app| app.set_vcp(&id, VCP_VOLUME, value)));
        self.flyout.on_set_all(|value| {
            with_app(|app| {
                app.controller.set_all_brightness(percent(value));
                app.push_monitors(&app.controller.monitors());
            })
        });
        self.flyout
            .on_set_power(|id, on| with_app(|app| app.controller.set_power(&id, on)));
        self.flyout
            .on_open_settings(|| with_app(App::open_settings));
        self.flyout.on_refresh(|| with_app(App::refresh));
        self.flyout.on_close(|| with_app(App::hide_flyout));
        self.flyout.on_toggle_link_all(|linked| {
            with_app(|app| {
                let mut next = app.prefs.lock().unwrap().clone();
                next.link_all = linked;
                app.commit_settings(next);
            })
        });
        self.flyout.window().on_winit_window_event(|_, event| {
            match event {
                WindowEvent::Focused(false) => dispatch(App::flyout_blurred),
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                    dispatch(App::reposition_flyout);
                }
                _ => {}
            }
            EventResult::Propagate
        });
        self.settings.window().on_close_requested(|| {
            with_app(|app| app.record_hotkey(false));
            CloseRequestResponse::HideWindow
        });
        self.settings.on_changed(|| with_app(App::settings_changed));
        self.settings.on_refresh_monitors(|| with_app(App::refresh));
        self.settings
            .on_recording(|recording| with_app(|app| app.record_hotkey(recording)));
        self.settings.on_set_name(|id, name| {
            with_app(|app| {
                let mut next = app.prefs.lock().unwrap().clone();
                let name = name.trim();
                if name.is_empty() {
                    next.names.remove(id.as_str());
                } else {
                    next.names.insert(id.to_string(), name.to_owned());
                }
                app.commit_settings(next);
            })
        });
        self.settings.on_set_hidden(|id, hidden| {
            with_app(|app| {
                let mut next = app.prefs.lock().unwrap().clone();
                next.hidden.retain(|entry| entry != id.as_str());
                if hidden {
                    next.hidden.push(id.to_string());
                }
                app.commit_settings(next);
            })
        });
    }

    pub fn refresh(&self) {
        // One scan running plus one queued is enough; extra clicks add nothing.
        if self.pending_scans.get() >= 2 {
            return;
        }
        self.pending_scans.set(self.pending_scans.get() + 1);
        self.flyout.set_loading(true);
        let controller = Arc::clone(&self.controller);
        let spawned = std::thread::Builder::new().spawn(move || {
            let silent = controller.refresh();
            dispatch(move |app| {
                let remaining = app.pending_scans.get() - 1;
                app.pending_scans.set(remaining);
                app.flyout.set_loading(remaining != 0);
                // Read the latest snapshot so a queued scan result cannot undo a slider update.
                app.push_monitors(&app.controller.monitors());
                let attempts = app.rescan_attempts.get();
                if silent && remaining == 0 && !app.rescan_timer.running() && attempts < MAX_RESCAN_ATTEMPTS {
                    app.rescan_attempts.set(attempts + 1);
                    app.start_rescan_timer(RESCAN_DELAY * 2 * (attempts + 1));
                }
            });
        });
        if let Err(error) = spawned {
            eprintln!("Could not start monitor scan: {error}");
            let remaining = self.pending_scans.get() - 1;
            self.pending_scans.set(remaining);
            self.flyout.set_loading(remaining != 0);
        }
    }

    fn start_rescan_timer(&self, delay: Duration) {
        self.rescan_timer
            .start(TimerMode::SingleShot, delay, || with_app(App::refresh));
    }

    fn set_vcp(&self, id: &str, code: u8, value: i32) {
        let mut value = percent(value);
        if code == VCP_BRIGHTNESS {
            let Some(info) = self.controller.monitors().into_iter().find(|m| m.id == id) else {
                return;
            };
            value = ((u64::from(value) * u64::from(info.max_brightness) + 50) / 100) as u32;
        }
        self.controller.set_vcp(id, code, value);
        self.push_monitors(&self.controller.monitors());
    }

    pub fn push_monitors(&self, monitors: &[MonitorInfo]) {
        let prefs = self.prefs.lock().unwrap();
        let mut rows = Vec::new();
        let mut entries = Vec::with_capacity(monitors.len());
        let mut sum = 0;
        for monitor in monitors {
            let custom = prefs.names.get(&monitor.id).map_or("", String::as_str);
            let hidden = prefs.hidden.contains(&monitor.id);
            entries.push(MonitorEntry {
                id: monitor.id.as_str().into(),
                default_name: monitor.name.as_str().into(),
                custom_name: custom.into(),
                hidden,
                is_wmi: monitor.kind == MonitorKind::Wmi,
            });
            if hidden {
                continue;
            }
            let max = u64::from(monitor.max_brightness);
            let raw = u64::from(monitor.brightness).min(max);
            let brightness = ((raw * 100 + max / 2) / max.max(1)) as i32;
            sum += brightness;
            rows.push(MonitorRow {
                id: monitor.id.as_str().into(),
                name: if custom.is_empty() {
                    monitor.name.as_str()
                } else {
                    custom
                }
                .into(),
                brightness,
                has_contrast: monitor.contrast.is_some(),
                contrast: monitor.contrast.unwrap_or_default() as i32,
                has_volume: monitor.volume.is_some(),
                volume: monitor.volume.unwrap_or_default() as i32,
                supports_power: monitor.supports_power,
                is_wmi: monitor.kind == MonitorKind::Wmi,
            });
        }
        let count = rows.len() as i32;
        self.flyout.set_master((sum + count / 2) / count.max(1));
        self.flyout.set_total_monitors(monitors.len() as i32);
        self.flyout.set_display_count_many(
            i18n::t(&prefs.language, "flyout.displayCountMany")
                .replace("{count}", &count.to_string())
                .into(),
        );
        update_model(&self.rows, rows);
        update_model(&self.entries, entries);
    }

    pub fn tray_press(&self) {
        self.was_visible_on_press.set(self.flyout_visible.get());
    }

    pub fn tray_release(&self, rect: IconRect) {
        if self.was_visible_on_press.replace(false) {
            self.hide_flyout();
        } else {
            self.show_flyout(Some(rect));
        }
    }

    pub fn show_flyout(&self, rect: Option<IconRect>) {
        if let Some(rect) = rect.or_else(|| self.tray.rect()) {
            self.tray_rect.set(Some(rect));
        }
        self.push_monitors(&self.controller.monitors());
        let prefs = self.prefs.lock().unwrap();
        let dark = theme::resolved_dark(&prefs.theme);
        theme::apply(&self.flyout.global::<Theme>(), &prefs.theme);
        drop(prefs);
        self.flyout.set_repaint_tick(self.flyout.get_repaint_tick().wrapping_add(1) & 0x3fff_ffff);
        if let Err(error) = self.flyout.show() {
            eprintln!("Could not show flyout: {error}");
            return;
        }
        self.flyout_visible.set(true);
        self.flyout_shown_at.set(Some(Instant::now()));
        let window = self.flyout.window();
        // No Mica/Acrylic: DWM backdrops hide Slint's software-rendered (GDI) content.
        window.with_winit_window(|native| {
            use slint::winit_030::winit::platform::windows::WindowExtWindows;
            // Let winit own the styles: raw SetWindowLongPtr edits are overwritten by winit.
            native.set_skip_taskbar(true);
            apply_dwm_frame(native, dark, None);
        });
        self.reposition_flyout();
        window.with_winit_window(force_foreground);
        // A re-shown software-rendered window keeps no pixels; force a full repaint.
        window.request_redraw();
        Timer::single_shot(Duration::from_millis(30), || {
            with_app(|app| app.flyout.window().request_redraw());
        });
    }

    fn reposition_flyout(&self) {
        if self.flyout_visible.get() {
            placement::position_flyout(self.flyout.window(), self.tray_rect.get());
        }
    }

    /// The shell re-activates the taskbar right after a tray click; ignore that blur.
    fn flyout_blurred(&self) {
        let fresh = self
            .flyout_shown_at
            .get()
            .is_some_and(|at| at.elapsed() < Duration::from_millis(600));
        if fresh && self.flyout_visible.get() {
            self.flyout.window().with_winit_window(force_foreground);
        } else {
            self.hide_flyout();
        }
    }

    pub fn hide_flyout(&self) {
        if self.flyout_visible.replace(false) {
            report(self.flyout.hide());
        }
    }

    pub fn open_settings(&self) {
        self.hide_flyout();
        let (theme_name, language) = {
            let prefs = self.prefs.lock().unwrap();
            (prefs.theme.clone(), prefs.language.clone())
        };
        let dark = theme::resolved_dark(&theme_name);
        theme::apply(&self.settings.global::<Theme>(), &theme_name);
        self.settings.set_repaint_tick(self.settings.get_repaint_tick().wrapping_add(1) & 0x3fff_ffff);
        report(self.settings.show());
        self.update_settings_title(&language);
        let caption = caption_colors(&self.settings.global::<Theme>());
        self.settings.window().with_winit_window(|native| {
            apply_dwm_frame(native, dark, Some(caption));
            native.focus_window();
        });
    }

    pub fn show_osd(&self, pct: u32) {
        let palette = self.flyout.global::<Theme>();
        theme::apply(&palette, &self.prefs.lock().unwrap().theme);
        let dark = palette.get_dark();
        let accent = palette.get_accent();
        self.osd.show(pct, dark, (accent.red(), accent.green(), accent.blue()));
        self.osd_timer
            .start(TimerMode::SingleShot, Duration::from_millis(1200), || {
                with_app(|app| app.osd.hide());
            });
    }

    fn record_hotkey(&self, recording: bool) {
        if self.recording.replace(recording) == recording {
            return;
        }
        if let Err(error) = self
            .shortcuts
            .borrow_mut()
            .recording(recording, &self.prefs.lock().unwrap())
        {
            self.settings.set_hotkey_error(error.into());
        }
    }

    fn settings_changed(&self) {
        let next = Settings {
            step: percent(self.settings.get_step()),
            hotkey_up: self.settings.get_hotkey_up().into(),
            hotkey_down: self.settings.get_hotkey_down().into(),
            link_all: self.settings.get_link_all(),
            scroll_enabled: self.settings.get_scroll_enabled(),
            show_osd: self.settings.get_show_osd(),
            show_power_controls: self.settings.get_show_power_controls(),
            autostart: self.settings.get_autostart(),
            theme: self.settings.get_theme().into(),
            language: self.settings.get_language().into(),
            ..self.prefs.lock().unwrap().clone()
        };
        self.commit_settings(next);
    }

    pub fn toggle_autostart(&self) {
        let mut next = self.prefs.lock().unwrap().clone();
        next.autostart = !next.autostart;
        self.commit_settings(next);
    }

    fn commit_settings(&self, next: Settings) {
        self.status_timer.stop();
        match self.apply_settings(next) {
            Ok(()) => {
                self.settings.set_hotkey_error("".into());
                let lang = self.prefs.lock().unwrap().language.clone();
                self.settings
                    .set_save_status(i18n::t(&lang, "settings.saved").into());
                self.settings.set_save_status_kind(2);
                self.status_timer.start(
                    TimerMode::SingleShot,
                    Duration::from_millis(1800),
                    || {
                        with_app(|app| app.settings.set_save_status_kind(0));
                    },
                );
            }
            Err(error) => {
                eprintln!("Could not save settings: {error}");
                let mut current = self.prefs.lock().unwrap();
                if let Ok(enabled) = autostart::enabled() {
                    current.autostart = enabled;
                }
                let lang = current.language.clone();
                self.sync_widgets(&current);
                self.settings.set_hotkey_error(error.into());
                self.settings
                    .set_save_status(i18n::t(&lang, "settings.saveError").into());
                self.settings.set_save_status_kind(3);
            }
        }
    }

    pub fn apply_settings(&self, mut next: Settings) -> Result<(), String> {
        next.normalize();
        let mut current = self.prefs.lock().unwrap();
        let hotkeys_changed =
            current.hotkey_up != next.hotkey_up || current.hotkey_down != next.hotkey_down;
        let was_enabled = autostart::enabled().map_err(|error| error.to_string())?;
        if was_enabled != next.autostart {
            autostart::set(next.autostart).map_err(|error| error.to_string())?;
        }
        let result = (|| {
            if hotkeys_changed {
                self.shortcuts.borrow_mut().replace(&next)?;
            }
            if let Err(error) = next.save() {
                if hotkeys_changed {
                    report(self.shortcuts.borrow_mut().replace(&current));
                }
                return Err(error.to_string());
            }
            Ok(())
        })();
        if hotkeys_changed && self.recording.get() {
            report(self.shortcuts.borrow_mut().recording(true, &current));
        }
        if let Err(error) = result {
            if was_enabled != next.autostart {
                report(autostart::set(was_enabled));
            }
            return Err(error);
        }
        *current = next;
        tray_scroll::set_enabled(current.scroll_enabled);
        self.sync_widgets(&current);
        drop(current);
        self.push_monitors(&self.controller.monitors());
        Ok(())
    }

    fn sync_widgets(&self, prefs: &Settings) {
        self.settings
            .set_step(prefs.step.min(i32::MAX as u32) as i32);
        self.settings.set_hotkey_up(prefs.hotkey_up.as_str().into());
        self.settings
            .set_hotkey_down(prefs.hotkey_down.as_str().into());
        self.settings.set_link_all(prefs.link_all);
        self.settings.set_scroll_enabled(prefs.scroll_enabled);
        self.settings.set_show_osd(prefs.show_osd);
        self.settings
            .set_show_power_controls(prefs.show_power_controls);
        self.settings.set_autostart(prefs.autostart);
        self.settings.set_theme(prefs.theme.as_str().into());
        self.settings.set_language(prefs.language.as_str().into());
        self.flyout.set_step(prefs.step.clamp(1, 25) as i32);
        self.flyout.set_link_all(prefs.link_all);
        self.flyout.set_show_power(prefs.show_power_controls);
        self.flyout.set_display_count_many(
            i18n::t(&prefs.language, "flyout.displayCountMany")
                .replace("{count}", &self.rows.row_count().to_string())
                .into(),
        );
        self.tray.sync(prefs);

        let dark = theme::resolved_dark(&prefs.theme);
        for (translations, palette) in [
            (self.flyout.global::<I18n>(), self.flyout.global::<Theme>()),
            (
                self.settings.global::<I18n>(),
                self.settings.global::<Theme>(),
            ),
        ] {
            let language = prefs.language.clone();
            translations.on_tr(move |key, _| i18n::t(&language, &key).into());
            translations.set_rev(translations.get_rev().wrapping_add(1));
            theme::apply(&palette, &prefs.theme);
        }
        self.flyout
            .window()
            .with_winit_window(|native| apply_dwm_frame(native, dark, None));
        let caption = caption_colors(&self.settings.global::<Theme>());
        self.settings
            .window()
            .with_winit_window(|native| apply_dwm_frame(native, dark, Some(caption)));
        self.update_settings_title(&prefs.language);
    }

    fn update_settings_title(&self, language: &str) {
        let title = if language == "en" {
            "BrightnessTray Settings"
        } else {
            "BrightnessTray Ayarları"
        };
        self.settings
            .window()
            .with_winit_window(|native| native.set_title(title));
    }
}

fn update_model<T: PartialEq + Clone + 'static>(model: &VecModel<T>, rows: Vec<T>) {
    if model.row_count() != rows.len() {
        model.set_vec(rows);
        return;
    }
    for (index, row) in rows.into_iter().enumerate() {
        if model.row_data(index).as_ref() != Some(&row) {
            model.set_row_data(index, row);
        }
    }
}

fn percent(value: i32) -> u32 {
    value.clamp(0, 100) as u32
}

fn colorref(color: slint::Color) -> COLORREF {
    COLORREF(u32::from(color.red()) | u32::from(color.green()) << 8 | u32::from(color.blue()) << 16)
}

/// Title bar painted in the window's own background so it merges with the content.
fn caption_colors(theme: &Theme) -> (COLORREF, COLORREF) {
    (colorref(theme.get_bg()), colorref(theme.get_text()))
}

fn apply_dwm_frame(
    window: &impl HasWindowHandle,
    dark: bool,
    caption: Option<(COLORREF, COLORREF)>,
) {
    let Ok(handle) = window.window_handle() else {
        return;
    };
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return;
    };
    let hwnd = HWND(handle.hwnd.get() as _);
    let corner: DWM_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND;
    let dark_mode = BOOL::from(dark);
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&corner as *const DWM_WINDOW_CORNER_PREFERENCE).cast(),
            std::mem::size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&dark_mode as *const BOOL).cast(),
            std::mem::size_of::<BOOL>() as u32,
        );
        if let Some((background, text)) = caption {
            for (attribute, color) in [(DWMWA_CAPTION_COLOR, background), (DWMWA_TEXT_COLOR, text)] {
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    attribute,
                    (&color as *const COLORREF).cast(),
                    std::mem::size_of::<COLORREF>() as u32,
                );
            }
        }
    }
}

fn force_foreground(native: &slint::winit_030::winit::window::Window) {
    native.focus_window();
    if let Ok(handle) = native.window_handle() {
        if let RawWindowHandle::Win32(handle) = handle.as_raw() {
            let _ = unsafe { SetForegroundWindow(HWND(handle.hwnd.get() as _)) };
        }
    }
}

fn report<T, E: std::fmt::Display>(result: Result<T, E>) {
    if let Err(error) = result {
        eprintln!("BrightnessTray: {error}");
    }
}

/// Monitor handles go stale when a monitor sleeps or is reconnected; open new ones.
/// Callable from any thread; bursts collapse into one scan.
pub fn displays_changed() {
    dispatch(|app| {
        app.rescan_attempts.set(0);
        app.start_rescan_timer(RESCAN_DELAY);
    });
}

pub fn wake() {
    dispatch(|app| app.show_flyout(None));
}
