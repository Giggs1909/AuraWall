// AuraWall — Hujan (rain whose density follows precipitation; click makes a puddle ripple)
// @params begin
const ACCENT: vec3f = vec3f(1.0, 0.42, 0.17);
const COL_A: vec3f = vec3f(0.62, 0.86, 0.96);
const COL_B: vec3f = vec3f(0.05, 0.10, 0.20);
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

fn rain_layer(p: vec2f, t: f32, seed: f32, colw: f32, density: f32, slant: f32, speed_scale: f32, len_scale: f32) -> f32 {
  let q = vec2f(p.x + p.y * slant, p.y);
  let cx = floor(q.x / colw);
  let fx = fract(q.x / colw) - 0.5;
  let rnd = hash21(vec2f(cx, seed));
  let speed = speed_scale * (1.6 + 1.2 * rnd);
  let len = len_scale * (0.55 + 0.25 * rnd);
  let yy = (q.y + t * speed + rnd * 5.0) / len;
  let id = floor(yy);
  let fy = fract(yy);
  let r2 = hash21(vec2f(cx + 13.0, id + seed * 3.7));
  let present = step(r2, density * (0.4 + 0.6 * rnd));
  let width = 0.05 + 0.04 * rnd;
  let dx = abs(fx - (r2 - 0.5) * 0.55);
  let line = 1.0 - smoothstep(0.0, width, dx);
  let tail = smoothstep(0.0, 0.12, fy) * (1.0 - smoothstep(0.45, 1.0, fy));
  return line * tail * present;
}

fn splash(p: vec2f, t: f32, density: f32) -> f32 {
  let cs = 0.15;
  let id = floor(p / cs);
  let f = fract(p / cs) - 0.5;
  let r = hash21(id + vec2f(11.3, 5.7));
  let phase = fract(t * (0.55 + 0.55 * hash21(id + vec2f(3.0, 8.0))) + r);
  let hit = step(r, density);
  let rad = phase * 0.44;
  let d = (length(f) - rad) * 11.0;
  return exp(-d * d) * (1.0 - phase) * hit;
}

fn click_ripple(uv: vec2f, aspect: f32, c: vec2f, age: f32) -> f32 {
  if (age < 0.0 || age > 3.0) {
    return 0.0;
  }
  let d = length((uv - c) * vec2f(aspect, 1.0));
  let rad = age * 0.30;
  let dd1 = (d - rad) * 26.0;
  let dd2 = (d - rad * 0.55) * 36.0;
  let fade = 1.0 - smoothstep(0.0, 3.0, age);
  let r1 = exp(-dd1 * dd1);
  let r2 = exp(-dd2 * dd2) * 0.5;
  return (r1 + r2) * fade;
}

@fragment
fn fs_main(in: VSOut) -> @location(0) vec4f {
  let uv = in.uv;
  let aspect = u.resolution.x / max(u.resolution.y, 1.0);
  let p = vec2f((uv.x - 0.5) * aspect, uv.y - 0.5);
  let t = u.time;
  let dens = clamp(u.precipitation, 0.0, 1.0);

  var rain = 0.0;
  rain = rain + rain_layer(p, t, 1.0, 0.050, dens, -0.16, 1.9, 0.50) * 0.85;
  rain = rain + rain_layer(p + vec2f(0.37, 0.11), t, 2.3, 0.038, dens, -0.22, 2.6, 0.42) * 0.65;
  rain = rain + rain_layer(p + vec2f(0.61, 0.43), t, 4.7, 0.068, dens, -0.12, 1.3, 0.65) * 0.55;

  // Ground splashes, denser toward the bottom of the frame.
  let sp = vec2f(p.x, p.y * 1.8 + 0.3);
  let ground = smoothstep(-0.08, 0.18, p.y);
  let spl = splash(sp, t, dens * 0.85) * ground;

  let cr = click_ripple(uv, aspect, u.click, t - u.click_time);

  let bgTop = COL_B * 0.16;
  let bgBot = mix(COL_B * 0.34, COL_A * 0.12, 0.35);
  var color = mix(bgTop, bgBot, smoothstep(0.0, 1.0, uv.y));

  let glow = exp(-length((uv - vec2f(0.5, 0.80)) * vec2f(aspect, 1.6)) * 2.6);
  color = color + mix(COL_B, COL_A, 0.4) * glow * 0.22;

  let rainCol = mix(COL_A, ACCENT, 0.15);
  color = color + rainCol * rain * (0.45 + 0.55 * dens) * 0.95;
  color = color + mix(COL_A, vec3f(1.0), 0.3) * spl * (0.25 + 0.45 * dens) * 0.6;
  color = color + mix(ACCENT, vec3f(1.0), 0.35) * cr * (0.35 + 0.5 * dens) * 0.9;

  let vp = vec2f((uv.x - 0.5) * 1.0, (uv.y - 0.5) * 1.2);
  color = color * (1.0 - 0.28 * dot(vp, vp));
  color = color * INTENSITY;
  color = color + vec3f((hash21(uv * u.resolution) - 0.5) / 255.0);
  return vec4f(clamp(color, vec3f(0.0), vec3f(1.0)), 1.0);
}
