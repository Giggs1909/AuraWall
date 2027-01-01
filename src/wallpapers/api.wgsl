// AuraWall — Api (campfire whose intensity and flame height follow energy)
// @params begin
const ACCENT: vec3f = vec3f(1.0, 0.42, 0.17);
const COL_A: vec3f = vec3f(1.0, 0.82, 0.40);
const COL_B: vec3f = vec3f(0.23, 0.05, 0.02);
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

fn vnoise(p: vec2f) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let w = f * f * (3.0 - 2.0 * f);
  let a = hash21(i);
  let b = hash21(i + vec2f(1.0, 0.0));
  let c = hash21(i + vec2f(0.0, 1.0));
  let d = hash21(i + vec2f(1.0, 1.0));
  return mix(mix(a, b, w.x), mix(c, d, w.x), w.y);
}

fn fbm(p: vec2f) -> f32 {
  var v = 0.0;
  var amp = 0.5;
  var q = p;
  for (var i = 0; i < 3; i = i + 1) {
    v = v + amp * vnoise(q);
    q = q * 2.03 + vec2f(1.7, 9.2);
    amp = amp * 0.5;
  }
  return v;
}

fn sd_seg(p: vec2f, a: vec2f, b: vec2f, r: f32) -> f32 {
  let pa = p - a;
  let ba = b - a;
  let h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
  return length(pa - ba * h) - r;
}

@fragment
fn fs_main(in: VSOut) -> @location(0) vec4f {
  let uv = in.uv;
  let aspect = u.resolution.x / max(u.resolution.y, 1.0);
  let p = vec2f((uv.x - 0.5) * aspect, 0.5 - uv.y); // y up positive
  let t = u.time;
  let e = clamp(u.energy, 0.0, 1.0);
  let alive = 0.22 + 0.78 * smoothstep(0.0, 0.25, e);

  let base = -0.30;
  let flameH = 0.22 + 0.55 * e;
  let h = (p.y - base) / flameH;
  // flame leans toward cursor.x
  let lean = (u.cursor.x - 0.5) * 0.30;
  let lx = p.x - lean * clamp(h, 0.0, 1.2);

  let w1 = fbm(vec2f(lx * 5.0 + 1.7, h * 2.2 - t * 1.4));
  let w2 = fbm(vec2f(lx * 9.0 - 3.1, h * 3.5 - t * 2.3));
  let swirl = lx + (w1 - 0.5) * 0.22 * clamp(h, 0.0, 1.2);
  let prof = smoothstep(0.0, 0.12, h) * (1.0 - smoothstep(0.0, 1.0, h));
  let width = (0.075 + 0.05 * e) * prof + 0.004;
  let dx = abs(swirl) / width;
  let core = clamp(1.0 - dx, 0.0, 1.0);
  let cut = clamp(h + (w2 - 0.5) * 0.55, 0.0, 1.0);
  let gate = smoothstep(0.0, 0.04, h) * (1.0 - smoothstep(1.05, 1.3, h));
  let vfade = 1.0 - smoothstep(0.45, 1.0, cut);
  let flame = smoothstep(0.0, 1.0, core) * vfade * gate;
  let hot = clamp(1.0 - dx * 1.9, 0.0, 1.0) * (1.0 - smoothstep(0.15, 0.70, cut)) * gate;

  var color = mix(COL_B * 0.55, COL_B * 0.14, smoothstep(-0.5, 0.5, p.y));

  // Warm halo + ground glow
  let gd = length((p - vec2f(0.0, base + 0.10)) * vec2f(0.9, 1.25));
  let glow = exp(-gd * 3.1) * (0.22 + 0.55 * e) * alive;
  color = color + ACCENT * glow * 0.75 * INTENSITY;

  let gx = p.x * 2.6;
  let gy = (p.y + 0.43) * 9.0;
  let ground = exp(-(gx * gx + gy * gy)) * (0.18 + 0.50 * e) * alive;
  color = color + ACCENT * ground * 0.35 * INTENSITY;

  // Logs
  let log1 = sd_seg(p, vec2f(-0.26, -0.355), vec2f(0.26, -0.315), 0.036);
  let log2 = sd_seg(p, vec2f(-0.24, -0.305), vec2f(0.25, -0.360), 0.032);
  let logd = min(log1, log2);
  let logMask = 1.0 - smoothstep(-0.004, 0.004, logd);
  let bark = 0.85 + 0.30 * fbm(vec2f(p.x * 30.0, p.y * 60.0));
  let rimLit = exp(min(logd, 0.0) * 110.0);
  let logCol = mix(vec3f(0.055, 0.040, 0.032), COL_B * 0.75, 0.35) * bark + ACCENT * rimLit * 0.45 * alive;
  color = mix(color, logCol, logMask);

  // Flame
  let fshape = flame * alive;
  let fa = clamp(fshape * 1.25, 0.0, 1.0);
  let flameBaseCol = mix(COL_B * 1.6, ACCENT, smoothstep(0.08, 0.50, flame));
  let flameCol = mix(flameBaseCol, COL_A, smoothstep(0.15, 0.75, hot));
  color = color * (1.0 - fa * 0.35) + flameCol * fa * 1.30 * INTENSITY;

  // Rising embers
  let sq = vec2f(p.x / 0.085, (p.y - base) / 0.65);
  let eid = floor(sq);
  let ef = fract(sq) - 0.5;
  let er = hash21(eid + vec2f(17.0, 3.0));
  let elife = fract(t * (0.18 + 0.35 * hash21(eid + vec2f(5.0, 11.0))) + er);
  let activeE = step(er, 0.10 + 0.45 * e) * step(base + 0.02, p.y);
  let ex = (hash21(eid + vec2f(23.0, 7.0)) - 0.5) * 0.55 + sin(t * 2.6 + er * 6.283) * 0.10 * elife;
  let ey = (elife - 0.5) * 0.9;
  let edx = ef.x - ex;
  let edy = ef.y - ey;
  let ember = exp(-(edx * edx * 1600.0 + edy * edy * 300.0)) * activeE * (1.0 - elife);
  color = color + mix(ACCENT, COL_A, 0.6) * ember * (0.9 + 0.5 * e) * INTENSITY;

  let vp = vec2f(p.x * 1.0, p.y * 1.25);
  color = color * (1.0 - 0.26 * dot(vp, vp));
  color = color + vec3f((hash21(uv * u.resolution) - 0.5) / 255.0);
  return vec4f(clamp(color, vec3f(0.0), vec3f(1.0)), 1.0);
}
