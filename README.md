# BrightnessTray

Harici monitörlerin parlaklığını sistem tepsisinden ayarlayan hafif bir Windows uygulaması (DDC/CI).
A lightweight Windows tray app to control external monitor brightness over DDC/CI.

<p align="center">
  <img src="docs/screenshots/flyout.png" alt="Flyout" width="360">
  <img src="docs/screenshots/flyout-sakura.png" alt="Sakura theme" width="360">
</p>

## İndir / Download

[Releases](../../releases/latest) sayfasından `BrightnessTray_x.y.z_x64-setup.exe` dosyasını indirip kurun.
Download `BrightnessTray_x.y.z_x64-setup.exe` from [Releases](../../releases/latest).

Windows 10/11, WebView2 (Windows 11'de hazır gelir / preinstalled on Windows 11).

## Özellikler / Features

- **Monitör başına parlaklık** — her ekran için ayrı kaydırıcı, isteğe bağlı "tümünü bağla"
  / per-monitor brightness sliders with optional "link all"
- **Kontrast, ses, ekranı aç/kapat** — monitör destekliyorsa (DDC/CI VCP 0x12, 0x62, 0xD6)
  / contrast, volume and display on/off when the monitor supports them
- **Tray ikonunda fare tekerleği** ile tüm ekranları ayarlama / scroll on the tray icon
- **Global kısayollar** (varsayılan Ctrl+Alt+↑/↓) ve ekranda gösterge (OSD)
  / global hotkeys with an on-screen indicator
- **Temalar:** Sistem, Açık, Koyu, Sakura, Forest, Sunset, Ocean
- **Türkçe / English** arayüz
- Başlangıçta çalıştırma, monitör yeniden adlandırma/gizleme
- ~3.5 MB exe, Tauri 2 + Rust

## Ekran görüntüleri / Screenshots

| Panel | Genişletilmiş / Expanded (EN) | Koyu / Dark |
|---|---|---|
| ![](docs/screenshots/flyout.png) | ![](docs/screenshots/flyout-en.png) | ![](docs/screenshots/flyout-dark.png) |

| Sakura | Forest | Sunset | Ocean |
|---|---|---|---|
| ![](docs/screenshots/flyout-sakura.png) | ![](docs/screenshots/flyout-forest.png) | ![](docs/screenshots/flyout-sunset.png) | ![](docs/screenshots/flyout-ocean.png) |

| Ayarlar / Settings | Sakura | English (Dark) |
|---|---|---|
| ![](docs/screenshots/settings.png) | ![](docs/screenshots/settings-sakura.png) | ![](docs/screenshots/settings-en.png) |

OSD: ![](docs/screenshots/osd.png)

## Kaynaktan derleme / Build from source

Gereksinimler: Node.js 20+, Rust (stable, MSVC), WebView2.

```powershell
npm install
npm run tauri build
```

Çıktı: `src-tauri/target/release/bundle/nsis/`

## Notlar / Notes

- Parlaklık DDC/CI ile değiştirilir; monitörün OSD menüsünde DDC/CI açık olmalıdır.
  DDC/CI must be enabled in the monitor's OSD menu.
- Dizüstü dahili ekranları WMI üzerinden desteklenir. Laptop panels are supported via WMI.
- Ayarlar: `%APPDATA%\BrightnessTray\settings.json`
