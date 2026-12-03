<div align="center">

  <img src="docs/banner.svg" alt="BrightnessTray — Windows sistem tepsisinden harici monitör parlaklık kontrolü" width="100%" />

  <br /><br />

  <p>
    <img src="https://img.shields.io/badge/Windows-10%20%2F%2011-0078D4?style=flat-square&logo=windows&logoColor=white" alt="Windows 10/11" />
    <img src="https://img.shields.io/badge/Tauri-2-FFC131?style=flat-square&logo=tauri&logoColor=1E1E1E" alt="Tauri 2" />
    <img src="https://img.shields.io/badge/Rust-Stable-CE422B?style=flat-square&logo=rust&logoColor=white" alt="Rust" />
    <a href="https://github.com/blaidq-a/BrightnessTray/releases/latest">
      <img src="https://img.shields.io/badge/Release-v0.1.0-16A34A?style=flat-square&logo=github&logoColor=white" alt="Release v0.1.0" />
    </a>
  </p>

  <h3>
    <a href="https://github.com/blaidq-a/BrightnessTray/releases/latest">⬇ İndir / Download — v0.1.0</a>
  </h3>

  <p>
    Harici monitörlerin parlaklığını Windows sistem tepsisinden <strong>DDC/CI</strong> ile, dizüstü dahili ekranlarını ise <strong>WMI</strong> ile ayarlayan hafif ve hızlı uygulama.<br />
    <strong>Tauri 2 + Rust</strong> ile geliştirilmiştir (~3.5 MB).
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
- ⚡ **Hafif ve taşınabilir yapılandırma:** Tauri 2 + Rust mimarisiyle ~3.5 MB çalıştırılabilir dosya. Ayarlar `%APPDATA%\BrightnessTray\settings.json` dosyasında tutulur.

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
| `BrightnessTray_0.1.0_x64-setup.exe` | Kurulum *(önerilen)* | Başlat menüsü kısayolu ve kaldırma desteği ile standart kurulum |
| `BrightnessTray_0.1.0_x64-portable.exe` | Taşınabilir | Kurulum gerektirmez; sistemde **Microsoft Edge WebView2** bulunmalıdır *(Windows 11'de hazır gelir)* |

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

- **Node.js 20+**
- **Rust** (stable, MSVC araç zinciri)
- **Microsoft Edge WebView2**

### Derleme Adımları

```powershell
npm install
npm run tauri build
```

Derleme çıktısı `src-tauri/target/release/bundle/nsis/` klasöründe oluşturulur.

### Proje Yapısı

```text
BrightnessTray/
├── flyout.html / settings.html / osd.html   # Pencere giriş noktaları
├── src/                                     # Arayüz (TypeScript + CSS)
│   ├── flyout.ts                            # Sistem tepsisi parlaklık paneli
│   ├── settings.ts                          # Ayarlar penceresi
│   ├── osd.ts                               # Ekranda parlaklık göstergesi (OSD)
│   ├── i18n.ts                              # Türkçe / English çeviriler
│   └── styles/
│       ├── fluent.css                       # Fluent arayüz stilleri
│       └── themes.css                       # 7 tema renk paleti
└── src-tauri/src/                           # Rust arka ucu (Tauri 2)
    ├── main.rs                              # Uygulama yaşam döngüsü, tray ve pencere konumlandırma
    ├── commands.rs                          # Arayüzden çağrılan Tauri komutları
    ├── hotkeys.rs                           # Global kısayollar ve OSD tetikleme
    ├── settings.rs                          # settings.json okuma/yazma
    ├── monitors.rs                          # DDC/CI ve WMI monitör erişimi
    ├── worker.rs                            # Monitör başına iş parçacığı
    └── tray_scroll.rs                       # Tray ikonu üzerinde fare tekerleği yakalama
```

---

> 💡 *BrightnessTray, [Twinkle Tray](https://twinkletray.com/)'den ilham alınarak geliştirilmiştir.*

---

<a id="english"></a>

<details>
<summary>🇬🇧 English</summary>

<br />

### BrightnessTray

A lightweight Windows system tray app to adjust external monitor brightness over **DDC/CI** (and built-in laptop panels via **WMI**), built with **Tauri 2 + Rust** (~3.5 MB executable).

#### Download

Get the latest release from [GitHub Releases](https://github.com/blaidq-a/BrightnessTray/releases/latest):

- `BrightnessTray_0.1.0_x64-setup.exe` — Standard installer (**recommended**)
- `BrightnessTray_0.1.0_x64-portable.exe` — Portable executable (requires Microsoft Edge WebView2, preinstalled on Windows 11)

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

Prerequisites: **Node.js 20+**, **Rust (stable, MSVC)**, **WebView2**.

```powershell
npm install
npm run tauri build
```

Installer output: `src-tauri/target/release/bundle/nsis/`

**Project layout:** `src/` contains the TypeScript UI (`flyout`, `settings`, `osd`), `i18n`, and `styles/themes`; `src-tauri/src/` contains the Rust backend (`main`, `commands`, `hotkeys`, `settings`, `monitors` for DDC/CI & WMI, `worker` with per-monitor worker threads, and `tray_scroll`).

*Inspired by [Twinkle Tray](https://twinkletray.com/).*

</details>
