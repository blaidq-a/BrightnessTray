use slint::Color;
use windows::{
    core::w,
    Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD},
};

use crate::Theme;

pub fn system_dark() -> bool {
    let mut value = 1u32;
    let mut size = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&mut value as *mut u32).cast()),
            Some(&mut size),
        )
    };
    status.is_ok() && value == 0
}

pub fn resolved_dark(name: &str) -> bool {
    match name {
        "dark" | "forest" | "sunset" => true,
        "light" | "sakura" | "ocean" => false,
        _ => system_dark(),
    }
}

struct PaletteSpec {
    dark: bool,
    resolved_name: &'static str,
    // CSS RRGGBBAA colors matching docs/legacy-ui/fluent.css & themes.css
    bg: u32,
    surface: u32,
    surface_alt: u32,
    panel_footer: u32,
    card_hover: u32,
    control: u32,
    control_hover: u32,
    control_active: u32,
    subtle_hover: u32,
    subtle_active: u32,
    badge: u32,
    text: u32,
    text_dim: u32,
    text_tertiary: u32,
    accent: u32,
    accent_hover: u32,
    accent_active: u32,
    accent_subtle: u32,
    accent_border: u32,
    accent_text: u32,
    recording_text: u32,
    border: u32,
    border_card: u32,
    border_control: u32,
    border_control_bottom: u32,
    border_divider: u32,
    track: u32,
    thumb_bg: u32,
    thumb_border: u32,
    toggle_border: u32,
    toggle_knob: u32,
    toggle_bg: u32,
    toggle_bg_hover: u32,
    danger_text: u32,
    success_text: u32,
    shimmer_base: u32,
    // Opaque, non-pure-black colors for the LWA_COLORKEY OSD pill
    osd_bg: u32,
    osd_border: u32,
    osd_text: u32,
    osd_track: u32,
}

fn c(rgba: u32) -> Color {
    Color::from_argb_encoded(rgba.rotate_right(8))
}

const LIGHT: PaletteSpec = PaletteSpec {
    dark: false,
    resolved_name: "light",
    bg: 0xf3f3f3ff,
    surface: 0xffffffb8,
    surface_alt: 0xf9f9f98f,
    panel_footer: 0xebebebb8,
    card_hover: 0xffffffe0,
    control: 0xffffffbf,
    control_hover: 0xf9f9f9e6,
    control_active: 0xf5f5f5a6,
    subtle_hover: 0x0000000b,
    subtle_active: 0x00000006,
    badge: 0x0000000e,
    text: 0x000000e4,
    text_dim: 0x0000009b,
    text_tertiary: 0x00000072,
    accent: 0x0067c0ff,
    accent_hover: 0x005fb8ff,
    accent_active: 0x00529eff,
    accent_subtle: 0x0067c01a,
    accent_border: 0x0067c047,
    accent_text: 0xffffffff,
    recording_text: 0x0067c0ff,
    border: 0x7575753d,
    border_card: 0x00000010,
    border_control: 0x00000017,
    border_control_bottom: 0x00000038,
    border_divider: 0x00000011,
    track: 0x00000038,
    thumb_bg: 0xffffffff,
    thumb_border: 0x00000029,
    toggle_border: 0x00000073,
    toggle_knob: 0x0000009e,
    toggle_bg: 0x00000005,
    toggle_bg_hover: 0x0000000e,
    danger_text: 0xc42b1cff,
    success_text: 0x0f7b0fff,
    shimmer_base: 0x0000000e,
    osd_bg: 0xf3f3f3ff,
    osd_border: 0xd6d6d6ff,
    osd_text: 0x1a1a1aff,
    osd_track: 0xc4c4c4ff,
};

const DARK: PaletteSpec = PaletteSpec {
    dark: true,
    resolved_name: "dark",
    bg: 0x202020ff,
    surface: 0xffffff0e,
    surface_alt: 0xffffff09,
    panel_footer: 0x191919c7,
    card_hover: 0xffffff16,
    control: 0xffffff11,
    control_hover: 0xffffff18,
    control_active: 0xffffff0a,
    subtle_hover: 0xffffff11,
    subtle_active: 0xffffff0b,
    badge: 0xffffff14,
    text: 0xffffffff,
    text_dim: 0xffffffc8,
    text_tertiary: 0xffffff8b,
    accent: 0x4cc2ffff,
    accent_hover: 0x60cdffff,
    accent_active: 0x38b2f0ff,
    accent_subtle: 0x4cc2ff24,
    accent_border: 0x4cc2ff57,
    accent_text: 0x000000ff,
    recording_text: 0x4cc2ffff,
    border: 0xffffff18,
    border_card: 0xffffff12,
    border_control: 0xffffff18,
    border_control_bottom: 0xffffff29,
    border_divider: 0xffffff14,
    track: 0xffffff42,
    thumb_bg: 0x454545ff,
    thumb_border: 0xffffff24,
    toggle_border: 0xffffff8b,
    toggle_knob: 0xffffffc8,
    toggle_bg: 0xffffff08,
    toggle_bg_hover: 0xffffff13,
    danger_text: 0xff99a4ff,
    success_text: 0x6ccb5fff,
    shimmer_base: 0xffffff0e,
    osd_bg: 0x2c2c2cff,
    osd_border: 0x454545ff,
    osd_text: 0xffffffff,
    osd_track: 0x5c5c5cff,
};

const SAKURA: PaletteSpec = PaletteSpec {
    dark: false,
    resolved_name: "sakura",
    bg: 0xfff5f8ff,
    surface: 0xfffafcff,
    surface_alt: 0xfff0f5ff,
    panel_footer: 0xfdecf2ff,
    card_hover: 0xffffffff,
    control: 0xffffffff,
    control_hover: 0xfff6f9ff,
    control_active: 0xfcebf1ff,
    subtle_hover: 0xe7548014,
    subtle_active: 0xe7548024,
    badge: 0xe754801c,
    text: 0x4a2a35ff,
    text_dim: 0x734957ff,
    text_tertiary: 0x875c6aff,
    accent: 0xe75480ff,
    accent_hover: 0xd04070ff,
    accent_active: 0xb83260ff,
    accent_subtle: 0xe754801f,
    accent_border: 0xe7548057,
    accent_text: 0xffffffff,
    recording_text: 0xb83260ff,
    border: 0xe754803d,
    border_card: 0xe7548029,
    border_control: 0xe7548038,
    border_control_bottom: 0xb8326057,
    border_divider: 0xe7548024,
    track: 0xe7548038,
    thumb_bg: 0xfffafcff,
    thumb_border: 0xe7548059,
    toggle_border: 0x7349578c,
    toggle_knob: 0x734957ff,
    toggle_bg: 0xe754800a,
    toggle_bg_hover: 0xe754801a,
    danger_text: 0xb82538ff,
    success_text: 0x166d3bff,
    shimmer_base: 0xe7548014,
    osd_bg: 0xfff5f8ff,
    osd_border: 0xf0bfd0ff,
    osd_text: 0x4a2a35ff,
    osd_track: 0xe8c5d1ff,
};

const FOREST: PaletteSpec = PaletteSpec {
    dark: true,
    resolved_name: "forest",
    bg: 0x14201aff,
    surface: 0x1c2b23ff,
    surface_alt: 0x18261fff,
    panel_footer: 0x0f1914ff,
    card_hover: 0x22342aff,
    control: 0x23362cff,
    control_hover: 0x2a4035ff,
    control_active: 0x1a2921ff,
    subtle_hover: 0x5fd39a1a,
    subtle_active: 0x5fd39a29,
    badge: 0x5fd39a24,
    text: 0xe6f2eaff,
    text_dim: 0xa9c4b3ff,
    text_tertiary: 0x84a390ff,
    accent: 0x5fd39aff,
    accent_hover: 0x75dfa9ff,
    accent_active: 0x48be84ff,
    accent_subtle: 0x5fd39a24,
    accent_border: 0x5fd39a57,
    accent_text: 0x0b1a12ff,
    recording_text: 0x5fd39aff,
    border: 0x5fd39a2e,
    border_card: 0xe6f2ea17,
    border_control: 0xe6f2ea1f,
    border_control_bottom: 0x5fd39a3d,
    border_divider: 0xe6f2ea17,
    track: 0xe6f2ea3d,
    thumb_bg: 0x2a4035ff,
    thumb_border: 0x5fd39a57,
    toggle_border: 0xa9c4b394,
    toggle_knob: 0xc8ded0ff,
    toggle_bg: 0xe6f2ea0a,
    toggle_bg_hover: 0x5fd39a1a,
    danger_text: 0xff99a4ff,
    success_text: 0x75dfa9ff,
    shimmer_base: 0xe6f2ea0f,
    osd_bg: 0x1c2b23ff,
    osd_border: 0x335040ff,
    osd_text: 0xe6f2eaff,
    osd_track: 0x485e51ff,
};

const SUNSET: PaletteSpec = PaletteSpec {
    dark: true,
    resolved_name: "sunset",
    bg: 0x2a1a17ff,
    surface: 0x36221dff,
    surface_alt: 0x301e1aff,
    panel_footer: 0x221412ff,
    card_hover: 0x402923ff,
    control: 0x432b25ff,
    control_hover: 0x4e332cff,
    control_active: 0x34201bff,
    subtle_hover: 0xff8a5c1c,
    subtle_active: 0xff8a5c2e,
    badge: 0xff8a5c26,
    text: 0xfbe9e2ff,
    text_dim: 0xd8b6aaff,
    text_tertiary: 0xba9588ff,
    accent: 0xff8a5cff,
    accent_hover: 0xffa07aff,
    accent_active: 0xe87347ff,
    accent_subtle: 0xff8a5c26,
    accent_border: 0xff8a5c5c,
    accent_text: 0x22100bff,
    recording_text: 0xff8a5cff,
    border: 0xff8a5c33,
    border_card: 0xfbe9e21a,
    border_control: 0xfbe9e221,
    border_control_bottom: 0xff8a5c47,
    border_divider: 0xfbe9e21a,
    track: 0xfbe9e240,
    thumb_bg: 0x4e332cff,
    thumb_border: 0xff8a5c5c,
    toggle_border: 0xd8b6aa94,
    toggle_knob: 0xebd1c7ff,
    toggle_bg: 0xfbe9e20a,
    toggle_bg_hover: 0xff8a5c1f,
    danger_text: 0xff9e9eff,
    success_text: 0x7ee081ff,
    shimmer_base: 0xfbe9e20f,
    osd_bg: 0x36221dff,
    osd_border: 0x5c3a31ff,
    osd_text: 0xfbe9e2ff,
    osd_track: 0x694e46ff,
};

const OCEAN: PaletteSpec = PaletteSpec {
    dark: false,
    resolved_name: "ocean",
    bg: 0xf2fafcff,
    surface: 0xffffffff,
    surface_alt: 0xeaf6f9ff,
    panel_footer: 0xe6f4f8ff,
    card_hover: 0xf7fcfdff,
    control: 0xffffffff,
    control_hover: 0xf2fafcff,
    control_active: 0xe4f3f7ff,
    subtle_hover: 0x0e8fb014,
    subtle_active: 0x0e8fb024,
    badge: 0x0e8fb01c,
    text: 0x10303aff,
    text_dim: 0x355b67ff,
    text_tertiary: 0x4b707cff,
    accent: 0x0e8fb0ff,
    accent_hover: 0x0b7a97ff,
    accent_active: 0x086680ff,
    accent_subtle: 0x0e8fb01c,
    accent_border: 0x0e8fb04d,
    accent_text: 0xffffffff,
    recording_text: 0x086680ff,
    border: 0x0e8fb038,
    border_card: 0x0e8fb024,
    border_control: 0x10303a24,
    border_control_bottom: 0x0e8fb057,
    border_divider: 0x0e8fb021,
    track: 0x10303a33,
    thumb_bg: 0xffffffff,
    thumb_border: 0x0e8fb052,
    toggle_border: 0x355b6785,
    toggle_knob: 0x355b67ff,
    toggle_bg: 0x0e8fb00a,
    toggle_bg_hover: 0x0e8fb01a,
    danger_text: 0xb92b27ff,
    success_text: 0x0f7640ff,
    shimmer_base: 0x0e8fb014,
    osd_bg: 0xf2fafcff,
    osd_border: 0xbfe0eaff,
    osd_text: 0x10303aff,
    osd_track: 0xc1d4daff,
};

pub fn apply(theme: &Theme<'_>, name: &str) {
    let spec = match name {
        "sakura" => &SAKURA,
        "forest" => &FOREST,
        "sunset" => &SUNSET,
        "ocean" => &OCEAN,
        "dark" => &DARK,
        "light" => &LIGHT,
        _ if system_dark() => &DARK,
        _ => &LIGHT,
    };

    theme.set_dark(spec.dark);
    theme.set_theme_name(spec.resolved_name.into());
    theme.set_bg(c(spec.bg));
    theme.set_surface(c(spec.surface));
    theme.set_surface_alt(c(spec.surface_alt));
    theme.set_panel_footer(c(spec.panel_footer));
    theme.set_card_hover(c(spec.card_hover));
    theme.set_control(c(spec.control));
    theme.set_control_hover(c(spec.control_hover));
    theme.set_control_active(c(spec.control_active));
    theme.set_subtle_hover(c(spec.subtle_hover));
    theme.set_subtle_active(c(spec.subtle_active));
    theme.set_badge(c(spec.badge));
    theme.set_text(c(spec.text));
    theme.set_text_dim(c(spec.text_dim));
    theme.set_text_tertiary(c(spec.text_tertiary));
    theme.set_accent(c(spec.accent));
    theme.set_accent_hover(c(spec.accent_hover));
    theme.set_accent_active(c(spec.accent_active));
    theme.set_accent_subtle(c(spec.accent_subtle));
    theme.set_accent_border(c(spec.accent_border));
    theme.set_accent_text(c(spec.accent_text));
    theme.set_recording_text(c(spec.recording_text));
    theme.set_border(c(spec.border));
    theme.set_border_card(c(spec.border_card));
    theme.set_border_control(c(spec.border_control));
    theme.set_border_control_bottom(c(spec.border_control_bottom));
    theme.set_border_divider(c(spec.border_divider));
    theme.set_track(c(spec.track));
    theme.set_thumb_bg(c(spec.thumb_bg));
    theme.set_thumb_border(c(spec.thumb_border));
    theme.set_toggle_border(c(spec.toggle_border));
    theme.set_toggle_knob(c(spec.toggle_knob));
    theme.set_toggle_bg(c(spec.toggle_bg));
    theme.set_toggle_bg_hover(c(spec.toggle_bg_hover));
    theme.set_danger_text(c(spec.danger_text));
    theme.set_success_text(c(spec.success_text));
    theme.set_shimmer_base(c(spec.shimmer_base));
    theme.set_osd_bg(c(spec.osd_bg));
    theme.set_osd_border(c(spec.osd_border));
    theme.set_osd_text(c(spec.osd_text));
    theme.set_osd_track(c(spec.osd_track));
}
