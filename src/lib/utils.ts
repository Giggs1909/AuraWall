export function formatMB(mb: number): string {
  if (!Number.isFinite(mb) || mb < 0) return '0 MB';
  if (mb >= 1024) return `${(mb / 1024).toFixed(1)} GB`;
  return `${mb.toFixed(mb < 10 ? 1 : 0)} MB`;
}

export function formatFPS(fps: number): string {
  if (!Number.isFinite(fps) || fps <= 0) return '— fps';
  return `${Math.round(fps)} fps`;
}
