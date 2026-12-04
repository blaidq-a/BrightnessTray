use slint::{PhysicalPosition, Window};
use windows::Win32::{
    Foundation::{POINT, RECT},
    Graphics::Gdi::{GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTOPRIMARY},
    UI::WindowsAndMessaging::GetCursorPos,
};

use crate::tray::IconRect;

fn monitor(point: POINT) -> Option<(RECT, RECT)> {
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe {
        GetMonitorInfoW(MonitorFromPoint(point, MONITOR_DEFAULTTOPRIMARY), &mut info)
            .as_bool()
            .then_some((info.rcMonitor, info.rcWork))
    }
}

pub fn position_flyout(window: &Window, icon: Option<IconRect>) {
    let (x, y, icon_width, icon_height) = match icon {
        Some(rect) => (
            rect.position.x as i32,
            rect.position.y as i32,
            rect.size.width as i32,
            rect.size.height as i32,
        ),
        None => {
            let mut point = POINT::default();
            let _ = unsafe { GetCursorPos(&mut point) };
            (point.x, point.y, 0, 0)
        }
    };
    let cx = x + icon_width / 2;
    let cy = y + icon_height / 2;
    let Some((bounds, work)) = monitor(POINT { x: cx, y: cy }) else {
        return;
    };
    let size = window.size();
    let (width, height) = (size.width as i32, size.height as i32);
    let gap = 12;
    let above = (cx - width / 2, y - height - gap);
    let below = (cx - width / 2, y + icon_height + gap);
    let to_right = (x + icon_width + gap, cy - height / 2);
    let to_left = (x - width - gap, cy - height / 2);
    let (x, y) = if work.left > bounds.left && cx < work.left {
        to_right
    } else if work.right < bounds.right && cx >= work.right {
        to_left
    } else if work.top > bounds.top && cy < work.top {
        below
    } else if work.bottom < bounds.bottom && cy >= work.bottom {
        above
    } else {
        [
            (bounds.bottom - cy, above),
            (cy - bounds.top, below),
            (cx - bounds.left, to_right),
            (bounds.right - cx, to_left),
        ]
        .into_iter()
        .min_by_key(|edge| edge.0)
        .unwrap()
        .1
    };
    window.set_position(PhysicalPosition::new(
        x.clamp(work.left, (work.right - width).max(work.left)),
        y.clamp(work.top, (work.bottom - height).max(work.top)),
    ));
}
