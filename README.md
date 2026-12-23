<div align="center">

  <img src="docs/banner.svg" alt="BrightnessTray — Windows sistem tepsisinden harici monitör parlaklık kontrolü" width="100%" />

  <br /><br />

  <p>
    <img src="https://img.shields.io/badge/Windows-10%20%2F%2011-0078D4?style=flat-square&logo=windows&logoColor=white" alt="Windows 10/11" />
    <img src="https://img.shields.io/badge/Slint-1.16-2379F4?style=flat-square&logo=slint&logoColor=white" alt="Slint 1.16" />
    <img src="https://img.shields.io/badge/RAM-~4%20MB-16A34A?style=flat-square" alt="~4 MB RAM" />
    <img src="https://img.shields.io/badge/Rust-Stable-CE422B?style=flat-square&logo=rust&logoColor=white" alt="Rust" />
    <a href="https://github.com/blaidq-a/BrightnessTray/releases/latest">
      <img src="https://img.shields.io/badge/Release-v0.2.1-16A34A?style=flat-square&logo=github&logoColor=white" alt="Release v0.2.1" />
    </a>
  </p>

  <h3>
    <a href="https://github.com/blaidq-a/BrightnessTray/releases/latest">⬇ İndir / Download — v0.2.1</a>
  </h3>

  <p>
    Harici monitörlerin parlaklığını Windows sistem tepsisinden <strong>DDC/CI</strong> ile, dizüstü dahili ekranlarını ise <strong>WMI</strong> ile ayarlayan hafif ve hızlı uygulama.<br />
    <strong>Rust + <a href="https://slint.dev">Slint</a></strong> ile yerel arayüz: tek süreç, WebView yok, boştayken <strong>~4 MB RAM</strong>.
  </p>

  <p>
    <a href="#ozellikler">Özellikler</a> •
    <a href="#temalar">Temalar</a> •
    <a href="#ayarlar">Ayarlar</a> •
    <a href="#kisayollar">Kısayollar</a> •
    <a href="#kurulum">Kurulum</a> •
    <a href="#sss">SSS</a> •
    <a href="#derleme">Derleme</a> •
    <a href="#english">🇬🇧 English</a>
  </p>

  <br />

  <img src="docs/screenshots/flyout.png" alt="BrightnessTray — Açık tema paneli" width="340" />
  &nbsp;&nbsp;
  <img src="docs/screenshots/flyout-sakura.png" alt="BrightnessTray — Sakura tema paneli" width="340" />

</div>

---

<a id="ozellikler"></a>

## ✨ Özellikler

- ☀️ **Monitör başına tam kontrol:** Her ekran için ayrı parlaklık kaydırıcısı; monitör destekliyorsa genişletilebilir kartta **kontrast**, **ses** ve **ekran aç/kapat** kontrolleri (DDC/CI VCP `0x12`, `0x62`, `0xD6`).
- 🔗 **Tümünü bağla:** Tek bir kaydırıcıyla tüm bağlı ekranların parlaklığını senkronize olarak ayarlayın.
- 🖱️ **Tray ikonunda fare tekerleği:** Paneli açmadan sistem tepsisi simgesi üzerinde fare tekerleğini çevirerek anında parlaklık değiştirin.
- ⌨️ **Global kısayollar + OSD:** Varsayılan `Ctrl+Alt+↑` / `Ctrl+Alt+↓` (ayarlardan değiştirilebilir) kısayolları ve parlaklık değiştiğinde ekranda beliren şık **OSD** göstergesi.
- 🎨 **7 yerleşik tema:** **Sistem**, **Açık**, **Koyu**, **Sakura**, **Forest**, **Sunset** ve **Ocean** görünümleri.
- 🌍 **Türkçe / English arayüz:** Ayarlardan anında değiştirilebilen çift dil desteği.
- 💻 **DDC/CI ve WMI desteği:** Harici monitörler DDC/CI, dizüstü bilgisayar dahili panelleri ise WMI üzerinden yönetilir.
- 🏷️ **Monitör yönetimi:** Ekranları özel isimlerle yeniden adlandırın, kullanmadıklarınızı listeden gizleyin.
- 🚀 **Başlangıçta çalıştırma:** Windows açıldığında sistem tepsisinde sessizce başlar.
- ⚡ **Gerçekten hafif:** Yerel Slint arayüzü (yazılım çizici), tek süreç ve WebView2 yok; boştayken ~4 MB özel bellek (eski Tauri/WebView2 sürümünde ~150 MB). Ayarlar `%APPDATA%\BrightnessTray\settings.json` dosyasında tutulur.

---

<a id="temalar"></a>

## 🎨 Tema Galerisi

BrightnessTray toplam **7 tema** sunar: Windows açık/koyu temasını otomatik takip eden **Sistem** teması ile birlikte aşağıdaki 6 özel renk teması:

| Açık | Koyu | Sakura |
| :---: | :---: | :---: |
| <img src="docs/screenshots/flyout.png" alt="Açık tema" width="260" /> | <img src="docs/screenshots/flyout-dark.png" alt="Koyu tema" width="260" /> | <img src="docs/screenshots/flyout-sakura.png" alt="Sakura teması" width="260" /> |

| Forest | Sunset | Ocean |
| :---: | :---: | :---: |
| <img src="docs/screenshots/flyout-forest.png" alt="Forest teması" width="260" /> | <img src="docs/screenshots/flyout-sunset.png" alt="Sunset teması" width="260" /> | <img src="docs/screenshots/flyout-ocean.png" alt="Ocean teması" width="260" /> |

---

<a id="ayarlar"></a>

## 🎛️ Kontroller ve Ayarlar

### Genişletilmiş Monitör Kartı ve OSD

Her monitör kartındaki ok simgesine tıklayarak desteklenen ek kontrollere (**kontrast**, **ses** ve **ekran aç/kapat**) ulaşabilirsiniz. Global kısayollar veya tray tekerleği kullanıldığında ekranda sade bir **OSD** göstergesi belirir.

| Genişletilmiş Kart (English) | OSD Göstergesi |
| :---: | :---: |
| <img src="docs/screenshots/flyout-en.png" alt="Genişletilmiş monitör kartı — kontrast, ses ve ekran aç/kapat" width="320" /> | <img src="docs/screenshots/osd.png" alt="Ekranda parlaklık göstergesi (OSD)" width="300" /> |

### Ayarlar Penceresi

Dil, tema, adım büyüklüğü, tray tekerleği, OSD, global kısayollar ve monitör yeniden adlandırma/gizleme seçeneklerinin tamamı tek pencerede yer alır.

| Açık (Türkçe) | Sakura (Türkçe) | Koyu (English) |
| :---: | :---: | :---: |
| <img src="docs/screenshots/settings.png" alt="Ayarlar — Açık tema" width="260" /> | <img src="docs/screenshots/settings-sakura.png" alt="Ayarlar — Sakura tema" width="260" /> | <img src="docs/screenshots/settings-en.png" alt="Settings — Dark theme (English)" width="260" /> |

---

<a id="kisayollar"></a>

## ⌨️ Kısayollar

| Kısayol / Eylem | İşlev |
| :--- | :--- |
| <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>↑</kbd> | Tüm ekranların parlaklığını artır *(ayarlardan değiştirilebilir)* |
| <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>↓</kbd> | Tüm ekranların parlaklığını azalt *(ayarlardan değiştirilebilir)* |
| **Tray ikonu + Fare tekerleği** | Paneli açmadan tüm ekranların parlaklığını adım adım ayarla |
| **Tray ikonu sol tık** | Parlaklık panelini (flyout) aç / kapat |
| **Tray ikonu sağ tık** | Hızlı menü *(Ayarlar, Monitörleri yenile, Başlangıçta çalıştır, Çıkış)* |
| <kbd>Esc</kbd> / <kbd>Backspace</kbd> | Ayarlarda kısayol kaydederken iptal et / kısayolu temizle |

---

<a id="kurulum"></a>

## 📦 Kurulum

En güncel sürümü [Releases](https://github.com/blaidq-a/BrightnessTray/releases/latest) sayfasından indirin:

| Dosya | Tür | Açıklama |
| :--- | :--- | :--- |
| `BrightnessTray_0.2.1_x64-setup.exe` | Kurulum *(önerilen)* | Yönetici izni istemez; Başlat menüsü kısayolu ve kaldırma desteği. Eski `v0.1.0` kurulumunun üzerine kurulur |
| `BrightnessTray_0.2.1_x64-portable.exe` | Taşınabilir | Tek dosya, kurulum gerektirmez |

Hiçbiri WebView2 gerektirmez.

> [!NOTE]
> Taşınabilir sürümde exe'yi kalıcı bir klasöre koyup oradan çalıştırın; **Başlangıçta çalıştır** seçeneği exe'nin o anki konumunu kaydeder. Eski Tauri/WebView2 sürümü (`v0.1.0`, ~150 MB RAM) [Releases](https://github.com/blaidq-a/BrightnessTray/releases) sayfasında durmaktadır.

1. İndirdiğiniz `.exe` dosyasını çalıştırın.
2. Uygulama sistem tepsisinde güneş simgesi olarak açılır.
3. Simgeye tıklayarak monitör parlaklığınızı ayarlayabilir, sağ tıklayarak **Ayarlar** penceresini açabilirsiniz.
4. Tüm tercihleriniz `%APPDATA%\BrightnessTray\settings.json` dosyasında saklanır.

> [!NOTE]
> Çalıştırılabilir dosyalar kod imzalı olmadığı için Windows SmartScreen uyarısı görünebilir. Devam etmek için uyarı penceresinde **Ek bilgi** → **Yine de çalıştır** adımlarını izleyin.

---

<a id="sss"></a>

## ❓ SSS ve Sorun Giderme

<details open>
<summary><strong>Monitör listede görünmüyor veya parlaklık değişmiyor</strong></summary>

Monitörünüzün kendi fiziksel tuşlarıyla **OSD menüsünü** açın, **DDC/CI** seçeneğinin etkin olduğundan emin olun ve ardından BrightnessTray içindeki **Yenile** düğmesine tıklayın. Bazı HDMI/USB-C dönüştürücüleri DDC/CI sinyallerini iletmeyebilir; mümkünse doğrudan bağlantı kullanın.

</details>

<details>
<summary><strong>Tray ikonunda fare tekerleği çalışmıyor</strong></summary>

Uygulama simgesi Windows sistem tepsisinin taşma menüsünde (`^` gizli simgeler alanı) bulunuyorsa fare tekerleği olayları yakalanamayabilir. BrightnessTray ikonunu doğrudan görev çubuğundaki görünür alana sürükleyip bırakın.

</details>

<details>
<summary><strong>Windows SmartScreen uyarısı veriyor</strong></summary>

Çalıştırılabilir dosyalar kod imzalama sertifikasıyla imzalanmadığı için Windows ilk çalıştırmada uyarı gösterebilir. Devam etmek için **Ek bilgi** → **Yine de çalıştır** seçeneğini kullanabilir veya uygulamayı doğrudan kaynak koddan kendiniz derleyebilirsiniz.

</details>

<details>
<summary><strong>Kontrast, ses veya ekran aç/kapat düğmesi görünmüyor</strong></summary>

Ek kontroller yalnızca monitör ilgili DDC/CI VCP komutlarını desteklediğinde otomatik olarak gösterilir. Düğme görünmüyorsa monitörünüz bu özelliği DDC/CI üzerinden desteklemiyordur. Ekran aç/kapat düğmeleri için ayrıca **Ayarlar → Kontrol** bölümündeki ilgili seçeneğin açık olduğundan emin olun.

</details>

---

<a id="derleme"></a>

## 🛠️ Kaynaktan Derleme

### Gereksinimler

- **Rust** (stable, MSVC araç zinciri)

Node.js veya WebView2 gerekmez.

### Derleme Adımları

```powershell
cargo build --release
```

Çıktı: `target/release/brightness-tray.exe`. Yayınlanacak exe ve kurulum paketi için ([NSIS 3](https://nsis.sourceforge.io/) gerekir):

```powershell
powershell -ExecutionPolicy Bypass -File installer\build.ps1
```

Bu betik, derleyicinin exe'ye gömdüğü `C:\Users\<ad>` yollarını gizler; düz `cargo build` gizlemez.

### Proje Yapısı

```text
BrightnessTray/
├── ui/                    # Slint arayüzü
│   ├── app.slint          # Dışa aktarılan pencereler ve ortak tipler
│   ├── flyout.slint       # Sistem tepsisi parlaklık paneli
│   ├── settings.slint     # Ayarlar penceresi
│   └── common.slint       # Tema, çeviri, kaydırıcı, buton ve simgeler
├── src/                   # Rust
│   ├── main.rs            # Tek örnek kontrolü ve başlangıç
│   ├── app.rs             # Pencereler, tray olayları, ayar uygulama
│   ├── osd.rs             # Yerel katmanlı OSD penceresi (tiny-skia)
│   ├── tray.rs            # Tray simgesi ve menüsü
│   ├── hotkeys.rs         # Global kısayollar
│   ├── autostart.rs       # Başlangıçta çalıştırma (HKCU\...\Run)
│   ├── placement.rs       # Panelin tray simgesine göre konumu
│   ├── theme.rs, i18n.rs  # 7 tema paleti, Türkçe / English metinler
│   ├── settings.rs        # settings.json okuma/yazma
│   ├── monitors.rs        # DDC/CI ve WMI monitör erişimi
│   ├── worker.rs          # Monitör başına iş parçacığı
│   └── tray_scroll.rs     # Tray ikonu üzerinde fare tekerleği
└── docs/legacy-ui/        # Eski Tauri/WebView arayüzü (referans)
```

---

> 💡 *BrightnessTray, [Twinkle Tray](https://twinkletray.com/)'den ilham alınarak geliştirilmiştir. Arayüz [Slint](https://slint.dev) ile yapılmıştır.*

---

<a id="english"></a>

<details>
<summary>🇬🇧 English</summary>

<br />

### BrightnessTray

A lightweight Windows system tray app to adjust external monitor brightness over **DDC/CI** (and built-in laptop panels via **WMI**), built with **Rust + [Slint](https://slint.dev)**: native UI, single process, no WebView, **~4 MB RAM** at idle (the old Tauri/WebView2 build used ~150 MB).

#### Download

Get the latest release from [GitHub Releases](https://github.com/blaidq-a/BrightnessTray/releases/latest):

- `BrightnessTray_0.2.1_x64-setup.exe` — Per-user installer (**recommended**, no admin rights): Start menu shortcut, uninstaller, upgrades a v0.1.0 install in place
- `BrightnessTray_0.2.1_x64-portable.exe` — Single portable executable

Neither needs WebView2.

> **Note:** With the portable exe, put it in a permanent folder before enabling **Run at startup** (it registers the exe's current path). The old Tauri/WebView2 build (`v0.1.0`, ~150 MB RAM) is still available on the Releases page.

> **SmartScreen notice:** Binaries are unsigned, so Windows SmartScreen may show a warning on first run. Click **More info → Run anyway** to continue.

Settings are stored at `%APPDATA%\BrightnessTray\settings.json`.

#### Key Features

- ☀️ **Per-monitor controls:** Brightness slider per display, plus expandable **contrast**, **volume**, and **display on/off** controls when supported by the monitor (DDC/CI).
- 🔗 **Link all:** Sync brightness across all monitors simultaneously.
- 🖱️ **Tray icon scroll:** Adjust brightness directly by scrolling the mouse wheel over the tray icon.
- ⌨️ **Global hotkeys + OSD:** Customizable global shortcuts (default `Ctrl+Alt+↑` / `Ctrl+Alt+↓`) with a clean on-screen indicator.
- 🎨 **7 built-in themes:** System, Light, Dark, Sakura, Forest, Sunset, and Ocean.
- 🌍 **Bilingual UI:** Switch between Turkish and English anytime.
- 💻 **External & laptop displays:** DDC/CI for external monitors, WMI for laptop panels.
- 🏷️ **Customization:** Rename or hide monitors, adjust step size, and launch at Windows startup.

#### Default Shortcuts

| Action | Shortcut |
| :--- | :--- |
| Increase brightness (all displays) | `Ctrl + Alt + ↑` *(customizable)* |
| Decrease brightness (all displays) | `Ctrl + Alt + ↓` *(customizable)* |
| Quick brightness step | Scroll mouse wheel over tray icon |
| Toggle flyout panel | Left-click tray icon |
| Quick menu | Right-click tray icon |

#### Troubleshooting

- **Monitor not listed / brightness does not change:** Enable **DDC/CI** in your monitor's on-screen (OSD) menu and click **Refresh**.
- **Mouse wheel on tray icon not working:** Scrolling may not work while the icon sits inside the hidden overflow menu (`^`). Drag the BrightnessTray icon directly onto the visible taskbar area.
- **SmartScreen warning:** The executable is unsigned; click **More info → Run anyway**, or build from source.
- **Contrast / volume / power buttons missing:** Extra controls only appear when the monitor reports support for those DDC/CI features (also check Settings for the display power buttons toggle).

#### Build from Source

Prerequisites: **Rust (stable, MSVC)**. No Node.js or WebView2 needed.

```powershell
cargo build --release
```

Output: `target/release/brightness-tray.exe`. To build the files for a release (needs NSIS 3), run `powershell -ExecutionPolicy Bypass -File installer\build.ps1`; it also keeps your `C:\Users\<name>` path out of the exe, which plain `cargo build` does not.

**Project layout:** `ui/` holds the Slint UI (`flyout`, `settings`, shared `common` components/themes); `src/` holds the Rust code (`app` window/tray wiring, `osd` native layered OSD window, `tray`, `hotkeys`, `autostart`, `placement`, `theme`, `i18n`, `settings`, `monitors` for DDC/CI & WMI, `worker` per-monitor threads, `tray_scroll`). The old web UI is kept in `docs/legacy-ui/` for reference.

*Inspired by [Twinkle Tray](https://twinkletray.com/). UI built with [Slint](https://slint.dev).*

</details>
