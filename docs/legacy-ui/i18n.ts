export type Lang = 'tr' | 'en';

export const TRANSLATIONS = {
  // Common
  'common.refresh': {
    tr: 'Yenile',
    en: 'Refresh',
  },
  'common.settings': {
    tr: 'Ayarlar',
    en: 'Settings',
  },
  'common.hide': {
    tr: 'Gizle',
    en: 'Hide',
  },
  'common.clear': {
    tr: 'Temizle',
    en: 'Clear',
  },

  // Themes
  'theme.system': {
    tr: 'Sistem varsayılanı',
    en: 'System default',
  },
  'theme.light': {
    tr: 'Açık',
    en: 'Light',
  },
  'theme.dark': {
    tr: 'Koyu',
    en: 'Dark',
  },
  'theme.sakura': {
    tr: 'Sakura',
    en: 'Sakura',
  },
  'theme.forest': {
    tr: 'Orman',
    en: 'Forest',
  },
  'theme.sunset': {
    tr: 'Gün batımı',
    en: 'Sunset',
  },
  'theme.ocean': {
    tr: 'Okyanus',
    en: 'Ocean',
  },

  // Flyout window
  'flyout.windowTitle': {
    tr: 'Parlaklık — BrightnessTray',
    en: 'Brightness — BrightnessTray',
  },
  'flyout.panelAria': {
    tr: 'Parlaklık denetimi',
    en: 'Brightness control',
  },
  'flyout.title': {
    tr: 'Parlaklık',
    en: 'Brightness',
  },
  'flyout.refreshAria': {
    tr: 'Ekranları yenile',
    en: 'Refresh displays',
  },
  'flyout.openSettings': {
    tr: 'Ayarları aç',
    en: 'Open settings',
  },
  'flyout.openSettingsAria': {
    tr: 'Ayarları aç',
    en: 'Open settings',
  },
  'flyout.linkAll': {
    tr: 'Bağla',
    en: 'Link',
  },
  'flyout.linkAllAria': {
    tr: 'Tüm ekranları bağla',
    en: 'Link all displays',
  },
  'flyout.allDisplays': {
    tr: 'Tüm ekranlar',
    en: 'All displays',
  },
  'flyout.allDisplaysBrightnessAria': {
    tr: 'Tüm ekranlar parlaklık',
    en: 'All displays brightness',
  },
  'flyout.extraControls': {
    tr: 'Ek kontroller',
    en: 'Extra controls',
  },
  'flyout.showExtrasAria': {
    tr: '{name} ek kontrollerini göster',
    en: 'Show extra controls for {name}',
  },
  'flyout.hideExtrasAria': {
    tr: '{name} ek kontrollerini gizle',
    en: 'Hide extra controls for {name}',
  },
  'flyout.brightnessAria': {
    tr: '{name} parlaklık',
    en: '{name} brightness',
  },
  'flyout.contrast': {
    tr: 'Kontrast',
    en: 'Contrast',
  },
  'flyout.contrastAria': {
    tr: '{name} kontrast',
    en: '{name} contrast',
  },
  'flyout.volume': {
    tr: 'Ses',
    en: 'Volume',
  },
  'flyout.volumeAria': {
    tr: '{name} ses',
    en: '{name} volume',
  },
  'flyout.turnOff': {
    tr: 'Ekranı kapat',
    en: 'Turn off',
  },
  'flyout.turnOffAria': {
    tr: '{name} ekranını kapat',
    en: 'Turn off {name}',
  },
  'flyout.turnOn': {
    tr: 'Ekranı aç',
    en: 'Turn on',
  },
  'flyout.turnOnAria': {
    tr: '{name} ekranını aç',
    en: 'Turn on {name}',
  },
  'flyout.searchingDisplays': {
    tr: 'Ekranlar aranıyor…',
    en: 'Searching for displays…',
  },
  'flyout.displayCountZero': {
    tr: '0 ekran',
    en: '0 displays',
  },
  'flyout.displayCountOne': {
    tr: '1 ekran',
    en: '1 display',
  },
  'flyout.displayCountMany': {
    tr: '{count} ekran',
    en: '{count} displays',
  },
  'flyout.loadError': {
    tr: 'Ekran bilgileri alınamadı',
    en: 'Could not load display info',
  },
  'flyout.noDisplays': {
    tr: 'DDC/CI destekleyen ekran bulunamadı',
    en: 'No DDC/CI capable display found',
  },
  'flyout.allHidden': {
    tr: 'Tüm ekranlar ayarlardan gizlendi',
    en: 'All displays are hidden in settings',
  },

  // Settings window
  'settings.windowTitle': {
    tr: 'Ayarlar — BrightnessTray',
    en: 'Settings — BrightnessTray',
  },
  'settings.saving': {
    tr: 'Kaydediliyor…',
    en: 'Saving…',
  },
  'settings.saved': {
    tr: 'Kaydedildi',
    en: 'Saved',
  },
  'settings.saveError': {
    tr: 'Kaydetme hatası',
    en: 'Failed to save',
  },
  'settings.hotkeyRegisterError': {
    tr: 'Kısayol kaydedilemedi',
    en: 'Could not register shortcut',
  },
  'settings.hotkeyRegisterErrorDetail': {
    tr: 'Kısayol kaydedilemedi: {error}',
    en: 'Could not register shortcut: {error}',
  },
  'settings.sectionGeneral': {
    tr: 'Genel',
    en: 'General',
  },
  'settings.autostartTitle': {
    tr: 'Başlangıçta çalıştır',
    en: 'Start with Windows',
  },
  'settings.autostartDesc': {
    tr: 'Windows oturumu açıldığında BrightnessTray otomatik olarak başlar',
    en: 'Automatically launch BrightnessTray when you sign in to Windows',
  },
  'settings.languageTitle': {
    tr: 'Dil',
    en: 'Language',
  },
  'settings.languageDesc': {
    tr: 'Uygulama arayüz dilini seçin',
    en: 'Choose the application display language',
  },
  'settings.languageAria': {
    tr: 'Dil seçimi',
    en: 'Select language',
  },
  'settings.themeTitle': {
    tr: 'Tema',
    en: 'Theme',
  },
  'settings.themeDesc': {
    tr: 'Uygulamanın renk görünümünü seçin',
    en: 'Choose the color appearance of the app',
  },
  'settings.themeAria': {
    tr: 'Tema seçimi',
    en: 'Select theme',
  },
  'settings.themeSwatchesAria': {
    tr: 'Tema renk önizlemeleri',
    en: 'Theme color previews',
  },
  'settings.sectionControl': {
    tr: 'Kontrol',
    en: 'Control',
  },
  'settings.stepTitle': {
    tr: 'Adım büyüklüğü',
    en: 'Step size',
  },
  'settings.stepDesc': {
    tr: 'Kısayollar ve fare tekerleği ile her adımda değişim yüzdesi',
    en: 'Brightness change percentage per step for shortcuts and mouse wheel',
  },
  'settings.scrollTitle': {
    tr: 'Tray ikonunda tekerlekle ayar',
    en: 'Adjust with mouse wheel on tray icon',
  },
  'settings.scrollDesc': {
    tr: 'Görev çubuğu simgesi üzerinde fare tekerleği ile parlaklığı ayarla',
    en: 'Scroll the mouse wheel over the taskbar icon to adjust brightness',
  },
  'settings.osdTitle': {
    tr: 'OSD göster',
    en: 'Show OSD',
  },
  'settings.osdDesc': {
    tr: 'Parlaklık değiştiğinde ekranda küçük gösterge penceresi göster',
    en: 'Show a small on-screen indicator when brightness changes',
  },
  'settings.powerControlsTitle': {
    tr: 'Ekran açma/kapatma düğmelerini göster',
    en: 'Show display on/off buttons',
  },
  'settings.powerControlsDesc': {
    tr: 'Destekleyen ekranların ek kontrollerinde ekranı açma ve kapatma düğmelerini göster',
    en: 'Show turn on and turn off buttons in extra controls for supported displays',
  },
  'settings.sectionHotkeys': {
    tr: 'Kısayollar',
    en: 'Shortcuts',
  },
  'settings.hotkeyUpTitle': {
    tr: 'Parlaklık artır',
    en: 'Increase brightness',
  },
  'settings.hotkeyUpDesc': {
    tr: 'Tüm ekranların parlaklığını artırmak için genel kısayol',
    en: 'Global shortcut to increase brightness on all displays',
  },
  'settings.hotkeyUpAria': {
    tr: 'Parlaklık artır kısayolu',
    en: 'Increase brightness shortcut',
  },
  'settings.hotkeyUpClearAria': {
    tr: 'Parlaklık artır kısayolunu temizle',
    en: 'Clear increase brightness shortcut',
  },
  'settings.hotkeyDownTitle': {
    tr: 'Parlaklık azalt',
    en: 'Decrease brightness',
  },
  'settings.hotkeyDownDesc': {
    tr: 'Tüm ekranların parlaklığını azaltmak için genel kısayol',
    en: 'Global shortcut to decrease brightness on all displays',
  },
  'settings.hotkeyDownAria': {
    tr: 'Parlaklık azalt kısayolu',
    en: 'Decrease brightness shortcut',
  },
  'settings.hotkeyDownClearAria': {
    tr: 'Parlaklık azalt kısayolunu temizle',
    en: 'Clear decrease brightness shortcut',
  },
  'settings.hotkeysHint': {
    tr: 'Kaydetmek için kutuya tıklayıp tuş kombinasyonuna basın. İptal için Esc, temizlemek için Backspace kullanın.',
    en: 'Click a box and press a key combination to record. Press Esc to cancel or Backspace to clear.',
  },
  'settings.hotkeyRecording': {
    tr: 'Tuşlara basın…',
    en: 'Press keys…',
  },
  'settings.hotkeyEmpty': {
    tr: 'Atanmadı',
    en: 'Not set',
  },
  'settings.sectionMonitors': {
    tr: 'Monitörler',
    en: 'Displays',
  },
  'settings.noMonitorsDetected': {
    tr: 'Algılanan ekran bulunamadı.',
    en: 'No displays detected.',
  },
  'settings.monitorRenameAria': {
    tr: '{name} için özel ad',
    en: 'Custom name for {name}',
  },
  'settings.monitorHideAria': {
    tr: '{name} ekranını gizle',
    en: 'Hide {name}',
  },

  // OSD window
  'osd.windowTitle': {
    tr: 'OSD — BrightnessTray',
    en: 'OSD — BrightnessTray',
  },
  'osd.indicatorAria': {
    tr: 'Parlaklık göstergesi',
    en: 'Brightness indicator',
  },
} as const satisfies Record<string, Record<Lang, string>>;

export type TranslationKey = keyof typeof TRANSLATIONS;

let currentLang: Lang = 'tr';

export function isLang(value: string): value is Lang {
  return value === 'tr' || value === 'en';
}

export function isTranslationKey(key: string): key is TranslationKey {
  return Object.prototype.hasOwnProperty.call(TRANSLATIONS, key);
}

export function getLang(): Lang {
  return currentLang;
}

export function setLang(lang: Lang): void {
  currentLang = lang;
  document.documentElement.lang = lang;
}

export function t(key: TranslationKey, params?: Record<string, string | number>): string {
  let text: string = TRANSLATIONS[key][currentLang];
  if (params) {
    for (const [paramKey, paramValue] of Object.entries(params)) {
      text = text.replaceAll(`{${paramKey}}`, String(paramValue));
    }
  }
  return text;
}

export function applyDomTranslations(root: ParentNode = document): void {
  const textEls = root.querySelectorAll<HTMLElement>('[data-i18n]');
  for (const el of textEls) {
    const key = el.dataset.i18n;
    if (key && isTranslationKey(key)) {
      el.textContent = t(key);
    }
  }

  const titleEls = root.querySelectorAll<HTMLElement>('[data-i18n-title]');
  for (const el of titleEls) {
    const key = el.dataset.i18nTitle;
    if (key && isTranslationKey(key)) {
      el.title = t(key);
    }
  }

  const ariaEls = root.querySelectorAll<HTMLElement>('[data-i18n-aria-label]');
  for (const el of ariaEls) {
    const key = el.dataset.i18nAriaLabel;
    if (key && isTranslationKey(key)) {
      el.setAttribute('aria-label', t(key));
    }
  }
}
