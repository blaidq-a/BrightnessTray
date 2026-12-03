import {
  DEFAULT_SETTINGS,
  THEME_MODES,
  applyTheme,
  clamp,
  getMonitors,
  getSettings,
  isThemeMode,
  onMonitorsChanged,
  onSettingsChanged,
  refreshMonitors,
  updateSettings,
} from './api';
import type { MonitorInfo, Settings, ThemeMode } from './api';
import { applyDomTranslations, isLang, setLang, t } from './i18n';
import type { TranslationKey } from './i18n';
import { clearIcon, laptopIcon, monitorIcon, refreshIcon } from './icons';

const SAVE_DEBOUNCE_MS = 300;

const THEME_META: Record<ThemeMode, { labelKey: TranslationKey; swatch: string }> = {
  system: {
    labelKey: 'theme.system',
    swatch: 'linear-gradient(135deg, #0067c0 50%, #4cc2ff 50%)',
  },
  light: {
    labelKey: 'theme.light',
    swatch: '#0067c0',
  },
  dark: {
    labelKey: 'theme.dark',
    swatch: '#4cc2ff',
  },
  sakura: {
    labelKey: 'theme.sakura',
    swatch: '#e75480',
  },
  forest: {
    labelKey: 'theme.forest',
    swatch: '#5fd39a',
  },
  sunset: {
    labelKey: 'theme.sunset',
    swatch: '#ff8a5c',
  },
  ocean: {
    labelKey: 'theme.ocean',
    swatch: '#0e8fb0',
  },
};

const autostartToggle = document.getElementById('setting-autostart') as HTMLInputElement | null;
const languageSelect = document.getElementById('setting-language') as HTMLSelectElement | null;
const themeSelect = document.getElementById('setting-theme') as HTMLSelectElement | null;
const themeSwatchesEl = document.getElementById('theme-swatches') as HTMLDivElement | null;
const stepControl = document.getElementById('step-control') as HTMLElement | null;
const stepSlider = document.getElementById('setting-step') as HTMLInputElement | null;
const stepValueEl = document.getElementById('setting-step-value') as HTMLSpanElement | null;
const scrollToggle = document.getElementById('setting-scroll') as HTMLInputElement | null;
const osdToggle = document.getElementById('setting-osd') as HTMLInputElement | null;
const powerControlsToggle = document.getElementById(
  'setting-power-controls',
) as HTMLInputElement | null;
const hotkeyUpBtn = document.getElementById('hotkey-up') as HTMLButtonElement | null;
const hotkeyUpClearBtn = document.getElementById('hotkey-up-clear') as HTMLButtonElement | null;
const hotkeyDownBtn = document.getElementById('hotkey-down') as HTMLButtonElement | null;
const hotkeyDownClearBtn = document.getElementById('hotkey-down-clear') as HTMLButtonElement | null;
const refreshMonitorsBtn = document.getElementById(
  'btn-refresh-monitors',
) as HTMLButtonElement | null;
const monitorsListEl = document.getElementById('monitors-list') as HTMLElement | null;
const saveStatusEl = document.getElementById('save-status') as HTMLSpanElement | null;

let settings: Settings = { ...DEFAULT_SETTINGS, names: {}, hidden: [] };
let savedSettings = settings;
let pendingPatch: Partial<Settings> = {};
let savingPatch: Partial<Settings> | null = null;
let monitors: MonitorInfo[] = [];
let saveTimer: number | null = null;
let statusFadeTimer: number | null = null;
let lastStatusKey: TranslationKey | null = null;
let isRefreshingMonitors = false;

type HotkeyField = 'hotkeyUp' | 'hotkeyDown';

interface HotkeyControl {
  field: HotkeyField;
  button: HTMLButtonElement;
  clearButton: HTMLButtonElement;
  error: HTMLSpanElement;
  errorDetail: string | null;
  recording: boolean;
}

const hotkeyControls: HotkeyControl[] = [];
const themeSwatchButtons = new Map<ThemeMode, HTMLButtonElement>();

function showSaveStatus(messageKey: TranslationKey, kind: 'neutral' | 'success' | 'error'): void {
  if (!saveStatusEl) {
    return;
  }
  if (statusFadeTimer !== null) {
    window.clearTimeout(statusFadeTimer);
    statusFadeTimer = null;
  }
  lastStatusKey = messageKey;
  saveStatusEl.textContent = t(messageKey);
  saveStatusEl.className = `save-status is-visible${
    kind === 'success' ? ' is-success' : kind === 'error' ? ' is-error' : ''
  }`;

  if (kind === 'success') {
    statusFadeTimer = window.setTimeout(() => {
      saveStatusEl.classList.remove('is-visible');
      lastStatusKey = null;
      statusFadeTimer = null;
    }, 1800);
  }
}

function renderHotkeyError(control: HotkeyControl): void {
  if (control.errorDetail === null) {
    control.error.textContent = '';
    return;
  }
  const detail = control.errorDetail.trim();
  control.error.textContent =
    detail.length > 0
      ? t('settings.hotkeyRegisterErrorDetail', { error: detail })
      : t('settings.hotkeyRegisterError');
}

function scheduleSave(patch: Partial<Settings>, immediate = false): void {
  settings = { ...settings, ...patch };
  pendingPatch = { ...pendingPatch, ...patch };
  for (const control of hotkeyControls) {
    if (control.field in patch) {
      control.errorDetail = null;
      renderHotkeyError(control);
    }
  }
  if (saveTimer !== null) {
    window.clearTimeout(saveTimer);
    saveTimer = null;
  }
  showSaveStatus('settings.saving', 'neutral');
  if (immediate) {
    void savePendingPatch();
  } else {
    saveTimer = window.setTimeout(() => {
      saveTimer = null;
      void savePendingPatch();
    }, SAVE_DEBOUNCE_MS);
  }
}

async function savePendingPatch(): Promise<void> {
  if (savingPatch || Object.keys(pendingPatch).length === 0) {
    return;
  }
  const patch = pendingPatch;
  pendingPatch = {};
  savingPatch = patch;
  const beforeSave = savedSettings;
  try {
    await updateSettings(patch);
    if (savedSettings === beforeSave) {
      savedSettings = { ...savedSettings, ...patch };
    }
    if (Object.keys(pendingPatch).length === 0) {
      showSaveStatus('settings.saved', 'success');
    }
  } catch (error) {
    const hotkeys = hotkeyControls.filter((control) => control.field in patch);
    const errorMessage = error instanceof Error ? error.message : String(error);
    showSaveStatus('settings.saveError', 'error');
    for (const control of hotkeys) {
      if (!(control.field in pendingPatch)) {
        control.errorDetail = errorMessage;
        renderHotkeyError(control);
      }
    }
  } finally {
    savingPatch = null;
    reconcileSettings();
    if (saveTimer === null) {
      void savePendingPatch();
    }
  }
}

function updateStepVisual(step: number): void {
  const clamped = clamp(Math.round(step), 1, 25);
  if (stepSlider) {
    stepSlider.value = String(clamped);
    const pct = ((clamped - 1) / 24) * 100;
    stepSlider.style.setProperty('--val', `${pct}%`);
  }
  if (stepValueEl) {
    stepValueEl.textContent = `${clamped}%`;
  }
}

function syncThemeSwatches(): void {
  for (const [mode, btn] of themeSwatchButtons.entries()) {
    const label = t(THEME_META[mode].labelKey);
    const isActive = settings.theme === mode;
    btn.classList.toggle('is-active', isActive);
    btn.setAttribute('aria-checked', String(isActive));
    btn.title = label;
    btn.setAttribute('aria-label', label);
  }
}

function selectTheme(nextTheme: ThemeMode): void {
  if (themeSelect) {
    themeSelect.value = nextTheme;
  }
  applyTheme(nextTheme);
  scheduleSave({ theme: nextTheme }, true);
  syncThemeSwatches();
}

function buildThemeSwatches(): void {
  if (!themeSwatchesEl) {
    return;
  }
  themeSwatchesEl.innerHTML = '';
  themeSwatchButtons.clear();

  for (const mode of THEME_MODES) {
    const meta = THEME_META[mode];
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'theme-swatch';
    btn.setAttribute('role', 'radio');
    btn.setAttribute('aria-checked', 'false');
    btn.style.setProperty('--swatch-color', meta.swatch);
    btn.addEventListener('click', () => {
      selectTheme(mode);
    });
    themeSwatchesEl.append(btn);
    themeSwatchButtons.set(mode, btn);
  }
  syncThemeSwatches();
}

function mapEventKeyToTauriKey(event: KeyboardEvent): string | null {
  const { code, key } = event;

  if (code.startsWith('Numpad')) {
    return code;
  }

  if (
    key === 'Control' ||
    key === 'Alt' ||
    key === 'Shift' ||
    key === 'Meta' ||
    key === 'OS' ||
    key === 'AltGraph'
  ) {
    return null;
  }

  switch (key) {
    case 'ArrowUp':
      return 'Up';
    case 'ArrowDown':
      return 'Down';
    case 'ArrowLeft':
      return 'Left';
    case 'ArrowRight':
      return 'Right';
    case 'PageUp':
      return 'PageUp';
    case 'PageDown':
      return 'PageDown';
    default:
      break;
  }

  const fnMatch = /^F([1-9]|1[0-2])$/.exec(key);
  if (fnMatch) {
    return key;
  }

  const keyCodeMatch = /^Key([A-Z])$/.exec(code);
  if (keyCodeMatch && keyCodeMatch[1]) {
    return keyCodeMatch[1];
  }

  const digitCodeMatch = /^Digit([0-9])$/.exec(code);
  if (digitCodeMatch && digitCodeMatch[1]) {
    return digitCodeMatch[1];
  }

  if (/^[a-zA-Z0-9]$/.test(key)) {
    return key.toUpperCase();
  }

  return null;
}

function buildShortcutString(event: KeyboardEvent): string | null {
  const mainKey = mapEventKeyToTauriKey(event);
  if (!mainKey) {
    return null;
  }

  const parts: string[] = [];
  if (event.ctrlKey) {
    parts.push('Ctrl');
  }
  if (event.altKey) {
    parts.push('Alt');
  }
  if (event.shiftKey) {
    parts.push('Shift');
  }
  if (event.metaKey) {
    parts.push('Super');
  }
  parts.push(mainKey);
  return parts.join('+');
}

function renderHotkeyControl(control: HotkeyControl): void {
  const value = settings[control.field];
  if (control.recording) {
    control.button.textContent = t('settings.hotkeyRecording');
    control.button.classList.add('is-recording');
    control.button.classList.remove('is-empty');
  } else if (value.trim().length > 0) {
    control.button.textContent = value;
    control.button.classList.remove('is-recording', 'is-empty');
  } else {
    control.button.textContent = t('settings.hotkeyEmpty');
    control.button.classList.remove('is-recording');
    control.button.classList.add('is-empty');
  }
  control.clearButton.disabled = value.trim().length === 0;
}

function stopAllRecording(): void {
  for (const ctrl of hotkeyControls) {
    if (ctrl.recording) {
      ctrl.recording = false;
      renderHotkeyControl(ctrl);
    }
  }
}

function bindHotkeyRecorder(
  field: HotkeyField,
  button: HTMLButtonElement | null,
  clearButton: HTMLButtonElement | null,
): void {
  if (!button || !clearButton) {
    return;
  }

  clearButton.innerHTML = clearIcon('icon');
  const error = document.createElement('span');
  error.className = 'setting-card__desc';
  error.setAttribute('role', 'alert');
  button.closest('.setting-card')?.querySelector('.setting-card__info')?.append(error);

  const control: HotkeyControl = {
    field,
    button,
    clearButton,
    error,
    errorDetail: null,
    recording: false,
  };
  hotkeyControls.push(control);

  const startRecording = (): void => {
    stopAllRecording();
    control.recording = true;
    renderHotkeyControl(control);
    button.focus();
  };

  button.addEventListener('click', () => {
    if (control.recording) {
      control.recording = false;
      renderHotkeyControl(control);
    } else {
      startRecording();
    }
  });

  button.addEventListener('keydown', (event: KeyboardEvent) => {
    if (!control.recording) {
      if (event.key === 'Enter' || event.key === ' ') {
        event.preventDefault();
        startRecording();
      } else if (event.key === 'Backspace' && settings[field].length > 0) {
        event.preventDefault();
        scheduleSave({ [field]: '' });
        renderHotkeyControl(control);
      }
      return;
    }

    event.preventDefault();
    event.stopPropagation();

    if (event.key === 'Escape') {
      control.recording = false;
      renderHotkeyControl(control);
      return;
    }

    if (event.key === 'Backspace') {
      control.recording = false;
      scheduleSave({ [field]: '' });
      renderHotkeyControl(control);
      return;
    }

    const shortcut = buildShortcutString(event);
    if (!shortcut) {
      return;
    }

    control.recording = false;
    scheduleSave({ [field]: shortcut });
    renderHotkeyControl(control);
  });

  button.addEventListener('blur', () => {
    if (control.recording) {
      control.recording = false;
      renderHotkeyControl(control);
    }
  });

  clearButton.addEventListener('click', () => {
    control.recording = false;
    scheduleSave({ [field]: '' });
    renderHotkeyControl(control);
  });
}

function renderMonitorsSection(): void {
  if (!monitorsListEl) {
    return;
  }

  const activeEl = document.activeElement;
  const activeMonitorInputId =
    activeEl instanceof HTMLInputElement ? activeEl.dataset.renameMonitorId ?? null : null;

  monitorsListEl.innerHTML = '';

  if (monitors.length === 0) {
    const empty = document.createElement('div');
    empty.className = 'monitor-empty-card';
    empty.textContent = t('settings.noMonitorsDetected');
    monitorsListEl.append(empty);
    return;
  }

  const hiddenSet = new Set(settings.hidden);

  for (const monitor of monitors) {
    const row = document.createElement('div');
    row.className = 'monitor-setting-card';

    const meta = document.createElement('div');
    meta.className = 'monitor-setting-card__meta';

    const iconWrap = document.createElement('span');
    iconWrap.className = 'monitor-card__icon';
    iconWrap.innerHTML = monitor.kind === 'Wmi' ? laptopIcon('icon icon--md') : monitorIcon('icon icon--md');

    const namesWrap = document.createElement('div');
    namesWrap.className = 'monitor-setting-card__names';

    const hwName = document.createElement('span');
    hwName.className = 'monitor-setting-card__hw';
    hwName.textContent = monitor.name;
    hwName.title = monitor.name;

    const kindBadge = document.createElement('span');
    kindBadge.className = 'monitor-kind-badge';
    kindBadge.textContent = monitor.kind === 'Ddc' ? 'DDC/CI' : 'WMI';

    namesWrap.append(hwName, kindBadge);
    meta.append(iconWrap, namesWrap);

    const controls = document.createElement('div');
    controls.className = 'monitor-setting-card__controls';

    const renameInput = document.createElement('input');
    renameInput.type = 'text';
    renameInput.className = 'fluent-input monitor-setting-card__rename';
    renameInput.placeholder = monitor.name;
    renameInput.value = settings.names[monitor.id] ?? '';
    renameInput.dataset.renameMonitorId = monitor.id;
    renameInput.setAttribute('aria-label', t('settings.monitorRenameAria', { name: monitor.name }));

    renameInput.addEventListener('input', () => {
      const nextNames: Record<string, string> = { ...settings.names };
      const trimmed = renameInput.value.trim();
      if (trimmed.length > 0) {
        nextNames[monitor.id] = trimmed;
      } else {
        delete nextNames[monitor.id];
      }
      scheduleSave({ names: nextNames });
    });

    const hideLabel = document.createElement('label');
    hideLabel.className = 'fluent-toggle fluent-toggle--compact';

    const hideText = document.createElement('span');
    hideText.className = 'fluent-toggle__label';
    hideText.textContent = t('common.hide');

    const hideToggle = document.createElement('input');
    hideToggle.type = 'checkbox';
    hideToggle.className = 'fluent-toggle__input';
    hideToggle.setAttribute('role', 'switch');
    hideToggle.setAttribute('aria-label', t('settings.monitorHideAria', { name: monitor.name }));
    hideToggle.checked = hiddenSet.has(monitor.id);

    hideToggle.addEventListener('change', () => {
      const nextHidden = new Set(settings.hidden);
      if (hideToggle.checked) {
        nextHidden.add(monitor.id);
      } else {
        nextHidden.delete(monitor.id);
      }
      scheduleSave({ hidden: Array.from(nextHidden) });
    });

    hideLabel.append(hideText, hideToggle);
    controls.append(renameInput, hideLabel);
    row.append(meta, controls);
    monitorsListEl.append(row);

    if (activeMonitorInputId === monitor.id) {
      renameInput.focus();
    }
  }
}

function applyLanguage(): void {
  setLang(settings.language);
  document.title = t('settings.windowTitle');
  applyDomTranslations();

  if (refreshMonitorsBtn) {
    refreshMonitorsBtn.innerHTML = `${refreshIcon('icon')}<span>${t('common.refresh')}</span>`;
  }

  syncThemeSwatches();

  for (const ctrl of hotkeyControls) {
    renderHotkeyControl(ctrl);
    renderHotkeyError(ctrl);
  }

  if (saveStatusEl && saveStatusEl.classList.contains('is-visible') && lastStatusKey) {
    saveStatusEl.textContent = t(lastStatusKey);
  }

  renderMonitorsSection();
}

function syncFormFromSettings(): void {
  applyTheme(settings.theme);

  if (autostartToggle) {
    autostartToggle.checked = settings.autostart;
  }
  if (languageSelect) {
    languageSelect.value = settings.language;
  }
  if (themeSelect) {
    themeSelect.value = settings.theme;
  }
  syncThemeSwatches();
  updateStepVisual(settings.step);
  if (scrollToggle) {
    scrollToggle.checked = settings.scrollEnabled;
  }
  if (osdToggle) {
    osdToggle.checked = settings.showOsd;
  }
  if (powerControlsToggle) {
    powerControlsToggle.checked = settings.showPowerControls;
  }
  for (const ctrl of hotkeyControls) {
    if (!ctrl.recording) {
      renderHotkeyControl(ctrl);
    }
  }
}

function bindControls(): void {
  if (autostartToggle) {
    autostartToggle.addEventListener('change', () => {
      scheduleSave({ autostart: autostartToggle.checked });
    });
  }

  if (languageSelect) {
    languageSelect.addEventListener('change', () => {
      if (isLang(languageSelect.value)) {
        scheduleSave({ language: languageSelect.value }, true);
        applyLanguage();
      }
    });
  }

  buildThemeSwatches();

  if (themeSelect) {
    themeSelect.addEventListener('change', () => {
      if (isThemeMode(themeSelect.value)) {
        selectTheme(themeSelect.value);
      }
    });
  }

  if (stepSlider) {
    const applyStep = (next: number): void => {
      const clamped = clamp(Math.round(next), 1, 25);
      updateStepVisual(clamped);
      scheduleSave({ step: clamped });
    };

    stepSlider.addEventListener('input', () => {
      applyStep(Number(stepSlider.value));
    });

    if (stepControl) {
      stepControl.addEventListener(
        'wheel',
        (event: WheelEvent) => {
          event.preventDefault();
          if (event.deltaY === 0) {
            return;
          }
          const delta = event.deltaY < 0 ? 1 : -1;
          applyStep(Number(stepSlider.value) + delta);
        },
        { passive: false },
      );
    }
  }

  if (scrollToggle) {
    scrollToggle.addEventListener('change', () => {
      scheduleSave({ scrollEnabled: scrollToggle.checked });
    });
  }

  if (osdToggle) {
    osdToggle.addEventListener('change', () => {
      scheduleSave({ showOsd: osdToggle.checked });
    });
  }

  if (powerControlsToggle) {
    powerControlsToggle.addEventListener('change', () => {
      scheduleSave({ showPowerControls: powerControlsToggle.checked });
    });
  }

  bindHotkeyRecorder('hotkeyUp', hotkeyUpBtn, hotkeyUpClearBtn);
  bindHotkeyRecorder('hotkeyDown', hotkeyDownBtn, hotkeyDownClearBtn);

  if (refreshMonitorsBtn) {
    refreshMonitorsBtn.innerHTML = `${refreshIcon('icon')}<span>${t('common.refresh')}</span>`;
    refreshMonitorsBtn.addEventListener('click', () => {
      if (isRefreshingMonitors) {
        return;
      }
      isRefreshingMonitors = true;
      refreshMonitorsBtn.disabled = true;
      void refreshMonitors()
        .then((list) => {
          monitors = list;
          renderMonitorsSection();
        })
        .catch(() => undefined)
        .finally(() => {
          isRefreshingMonitors = false;
          refreshMonitorsBtn.disabled = false;
        });
    });
  }
}

function reconcileSettings(): void {
  const previous = settings;
  settings = { ...savedSettings, ...savingPatch, ...pendingPatch };
  syncFormFromSettings();
  if (previous.language !== settings.language) {
    applyLanguage();
  } else if (
    JSON.stringify(previous.names) !== JSON.stringify(settings.names) ||
    JSON.stringify(previous.hidden) !== JSON.stringify(settings.hidden)
  ) {
    renderMonitorsSection();
  }
}

async function init(): Promise<void> {
  await onSettingsChanged((updated) => {
    savedSettings = updated;
    reconcileSettings();
  });

  const initialSettings = savedSettings;
  const [loadedSettings, loadedMonitors] = await Promise.all([
    getSettings().catch(() => ({ ...DEFAULT_SETTINGS, names: {}, hidden: [] })),
    getMonitors().catch(() => [] as MonitorInfo[]),
  ]);

  if (savedSettings === initialSettings) {
    savedSettings = loadedSettings;
  }
  settings = savedSettings;
  monitors = loadedMonitors;
  bindControls();
  syncFormFromSettings();
  applyLanguage();

  await onMonitorsChanged((updated) => {
    monitors = updated;
    renderMonitorsSection();
  });
}

void init();
