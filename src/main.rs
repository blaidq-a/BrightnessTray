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
        Foundation::{
            CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE, HWND, LPARAM, LRESULT, WPARAM,
        },
        System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
        UI::WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, DestroyWindow, PostMessageW, RegisterClassW,
            RegisterWindowMessageW, HWND_BROADCAST, WINDOW_EX_STYLE, WNDCLASSW, WS_POPUP,
        },
    },
};

slint::include_modules!();

static WAKE_MESSAGE: AtomicU32 = AtomicU32::new(0);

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

unsafe extern "system" fn wake_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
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
        let _window = WakeWindow(CreateWindowExW(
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
        // Keep both native handles alive while Slint runs the Windows message loop.
        app::run()
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("BrightnessTray: {error}");
    }
}
