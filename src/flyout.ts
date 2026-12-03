import { LogicalSize } from '@tauri-apps/api/dpi';
import { getCurrentWindow } from '@tauri-apps/api/window';
import {
  DEFAULT_SETTINGS,
  VCP,
  applyTheme,
  clamp,
  getMonitorDisplayName,
  getMonitors,
  getSettings,
  hideFlyout,
  onFlyoutOpen,
  onMonitorsChanged,
  onSettingsChanged,
  openSettings,
  percentToRaw,
  rawToPercent,
  refreshMonitors,
  repositionFlyout,
  setAllBrightness,
  setPower,
  setVcp,
  updateSettings,
} from './api';
import type { MonitorInfo, Settings } from './api';
import { applyDomTranslations, setLang, t } from './i18n';
import {
  chevronDownIcon,
  contrastIcon,
  laptopIcon,
  linkIcon,
  monitorIcon,
  powerIcon,
  refreshIcon,
  settingsIcon,
  sunIcon,
  volumeIcon,
} from './icons';

const FLYOUT_WIDTH = 360;
const MIN_HEIGHT = 110;
const MAX_HEIGHT = 640;

interface SliderBinding {
  input: HTMLInputElement;
  valueEl: HTMLSpanElement;
  iconEl?: HTMLSpanElement;
}

interface MonitorCardRefs {
  brightness: SliderBinding;
  contrast?: SliderBinding;
  volume?: SliderBinding;
}

class RafCoalescer {
  private readonly pending = new Map<string, () => void>();
  private rafId: number | null = null;

  schedule(key: string, action: () => void): void {
    this.pending.set(key, action);
    if (this.rafId === null) {
      this.rafId = window.requestAnimationFrame(() => {
        this.rafId = null;
        const batch = Array.from(this.pending.values());
        this.pending.clear();
        for (const fn of batch) {
          fn();
        }
      });
    }
  }
}

const panelEl = document.getElementById('flyout-panel') as HTMLElement | null;
const contentEl = document.getElementById('flyout-content') as HTMLElement | null;
const refreshBtn = document.getElementById('btn-refresh') as HTMLButtonElement | null;
const settingsBtn = document.getElementById('btn-settings') as HTMLButtonElement | null;
const footerMetaEl = document.getElementById('footer-meta') as HTMLSpanElement | null;
const footerLinkLabelEl = document.getElementById('footer-link-label') as HTMLSpanElement | null;
const linkAllToggle = document.getElementById('toggle-link-all') as HTMLInputElement | null;

let settings: Settings = { ...DEFAULT_SETTINGS, names: {}, hidden: [] };
let monitors: MonitorInfo[] = [];
let isLoading = true;
let isRefreshing = false;
let loadError = false;
let lastRenderedSignature = '';
let lastWindowHeight = 0;
let resizeRafId: number | null = null;

const expandedIds = new Set<string>();
const draggingKeys = new Set<string>();
const cardRefs = new Map<string, MonitorCardRefs>();
let masterSliderRef: SliderBinding | null = null;

const rafCoalescer = new RafCoalescer();

function setSliderVisual(binding: SliderBinding, percent: number): void {
  const clamped = clamp(Math.round(percent), 0, 100);
  binding.input.value = String(clamped);
  binding.input.style.setProperty('--val', `${clamped}%`);
  binding.valueEl.textContent = `${clamped}%`;
}

function getVisibleMonitors(): MonitorInfo[] {
  const hiddenSet = new Set(settings.hidden);
  return monitors.filter((m) => !hiddenSet.has(m.id));
}

function computeAverageBrightness(list: MonitorInfo[]): number {
  if (list.length === 0) {
    return 0;
  }
  let sum = 0;
  for (const m of list) {
    sum += rawToPercent(m.brightness, m.maxBrightness);
  }
  return Math.round(sum / list.length);
}

function buildStructureSignature(visible: MonitorInfo[]): string {
  const parts = visible.map((m) => {
    const displayName = getMonitorDisplayName(m, settings.names);
    return [
      m.id,
      displayName,
      m.kind,
      m.contrast !== null ? '1' : '0',
      m.volume !== null ? '1' : '0',
      m.supportsPower ? '1' : '0',
    ].join(':');
  });
  return [
    isLoading ? 'L' : 'R',
    loadError ? 'E' : 'O',
    settings.linkAll ? 'A' : 'S',
    settings.showPowerControls ? 'P' : 'N',
    settings.language,
    String(monitors.length),
    parts.join('|'),
  ].join('#');
}

function applyLanguage(): void {
  setLang(settings.language);
  document.title = t('flyout.windowTitle');
  applyDomTranslations();
  if (footerLinkLabelEl) {
    footerLinkLabelEl.innerHTML = `${linkIcon('icon')}<span>${t('flyout.linkAll')}</span>`;
  }
}

function syncWindowSize(): void {
  if (!panelEl) {
    return;
  }
  if (resizeRafId !== null) {
    window.cancelAnimationFrame(resizeRafId);
  }
  resizeRafId = window.requestAnimationFrame(() => {
    resizeRafId = null;
    if (!panelEl) {
      return;
    }
    const measured = Math.ceil(panelEl.getBoundingClientRect().height);
    const height = clamp(measured, MIN_HEIGHT, MAX_HEIGHT);
    if (height === lastWindowHeight) {
      return;
    }
    lastWindowHeight = height;
    void getCurrentWindow()
      .setSize(new LogicalSize(FLYOUT_WIDTH, height))
      .then(repositionFlyout)
      .catch(() => {
        lastWindowHeight = 0;
      });
  });
}

function playEntranceAnimation(): void {
  if (!panelEl) {
    return;
  }
  panelEl.classList.remove('flyout-enter');
  void panelEl.offsetWidth;
  panelEl.classList.add('flyout-enter');
}

function bindDragTracking(input: HTMLInputElement, dragKey: string): void {
  const endDrag = (): void => {
    draggingKeys.delete(dragKey);
  };

  input.addEventListener('pointerdown', () => {
    draggingKeys.add(dragKey);
    window.addEventListener('pointerup', endDrag, { once: true });
    window.addEventListener('pointercancel', endDrag, { once: true });
  });

  input.addEventListener('blur', endDrag);
}

function bindWheelStep(
  container: HTMLElement,
  input: HTMLInputElement,
  onValueChange: (nextPercent: number) => void,
): void {
  container.addEventListener(
    'wheel',
    (event: WheelEvent) => {
      event.preventDefault();
      if (event.deltaY === 0) {
        return;
      }
      const step = clamp(Math.round(settings.step), 1, 25);
      const direction = event.deltaY < 0 ? 1 : -1;
      const current = Number(input.value);
      const next = clamp(current + direction * step, 0, 100);
      if (next !== current) {
        onValueChange(next);
      }
    },
    { passive: false },
  );
}

function updateMasterSliderVisual(): void {
  if (!masterSliderRef || draggingKeys.has('all')) {
    return;
  }
  const visible = getVisibleMonitors();
  setSliderVisual(masterSliderRef, computeAverageBrightness(visible));
}

function createMasterCard(visible: MonitorInfo[]): HTMLElement {
  const card = document.createElement('article');
  card.className = 'monitor-card monitor-card--master';

  const header = document.createElement('div');
  header.className = 'monitor-card__header';

  const identity = document.createElement('div');
  identity.className = 'monitor-card__identity';

  const iconWrap = document.createElement('span');
  iconWrap.className = 'monitor-card__icon';
  iconWrap.innerHTML = sunIcon('icon');

  const nameEl = document.createElement('span');
  nameEl.className = 'monitor-card__name';
  nameEl.textContent = t('flyout.allDisplays');

  identity.append(iconWrap, nameEl);
  header.append(identity);

  const sliderRow = document.createElement('div');
  sliderRow.className = 'slider-row';

  const slider = document.createElement('input');
  slider.type = 'range';
  slider.className = 'fluent-slider';
  slider.min = '0';
  slider.max = '100';
  slider.step = '1';
  slider.setAttribute('aria-label', t('flyout.allDisplaysBrightnessAria'));

  const valueEl = document.createElement('span');
  valueEl.className = 'slider-row__value';

  const binding: SliderBinding = { input: slider, valueEl };
  masterSliderRef = binding;
  setSliderVisual(binding, computeAverageBrightness(visible));

  const applyAllPercent = (percent: number): void => {
    setSliderVisual(binding, percent);
    const currentVisible = getVisibleMonitors();
    for (const m of currentVisible) {
      m.brightness = percentToRaw(percent, m.maxBrightness);
      const ref = cardRefs.get(m.id);
      if (ref) {
        setSliderVisual(ref.brightness, percent);
      }
    }
    rafCoalescer.schedule('all', () => {
      void setAllBrightness(percent).catch(() => undefined);
    });
  };

  bindDragTracking(slider, 'all');
  slider.addEventListener('input', () => {
    applyAllPercent(Number(slider.value));
  });
  bindWheelStep(sliderRow, slider, applyAllPercent);

  sliderRow.append(slider, valueEl);
  card.append(header, sliderRow);
  return card;
}

function createMonitorCard(monitor: MonitorInfo): HTMLElement {
  const displayName = getMonitorDisplayName(monitor, settings.names);
  const showPower = monitor.supportsPower && settings.showPowerControls;
  const hasExtras = monitor.contrast !== null || monitor.volume !== null || showPower;
  const isExpanded = hasExtras && expandedIds.has(monitor.id);

  const card = document.createElement('article');
  card.className = 'monitor-card';
  card.dataset.monitorId = monitor.id;

  const header = document.createElement('div');
  header.className = 'monitor-card__header';

  const identity = document.createElement('div');
  identity.className = 'monitor-card__identity';

  const iconWrap = document.createElement('span');
  iconWrap.className = 'monitor-card__icon';
  iconWrap.innerHTML = monitor.kind === 'Wmi' ? laptopIcon('icon') : monitorIcon('icon');

  const nameEl = document.createElement('span');
  nameEl.className = 'monitor-card__name';
  nameEl.textContent = displayName;
  nameEl.title = displayName;

  identity.append(iconWrap, nameEl);
  header.append(identity);

  let extrasEl: HTMLDivElement | null = null;
  let chevronBtn: HTMLButtonElement | null = null;

  if (hasExtras) {
    chevronBtn = document.createElement('button');
    chevronBtn.type = 'button';
    chevronBtn.className = 'icon-btn monitor-card__chevron';
    chevronBtn.setAttribute('aria-expanded', String(isExpanded));
    chevronBtn.setAttribute(
      'aria-label',
      isExpanded
        ? t('flyout.hideExtrasAria', { name: displayName })
        : t('flyout.showExtrasAria', { name: displayName }),
    );
    chevronBtn.title = isExpanded ? t('common.hide') : t('flyout.extraControls');
    chevronBtn.innerHTML = chevronDownIcon('icon');
    header.append(chevronBtn);
  }

  // Primary brightness slider row
  const brightnessRow = document.createElement('div');
  brightnessRow.className = 'slider-row';

  const brightnessSlider = document.createElement('input');
  brightnessSlider.type = 'range';
  brightnessSlider.className = 'fluent-slider';
  brightnessSlider.min = '0';
  brightnessSlider.max = '100';
  brightnessSlider.step = '1';
  brightnessSlider.setAttribute('aria-label', t('flyout.brightnessAria', { name: displayName }));

  const brightnessVal = document.createElement('span');
  brightnessVal.className = 'slider-row__value';

  const brightnessBinding: SliderBinding = {
    input: brightnessSlider,
    valueEl: brightnessVal,
  };
  setSliderVisual(brightnessBinding, rawToPercent(monitor.brightness, monitor.maxBrightness));

  const brightnessKey = `${monitor.id}:brightness`;
  const applyBrightnessPercent = (percent: number): void => {
    setSliderVisual(brightnessBinding, percent);
    const target = monitors.find((m) => m.id === monitor.id);
    const maxB = target ? target.maxBrightness : monitor.maxBrightness;
    const rawValue = percentToRaw(percent, maxB);
    if (target) {
      target.brightness = rawValue;
    }
    if (settings.linkAll) {
      updateMasterSliderVisual();
    }
    rafCoalescer.schedule(brightnessKey, () => {
      void setVcp(monitor.id, VCP.BRIGHTNESS, rawValue).catch(() => undefined);
    });
  };

  bindDragTracking(brightnessSlider, brightnessKey);
  brightnessSlider.addEventListener('input', () => {
    applyBrightnessPercent(Number(brightnessSlider.value));
  });
  bindWheelStep(brightnessRow, brightnessSlider, applyBrightnessPercent);

  brightnessRow.append(brightnessSlider, brightnessVal);
  card.append(header, brightnessRow);

  const refs: MonitorCardRefs = { brightness: brightnessBinding };

  if (hasExtras) {
    extrasEl = document.createElement('div');
    extrasEl.className = isExpanded ? 'monitor-extras is-open' : 'monitor-extras';

    const extrasInner = document.createElement('div');
    extrasInner.className = 'monitor-extras__inner';

    const extrasBody = document.createElement('div');
    extrasBody.className = 'monitor-extras__body';

    if (monitor.contrast !== null) {
      const sub = document.createElement('div');
      sub.className = 'sub-control';

      const label = document.createElement('div');
      label.className = 'sub-control__label';
      label.innerHTML = contrastIcon('icon');
      const contrastText = document.createElement('span');
      contrastText.textContent = t('flyout.contrast');
      label.append(contrastText);

      const row = document.createElement('div');
      row.className = 'slider-row';

      const slider = document.createElement('input');
      slider.type = 'range';
      slider.className = 'fluent-slider';
      slider.min = '0';
      slider.max = '100';
      slider.step = '1';
      slider.setAttribute('aria-label', t('flyout.contrastAria', { name: displayName }));

      const valEl = document.createElement('span');
      valEl.className = 'slider-row__value';

      const contrastBinding: SliderBinding = { input: slider, valueEl: valEl };
      setSliderVisual(contrastBinding, monitor.contrast);
      refs.contrast = contrastBinding;

      const contrastKey = `${monitor.id}:contrast`;
      const applyContrast = (percent: number): void => {
        const clamped = clamp(Math.round(percent), 0, 100);
        setSliderVisual(contrastBinding, clamped);
        const target = monitors.find((m) => m.id === monitor.id);
        if (target) {
          target.contrast = clamped;
        }
        rafCoalescer.schedule(contrastKey, () => {
          void setVcp(monitor.id, VCP.CONTRAST, clamped).catch(() => undefined);
        });
      };

      bindDragTracking(slider, contrastKey);
      slider.addEventListener('input', () => {
        applyContrast(Number(slider.value));
      });
      bindWheelStep(row, slider, applyContrast);

      row.append(slider, valEl);
      sub.append(label, row);
      extrasBody.append(sub);
    }

    if (monitor.volume !== null) {
      const sub = document.createElement('div');
      sub.className = 'sub-control';

      const label = document.createElement('div');
      label.className = 'sub-control__label';

      const volIconSpan = document.createElement('span');
      volIconSpan.className = 'slider-row__icon';
      volIconSpan.innerHTML = volumeIcon(monitor.volume <= 0, 'icon');

      const volText = document.createElement('span');
      volText.textContent = t('flyout.volume');
      label.append(volIconSpan, volText);

      const row = document.createElement('div');
      row.className = 'slider-row';

      const slider = document.createElement('input');
      slider.type = 'range';
      slider.className = 'fluent-slider';
      slider.min = '0';
      slider.max = '100';
      slider.step = '1';
      slider.setAttribute('aria-label', t('flyout.volumeAria', { name: displayName }));

      const valEl = document.createElement('span');
      valEl.className = 'slider-row__value';

      const volumeBinding: SliderBinding = {
        input: slider,
        valueEl: valEl,
        iconEl: volIconSpan,
      };
      setSliderVisual(volumeBinding, monitor.volume);
      refs.volume = volumeBinding;

      const volumeKey = `${monitor.id}:volume`;
      const applyVolume = (percent: number): void => {
        const clamped = clamp(Math.round(percent), 0, 100);
        setSliderVisual(volumeBinding, clamped);
        volIconSpan.innerHTML = volumeIcon(clamped <= 0, 'icon');
        const target = monitors.find((m) => m.id === monitor.id);
        if (target) {
          target.volume = clamped;
        }
        rafCoalescer.schedule(volumeKey, () => {
          void setVcp(monitor.id, VCP.VOLUME, clamped).catch(() => undefined);
        });
      };

      bindDragTracking(slider, volumeKey);
      slider.addEventListener('input', () => {
        applyVolume(Number(slider.value));
      });
      bindWheelStep(row, slider, applyVolume);

      row.append(slider, valEl);
      sub.append(label, row);
      extrasBody.append(sub);
    }

    if (showPower) {
      const powerRow = document.createElement('div');
      powerRow.className = 'monitor-power-row';

      const powerOffBtn = document.createElement('button');
      powerOffBtn.type = 'button';
      powerOffBtn.className = 'fluent-btn fluent-btn--secondary fluent-btn--compact';
      powerOffBtn.setAttribute('aria-label', t('flyout.turnOffAria', { name: displayName }));
      powerOffBtn.innerHTML = `${powerIcon('icon')}<span>${t('flyout.turnOff')}</span>`;
      powerOffBtn.addEventListener('click', () => {
        void setPower(monitor.id, false).catch(() => undefined);
      });

      const powerOnBtn = document.createElement('button');
      powerOnBtn.type = 'button';
      powerOnBtn.className = 'fluent-btn fluent-btn--secondary fluent-btn--compact';
      powerOnBtn.setAttribute('aria-label', t('flyout.turnOnAria', { name: displayName }));
      powerOnBtn.innerHTML = `${powerIcon('icon')}<span>${t('flyout.turnOn')}</span>`;
      powerOnBtn.addEventListener('click', () => {
        void setPower(monitor.id, true).catch(() => undefined);
      });

      powerRow.append(powerOffBtn, powerOnBtn);
      extrasBody.append(powerRow);
    }

    extrasInner.append(extrasBody);
    extrasEl.append(extrasInner);
    card.append(extrasEl);

    if (chevronBtn) {
      const btn = chevronBtn;
      const panel = extrasEl;
      btn.addEventListener('click', () => {
        const nextOpen = !expandedIds.has(monitor.id);
        if (nextOpen) {
          expandedIds.add(monitor.id);
        } else {
          expandedIds.delete(monitor.id);
        }
        panel.classList.toggle('is-open', nextOpen);
        btn.setAttribute('aria-expanded', String(nextOpen));
        btn.setAttribute(
          'aria-label',
          nextOpen
            ? t('flyout.hideExtrasAria', { name: displayName })
            : t('flyout.showExtrasAria', { name: displayName }),
        );
        btn.title = nextOpen ? t('common.hide') : t('flyout.extraControls');
        syncWindowSize();
      });
    }
  }

  cardRefs.set(monitor.id, refs);
  return card;
}

function renderSkeletons(): HTMLElement[] {
  const nodes: HTMLElement[] = [];
  for (let i = 0; i < 2; i += 1) {
    const sk = document.createElement('div');
    sk.className = 'skeleton-card';
    sk.setAttribute('aria-hidden', 'true');

    const titleLine = document.createElement('div');
    titleLine.className = 'skeleton-line skeleton-line--title';

    const sliderLine = document.createElement('div');
    sliderLine.className = 'skeleton-line skeleton-line--slider';

    sk.append(titleLine, sliderLine);
    nodes.push(sk);
  }
  return nodes;
}

function renderEmptyState(message: string, actionLabel: string, onAction: () => void): HTMLElement {
  const wrap = document.createElement('div');
  wrap.className = 'empty-state';

  const icon = document.createElement('div');
  icon.className = 'empty-state__icon';
  icon.innerHTML = monitorIcon('icon icon--lg');

  const text = document.createElement('p');
  text.className = 'empty-state__text';
  text.textContent = message;

  const btn = document.createElement('button');
  btn.type = 'button';
  btn.className = 'fluent-btn';
  btn.textContent = actionLabel;
  btn.addEventListener('click', onAction);

  wrap.append(icon, text, btn);
  return wrap;
}

function updateFooter(visible: MonitorInfo[]): void {
  if (footerMetaEl) {
    if (isLoading) {
      footerMetaEl.textContent = t('flyout.searchingDisplays');
    } else if (visible.length === 0) {
      footerMetaEl.textContent = t('flyout.displayCountZero');
    } else if (visible.length === 1) {
      footerMetaEl.textContent = t('flyout.displayCountOne');
    } else {
      footerMetaEl.textContent = t('flyout.displayCountMany', { count: visible.length });
    }
  }
  if (linkAllToggle) {
    linkAllToggle.checked = settings.linkAll;
  }
}

function syncValuesInPlace(visible: MonitorInfo[]): void {
  for (const monitor of visible) {
    const ref = cardRefs.get(monitor.id);
    if (!ref) {
      continue;
    }
    if (!draggingKeys.has('all') && !draggingKeys.has(`${monitor.id}:brightness`)) {
      setSliderVisual(ref.brightness, rawToPercent(monitor.brightness, monitor.maxBrightness));
    }
    if (ref.contrast && monitor.contrast !== null && !draggingKeys.has(`${monitor.id}:contrast`)) {
      setSliderVisual(ref.contrast, monitor.contrast);
    }
    if (ref.volume && monitor.volume !== null && !draggingKeys.has(`${monitor.id}:volume`)) {
      setSliderVisual(ref.volume, monitor.volume);
      if (ref.volume.iconEl) {
        ref.volume.iconEl.innerHTML = volumeIcon(monitor.volume <= 0, 'icon');
      }
    }
  }
  if (settings.linkAll) {
    updateMasterSliderVisual();
  }
}

function render(forceRebuild = false): void {
  if (!contentEl) {
    return;
  }

  const visible = getVisibleMonitors();
  updateFooter(visible);

  const signature = buildStructureSignature(visible);
  if (!forceRebuild && signature === lastRenderedSignature) {
    syncValuesInPlace(visible);
    return;
  }

  lastRenderedSignature = signature;
  cardRefs.clear();
  masterSliderRef = null;
  contentEl.innerHTML = '';

  if (isLoading) {
    contentEl.append(...renderSkeletons());
    syncWindowSize();
    return;
  }

  if (loadError) {
    contentEl.append(
      renderEmptyState(t('flyout.loadError'), t('common.refresh'), () => {
        void handleRefresh();
      }),
    );
    syncWindowSize();
    return;
  }

  if (monitors.length === 0) {
    contentEl.append(
      renderEmptyState(t('flyout.noDisplays'), t('common.refresh'), () => {
        void handleRefresh();
      }),
    );
    syncWindowSize();
    return;
  }

  if (visible.length === 0) {
    contentEl.append(
      renderEmptyState(t('flyout.allHidden'), t('flyout.openSettings'), () => {
        void openSettings().catch(() => undefined);
      }),
    );
    syncWindowSize();
    return;
  }

  if (settings.linkAll) {
    contentEl.append(createMasterCard(visible));
  }

  for (const monitor of visible) {
    contentEl.append(createMonitorCard(monitor));
  }

  syncWindowSize();
}

function setRefreshingState(active: boolean): void {
  isRefreshing = active;
  if (refreshBtn) {
    refreshBtn.classList.toggle('is-spinning', active);
    refreshBtn.disabled = active;
  }
}

async function handleRefresh(): Promise<void> {
  if (isRefreshing) {
    return;
  }
  setRefreshingState(true);
  loadError = false;
  try {
    monitors = await refreshMonitors();
    isLoading = false;
  } catch {
    loadError = monitors.length === 0;
    isLoading = false;
  } finally {
    setRefreshingState(false);
    render();
  }
}

async function fetchMonitorsSilently(): Promise<void> {
  try {
    const latest = await getMonitors();
    monitors = latest;
    loadError = false;
    isLoading = false;
    render();
  } catch {
    if (isLoading) {
      isLoading = false;
      loadError = true;
      render();
    }
  }
}

async function loadSettings(): Promise<void> {
  try {
    settings = await getSettings();
  } catch {
    // Keep current defaults when settings cannot be loaded.
  }
  applyTheme(settings.theme);
  applyLanguage();
}

function setupStaticChrome(): void {
  if (refreshBtn) {
    refreshBtn.innerHTML = refreshIcon('icon');
    refreshBtn.addEventListener('click', () => {
      void handleRefresh();
    });
  }

  if (settingsBtn) {
    settingsBtn.innerHTML = settingsIcon('icon');
    settingsBtn.addEventListener('click', () => {
      void openSettings().catch(() => undefined);
    });
  }

  applyLanguage();

  if (linkAllToggle) {
    linkAllToggle.addEventListener('change', () => {
      settings = {
        ...settings,
        linkAll: linkAllToggle.checked,
      };
      render();
      void updateSettings({ linkAll: linkAllToggle.checked }).catch(() => {
        void loadSettings().then(() => render());
      });
    });
  }

  window.addEventListener('keydown', (event: KeyboardEvent) => {
    if (event.key === 'Escape') {
      event.preventDefault();
      void hideFlyout().catch(() => undefined);
    }
  });

  if (panelEl && typeof ResizeObserver !== 'undefined') {
    const observer = new ResizeObserver(() => {
      syncWindowSize();
    });
    observer.observe(panelEl);
  }
}

async function init(): Promise<void> {
  setupStaticChrome();
  render(true);
  playEntranceAnimation();

  await loadSettings();
  render();
  await fetchMonitorsSilently();

  await Promise.all([
    onMonitorsChanged((updated) => {
      monitors = updated;
      isLoading = false;
      loadError = false;
      render();
    }),
    onFlyoutOpen(() => {
      playEntranceAnimation();
      void fetchMonitorsSilently();
    }),
    onSettingsChanged((updated) => {
      settings = updated;
      applyTheme(settings.theme);
      applyLanguage();
      render();
    }),
  ]);
}

void init();
