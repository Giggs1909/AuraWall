import type { Config, ShadowLevel } from './types';

export const tokens = {
  color: {
    light: { bg: '#EDEDF2', card: '#FFFFFF', text: '#1A1A1E' },
    dark: { bg: '#141417', card: '#2A2A2E', text: '#F5F5F7' },
    accent: '#FF6B2C'
  },
  radius: { card: 20, button: 14, pill: 999, window: 24 },
  shadow: {
    soft: '0 2px 6px rgba(0,0,0,0.05), 0 16px 40px rgba(0,0,0,0.08)',
    softInset: 'inset 0 1px 0 rgba(255,255,255,0.8)',
    // PRD only specifies Soft; Thick/Off derived for the shadow config option.
    thick: '0 4px 12px rgba(0,0,0,0.10), 0 24px 56px rgba(0,0,0,0.16)',
    off: 'none'
  },
  typography: {
    titleWeight: 600,
    titleTracking: '-0.5px',
    bodyWeight: 400,
    numeric: 'tabular-nums'
  },
  spacing: 8
} as const;

export type ResolvedTheme = 'light' | 'dark';

export function resolveTheme(theme: Config['theme']): ResolvedTheme {
  if (theme === 'Light') return 'light';
  if (theme === 'Dark') return 'dark';
  return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
}

export function shadowFor(level: ShadowLevel): string {
  if (level === 'Thick') return tokens.shadow.thick;
  if (level === 'Off') return tokens.shadow.off;
  return tokens.shadow.soft;
}

/** Push the active tokens onto the root element as CSS variables. */
export function applyTokens(cfg: Pick<Config, 'theme' | 'accent' | 'radius' | 'shadow' | 'cardOpacity'>): ResolvedTheme {
  const resolved = resolveTheme(cfg.theme);
  const c = tokens.color[resolved];
  const root = document.documentElement.style;
  root.setProperty('--aw-bg', c.bg);
  root.setProperty('--aw-card', c.card);
  root.setProperty('--aw-text', c.text);
  root.setProperty('--aw-accent', cfg.accent || tokens.color.accent);
  root.setProperty('--aw-radius-card', `${Math.min(32, Math.max(0, cfg.radius))}px`);
  root.setProperty('--aw-radius-button', `${tokens.radius.button}px`);
  root.setProperty('--aw-radius-pill', `${tokens.radius.pill}px`);
  root.setProperty('--aw-radius-window', `${tokens.radius.window}px`);
  root.setProperty('--aw-shadow-card', shadowFor(cfg.shadow));
  root.setProperty('--aw-shadow-inset', cfg.shadow === 'Off' ? '0 0 0 rgba(0,0,0,0)' : tokens.shadow.softInset);
  root.setProperty('--aw-card-opacity', String(Math.min(100, Math.max(60, cfg.cardOpacity)) / 100));
  root.setProperty('--aw-space', `${tokens.spacing}px`);
  document.documentElement.dataset.theme = resolved;
  return resolved;
}
