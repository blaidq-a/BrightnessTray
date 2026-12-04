use std::{ffi::c_void, mem::size_of, ptr};

use tiny_skia::{
    Color, FillRule, LineCap, Mask, Paint, Path, PathBuilder, Pixmap, Rect, Stroke, Transform,
};
use windows::{
    core::{w, Error, PCWSTR, Result},
    Win32::{
        Foundation::{
            GetLastError, COLORREF, ERROR_CLASS_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT,
            RECT, SIZE, WPARAM,
        },
        Graphics::Gdi::{
            CreateCompatibleDC, CreateDIBSection, CreateFontW, DeleteDC, DeleteObject, DrawTextW, GdiFlush,
            GetDC, GetMonitorInfoW, GetTextFaceW, MonitorFromPoint, ReleaseDC, SelectObject,
            SetBkColor, SetBkMode, SetTextColor, AC_SRC_ALPHA, AC_SRC_OVER, ANTIALIASED_QUALITY,
            BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, CLIP_DEFAULT_PRECIS,
            DEFAULT_CHARSET, DEFAULT_PITCH, DIB_RGB_COLORS, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE,
            DT_VCENTER, FF_DONTCARE, FW_NORMAL, HBITMAP, HFONT, MONITORINFO,
            MONITOR_DEFAULTTOPRIMARY, OUT_DEFAULT_PRECIS, TRANSPARENT,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI},
            WindowsAndMessaging::{
                CreateWindowExW, DefWindowProcW, DestroyWindow, FindWindowW, GetWindowRect, IsWindowVisible,
                RegisterClassW, ShowWindow,
                UpdateLayeredWindow, HTTRANSPARENT, SW_HIDE, SW_SHOWNOACTIVATE, ULW_ALPHA,
                WM_NCHITTEST, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
                WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
            },
        },
    },
};

const PILL_WIDTH: f32 = 188.0;
const PILL_HEIGHT: f32 = 48.0;
const PILL_RADIUS: f32 = 24.0;
const MARGIN: f32 = 8.0;
const WINDOW_WIDTH: f32 = PILL_WIDTH + 2.0 * MARGIN; // 204
const WINDOW_HEIGHT: f32 = PILL_HEIGHT + 2.0 * MARGIN; // 64
const BOTTOM_OFFSET: f32 = 24.0;
/// Height kept clear for a taskbar that reserves no work area (auto-hide / floating).
const TASKBAR_BAND: f32 = 64.0;

pub struct Osd {
    hwnd: HWND,
}

impl Osd {
    pub fn new() -> Result<Self> {
        let class_name = w!("BrightnessTray.Osd");
        let instance = unsafe { GetModuleHandleW(None)? }.into();
        let class = WNDCLASSW {
            lpfnWndProc: Some(osd_proc),
            hInstance: instance,
            lpszClassName: class_name,
            ..Default::default()
        };
        unsafe {
            if RegisterClassW(&class) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
                return Err(Error::from_win32());
            }
            let ex_style = WS_EX_LAYERED
                | WS_EX_TRANSPARENT
                | WS_EX_NOACTIVATE
                | WS_EX_TOOLWINDOW
                | WS_EX_TOPMOST;
            let hwnd = CreateWindowExW(
                ex_style,
                class_name,
                w!("BrightnessTray OSD"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                instance,
                None,
            )?;
            Ok(Self { hwnd })
        }
    }

    pub fn show(&self, percent: u32, dark: bool, accent: (u8, u8, u8)) {
        let (work, monitor, scale) = primary_monitor_work_and_scale();
        let Some(pixmap) = render_pixmap(percent, dark, accent, scale) else {
            return;
        };
        let width = pixmap.width() as i32;
        let pos_x = work.left + (work.right - work.left - width) / 2;
        let pill_bottom_in_win = ((MARGIN + PILL_HEIGHT) * scale).round() as i32;
        let bottom_gap = (BOTTOM_OFFSET * scale).round() as i32;
        let base = taskbar_safe_bottom(&work, &monitor, scale);
        let pos_y = (base - bottom_gap - pill_bottom_in_win).max(work.top);

        if update_layered_window(self.hwnd, &pixmap, POINT { x: pos_x, y: pos_y }).is_ok() {
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            }
        }
    }

    pub fn hide(&self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }
}

impl Drop for Osd {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

unsafe extern "system" fn osd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_NCHITTEST {
        LRESULT(HTTRANSPARENT as isize)
    } else {
        unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
    }
}

/// Bottom edge the OSD must stay above. Auto-hide or floating taskbars reserve no
/// work area, so fall back to the visible taskbar rect or a taskbar-sized band.
fn taskbar_safe_bottom(work: &RECT, monitor: &RECT, scale: f32) -> i32 {
    let mut bottom = work.bottom;
    if work.bottom >= monitor.bottom {
        bottom = monitor.bottom - (TASKBAR_BAND * scale).round() as i32;
    }
    let tray = unsafe { FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null()) };
    if let Ok(tray) = tray {
        let mut rect = RECT::default();
        let visible = unsafe { IsWindowVisible(tray).as_bool() };
        if visible && unsafe { GetWindowRect(tray, &mut rect) }.is_ok() {
            let docked_bottom = rect.bottom >= monitor.bottom - 2
                && rect.top > (monitor.top + monitor.bottom) / 2
                && rect.top < monitor.bottom;
            if docked_bottom {
                bottom = bottom.min(rect.top);
            }
        }
    }
    bottom
}

fn primary_monitor_work_and_scale() -> (RECT, RECT, f32) {
    let hmon = unsafe { MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY) };
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let fallback = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };
    let (work, monitor) = if unsafe { GetMonitorInfoW(hmon, &mut info).as_bool() } {
        (info.rcWork, info.rcMonitor)
    } else {
        (fallback, fallback)
    };
    let mut dpi_x = 96u32;
    let mut dpi_y = 96u32;
    let scale = if unsafe { GetDpiForMonitor(hmon, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) }
        .is_ok()
        && dpi_x > 0
    {
        dpi_x as f32 / 96.0
    } else {
        1.0
    };
    (work, monitor, scale)
}

fn rounded_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    let k = 0.552_284_75 * r;
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    if r > 0.0 {
        pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    }
    pb.line_to(x + w, y + h - r);
    if r > 0.0 {
        pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    }
    pb.line_to(x + r, y + h);
    if r > 0.0 {
        pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    }
    pb.line_to(x, y + r);
    if r > 0.0 {
        pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    }
    pb.close();
    pb.finish()
}

fn render_pixmap(percent: u32, dark: bool, accent: (u8, u8, u8), scale: f32) -> Option<Pixmap> {
    let percent = percent.min(100);
    let width = (WINDOW_WIDTH * scale).round().max(1.0) as u32;
    let height = (WINDOW_HEIGHT * scale).round().max(1.0) as u32;
    let mut pixmap = Pixmap::new(width, height)?;

    let pill_x = MARGIN * scale;
    let pill_y = MARGIN * scale;
    let pill_w = PILL_WIDTH * scale;
    let pill_h = PILL_HEIGHT * scale;
    let pill_r = PILL_RADIUS * scale;

    // Soft drop shadow inside the 8px transparent margin.
    let shadow_layers: [(f32, f32, f32); 6] = [
        (6.0, 1.8, 0.012),
        (5.0, 1.5, 0.020),
        (4.0, 1.2, 0.030),
        (3.0, 0.9, 0.044),
        (2.0, 0.6, 0.060),
        (1.0, 0.3, 0.080),
    ];
    let shadow_strength = if dark { 1.0 } else { 0.7 };
    for (expand, dy, alpha) in shadow_layers {
        let e = expand * scale;
        let y_off = dy * scale;
        if let Some(path) = rounded_rect_path(
            pill_x - e,
            pill_y - e + y_off,
            pill_w + 2.0 * e,
            pill_h + 2.0 * e,
            pill_r + e,
        ) {
            let mut paint = Paint::default();
            paint.set_color(Color::from_rgba(0.0, 0.0, 0.0, alpha * shadow_strength)?);
            paint.anti_alias = true;
            pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
        }
    }

    // Pill background.
    let bg = if dark {
        Color::from_rgba8(0x1c, 0x1c, 0x1c, 0xff)
    } else {
        Color::from_rgba8(0xf3, 0xf3, 0xf3, 0xff)
    };
    if let Some(pill_path) = rounded_rect_path(pill_x, pill_y, pill_w, pill_h, pill_r) {
        let mut paint = Paint::default();
        paint.set_color(bg);
        paint.anti_alias = true;
        pixmap.fill_path(&pill_path, &paint, FillRule::Winding, Transform::identity(), None);
    }

    // 1px inner border.
    let border_w = 1.0 * scale;
    let inset = border_w * 0.5;
    if let Some(border_path) = rounded_rect_path(
        pill_x + inset,
        pill_y + inset,
        pill_w - border_w,
        pill_h - border_w,
        pill_r - inset,
    ) {
        let border_color = if dark {
            Color::from_rgba(1.0, 1.0, 1.0, 0.08)?
        } else {
            Color::from_rgba(0.0, 0.0, 0.0, 0.07)?
        };
        let mut paint = Paint::default();
        paint.set_color(border_color);
        paint.anti_alias = true;
        let stroke = Stroke {
            width: border_w,
            ..Stroke::default()
        };
        pixmap.stroke_path(&border_path, &paint, &stroke, Transform::identity(), None);
    }

    let fg_rgb = if dark {
        (0xff_u8, 0xff_u8, 0xff_u8)
    } else {
        (0x1a_u8, 0x1a_u8, 0x1a_u8)
    };

    // Sun icon: 16x16 at padding-left 18, vertically centered.
    let sun_cx = pill_x + (18.0 + 8.0) * scale;
    let sun_cy = pill_y + (PILL_HEIGHT * 0.5) * scale;
    let mut fg_paint = Paint::default();
    fg_paint.set_color(Color::from_rgba8(fg_rgb.0, fg_rgb.1, fg_rgb.2, 0xff));
    fg_paint.anti_alias = true;
    let sun_stroke = Stroke {
        width: 1.5 * scale,
        line_cap: LineCap::Round,
        ..Stroke::default()
    };
    if let Some(circle) = PathBuilder::from_circle(sun_cx, sun_cy, 3.25 * scale) {
        pixmap.stroke_path(&circle, &fg_paint, &sun_stroke, Transform::identity(), None);
    }
    let mut rays_pb = PathBuilder::new();
    let r_in = 5.5 * scale;
    let r_out = 7.5 * scale;
    for i in 0..8 {
        let angle = (i as f32) * std::f32::consts::FRAC_PI_4;
        let (sin, cos) = angle.sin_cos();
        rays_pb.move_to(sun_cx + cos * r_in, sun_cy + sin * r_in);
        rays_pb.line_to(sun_cx + cos * r_out, sun_cy + sin * r_out);
    }
    if let Some(rays) = rays_pb.finish() {
        pixmap.stroke_path(&rays, &fg_paint, &sun_stroke, Transform::identity(), None);
    }

    // Progress track: padding-left 18 + icon 16 + gap 14 = 48; right = 188 - 18 - 28 - 14 = 128 -> width 80.
    let track_x = pill_x + (18.0 + 16.0 + 14.0) * scale;
    let track_w = (PILL_WIDTH - 18.0 - 16.0 - 14.0 - 14.0 - 28.0 - 18.0) * scale;
    let track_h = 4.0 * scale;
    let track_r = 2.0 * scale;
    let track_y = pill_y + (PILL_HEIGHT - 4.0) * 0.5 * scale;
    if let Some(track_path) = rounded_rect_path(track_x, track_y, track_w, track_h, track_r) {
        let mut rail_paint = Paint::default();
        rail_paint.set_color(Color::from_rgba(
            138.0 / 255.0,
            138.0 / 255.0,
            138.0 / 255.0,
            0.6,
        )?);
        rail_paint.anti_alias = true;
        pixmap.fill_path(&track_path, &rail_paint, FillRule::Winding, Transform::identity(), None);

        if percent > 0 {
            let fill_w = track_w * (percent as f32 / 100.0);
            let mut mask = Mask::new(width, height);
            if let Some(ref mut mask) = mask {
                mask.fill_path(&track_path, FillRule::Winding, true, Transform::identity());
            }
            let fill_path = if fill_w >= track_h {
                rounded_rect_path(track_x, track_y, fill_w, track_h, track_r)
            } else {
                Rect::from_xywh(track_x, track_y, fill_w, track_h).map(PathBuilder::from_rect)
            };
            if let Some(fill_path) = fill_path {
                let mut fill_paint = Paint::default();
                fill_paint.set_color(Color::from_rgba8(accent.0, accent.1, accent.2, 0xff));
                fill_paint.anti_alias = true;
                pixmap.fill_path(
                    &fill_path,
                    &fill_paint,
                    FillRule::Winding,
                    Transform::identity(),
                    mask.as_ref(),
                );
            }
        }
    }

    // Percentage number: right-aligned in 28px box, padding-right 18, vertically centered.
    let num_x = (pill_x + (PILL_WIDTH - 18.0 - 28.0) * scale).round() as i32;
    let num_y = pill_y.round() as i32;
    let num_w = (28.0 * scale).round().max(1.0) as i32;
    let num_h = pill_h.round().max(1.0) as i32;
    draw_number_gdi(&mut pixmap, percent, num_x, num_y, num_w, num_h, scale, fg_rgb);

    Some(pixmap)
}

fn create_osd_font(height: i32, face: PCWSTR) -> HFONT {
    unsafe {
        CreateFontW(
            height,
            0,
            0,
            0,
            FW_NORMAL.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET.0 as u32,
            OUT_DEFAULT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32,
            ANTIALIASED_QUALITY.0 as u32,
            (DEFAULT_PITCH.0 as u32) | (FF_DONTCARE.0 as u32),
            face,
        )
    }
}

fn draw_number_gdi(
    pixmap: &mut Pixmap,
    percent: u32,
    dst_x: i32,
    dst_y: i32,
    box_w: i32,
    box_h: i32,
    scale: f32,
    fg_rgb: (u8, u8, u8),
) {
    if box_w <= 0 || box_h <= 0 {
        return;
    }
    unsafe {
        let mem_dc = CreateCompatibleDC(None);
        if mem_dc.is_invalid() {
            return;
        }
        let bmi = top_down_bmi(box_w, box_h);
        let mut bits: *mut c_void = ptr::null_mut();
        let Ok(dib) = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) else {
            let _ = DeleteDC(mem_dc);
            return;
        };
        if bits.is_null() {
            let _ = DeleteObject(dib);
            let _ = DeleteDC(mem_dc);
            return;
        }
        let byte_len = (box_w as usize) * (box_h as usize) * 4;
        ptr::write_bytes(bits.cast::<u8>(), 0, byte_len);

        let old_bmp = SelectObject(mem_dc, dib);
        let font_height = -((14.0 * scale).round().max(1.0) as i32);
        let mut font = create_osd_font(font_height, w!("Segoe UI Variable Text"));
        let old_font = SelectObject(mem_dc, font);

        let mut face_buf = [0u16; 64];
        let face_len = GetTextFaceW(mem_dc, Some(&mut face_buf)) as usize;
        let mapped = String::from_utf16_lossy(&face_buf[..face_len.min(face_buf.len())]);
        if !mapped.contains("Segoe UI Variable") {
            let fallback = create_osd_font(font_height, w!("Segoe UI"));
            if !fallback.is_invalid() {
                SelectObject(mem_dc, fallback);
                let _ = DeleteObject(font);
                font = fallback;
            }
        }

        SetBkMode(mem_dc, TRANSPARENT);
        SetBkColor(mem_dc, COLORREF(0));
        SetTextColor(mem_dc, COLORREF(0x00FF_FFFF));

        let mut rect = RECT {
            left: 0,
            top: 0,
            right: box_w,
            bottom: box_h,
        };
        let mut text: Vec<u16> = percent.to_string().encode_utf16().collect();
        DrawTextW(
            mem_dc,
            &mut text,
            &mut rect,
            DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );

        let _ = GdiFlush();
        let src = std::slice::from_raw_parts(bits.cast::<u8>(), byte_len);
        let pm_w = pixmap.width() as i32;
        let pm_h = pixmap.height() as i32;
        let dst = pixmap.data_mut();
        let fr = fg_rgb.0 as f32;
        let fg = fg_rgb.1 as f32;
        let fb = fg_rgb.2 as f32;

        for ly in 0..box_h {
            let py = dst_y + ly;
            if py < 0 || py >= pm_h {
                continue;
            }
            for lx in 0..box_w {
                let px = dst_x + lx;
                if px < 0 || px >= pm_w {
                    continue;
                }
                let si = ((ly * box_w + lx) * 4) as usize;
                let b = src[si] as u32;
                let g = src[si + 1] as u32;
                let r = src[si + 2] as u32;
                let lum = r * 77 + g * 150 + b * 29;
                if lum == 0 {
                    continue;
                }
                let cov = (lum as f32) / (256.0 * 255.0);
                let inv = 1.0 - cov;
                let di = ((py * pm_w + px) * 4) as usize;
                // Premultiplied SourceOver: out_c = fg*cov + dst_c*(1-cov), out_a = cov + dst_a*(1-cov).
                dst[di] = (fr * cov + (dst[di] as f32) * inv).round().clamp(0.0, 255.0) as u8;
                dst[di + 1] =
                    (fg * cov + (dst[di + 1] as f32) * inv).round().clamp(0.0, 255.0) as u8;
                dst[di + 2] =
                    (fb * cov + (dst[di + 2] as f32) * inv).round().clamp(0.0, 255.0) as u8;
                dst[di + 3] =
                    (255.0 * cov + (dst[di + 3] as f32) * inv).round().clamp(0.0, 255.0) as u8;
            }
        }

        SelectObject(mem_dc, old_font);
        SelectObject(mem_dc, old_bmp);
        let _ = DeleteObject(font);
        let _ = DeleteObject(dib);
        let _ = DeleteDC(mem_dc);
    }
}

fn top_down_bmi(width: i32, height: i32) -> BITMAPINFO {
    BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height, // top-down DIB
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    }
}

fn update_layered_window(hwnd: HWND, pixmap: &Pixmap, pt_dst: POINT) -> Result<()> {
    let width = pixmap.width() as i32;
    let height = pixmap.height() as i32;
    unsafe {
        let screen_dc = GetDC(None);
        let mem_dc = CreateCompatibleDC(screen_dc);
        if mem_dc.is_invalid() {
            let _ = ReleaseDC(None, screen_dc);
            return Err(Error::from_win32());
        }

        let bmi = top_down_bmi(width, height);
        let mut bits: *mut c_void = ptr::null_mut();
        let dib_res = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0);
        let dib: HBITMAP = match dib_res {
            Ok(bmp) if !bits.is_null() => bmp,
            Ok(bmp) => {
                let _ = DeleteObject(bmp);
                let _ = DeleteDC(mem_dc);
                let _ = ReleaseDC(None, screen_dc);
                return Err(Error::from_win32());
            }
            Err(err) => {
                let _ = DeleteDC(mem_dc);
                let _ = ReleaseDC(None, screen_dc);
                return Err(err);
            }
        };

        // Copy premultiplied RGBA -> premultiplied BGRA.
        let src = pixmap.data();
        let dst = std::slice::from_raw_parts_mut(bits.cast::<u8>(), src.len());
        for (s, d) in src.chunks_exact(4).zip(dst.chunks_exact_mut(4)) {
            d[0] = s[2]; // B
            d[1] = s[1]; // G
            d[2] = s[0]; // R
            d[3] = s[3]; // A
        }

        let old_bmp = SelectObject(mem_dc, dib);
        let size = SIZE {
            cx: width,
            cy: height,
        };
        let pt_src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let result = UpdateLayeredWindow(
            hwnd,
            screen_dc,
            Some(&pt_dst),
            Some(&size),
            mem_dc,
            Some(&pt_src),
            COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        );

        SelectObject(mem_dc, old_bmp);
        let _ = DeleteObject(dib);
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(None, screen_dc);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn osd_renders_pill_at_scale_1() {
        let pixmap = render_pixmap(65, true, (0x4c, 0xc2, 0xff), 1.0).expect("pixmap");
        assert_eq!(pixmap.width(), 204);
        assert_eq!(pixmap.height(), 64);

        // Corner (0, 0) outside shadow and pill must be fully transparent.
        assert_eq!(pixmap.pixel(0, 0).unwrap().alpha(), 0);

        // Pill center must be opaque.
        assert_eq!(pixmap.pixel(102, 32).unwrap().alpha(), 255);

        // Left curve at mid-height (pill left edge x=8, y=32) has partial/full alpha.
        let edge_alpha = pixmap.pixel(8, 32).unwrap().alpha();
        assert!(
            edge_alpha > 0,
            "expected left curve edge alpha > 0, got {edge_alpha}"
        );

        // Number box (x: 8+142..8+170, y: 8..56) contains bright foreground glyph pixels.
        let has_glyph = (150..178).any(|x| {
            (16..48).any(|y| {
                let p = pixmap.pixel(x, y).unwrap();
                p.red() > 128 && p.alpha() == 255
            })
        });
        assert!(has_glyph, "expected rendered percentage digits in number box");
    }
}
