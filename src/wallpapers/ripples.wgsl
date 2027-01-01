// AuraWall — Ripples (water surface: cursor wake + last 5 clicks fade over 1s each)
// @params begin
const ACCENT: vec3f = vec3f(1.0, 0.42, 0.17);
const COL_A: vec3f = vec3f(0.45, 0.80, 0.95);
const COL_B: vec3f = vec3f(0.03, 0.10, 0.18);
const INTENSITY: f32 = 1.0;
// @params end

struct AuraUniforms {
  time: f32,
  precipitation: f32,
  energy: f32,
  scroll: f32,
  hour: f32,
  click_time: f32,
  _pad0: f32,
  _pad1: f32,
  resolution: vec2f,
  cursor: vec2f,
  click: vec2f,
  extra: vec2f,
  sand: f32,
  _pad3: f32,
  _pad4: f32,
}
@group(0) @binding(0) var<uniform> u: AuraUniforms;

struct ClickHistory {
  items: array<vec4f, 5>,
}
@group(0) @binding(1) var<uniform> clicks: ClickHistory;

struct VSOut {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,
}

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VSOut {
  var pts = array<vec2f, 3>(vec2f(-1.0, -1.0), vec2f(3.0, -1.0), vec2f(-1.0, 3.0));
  let xy = pts[vi];
  var o: VSOut;
  o.pos = vec4f(xy, 0.0, 1.0);
  o.uv = vec2f(xy.x * 0.5 + 0.5, 0.5 - xy.y * 0.5);
  return o;
}

fn hash21(p: vec2f) -> f32 {
  return fract(sin(dot(p, vec2f(127.1, 311.7))) * 43758.5453);
}

// Small ambient drops hitting the surface, scaled by precipitation.
fn ambient(p: vec2f, t: f32, density: f32) -> f32 {
  let cs = 0.22;
  let id = floor(p / cs);
  let f = fract(p / cs) - 0.5;
  let r = hash21(id + vec2f(4.1, 9.2));
  let phase = fract(t * (0.35 + 0.30 * hash21(id + vec2f(1.3, 6.6))) + r);
  let hit = step(r, density);
  let d = length(f) - phase * 0.45;
  let ring = sin(d * 46.0) * exp(-d * d * 18.0) * (1.0 - phase);
  return ring * hit;
}

// Concentric rings from one stored click: item = (uv.x, uv.y, click_time, active).
fn click_ring(p: vec2f, aspect: f32, item: vec4f, t: f32) -> f32 {
  let age = t - item.z;
  if (item.w < 0.5 || age < 0.0 || age >= 1.0) {
    return 0.0;
  }
  let cp = vec2f((item.x - 0.5) * aspect, item.y - 0.5);
  let d = length(p - cp) - age * 0.42;
  let fade = 1.0 - smoothstep(0.0, 1.0, age);
  let ring = sin(d * 62.0) * exp(-d * d * 110.0);
  let ring2 = sin(d * 62.0 + 1.6) * exp(-d * d * 40.0) * 0.45;
  return (ring + ring2) * fade;
}

@fragment
fn fs_main(in: VSOut) -> @location(0) vec4f {
  let uv = in.uv;
  let aspect = u.resolution.x / max(u.resolution.y, 1.0);
  let p = vec2f((uv.x - 0.5) * aspect, uv.y - 0.5);
  let t = u.time;
  let dens = 0.08 + 0.32 * clamp(u.precipitation, 0.0, 1.0);

  // Cursor wake: ring amplitude grows with cursor speed (extra.x, uv units / second).
  let cpos = vec2f((u.cursor.x - 0.5) * aspect, u.cursor.y - 0.5);
  let dc = length(p - cpos);
  let wakeAmp = clamp(u.extra.x * 0.8, 0.0, 1.0);
  let wake = sin(dc * 52.0 - t * 9.0) * exp(-dc * 5.5) * wakeAmp;
  let halo = exp(-dc * dc * 6.5) * (0.16 + 0.40 * wakeAmp);

  let amb = ambient(p, t, dens);
  let cw = click_ring(p, aspect, clicks.items[0], t)
         + click_ring(p, aspect, clicks.items[1], t)
         + click_ring(p, aspect, clicks.items[2], t)
         + click_ring(p, aspect, clicks.items[3], t)
         + click_ring(p, aspect, clicks.items[4], t);

  let waves = wake * 0.9 + amb * 0.55 + cw * 1.5;
  let crest = max(waves, 0.0);
  let trough = min(waves, 0.0);

  let bg = mix(COL_B * 0.22, COL_B * 0.46, smoothstep(0.0, 1.0, uv.y));
  let centerGlow = exp(-length(p * vec2f(0.8, 1.6)) * 2.2);
  var color = bg + COL_A * centerGlow * 0.10;

  color = color * (1.0 + trough * 0.35);
  let hi = mix(COL_A, ACCENT, smoothstep(0.10, 0.85, crest));
  color = color + hi * crest * 0.55 * INTENSITY;
  let glint = crest * crest * crest;
  color = color + vec3f(1.0) * glint * 0.30 * INTENSITY;
  color = color + COL_A * halo * 0.18 * INTENSITY;

  let vp = p * vec2f(1.0, 1.25);
  color = color * (1.0 - 0.28 * dot(vp, vp));
  color = color + vec3f((hash21(uv * u.resolution) - 0.5) / 255.0);
  return vec4f(clamp(color, vec3f(0.0), vec3f(1.0)), 1.0);
}
