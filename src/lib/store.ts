import { writable, derived, get } from 'svelte/store';
import type { Config, Wallpaper } from './types';
import { dummyWallpapers } from './dummy';
import { inTauri, tryInvoke } from './tauri';

function sixDigitToken(): string {
  return String(Math.floor(100000 + Math.random() * 900000));
}

export const defaultConfig: Config = {
  mode: 'Balanced',
  layoutPreset: 'Mac',
  theme: 'Auto',
  accent: '#FF6B2C',
  radius: 20,
  shadow: 'Soft',
  cardOpacity: 100,
  font: 'Inter',
  animation: 'Full',
  animationSpeed: 'Normal',
  magneticOn: true,
  magneticStrength: 'Soft',
  smartPauseOn: true,
  playlistOn: false,
  playlist: [],
  multiMonitorMode: 'PerMonitor',
  widgets: [],
  companionToken: sixDigitToken()
};

export const config = writable<Config>(defaultConfig);
export const configReady = writable(false);

// Dummy wallpaper list for Step 2 (UI only; backend owns the real list later).
export const wallpapers = writable<Wallpaper[]>(dummyWallpapers.map((w) => ({ ...w })));
export const activeWallpaperId = writable<string>('kala');
export const paused = writable(false);
export const wallpaperStatus = writable<'live' | 'static' | 'error' | null>(null);
export const activeWallpaper = derived(
  [wallpapers, activeWallpaperId],
  ([$ws, $id]) => $ws.find((w) => w.id === $id) ?? null
);

interface ApplyResult {
  status?: string;
  shader?: string;
}

// Dummy ids are UI ids; the engine expects the shader file stem (hujan-kota -> hujan).
function backendId(id: string): string {
  const w = get(wallpapers).find((x) => x.id === id);
  const file = w?.originalPath.split('/').pop()?.replace(/\.[^.]+$/, '');
  return (file || id).toLowerCase();
}

function resolveStoredId(value: string): string | undefined {
  const v = value.toLowerCase();
  return get(wallpapers).find((w) => w.id === value || backendId(w.id) === v)?.id;
}

export async function loadConfig(): Promise<Config> {
  if (!inTauri()) {
    configReady.set(true);
    return get(config);
  }
  const r = await tryInvoke<Partial<Config>>('load_config');
  if (r.ok && r.value) {
    const loaded = r.value;
    const merged: Config = { ...defaultConfig, ...loaded };
    if (!loaded.companionToken) {
      merged.companionToken = defaultConfig.companionToken;
    }
    config.set(merged);
    configReady.set(true);
    return merged;
  }
  configReady.set(true);
  return get(config);
}

export async function saveConfig(patch: Partial<Config>): Promise<Config> {
  const next: Config = { ...get(config), ...patch };
  config.set(next);
  await tryInvoke('save_config', { config: next });
  return next;
}

let saveTimer: ReturnType<typeof setTimeout> | undefined;
let pendingSave: Partial<Config> = {};

/** Update the store immediately and persist after 500ms of quiet (PRD debounce). */
export function setConfig(patch: Partial<Config>): void {
  config.update((c) => ({ ...c, ...patch }));
  pendingSave = { ...pendingSave, ...patch };
  if (saveTimer) clearTimeout(saveTimer);
  saveTimer = setTimeout(() => {
    const p = pendingSave;
    pendingSave = {};
    saveTimer = undefined;
    void saveConfig(p);
  }, 500);
}

export function updateWallpaper(id: string, patch: Partial<Wallpaper>): void {
  wallpapers.update((list) => list.map((w) => (w.id === id ? { ...w, ...patch } : w)));
}

export function toggleFavorite(id: string): void {
  wallpapers.update((list) => list.map((w) => (w.id === id ? { ...w, favorite: !w.favorite } : w)));
}

export function removeWallpaper(id: string): void {
  wallpapers.update((list) => list.filter((w) => w.id !== id));
  if (get(activeWallpaperId) === id) {
    activeWallpaperId.set(get(wallpapers)[0]?.id ?? '');
    paused.set(false);
  }
}

export async function applyWallpaper(id: string): Promise<void> {
  const local = resolveStoredId(id) ?? id;
  activeWallpaperId.set(local);
  paused.set(false);
  const r = await tryInvoke<ApplyResult>('apply_wallpaper', { id: backendId(local) });
  if (!r.ok) {
    wallpaperStatus.set('error');
    return;
  }
  wallpaperStatus.set(r.value?.status === 'static' ? 'static' : 'live');
  setConfig({ lastWallpaper: local });
}

export function togglePause(): void {
  void setPaused(!get(paused));
}

export async function setPaused(next: boolean): Promise<void> {
  const prev = get(paused);
  paused.set(next);
  const r = await tryInvoke<{ paused?: boolean }>(next ? 'pause_wallpaper' : 'resume_wallpaper');
  if (!r.ok) {
    paused.set(prev);
    return;
  }
  if (typeof r.value?.paused === 'boolean') paused.set(r.value.paused);
}

let restored = false;

/** Startup: apply the last saved wallpaper, or 'kala' once; inside Tauri only. */
export function restoreWallpaper(cfg: Config): void {
  if (restored || !inTauri()) return;
  restored = true;
  const last = cfg.lastWallpaper ? resolveStoredId(cfg.lastWallpaper) ?? cfg.lastWallpaper : 'kala';
  void applyWallpaper(last);
}
