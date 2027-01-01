import { convertFileSrc } from '@tauri-apps/api/core';
import { inTauri } from './tauri';

export function formatMB(mb: number): string {
  if (!Number.isFinite(mb) || mb < 0) return '0 MB';
  if (mb >= 1024) return `${(mb / 1024).toFixed(1)} GB`;
  return `${mb.toFixed(mb < 10 ? 1 : 0)} MB`;
}

export function formatFPS(fps: number): string {
  if (!Number.isFinite(fps) || fps <= 0) return '— fps';
  return `${Math.round(fps)} fps`;
}

/** Web thumbnails stay as-is; local file paths go through Tauri's asset protocol. */
export function thumbUrl(path: string): string | null {
  if (!path) return null;
  if (!inTauri()) return path;
  if (/^(https?:|data:|blob:|\/thumbs\/)/i.test(path)) return path;
  try {
    return convertFileSrc(path) || null;
  } catch (e) {
    console.error('convertFileSrc failed', e);
    return null;
  }
}
