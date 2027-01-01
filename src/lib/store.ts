import { writable, get } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import type { Config } from './types';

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

export async function loadConfig(): Promise<Config> {
  try {
    const loaded = await invoke<Partial<Config>>('load_config');
    const merged: Config = { ...defaultConfig, ...loaded };
    if (!loaded.companionToken) {
      merged.companionToken = defaultConfig.companionToken;
    }
    config.set(merged);
    configReady.set(true);
    return merged;
  } catch (e) {
    console.error('load_config failed, using defaults', e);
    configReady.set(true);
    return get(config);
  }
}

export async function saveConfig(patch: Partial<Config>): Promise<Config> {
  const next: Config = { ...get(config), ...patch };
  config.set(next);
  try {
    await invoke('save_config', { config: next });
  } catch (e) {
    console.error('save_config failed', e);
  }
  return next;
}
