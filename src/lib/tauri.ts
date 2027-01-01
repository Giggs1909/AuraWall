import { invoke } from '@tauri-apps/api/core';

export function inTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

function errorText(e: unknown): string {
  if (typeof e === 'string') return e;
  if (e instanceof Error) return e.message;
  return String(e);
}

export type InvokeResult<T> =
  | { ok: true; tauri: boolean; value: T | undefined }
  | { ok: false; error: string };

/**
 * Safe Tauri invoke: never throws. Outside Tauri it resolves ok with no value,
 * so browser dev keeps working without a backend.
 */
export async function tryInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<InvokeResult<T>> {
  if (!inTauri()) return { ok: true, tauri: false, value: undefined };
  try {
    return { ok: true, tauri: true, value: await invoke<T>(cmd, args) };
  } catch (e) {
    console.error(`${cmd} failed`, e);
    return { ok: false, error: errorText(e) };
  }
}
