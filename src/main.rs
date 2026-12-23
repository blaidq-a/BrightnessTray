#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod autostart;
mod hotkeys;
mod i18n;
mod monitors;
mod osd;
mod placement;
mod settings;
mod theme;
mod tray;
mod tray_scroll;
mod worker;

use std::sync::atomic::{AtomicU32, Ordering};
use windows::{
    core::w,
    Win32::{
        Devices::Display::GUID_DEVINTERFACE_MONITOR,
        Foundation::{
            CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE, HWND, LPARAM, LRESULT, WPARAM,
        },
        System::{
            LibraryLoader::GetModuleHandleW,
            Power::{RegisterPowerSettingNotification, POWERBROADCAST_SETTING},
            SystemServices::GUID_CONSOLE_DISPLAY_STATE,
            Threading::CreateMutexW,
        },
        UI::WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, DestroyWindow, PostMessageW, RegisterClassW,
            RegisterDeviceNotificationW, RegisterWindowMessageW, DBT_DEVICEARRIVAL,
            DBT_DEVTYP_DEVICEINTERFACE, DEVICE_NOTIFY_WINDOW_HANDLE, DEV_BROADCAST_DEVICEINTERFACE_W,
            DEV_BROADCAST_HDR, HWND_BROADCAST, PBT_APMRESUMEAUTOMATIC, PBT_POWERSETTINGCHANGE,
            WINDOW_EX_STYLE, WM_DEVICECHANGE, WM_DISPLAYCHANGE, WM_POWERBROADCAST, WNDCLASSW,
            WS_POPUP,
        },
    },
};

slint::include_modules!();

static WAKE_MESSAGE: AtomicU32 = AtomicU32::new(0);
/// Last console display state: 0 = off, 1 = on, 2 = dimmed.
static DISPLAY_STATE: AtomicU32 = AtomicU32::new(1);

struct InstanceMutex(HANDLE);

impl Drop for InstanceMutex {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

struct WakeWindow(HWND);

impl Drop for WakeWindow {
    fn drop(&mut self) {
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

/// True for messages after which the cached monitor handles may be stale.
unsafe fn is_display_event(msg: u32, wp: WPARAM, lp: LPARAM) -> bool {
    match (msg, wp.0 as u32) {
        (WM_DISPLAYCHANGE, _) | (WM_POWERBROADCAST, PBT_APMRESUMEAUTOMATIC) => true,
        (WM_DEVICECHANGE, DBT_DEVICEARRIVAL) if lp.0 != 0 => {
            // Volumes and ports are broadcast too; only monitor interfaces are registered.
            unsafe { (*(lp.0 as *const DEV_BROADCAST_HDR)).dbch_devicetype == DBT_DEVTYP_DEVICEINTERFACE }
        }
        (WM_POWERBROADCAST, PBT_POWERSETTINGCHANGE) if lp.0 != 0 => {
            let setting = unsafe { &*(lp.0 as *const POWERBROADCAST_SETTING) };
            if setting.PowerSetting != GUID_CONSOLE_DISPLAY_STATE {
                return false;
            }
            let state = u32::from(setting.Data[0]);
            DISPLAY_STATE.swap(state, Ordering::Relaxed) == 0 && state != 0
        }
        _ => false,
    }
}

/// Subscribe to monitor arrival and display on/off; both end with the window.
unsafe fn watch_displays(hwnd: HWND) {
    let filter = DEV_BROADCAST_DEVICEINTERFACE_W {
        dbcc_size: std::mem::size_of::<DEV_BROADCAST_DEVICEINTERFACE_W>() as u32,
        dbcc_devicetype: DBT_DEVTYP_DEVICEINTERFACE.0,
        dbcc_classguid: GUID_DEVINTERFACE_MONITOR,
        ..Default::default()
    };
    let target = HANDLE(hwnd.0);
    if let Err(error) =
        unsafe { RegisterDeviceNotificationW(target, (&raw const filter).cast(), DEVICE_NOTIFY_WINDOW_HANDLE) }
    {
        eprintln!("Could not watch monitor connections: {error}");
    }
    if let Err(error) = unsafe {
        RegisterPowerSettingNotification(target, &GUID_CONSOLE_DISPLAY_STATE, DEVICE_NOTIFY_WINDOW_HANDLE)
    } {
        eprintln!("Could not watch display power: {error}");
    }
}

unsafe extern "system" fn wake_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if unsafe { is_display_event(msg, wp, lp) } {
        app::displays_changed();
    }
    let wake_message = WAKE_MESSAGE.load(Ordering::Relaxed);
    if wake_message != 0 && msg == wake_message {
        app::wake();
        LRESULT(0)
    } else {
        unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let class_name = w!("BrightnessTray.WakeWindow");
    let message = unsafe { RegisterWindowMessageW(w!("BrightnessTray.ShowFlyout")) };
    if message == 0 {
        return Err(windows::core::Error::from_win32().into());
    }
    WAKE_MESSAGE.store(message, Ordering::Relaxed);
    let instance = unsafe { GetModuleHandleW(None)? }.into();
    let class = WNDCLASSW {
        lpfnWndProc: Some(wake_proc),
        hInstance: instance,
        lpszClassName: class_name,
        ..Default::default()
    };
    unsafe {
        if RegisterClassW(&class) == 0 {
            return Err(windows::core::Error::from_win32().into());
        }
        // A hidden top-level window receives HWND_BROADCAST, including during startup.
        let window = WakeWindow(CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            class_name,
            class_name,
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            instance,
            None,
        )?);
        let _mutex = InstanceMutex(CreateMutexW(
            None,
            false,
            w!("BrightnessTray.SingleInstance"),
        )?);
        if GetLastError() == ERROR_ALREADY_EXISTS {
            PostMessageW(HWND_BROADCAST, message, WPARAM(0), LPARAM(0))?;
            return Ok(());
        }
        watch_displays(window.0);
        // Keep both native handles alive while Slint runs the Windows message loop.
        app::run()
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("BrightnessTray: {error}");
    }
}
