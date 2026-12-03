use std::{
    sync::{
        atomic::{AtomicU64, Ordering},
        Mutex,
    },
    time::Duration,
};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use crate::{
    settings::Settings,
    worker::{average_pct, Controller},
};

fn parse_shortcuts(settings: &Settings) -> Result<[Option<Shortcut>; 2], String> {
    let parse = |value: &str| {
        let value = value.trim();
        if value.is_empty() {
            Ok(None)
        } else {
            value
                .parse::<Shortcut>()
                .map(Some)
                .map_err(|error| format!("{value}: {error}"))
        }
    };
    let up = parse(&settings.hotkey_up)?;
    let down = parse(&settings.hotkey_down)?;
    if up.is_some() && up == down {
        return Err("Aynı tuş birleşimi iki kısayola atanamaz.".into());
    }
    Ok([up, down])
}

pub fn register(app: &AppHandle, settings: &Settings) -> Result<(), String> {
    install_shortcuts(app, parse_shortcuts(settings)?)
}

pub fn replace(app: &AppHandle, settings: &Settings, previous: &Settings) -> Result<(), String> {
    let next = parse_shortcuts(settings)?;
    if let Err(error) = install_shortcuts(app, next) {
        return match register(app, previous) {
            Ok(()) => Err(error),
            Err(rollback) => Err(format!(
                "{error}. Önceki kısayollar geri yüklenemedi: {rollback}"
            )),
        };
    }
    Ok(())
}

fn install_shortcuts(app: &AppHandle, parsed: [Option<Shortcut>; 2]) -> Result<(), String> {
    let shortcuts = app.global_shortcut();
    shortcuts
        .unregister_all()
        .map_err(|error| error.to_string())?;
    for (shortcut, direction) in parsed.into_iter().zip([1, -1]) {
        let Some(shortcut) = shortcut else { continue };
        shortcuts
            .on_shortcut(shortcut, move |app, _, event| {
                if event.state == ShortcutState::Pressed {
                    adjust_brightness(app, direction);
                }
            })
            .map_err(|error| format!("{shortcut}: {error}"))?;
    }
    Ok(())
}

pub fn adjust_brightness(app: &AppHandle, direction: i32) {
    let (step, osd_enabled) = {
        let state = app.state::<Mutex<Settings>>();
        let settings = state.lock().unwrap();
        (settings.step.min(100) as i32, settings.show_osd)
    };
    let monitors = app
        .state::<Controller>()
        .adjust_all_brightness(direction.saturating_mul(step).clamp(-100, 100));
    if let Err(error) = app.emit("monitors-changed", &monitors) {
        eprintln!("Could not emit monitor update: {error}");
    }
    if osd_enabled && !monitors.is_empty() {
        show_osd(app, average_pct(&monitors));
    }
}

#[derive(Clone, Serialize)]
struct OsdPayload {
    value: u32,
}

static OSD_GENERATION: AtomicU64 = AtomicU64::new(0);

pub fn show_osd(app: &AppHandle, value: u32) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(window) = handle.get_webview_window("osd") else {
            return;
        };

        if let Ok(Some(monitor)) = window.primary_monitor() {
            let work = monitor.work_area();
            let scale = monitor.scale_factor();
            let (width, height) = crate::window_size_at_scale(&window, scale, 220.0, 64.0);
            let x = work.position.x + (work.size.width as i32 - width) / 2;
            let y = work.position.y
                + (work.size.height as i32 - height - (120.0 * scale) as i32).max(0);
            let _ = window.set_position(PhysicalPosition::new(x, y));
        }

        if let Err(error) = window.show() {
            eprintln!("Could not show OSD: {error}");
            return;
        }
        let generation = OSD_GENERATION.fetch_add(1, Ordering::Relaxed) + 1;
        let _ = window.emit("osd-show", OsdPayload { value });
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(50));
            let retry = window.clone();
            let _ = window.run_on_main_thread(move || {
                if OSD_GENERATION.load(Ordering::Relaxed) == generation {
                    let _ = retry.emit("osd-show", OsdPayload { value });
                }
            });
            std::thread::sleep(Duration::from_millis(1750));
            let dispatcher = window.clone();
            let _ = dispatcher.run_on_main_thread(move || {
                if OSD_GENERATION.load(Ordering::Relaxed) == generation {
                    let _ = window.hide();
                }
            });
        });
    });
}
