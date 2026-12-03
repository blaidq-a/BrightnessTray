import { DEFAULT_SETTINGS, applyTheme, clamp, getSettings, onOsdShow, onSettingsChanged } from './api';
import type { Settings } from './api';
import { applyDomTranslations, setLang, t } from './i18n';
import { sunIcon } from './icons';

const FADE_RESET_MS = 1200;

const capsuleEl = document.getElementById('osd-capsule') as HTMLElement | null;
const iconEl = document.getElementById('osd-icon') as HTMLSpanElement | null;
const fillEl = document.getElementById('osd-fill') as HTMLDivElement | null;
const valueEl = document.getElementById('osd-value') as HTMLSpanElement | null;

let resetTimer: number | null = null;
let isShown = false;

function showValue(rawValue: number): void {
  const percent = clamp(Math.round(rawValue), 0, 100);

  if (fillEl) {
    fillEl.style.width = `${percent}%`;
  }
  if (valueEl) {
    valueEl.textContent = `${percent}%`;
  }

  if (capsuleEl) {
    if (!isShown) {
      capsuleEl.classList.remove('is-visible');
      void capsuleEl.offsetWidth;
      capsuleEl.classList.add('is-visible');
      isShown = true;
    } else {
      capsuleEl.classList.add('is-visible');
    }
  }

  if (resetTimer !== null) {
    window.clearTimeout(resetTimer);
  }
  resetTimer = window.setTimeout(() => {
    isShown = false;
    resetTimer = null;
  }, FADE_RESET_MS);
}

function applySettings(loaded: Settings): void {
  applyTheme(loaded.theme);
  setLang(loaded.language);
  document.title = t('osd.windowTitle');
  applyDomTranslations();
}

async function syncSettings(): Promise<void> {
  try {
    const loaded = await getSettings();
    applySettings(loaded);
  } catch {
    applySettings(DEFAULT_SETTINGS);
  }
}

async function init(): Promise<void> {
  const osdListener = onOsdShow((payload) => {
    showValue(payload.value);
  });

  if (iconEl) {
    iconEl.innerHTML = sunIcon('icon icon--md');
  }

  document.addEventListener('visibilitychange', () => {
    if (document.hidden && capsuleEl) {
      capsuleEl.classList.remove('is-visible');
      isShown = false;
    }
  });

  await Promise.all([
    osdListener,
    onSettingsChanged((updated) => {
      applySettings(updated);
    }),
  ]);
  await syncSettings();
}

void init();
