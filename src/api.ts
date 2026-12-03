import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { UnlistenFn } from '@tauri-apps/api/event';
import { isLang } from './i18n';
import type { Lang } from './i18n';

export type { Lang };

export type MonitorKind = 'Ddc' | 'Wmi';

export interface MonitorInfo {
  id: string;
  name: string;
  brightness: number;
  maxBrightness: number;
  contrast: number | null;
  volume: number | null;
  supportsPower: boolean;
  kind: MonitorKind;
}

export const THEME_MODES = [
  'system',
  'light',
  'dark',
  'sakura',
  'forest',
  'sunset',
  'ocean',
] as const;

export type ThemeMode = (typeof THEME_MODES)[number];

export function isThemeMode(value: string): value is ThemeMode {
  return (THEME_MODES as readonly string[]).includes(value);
}

export interface Settings {
  step: number;
  hotkeyUp: string;
  hotkeyDown: string;
  linkAll: boolean;
  scrollEnabled: boolean;
  showOsd: boolean;
  showPowerControls: boolean;
  names: Record<string, string>;
  hidden: string[];
  autostart: boolean;
  theme: ThemeMode;
  language: Lang;
}

export interface OsdShowPayload {
  value: number;
}

export const VCP = {
  BRIGHTNESS: 0x10,
  CONTRAST: 0x12,
  VOLUME: 0x62,
} as const;

export type VcpCode = (typeof VCP)[keyof typeof VCP];

export const DEFAULT_SETTINGS: Settings = {
  step: 5,
  hotkeyUp: '',
  hotkeyDown: '',
  linkAll: false,
  scrollEnabled: true,
  showOsd: true,
  showPowerControls: true,
  names: {},
  hidden: [],
  autostart: false,
  theme: 'system',
  language: 'tr',
};

export function normalizeSettings(raw: Partial<Settings> | null | undefined): Settings {
  const src = raw ?? {};
  return {
    step: typeof src.step === 'number' ? src.step : DEFAULT_SETTINGS.step,
    hotkeyUp: typeof src.hotkeyUp === 'string' ? src.hotkeyUp : DEFAULT_SETTINGS.hotkeyUp,
    hotkeyDown: typeof src.hotkeyDown === 'string' ? src.hotkeyDown : DEFAULT_SETTINGS.hotkeyDown,
    linkAll: typeof src.linkAll === 'boolean' ? src.linkAll : DEFAULT_SETTINGS.linkAll,
    scrollEnabled:
      typeof src.scrollEnabled === 'boolean'
        ? src.scrollEnabled
        : DEFAULT_SETTINGS.scrollEnabled,
    showOsd: typeof src.showOsd === 'boolean' ? src.showOsd : DEFAULT_SETTINGS.showOsd,
    showPowerControls:
      typeof src.showPowerControls === 'boolean'
        ? src.showPowerControls
        : DEFAULT_SETTINGS.showPowerControls,
    names: src.names ? { ...src.names } : {},
    hidden: Array.isArray(src.hidden) ? [...src.hidden] : [],
    autostart: typeof src.autostart === 'boolean' ? src.autostart : DEFAULT_SETTINGS.autostart,
    theme:
      typeof src.theme === 'string' && isThemeMode(src.theme)
        ? src.theme
        : DEFAULT_SETTINGS.theme,
    language:
      typeof src.language === 'string' && isLang(src.language)
        ? src.language
        : DEFAULT_SETTINGS.language,
  };
}

export function clamp(value: number, min: number, max: number): number {
  if (Number.isNaN(value)) {
    return min;
  }
  return Math.min(max, Math.max(min, value));
}

export function rawToPercent(value: number, maxBrightness: number): number {
  if (maxBrightness <= 0) {
    return 0;
  }
  return Math.round((clamp(value, 0, maxBrightness) / maxBrightness) * 100);
}

export function percentToRaw(percent: number, maxBrightness: number): number {
  if (maxBrightness <= 0) {
    return 0;
  }
  return Math.round((clamp(percent, 0, 100) / 100) * maxBrightness);
}

export function applyTheme(theme: ThemeMode): void {
  const root = document.documentElement;
  if (theme === 'system') {
    root.removeAttribute('data-theme');
  } else {
    root.dataset.theme = theme;
  }
}

export function getMonitorDisplayName(
  monitor: MonitorInfo,
  names: Record<string, string>,
): string {
  const custom = names[monitor.id]?.trim();
  return custom && custom.length > 0 ? custom : monitor.name;
}

export function getMonitors(): Promise<MonitorInfo[]> {
  return invoke<MonitorInfo[]>('get_monitors');
}

export function refreshMonitors(): Promise<MonitorInfo[]> {
  return invoke<MonitorInfo[]>('refresh_monitors');
}

export function setVcp(id: string, code: VcpCode, value: number): Promise<void> {
  return invoke<void>('set_vcp', { id, code, value });
}

export function setAllBrightness(value: number): Promise<void> {
  return invoke<void>('set_all_brightness', { value });
}

export function setPower(id: string, on: boolean): Promise<void> {
  return invoke<void>('set_power', { id, on });
}

export function getSettings(): Promise<Settings> {
  return invoke<Partial<Settings>>('get_settings').then(normalizeSettings);
}

export function updateSettings(patch: Partial<Settings>): Promise<void> {
  return invoke<void>('update_settings', { patch });
}

export function openSettings(): Promise<void> {
  return invoke<void>('open_settings');
}

export function hideFlyout(): Promise<void> {
  return invoke<void>('hide_flyout');
}

export function repositionFlyout(): Promise<void> {
  return invoke<void>('reposition_flyout');
}

export function onMonitorsChanged(
  handler: (monitors: MonitorInfo[]) => void,
): Promise<UnlistenFn> {
  return listen<MonitorInfo[]>('monitors-changed', (event) => {
    handler(event.payload);
  });
}

export function onFlyoutOpen(handler: () => void): Promise<UnlistenFn> {
  return listen<unknown>('flyout-open', () => {
    handler();
  });
}

export function onSettingsChanged(handler: (settings: Settings) => void): Promise<UnlistenFn> {
  return listen<Partial<Settings>>('settings-changed', (event) => {
    handler(normalizeSettings(event.payload));
  });
}

export function onOsdShow(
  handler: (payload: OsdShowPayload) => void,
): Promise<UnlistenFn> {
  return listen<OsdShowPayload>('osd-show', (event) => {
    handler(event.payload);
  });
}
