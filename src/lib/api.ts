import { tryInvoke, type InvokeResult } from './tauri';
import type {
  CompanionInfo,
  Config,
  GeneratedShader,
  GpuStats,
  OptimizeMode,
  Wallpaper,
  WeatherKudus
} from './types';

export type { CompanionInfo, GeneratedShader, GpuStats, OptimizeMode, OptimizeProgress, WeatherKudus } from './types';

// Thin typed wrappers around the PRD Section 7 Tauri commands.
// Every call never throws; outside Tauri it resolves `{ ok: true, tauri: false, value: undefined }`.

export function optimizeWallpaper(id: string, mode: OptimizeMode): Promise<InvokeResult<void>> {
  return tryInvoke<void>('optimize_wallpaper', { id, mode });
}

export function importFile(path: string): Promise<InvokeResult<Wallpaper>> {
  return tryInvoke<Wallpaper>('import_file', { path });
}

export function importLink(url: string): Promise<InvokeResult<Wallpaper>> {
  return tryInvoke<Wallpaper>('import_link', { url });
}

export function getWallpapers(): Promise<InvokeResult<Wallpaper[]>> {
  return tryInvoke<Wallpaper[]>('get_wallpapers');
}

export function deleteWallpaper(id: string): Promise<InvokeResult<boolean>> {
  return tryInvoke<boolean>('delete_wallpaper', { id });
}

export function getGpuStats(): Promise<InvokeResult<GpuStats>> {
  return tryInvoke<GpuStats>('get_gpu_stats');
}

export function exportTheme(): Promise<InvokeResult<string>> {
  return tryInvoke<string>('export_theme');
}

export function importTheme(path: string): Promise<InvokeResult<Config>> {
  return tryInvoke<Config>('import_theme', { path });
}

export function exportBackup(): Promise<InvokeResult<string>> {
  return tryInvoke<string>('export_backup');
}

export function importBackup(path: string): Promise<InvokeResult<Config>> {
  return tryInvoke<Config>('import_backup', { path });
}

export function startCompanion(): Promise<InvokeResult<CompanionInfo>> {
  return tryInvoke<CompanionInfo>('start_companion');
}

export function stopCompanion(): Promise<InvokeResult<void>> {
  return tryInvoke<void>('stop_companion');
}

export function getWeatherKudus(): Promise<InvokeResult<WeatherKudus>> {
  return tryInvoke<WeatherKudus>('get_weather_kudus');
}

export function generateShader(prompt: string): Promise<InvokeResult<GeneratedShader>> {
  return tryInvoke<GeneratedShader>('generate_shader', { prompt });
}

export function browsePlatform(source: string, query: string): Promise<InvokeResult<{ items: import('./types').PlatformItem[] }>> {
  return tryInvoke('browse_platform', { source, query });
}
export function importImage(url: string): Promise<InvokeResult<Wallpaper>> {
  return tryInvoke('import_image', { url });
}
