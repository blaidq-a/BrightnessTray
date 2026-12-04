use std::sync::Mutex;

use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt;

use crate::{hotkeys, monitors::MonitorInfo, settings::Settings, tray_scroll, worker::Controller};

#[tauri::command]
pub fn get_monitors(controller: State<'_, Controller>) -> Vec<MonitorInfo> {
    controller.monitors()
}

#[tauri::command]
pub async fn refresh_monitors(app: AppHandle) -> Result<Vec<MonitorInfo>, String> {
    let controller = app.state::<Controller>().inner().clone();
    let monitors = tauri::async_runtime::spawn_blocking(move || controller.refresh())
        .await
        .map_err(|error| error.to_string())?;
    app.emit("monitors-changed", &monitors)
        .map_err(|error| error.to_string())?;
    Ok(monitors)
}

#[tauri::command]
pub fn set_vcp(controller: State<'_, Controller>, id: String, code: u8, value: u32) {
    controller.set_vcp(&id, code, value);
}

#[tauri::command]
pub fn set_all_brightness(controller: State<'_, Controller>, value: u32) {
    controller.set_all_brightness(value);
}

#[tauri::command]
pub fn set_power(controller: State<'_, Controller>, id: String, on: bool) {
    controller.set_power(&id, on);
}

#[tauri::command]
pub fn get_settings(app: AppHandle) -> Settings {
    app.state::<Mutex<Settings>>().lock().unwrap().clone()
}

#[tauri::command]
pub fn save_settings(app: AppHandle, settings: Settings) -> Result<(), String> {
    apply_settings(&app, |_| Ok(settings))
}

#[tauri::command]
pub fn update_settings(app: AppHandle, patch: Value) -> Result<(), String> {
    let Value::Object(patch) = patch else {
        return Err("Ayar güncellemesi bir JSON nesnesi olmalıdır.".into());
    };
    apply_settings(&app, |current| {
        let mut merged = serde_json::to_value(current).map_err(|error| error.to_string())?;
        merged.as_object_mut().unwrap().extend(patch);
        serde_json::from_value(merged).map_err(|error| error.to_string())
    })
}

pub fn toggle_autostart(app: &AppHandle) -> Result<(), String> {
    apply_settings(app, |current| {
        let mut settings = current.clone();
        settings.autostart = !settings.autostart;
        Ok(settings)
    })
}

fn apply_settings(
    app: &AppHandle,
    update: impl FnOnce(&Settings) -> Result<Settings, String>,
) -> Result<(), String> {
    let state = app.state::<Mutex<Settings>>();
    let mut current = state.lock().unwrap();
    let mut settings = update(&current)?;
    settings.normalize();
    let language_changed = current.language != settings.language;
    let hotkeys_changed =
        current.hotkey_up != settings.hotkey_up || current.hotkey_down != settings.hotkey_down;
    let manager = app.autolaunch();
    let was_enabled = manager.is_enabled().map_err(|error| error.to_string())?;
    if was_enabled != settings.autostart {
        set_autostart(app, settings.autostart)?;
    }

    let result = (|| {
        if hotkeys_changed {
            hotkeys::replace(app, &settings, &current)?;
        }
        if let Err(error) = settings.save() {
            if hotkeys_changed {
                crate::report(hotkeys::register(app, &current));
            }
            return Err(error.to_string());
        }
        Ok(())
    })();
    if let Err(error) = result {
        if was_enabled != settings.autostart {
            if let Err(rollback) = set_autostart(app, was_enabled) {
                eprintln!("Could not restore autostart: {rollback}");
            }
        }
        return Err(error);
    }

    *current = settings.clone();
    tray_scroll::set_enabled(settings.scroll_enabled);
    crate::sync_autostart_menu(app, settings.autostart);
    if language_changed {
        crate::sync_language(app, &settings.language);
    }
    crate::report(app.emit("settings-changed", &settings));
    Ok(())
}

fn set_autostart(app: &AppHandle, enabled: bool) -> Result<(), String> {
    let manager = app.autolaunch();
    if enabled {
        manager.enable()
    } else {
        manager.disable()
    }
    .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn open_settings(app: AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window("settings") {
        window.show()?;
        window.set_focus()?;
    }
    Ok(())
}

#[tauri::command]
pub fn hide_flyout(app: AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window("flyout") {
        window.hide()?;
    }
    Ok(())
}

#[tauri::command]
pub fn reposition_flyout(app: AppHandle) -> tauri::Result<()> {
    crate::reposition_flyout(&app)
}
