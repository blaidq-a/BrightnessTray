# AGENTS-NOTES — BrightnessTray native port (Claude maintains; agents read only)

Goal: drop Tauri/WebView2 (~150 MB) for a native Slint UI. Target: idle <=10 MB, flyout open <=20 MB, ONE process.

## Layout (after port)
- Root `Cargo.toml` (package `brightness-tray`), `build.rs`, `src/*.rs`, `ui/*.slint`, `icons/` (moved from `src-tauri/icons`).
- Unchanged core (moved from src-tauri/src): `monitors.rs`, `worker.rs` (Controller), `settings.rs`, `tray_scroll.rs`. Keep `settings.json` format (camelCase serde).
- Deleted: `src/*.ts`, `src/styles`, `*.html`, package*.json, vite/tsconfig, tauri.conf.json, capabilities/.

## Crates
slint 1.x `default-features=false, features=["std","backend-winit","renderer-software","compat-1-2","raw-window-handle-06","unstable-winit-030"]`, slint-build (style "fluent"), tray-icon, muda (via tray_icon::menu), global-hotkey, windows 0.58, serde/serde_json, wmi. No tauri, no webview.

## build.rs
Compiles `env BT_UI` or default `ui/app.slint`. `stub-ui/app.slint` = Codex's minimal stub with the SAME exports (only for compiling Rust while the real UI is written).

## Slint contract — `ui/app.slint` must export exactly these
```slint
export struct MonitorRow { id: string, name: string, brightness: int /*0-100 %*/,
  has-contrast: bool, contrast: int /*0-100*/, has-volume: bool, volume: int /*0-100*/, supports-power: bool }
export struct MonitorEntry { id: string, default-name: string, custom-name: string, hidden: bool }
export global Theme { in property <bool> dark; in property <color> bg; in property <color> surface;
  in property <color> surface-alt; in property <color> text; in property <color> text-dim;
  in property <color> accent; in property <color> accent-text; in property <color> border; in property <color> track; }
export global I18n { in property <int> rev; pure callback tr(string, int) -> string;
  public pure function t(key: string) -> string { return self.tr(key, self.rev); } }   // keys = src/i18n.ts keys
export component FlyoutWindow inherits Window {   // no-frame, always-on-top, background transparent-ish, width 360px, height = content
  in property <[MonitorRow]> monitors; in property <bool> loading; in property <bool> link-all;
  in property <int> master; in property <bool> show-power; in property <int> step;
  callback set-brightness(string, int); callback set-contrast(string, int); callback set-volume(string, int);
  callback set-all(int); callback set-power(string, bool); callback open-settings(); callback refresh(); callback close(); }
export component SettingsWindow inherits Window { // 720x560, normal frame
  in-out property <int> step; in-out property <string> hotkey-up; in-out property <string> hotkey-down;
  in-out property <bool> link-all; in-out property <bool> scroll-enabled; in-out property <bool> show-osd;
  in-out property <bool> show-power-controls; in-out property <bool> autostart;
  in-out property <string> theme;    // system|light|dark|sakura|forest|sunset|ocean
  in-out property <string> language; // tr|en
  in property <[MonitorEntry]> monitors; in property <string> hotkey-error;
  callback changed();                       // Rust reads all in-out props -> Settings
  callback set-name(string, string); callback set-hidden(string, bool);
  callback recording(bool);                 // true while capturing a hotkey (Rust suspends global hotkeys)
  callback refresh-monitors(); }
export component OsdWindow inherits Window {  // no-frame, 220x64, background transparent
  in property <int> value; in property <bool> shown; }
```
Hotkey string format: "Ctrl+Alt+Up" (modifiers Ctrl/Alt/Shift/Win, then key). Slint globals are per-window: Rust must set Theme/I18n on all three.

## Rust module contract
- `main.rs`: single-instance (named mutex + registered window message to wake flyout), create windows hidden, tray, hotkeys, tray_scroll, background DDC scan -> `slint::invoke_from_event_loop`, `slint::run_event_loop_until_quit()`.
- `app.rs`: `App { flyout, settings, osd, controller: Arc<Controller>, prefs: Arc<Mutex<Settings>>, tray_rect }` with `show_flyout(Option<IconRect>)`, `hide_flyout()`, `open_settings()`, `show_osd(pct)`, `apply_settings(new)`, `push_monitors(&[MonitorInfo])`.
- `tray.rs`, `hotkeys.rs` (global-hotkey), `autostart.rs` (HKCU Run key), `placement.rs` (port of old `position_flyout` algorithm), `i18n.rs` (port of src/i18n.ts tables), `theme.rs` (port of themes.css palettes + system light/dark via registry AppsUseLightTheme).
- Flyout hides on winit `Focused(false)`; keep the tray "was_visible_on_press" toggle logic. Win32 ex-styles via HWND: flyout/osd WS_EX_TOOLWINDOW; osd + WS_EX_NOACTIVATE|WS_EX_TRANSPARENT|WS_EX_LAYERED.
- Brightness pct <-> raw uses MonitorInfo.max_brightness (round). Hidden monitors are filtered out of the flyout.

## Tried / didn't work
- window-vibrancy Mica/Acrylic on Slint software-renderer windows => flyout renders blank (DWM backdrop hides GDI content). Removed; do not re-add.
- Re-shown Slint software windows paint nothing (transparent) unless something is dirty; request_redraw() is NOT enough. Fix: each window has `repaint-tick` bound into its background; Rust bumps it before show(). Keep it.
- Raw SetWindowLongPtr ex-style edits on winit windows get overwritten by winit; use winit APIs (set_skip_taskbar) instead.
- OSD is NOT Slint any more: src/osd.rs = native WS_EX_LAYERED window, tiny-skia + UpdateLayeredWindow (per-pixel alpha) for a smooth 188x48 pill like the Win11 volume OSD. DWM corners max 8px; color-key edges are jagged.
- Monitor handles go stale when a monitor sleeps or is reconnected; brightness then silently stops working. The hidden wake window in `main.rs` listens for display change / monitor arrival / resume / display-on and calls `app::displays_changed()` (debounced rescan). A failed write on a handle older than 15 s keeps its value, asks for a rescan and is replayed; power commands are never replayed.
- Build release files only with `installer/build.ps1`: plain `cargo build` embeds the user profile path (Windows user name) in the exe. Do not put the path in a committed `.cargo/config.toml`; that would publish it too.
