// All AuraWall animation goes through this file. No CSS `transition: all`.

export interface SpringState {
  value: number;
  velocity: number;
}

export interface SpringOptions {
  stiffness?: number;
  damping?: number;
  mass?: number;
}

/** Semi-implicit Euler spring step. Call each frame with dt in seconds. */
export function spring(
  current: number,
  target: number,
  velocity: number,
  dt: number,
  opts: SpringOptions = {}
): SpringState {
  const stiffness = opts.stiffness ?? 170;
  const damping = opts.damping ?? 26;
  const mass = opts.mass ?? 1;
  const clamped = Math.min(dt, 1 / 30);
  const force = -stiffness * (current - target);
  const damp = -damping * velocity;
  const accel = (force + damp) / mass;
  const v = velocity + accel * clamped;
  // Snap to rest when close enough to avoid endless tiny oscillation.
  if (Math.abs(v) < 0.01 && Math.abs(target - current) < 0.01) {
    return { value: target, velocity: 0 };
  }
  return { value: current + v * clamped, velocity: v };
}

/** Normalized pointer offset (-1..1) scaled by strength, for parallax layers. */
export function parallax(
  pointerX: number,
  pointerY: number,
  width: number,
  height: number,
  strength = 1
): { x: number; y: number } {
  if (width <= 0 || height <= 0) return { x: 0, y: 0 };
  const nx = (pointerX / width) * 2 - 1;
  const ny = (pointerY / height) * 2 - 1;
  return { x: -nx * strength, y: -ny * strength };
}

export interface Point {
  x: number;
  y: number;
}

/** Magnetic pull toward the pointer inside `radius` px; zero outside. */
export function magnetic(
  pointer: Point,
  center: Point,
  radius = 80,
  strength = 0.35
): Point {
  const dx = pointer.x - center.x;
  const dy = pointer.y - center.y;
  const dist = Math.hypot(dx, dy);
  if (dist >= radius || dist === 0) return { x: 0, y: 0 };
  const falloff = 1 - dist / radius;
  return { x: dx * strength * falloff, y: dy * strength * falloff };
}

export const STAGGER_STEP_MS = 40;
export const STAGGER_RISE_PX = 16;

/** Stagger delay: index * 40ms, each item rises 16px while fading in. */
export function stagger(index: number): { delay: number; rise: number } {
  return { delay: index * STAGGER_STEP_MS, rise: STAGGER_RISE_PX };
}

/** Frame-rate independent lerp for inertial scrolling (0..1 factor). */
export function inertiaScroll(current: number, target: number, factor = 0.12): number {
  const f = Math.min(1, Math.max(0, factor));
  const next = current + (target - current) * f;
  return Math.abs(target - next) < 0.5 ? target : next;
}

/** Breathing offset: 1px amplitude, 4s full period. */
export function breathing(timeMs: number, amplitudePx = 1): number {
  return Math.sin((timeMs / 4000) * Math.PI * 2) * amplitudePx;
}

export interface TrailPoint extends Point {
  t: number;
}

export const TRAIL_LIFETIME_MS = 600;

/** Cursor trail (preview only): drop points older than 0.6s. Returns a new array. */
export function cursorTrail(points: TrailPoint[], now: number): TrailPoint[] {
  return points.filter((p) => now - p.t < TRAIL_LIFETIME_MS);
}
