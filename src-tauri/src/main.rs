#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod hotkeys;
mod monitors;
mod settings;
mod tray_scroll;
mod worker;

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};

use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, PhysicalPosition, Rect, WebviewWindow, WindowEvent,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

use settings::Settings;
use worker::Controller;

const TRAY_ID: &str = "brightness";
const FLYOUT_WIDTH: f64 = 360.0;
const FLYOUT_HEIGHT: f64 = 300.0;

#[derive(Default)]
struct TrayRect(Mutex<Option<Rect>>);

struct TrayMenu {
    settings: MenuItem<tauri::Wry>,
    refresh: MenuItem<tauri::Wry>,
    autostart: CheckMenuItem<tauri::Wry>,
    exit: MenuItem<tauri::Wry>,
}

struct Labels {
    settings: &'static str,
    refresh: &'static str,
    autostart: &'static str,
    exit: &'static str,
    title: &'static str,
}

impl Labels {
    fn for_language(language: &str) -> Self {
        if language == "en" {
            Self {
                settings: "Settings",
                refresh: "Refresh monitors",
                autostart: "Run at startup",
                exit: "Quit",
                title: "BrightnessTray Settings",
            }
        } else {
            Self {
                settings: "Ayarlar",
                refresh: "Monitörleri yenile",
                autostart: "Başlangıçta çalıştır",
                exit: "Çıkış",
                title: "BrightnessTray Ayarları",
            }
        }
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            let rect = app
                .tray_by_id(TRAY_ID)
                .and_then(|tray| tray.rect().ok().flatten());
            report(show_flyout(app, rect));
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        // State is managed on the builder: webviews may invoke commands before setup ends.
        .manage(Mutex::new(Settings::load()))
        .manage(Controller::empty())
        .manage(TrayRect::default())
        .setup(|app| {
            let handle = app.handle();
            let settings = {
                let state = app.state::<Mutex<Settings>>();
                let mut s = state.lock().unwrap();
                match handle.autolaunch().is_enabled() {
                    Ok(enabled) => s.autostart = enabled,
                    Err(error) => eprintln!("Could not read autostart status: {error}"),
                }
                s.clone()
            };
            // DDC probing takes seconds: scan in the background, then notify the UI.
            let scan_app = handle.clone();
            std::thread::spawn(move || {
                let monitors = scan_app.state::<Controller>().refresh();
                let _ = scan_app.emit("monitors-changed", &monitors);
            });
            create_tray(handle, &settings)?;

            let scroll_app = handle.clone();
            tray_scroll::install(move |delta| hotkeys::adjust_brightness(&scroll_app, delta));
            tray_scroll::set_enabled(settings.scroll_enabled);
            let without_hotkeys = Settings {
                hotkey_up: String::new(),
                hotkey_down: String::new(),
                ..settings.clone()
            };
            if let Err(error) = hotkeys::replace(handle, &settings, &without_hotkeys) {
                eprintln!("Could not register startup shortcuts: {error}");
                *app.state::<Mutex<Settings>>().lock().unwrap() = without_hotkeys;
            }

            if let Some(window) = app.get_webview_window("flyout") {
                if window_vibrancy::apply_mica(&window, None).is_err() {
                    let _ = window_vibrancy::apply_acrylic(&window, Some((28, 28, 28, 120)));
                }
            }
            Ok(())
        })
        .on_window_event(|window, event| match (window.label(), event) {
            ("flyout", WindowEvent::Focused(false)) => {
                report(window.hide());
            }
            ("settings", WindowEvent::CloseRequested { api, .. }) => {
                api.prevent_close();
                report(window.hide());
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_monitors,
            commands::refresh_monitors,
            commands::set_vcp,
            commands::set_all_brightness,
            commands::set_power,
            commands::get_settings,
            commands::save_settings,
            commands::update_settings,
            commands::open_settings,
            commands::hide_flyout,
            commands::reposition_flyout,
        ])
        .run(tauri::generate_context!())
        .expect("Could not run BrightnessTray");
}

fn create_tray(app: &AppHandle, preferences: &Settings) -> tauri::Result<()> {
    let labels = Labels::for_language(&preferences.language);
    let settings = MenuItem::with_id(app, "settings", labels.settings, true, None::<&str>)?;
    let refresh = MenuItem::with_id(app, "refresh", labels.refresh, true, None::<&str>)?;
    let autostart = CheckMenuItem::with_id(
        app,
        "autostart",
        labels.autostart,
        true,
        preferences.autostart,
        None::<&str>,
    )?;
    let separator = PredefinedMenuItem::separator(app)?;
    let exit = MenuItem::with_id(app, "exit", labels.exit, true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&settings, &refresh, &autostart, &separator, &exit])?;
    app.manage(TrayMenu {
        settings,
        refresh,
        autostart,
        exit,
    });
    set_settings_title(app, labels.title);

    let was_visible_on_press = AtomicBool::new(false);
    let mut tray = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .tooltip("BrightnessTray")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "settings" => report(commands::open_settings(app.clone())),
            "refresh" => {
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    report(commands::refresh_monitors(app).await);
                });
            }
            "autostart" => {
                if let Err(error) = commands::toggle_autostart(app) {
                    eprintln!("Could not change autostart: {error}");
                    match app.autolaunch().is_enabled() {
                        Ok(enabled) => sync_autostart_menu(app, enabled),
                        Err(error) => eprintln!("Could not read autostart status: {error}"),
                    }
                }
            }
            "exit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(move |tray, event| match event {
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Down,
                ..
            }
            | TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } => {
                let visible = tray
                    .app_handle()
                    .get_webview_window("flyout")
                    .is_some_and(|window| window.is_visible().unwrap_or(false));
                was_visible_on_press.store(visible, Ordering::Relaxed);
            }
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                rect,
                ..
            } => {
                let app = tray.app_handle();
                if was_visible_on_press.swap(false, Ordering::Relaxed) {
                    report(commands::hide_flyout(app.clone()));
                } else {
                    report(show_flyout(app, Some(rect)));
                }
            }
            TrayIconEvent::Enter { rect, .. } | TrayIconEvent::Move { rect, .. } => {
                let position = rect.position.to_physical::<i32>(1.0);
                let size = rect.size.to_physical::<i32>(1.0);
                tray_scroll::set_icon_rect(position.x, position.y, size.width, size.height);
            }
            TrayIconEvent::Leave { .. } => tray_scroll::set_icon_rect(0, 0, 0, 0),
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

pub fn sync_autostart_menu(app: &AppHandle, enabled: bool) {
    if let Some(menu) = app.try_state::<TrayMenu>() {
        report(menu.autostart.set_checked(enabled));
    }
}

fn sync_language(app: &AppHandle, language: &str) {
    let labels = Labels::for_language(language);
    if let Some(menu) = app.try_state::<TrayMenu>() {
        report(menu.settings.set_text(labels.settings));
        report(menu.refresh.set_text(labels.refresh));
        report(menu.autostart.set_text(labels.autostart));
        report(menu.exit.set_text(labels.exit));
    }
    set_settings_title(app, labels.title);
}

fn set_settings_title(app: &AppHandle, title: &str) {
    if let Some(window) = app.get_webview_window("settings") {
        report(window.set_title(title));
    }
}

fn reposition_flyout(app: &AppHandle) -> tauri::Result<()> {
    let icon = *app.state::<TrayRect>().0.lock().unwrap();
    if let (Some(window), Some(icon)) = (app.get_webview_window("flyout"), icon) {
        position_flyout(&window, icon)?;
    }
    Ok(())
}

fn show_flyout(app: &AppHandle, icon: Option<Rect>) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window("flyout") else {
        return Ok(());
    };
    if let Some(icon) = icon {
        *app.state::<TrayRect>().0.lock().unwrap() = Some(icon);
    }
    reposition_flyout(app)?;
    window.show()?;
    window.set_focus()?;
    window.emit("flyout-open", ())
}

fn position_flyout(window: &WebviewWindow, icon: Rect) -> tauri::Result<()> {
    let pos = icon.position.to_physical::<i32>(1.0);
    let size = icon.size.to_physical::<i32>(1.0);
    let center_x = pos.x + size.width / 2;
    let center_y = pos.y + size.height / 2;
    let monitor = match window.monitor_from_point(f64::from(center_x), f64::from(center_y))? {
        Some(monitor) => monitor,
        None => match window.primary_monitor()? {
            Some(monitor) => monitor,
            None => return Ok(()),
        },
    };

    let scale = monitor.scale_factor();
    let (width, height) = window_size_at_scale(window, scale, FLYOUT_WIDTH, FLYOUT_HEIGHT);
    let gap = 12;
    let work = monitor.work_area();
    let left = work.position.x;
    let top = work.position.y;
    let right = left + work.size.width as i32;
    let bottom = top + work.size.height as i32;
    let bounds = monitor.position();
    let monitor_right = bounds.x + monitor.size().width as i32;
    let monitor_bottom = bounds.y + monitor.size().height as i32;

    let (x, y) = if left > bounds.x && center_x < left {
        (pos.x + size.width + gap, center_y - height / 2)
    } else if right < monitor_right && center_x >= right {
        (pos.x - width - gap, center_y - height / 2)
    } else if top > bounds.y && center_y < top {
        (center_x - width / 2, pos.y + size.height + gap)
    } else if bottom < monitor_bottom && center_y >= bottom {
        (center_x - width / 2, pos.y - height - gap)
    } else {
        // Auto-hidden taskbars can leave the entire monitor in the work area.
        let edges = [
            (
                monitor_bottom - center_y,
                center_x - width / 2,
                pos.y - height - gap,
            ),
            (
                center_y - bounds.y,
                center_x - width / 2,
                pos.y + size.height + gap,
            ),
            (
                center_x - bounds.x,
                pos.x + size.width + gap,
                center_y - height / 2,
            ),
            (
                monitor_right - center_x,
                pos.x - width - gap,
                center_y - height / 2,
            ),
        ];
        let (_, x, y) = edges.into_iter().min_by_key(|edge| edge.0).unwrap();
        (x, y)
    };

    window.set_position(PhysicalPosition::new(
        x.clamp(left, (right - width).max(left)),
        y.clamp(top, (bottom - height).max(top)),
    ))
}

fn window_size_at_scale(
    window: &WebviewWindow,
    scale: f64,
    fallback_width: f64,
    fallback_height: f64,
) -> (i32, i32) {
    let (width, height) = match (window.outer_size(), window.scale_factor()) {
        (Ok(size), Ok(current_scale)) => (
            f64::from(size.width) / current_scale,
            f64::from(size.height) / current_scale,
        ),
        _ => (fallback_width, fallback_height),
    };
    (
        (width * scale).round() as i32,
        (height * scale).round() as i32,
    )
}

fn report<T, E: std::fmt::Display>(result: Result<T, E>) {
    if let Err(error) = result {
        eprintln!("BrightnessTray: {error}");
    }
}
