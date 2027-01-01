// AuraWall — Kertas (origami paper sheet whose folds deepen and slide with scroll)
// @params begin
const ACCENT: vec3f = vec3f(1.0, 0.42, 0.17);
const COL_A: vec3f = vec3f(0.94, 0.90, 0.82);
const COL_B: vec3f = vec3f(0.34, 0.27, 0.22);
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

// Sharp triangular wave in [-1, 1]: piecewise-linear, gives flat paper facets.
fn tri(x: f32) -> f32 {
  let f = x - floor(x + 0.5);
  return 4.0 * abs(f) - 1.0;
}

// Derivative of tri(x) w.r.t. x (a.e.): +/- 4
fn dtri(x: f32) -> f32 {
  return 4.0 * sign(x - floor(x + 0.5));
}

@fragment
fn fs_main(in: VSOut) -> @location(0) vec4f {
  let uv = in.uv;
  let aspect = u.resolution.x / max(u.resolution.y, 1.0);
  let p = vec2f((uv.x - 0.5) * aspect, uv.y - 0.5);
  let sc = clamp(u.scroll, 0.0, 1.0);
  let depth = 0.45 + 0.55 * sc;
  let t = u.time * 0.04;

  // Two crossing pleat families; scroll shifts their phase and deepens the folds.
  let a1 = p.x * 3.2 + p.y * 0.9 + sc * 2.5 + t;
  let a2 = p.y * 2.7 - p.x * 0.7 + sc * 3.4 - t * 0.7;
  let h = 0.55 * tri(a1) + 0.45 * tri(a2);

  let d1 = 0.55 * dtri(a1);
  let d2 = 0.45 * dtri(a2);
  let gx = d1 * 3.2 - d2 * 0.7;
  let gy = d1 * 0.9 + d2 * 2.7;
  let bump = 0.075 * depth;
  let n = normalize(vec3f(-gx * bump, -gy * bump, 1.0));

  let lightDir = normalize(vec3f(-0.45, -0.62, 0.64));
  let halfVec = normalize(lightDir + vec3f(0.0, 0.0, 1.0));
  let diff = max(dot(n, lightDir), 0.0);
  let ao = 0.80 + 0.20 * smoothstep(-1.0, 1.0, h);
  let lit = smoothstep(0.08, 0.82, diff);
  let shade = clamp(lit * ao, 0.0, 1.0);

  var col = mix(COL_B * 0.80, COL_A, shade);
  let fib = fbm(p * 22.0) - 0.5;
  col = col * (1.0 + 0.10 * fib);

  // Specular sheen on facets
  let sp = max(dot(n, halfVec), 0.0);
  let sp2 = sp * sp;
  let sp4 = sp2 * sp2;
  let sp8 = sp4 * sp4;
  col = col + mix(vec3f(1.0), ACCENT, 0.15) * sp8 * sp8 * 0.10 * INTENSITY;

  // Crease lines: ridges catch light, valleys get a thin shadow.
  let f1 = a1 - floor(a1 + 0.5);
  let f2 = a2 - floor(a2 + 0.5);
  let ridge1 = 1.0 - smoothstep(0.0, 0.035, 0.5 - abs(f1));
  let ridge2 = 1.0 - smoothstep(0.0, 0.035, 0.5 - abs(f2));
  let valley1 = 1.0 - smoothstep(0.0, 0.022, abs(f1));
  let valley2 = 1.0 - smoothstep(0.0, 0.022, abs(f2));
  let ridge = clamp(ridge1 + ridge2, 0.0, 1.0);
  let valley = clamp(valley1 + valley2, 0.0, 1.0);
  col = col + mix(vec3f(1.0), ACCENT, 0.25) * ridge * (0.10 + 0.14 * sc) * INTENSITY;
  col = col * (1.0 - 0.16 * valley);

  // Cursor spotlight: warm reading light following the pointer.
  let cur = length((uv - u.cursor) * vec2f(aspect, 1.0));
  let spot = exp(-cur * cur * 3.0);
  col = col + ACCENT * spot * 0.10 * INTENSITY + vec3f(1.0) * spot * 0.05;

  let vp = vec2f((uv.x - 0.5), (uv.y - 0.5) * 1.2);
  col = col * (1.0 - 0.22 * dot(vp, vp));
  col = col * INTENSITY;
  col = col + vec3f((hash21(uv * u.resolution) - 0.5) / 255.0);
  return vec4f(clamp(col, vec3f(0.0), vec3f(1.0)), 1.0);
}
