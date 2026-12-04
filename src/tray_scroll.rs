//! Mouse-wheel over the tray icon. Tauri's tray has no wheel event, so a low-level
//! mouse hook checks whether the cursor is inside the icon rect (reported by Tauri's
//! Enter/Move tray events). The hook only does a cheap rect test and hands the delta
//! to a separate thread: LL hooks must return fast or Windows silently removes them.

use std::sync::{
    atomic::{AtomicBool, AtomicI32, Ordering},
    mpsc::{channel, Sender},
    Mutex, OnceLock,
};

use windows::Win32::{
    Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM},
    System::LibraryLoader::GetModuleHandleW,
    UI::WindowsAndMessaging::{
        CallNextHookEx, DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage, MSG,
        MSLLHOOKSTRUCT, WH_MOUSE_LL, WM_MOUSEWHEEL,
    },
};

static ENABLED: AtomicBool = AtomicBool::new(true);
static RECT: [AtomicI32; 4] = [AtomicI32::new(0), AtomicI32::new(0), AtomicI32::new(0), AtomicI32::new(0)];
static TX: OnceLock<Mutex<Sender<i32>>> = OnceLock::new();

pub fn set_icon_rect(x: i32, y: i32, w: i32, h: i32) {
    RECT[0].store(x, Ordering::Relaxed);
    RECT[1].store(y, Ordering::Relaxed);
    RECT[2].store(x + w, Ordering::Relaxed);
    RECT[3].store(y + h, Ordering::Relaxed);
}

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

unsafe extern "system" fn hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && wparam.0 as u32 == WM_MOUSEWHEEL && ENABLED.load(Ordering::Relaxed) {
        let ms = &*(lparam.0 as *const MSLLHOOKSTRUCT);
        let (l, t, r, b) = (
            RECT[0].load(Ordering::Relaxed),
            RECT[1].load(Ordering::Relaxed),
            RECT[2].load(Ordering::Relaxed),
            RECT[3].load(Ordering::Relaxed),
        );
        if r > l && ms.pt.x >= l && ms.pt.x < r && ms.pt.y >= t && ms.pt.y < b {
            let delta = (ms.mouseData >> 16) as u16 as i16 as i32;
            // try_lock: never block inside an LL hook. Only swallow if we took the event.
            if let Some(Ok(tx)) = TX.get().map(|m| m.try_lock()) {
                if tx.send(delta).is_ok() {
                    return LRESULT(1); // nothing under the tray icon should scroll
                }
            }
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

/// Install once. `on_scroll(+1 | -1)` per wheel notch, called on a background thread.
/// High-resolution wheels (deltas < 120) are accumulated into whole notches.
pub fn install<F: Fn(i32) + Send + Sync + 'static>(on_scroll: F) {
    let (tx, rx) = channel::<i32>();
    if TX.set(Mutex::new(tx)).is_err() {
        return; // already installed
    }
    std::thread::Builder::new()
        .name("tray-scroll-dispatch".into())
        .spawn(move || {
            let mut acc = 0i32;
            while let Ok(d) = rx.recv() {
                acc += d;
                while acc.abs() >= 120 {
                    let step = acc.signum();
                    acc -= step * 120;
                    on_scroll(step);
                }
            }
        })
        .expect("spawn dispatch");

    std::thread::Builder::new()
        .name("tray-scroll-hook".into())
        .spawn(|| unsafe {
            let hmod = HINSTANCE(GetModuleHandleW(None).map(|h| h.0).unwrap_or(std::ptr::null_mut()));
            let Ok(_hook) = SetWindowsHookExW(WH_MOUSE_LL, Some(hook), hmod, 0) else {
                eprintln!("tray scroll: SetWindowsHookExW failed");
                return;
            };
            // LL hooks are serviced by this thread's message loop.
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        })
        .expect("spawn hook");
}
