import { writable, derived, get } from 'svelte/store';
import type { CompanionInfo, Config, Mode, OptimizeMode, OptimizeProgress, Wallpaper } from './types';
import { dummyWallpapers } from './dummy';
import { inTauri, tryInvoke } from './tauri';
import { deleteWallpaper, getWallpapers, optimizeWallpaper, startCompanion, stopCompanion } from './api';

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

const BUILTIN_IDS = new Set(['kala', 'hujan-kota', 'ripples', 'pasir', 'api', 'kertas']);

/** Fill missing backend fields so partial/older JSON never breaks the UI. */
export function normalizeWallpaper(raw: Partial<Wallpaper> & { id: string }): Wallpaper {
  const num = (v: unknown, fallback: number) => (Number.isFinite(Number(v)) ? Number(v) : fallback);
  const id = String(raw.id);
  return {
    id,
    name: raw.name || id,
    type: raw.type || 'Shader',
    originalPath: raw.originalPath ?? '',
    optimizedPath: raw.optimizedPath ?? '',
    thumbnailPath: raw.thumbnailPath ?? '',
    resolution: raw.resolution || '—',
    fps: num(raw.fps, 0),
    sizeMB: num(raw.sizeMB, 0),
    gpuUsage: num(raw.gpuUsage, 0),
    favorite: Boolean(raw.favorite),
    volume: num(raw.volume, 0),
    speed: num(raw.speed, 1),
    filter: raw.filter || 'None',
    parallax: num(raw.parallax, 50),
    builtin: raw.builtin ?? BUILTIN_IDS.has(id),
    author: raw.author,
    version: raw.version,
    added: raw.added,
    popularity: raw.popularity
  };
}

// Dummy list stays as fallback outside Tauri / when get_wallpapers fails.
export const wallpapers = writable<Wallpaper[]>(
  dummyWallpapers.map((w) => normalizeWallpaper({ ...w, builtin: true }))
);
export const activeWallpaperId = writable<string>('kala');
export const paused = writable(false);
export const wallpaperStatus = writable<'live' | 'static' | 'error' | null>(null);
export const activeWallpaper = derived(
  [wallpapers, activeWallpaperId],
  ([$ws, $id]) => $ws.find((w) => w.id === $id) ?? null
);

/** Live optimize progress keyed by wallpaper id (from `optimize_progress` events). */
export const optimizeProgress = writable<Record<string, OptimizeProgress>>({});
export const companion = writable<CompanionInfo | null>(null);

interface ApplyResult {
  status?: string;
  shader?: string;
}

// Dummy ids are UI ids; the engine expects the shader file stem (hujan-kota -> hujan).
// Imported wallpapers keep their backend folder id (originalPath is a local file path).
function backendId(id: string): string {
  const w = get(wallpapers).find((x) => x.id === id);
  if (!w || !w.builtin) return id;
  const file = w.originalPath.split('/').pop()?.replace(/\.[^.]+$/, '');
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

/**
 * Fetch builtin + imported wallpapers from the backend. Favorites stay local:
 * a favorite toggled in this session wins over the backend value.
 */
export async function loadWallpapers(): Promise<Wallpaper[]> {
  const before = get(wallpapers);
  const r = await getWallpapers();
  if (!r.ok || !r.tauri || !Array.isArray(r.value)) return before;
  const localFavs = new Map(before.map((w) => [w.id, w.favorite]));
  const next = r.value
    .filter((w): w is Wallpaper => !!w && typeof w === 'object' && typeof w.id === 'string')
    .map((raw) => {
      const w = normalizeWallpaper(raw);
      return { ...w, favorite: localFavs.get(w.id) ?? w.favorite };
    });
  wallpapers.set(next);
  return next;
}

/** Insert or refresh one wallpaper (e.g. after import_file / import_link). */
export function upsertWallpaper(raw: Wallpaper): Wallpaper {
  const w = normalizeWallpaper(raw);
  const list = get(wallpapers);
  const existing = list.find((x) => x.id === w.id);
  const merged = existing ? { ...w, favorite: existing.favorite } : w;
  wallpapers.set(existing ? list.map((x) => (x.id === w.id ? merged : x)) : [merged, ...list]);
  return merged;
}

export function updateWallpaper(id: string, patch: Partial<Wallpaper>): void {
  wallpapers.update((list) => list.map((w) => (w.id === id ? { ...w, ...patch } : w)));
}

export function toggleFavorite(id: string): void {
  wallpapers.update((list) => list.map((w) => (w.id === id ? { ...w, favorite: !w.favorite } : w)));
}

export async function removeWallpaper(
  id: string
): Promise<{ ok: boolean; error?: string }> {
  const w = get(wallpapers).find((x) => x.id === id);
  if (w?.builtin) return { ok: false, error: 'Built-in wallpapers cannot be deleted.' };
  const r = await deleteWallpaper(id);
  if (!r.ok) return { ok: false, error: r.error };
  if (r.tauri && r.value === false) return { ok: false, error: 'Wallpaper could not be deleted.' };
  wallpapers.update((list) => list.filter((x) => x.id !== id));
  if (get(activeWallpaperId) === id) {
    activeWallpaperId.set(get(wallpapers)[0]?.id ?? '');
    paused.set(false);
  }
  return { ok: true };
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

/** Map the config performance mode to the backend optimizer mode. */
export function optimizeModeFor(mode: Mode): OptimizeMode {
  if (mode === 'Ultra Light') return 'ultra';
  if (mode === 'Gacor') return 'gacor';
  return 'balanced';
}

let optimizeListening = false;

async function ensureOptimizeListener(): Promise<void> {
  if (optimizeListening || !inTauri()) return;
  optimizeListening = true;
  try {
    const { listen } = await import('@tauri-apps/api/event');
    await listen<OptimizeProgress>('optimize_progress', (e) => {
      const p = e.payload;
      if (!p || typeof p.id !== 'string') return;
      const percent = Math.min(100, Math.max(0, Number.isFinite(Number(p.percent)) ? Number(p.percent) : 0));
      const entry: OptimizeProgress = { ...p, percent };
      optimizeProgress.update((map) => ({ ...map, [entry.id]: entry }));
      if (entry.status === 'done') {
        setTimeout(() => {
          optimizeProgress.update((map) => {
            if (map[entry.id]?.status !== 'done') return map;
            const next = { ...map };
            delete next[entry.id];
            return next;
          });
        }, 2500);
      }
    });
  } catch (e) {
    optimizeListening = false;
    console.error('optimize_progress listener failed', e);
  }
}

export async function runOptimize(
  id: string,
  mode: OptimizeMode
): Promise<{ ok: boolean; tauri: boolean; error?: string }> {
  if (!inTauri()) return { ok: true, tauri: false };
  await ensureOptimizeListener();
  optimizeProgress.update((map) => ({ ...map, [id]: { id, percent: 0, status: 'running' } }));
  const r = await optimizeWallpaper(id, mode);
  if (!r.ok) {
    optimizeProgress.update((map) => ({ ...map, [id]: { id, percent: 0, status: 'error', message: r.error } }));
    return { ok: false, tauri: true, error: r.error };
  }
  return { ok: true, tauri: true };
}

export async function startCompanionServer(): Promise<{ ok: boolean; tauri: boolean; error?: string; started?: boolean }> {
  const r = await startCompanion();
  if (!r.ok) return { ok: false, tauri: true, error: r.error };
  if (!r.tauri) return { ok: true, tauri: false };
  if (r.value) companion.set(r.value);
  return { ok: true, tauri: true, started: !!r.value };
}

export async function stopCompanionServer(): Promise<{ ok: boolean; tauri: boolean; error?: string }> {
  const r = await stopCompanion();
  if (!r.ok) return { ok: false, tauri: true, error: r.error };
  if (r.tauri) companion.set(null);
  return { ok: true, tauri: r.tauri };
}
