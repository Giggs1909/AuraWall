// AuraWall — Kala (aurora borealis that follows cursor + time of day)
// @params begin
const ACCENT: vec3f = vec3f(1.0, 0.42, 0.17);
const COL_A: vec3f = vec3f(0.16, 0.85, 0.72);
const COL_B: vec3f = vec3f(0.05, 0.12, 0.32);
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

@fragment
fn fs_main(in: VSOut) -> @location(0) vec4f {
  let uv = in.uv;
  let aspect = u.resolution.x / max(u.resolution.y, 1.0);
  let p = vec2f((uv.x - 0.5) * aspect, uv.y - 0.5);
  let t = u.time * 0.18;

  // Cursor acts as a horizon pull: curtain columns bend toward the cursor row.
  let cy = u.cursor.y - 0.5;
  let pull = (u.cursor.x - 0.5) * aspect;
  let near = exp(-(p.y - cy) * (p.y - cy) * 4.0);
  let x = p.x + pull * 0.30 * near;

  let n1 = fbm(vec2f(x * 1.7 + t * 0.35, p.y * 1.3 - t * 0.2) + vec2f(3.1, 1.7));
  let n2 = fbm(vec2f(x * 3.6 - t * 0.28, p.y * 2.4 + t * 0.16 + n1 * 1.4) + vec2f(7.3, 2.9));

  // Ridge line of the curtain; rays hang downward from it (toward larger uv.y).
  let ridge = -0.18 + 0.13 * sin(x * 2.6 + t * 1.1 + n1 * 2.2) + 0.05 * sin(x * 5.3 - t * 0.7);
  let below = p.y - ridge;
  let top = exp(min(below, 0.0) * 26.0);
  let body = exp(-max(below, 0.0) * 4.2);
  let shape = top * body;
  let rays = 0.55 + 0.45 * sin((x + n2 * 0.32) * 30.0 + n1 * 7.0 + t * 2.4);
  let rays2 = 0.5 + 0.5 * sin((x - n2 * 0.2) * 71.0 - t * 1.3);
  let cur = shape * (0.35 + 0.5 * rays + 0.2 * rays2) * (0.55 + 0.75 * n2);

  let hot = clamp(n2 * 0.9 + rays * 0.25, 0.0, 1.0);
  let col = mix(COL_A, ACCENT, smoothstep(0.25, 0.85, hot));
  let colDeep = mix(col, COL_B, smoothstep(0.0, 0.28, below));

  let dcur = length((uv - u.cursor) * vec2f(aspect, 1.0));
  let glow = exp(-dcur * dcur * 5.0);

  // hour: 1.0 at midnight, 0.0 at noon — dims the whole scene at night.
  let night = 0.5 + 0.5 * cos(u.hour * 0.2617994);
  let day = 1.0 - night;
  let lum = mix(1.0, 0.42, night);
  let bg = COL_B * mix(0.10, 0.32, day * 0.6);

  var color = bg + (colDeep * cur * 1.7 + ACCENT * glow * 0.16) * lum * INTENSITY;
  let vp = p * vec2f(1.0, 1.25);
  color = color * (1.0 - 0.30 * dot(vp, vp));
  color = color + vec3f((hash21(uv * u.resolution) - 0.5) / 255.0);
  return vec4f(clamp(color, vec3f(0.0), vec3f(1.0)), 1.0);
}
