// AuraWall — Pasir (3D-ish hourglass; engine animates flip angle via extra.y and sand via sand)
// @params begin
const ACCENT: vec3f = vec3f(1.0, 0.42, 0.17);
const COL_A: vec3f = vec3f(0.95, 0.80, 0.52);
const COL_B: vec3f = vec3f(0.10, 0.16, 0.22);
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

fn half_w(y: f32) -> f32 {
  let t = clamp(abs(y) / 0.36, 0.0, 1.0);
  let s = t * t * (3.0 - 2.0 * t);
  return mix(0.062, 0.225, s);
}

fn rbox(p: vec2f, c: vec2f, half: vec2f, r: f32) -> f32 {
  let d = abs(p - c) - half + vec2f(r, r);
  let dist = length(max(d, vec2f(0.0, 0.0))) + min(max(d.x, d.y), 0.0) - r;
  return 1.0 - smoothstep(-0.003, 0.003, dist);
}

@fragment
fn fs_main(in: VSOut) -> @location(0) vec4f {
  let uv = in.uv;
  let aspect = u.resolution.x / max(u.resolution.y, 1.0);
  let p = vec2f((uv.x - 0.5) * aspect, uv.y - 0.5);
  let t = u.time;

  let ang = u.extra.y;
  let ca = cos(ang);
  let sa = sin(ang);
  // world -> hourglass local space
  let q = vec2f(p.x * ca + p.y * sa, -p.x * sa + p.y * ca);

  let st = clamp(u.sand, 0.0, 1.0);
  let hw = half_w(q.y);
  let xm = 1.0 - smoothstep(hw - 0.006, hw, abs(q.x));
  let ym = 1.0 - smoothstep(0.360, 0.368, abs(q.y));
  let gm = xm * ym;

  // Backdrop + shadow
  let glow = exp(-dot(p, p) * 4.0);
  var color = COL_B * 0.16 + mix(COL_B, COL_A, 0.35) * glow * 0.20;
  let sdx = p.x * 3.2;
  let sdy = (p.y - 0.45) * 9.0;
  color = color * (1.0 - 0.38 * exp(-(sdx * sdx + sdy * sdy)));

  // Glass body tint
  let depth = clamp(abs(q.x) / max(hw, 0.001), 0.0, 1.0);
  let glassTint = mix(COL_B * 0.20, COL_B * 0.62, 1.0 - depth * depth);
  color = mix(color, glassTint + COL_A * 0.08, gm * 0.55);

  // Sand shading (cylindrical fake lighting + static grain)
  let nx = clamp((q.x + hw * 0.25) / max(hw, 0.001), -1.0, 1.0);
  let shade = 0.52 + 0.48 * sqrt(max(0.0, 1.0 - nx * nx));
  let grain = 0.92 + 0.16 * hash21(floor(q * 420.0));
  let sandC = mix(COL_A, ACCENT, 0.5) * shade * grain;

  // Upper bulb: drains from full (st = 1) to empty (st = 0)
  let dip = 0.045 * exp(-q.x * q.x * 1200.0) * (4.0 * st * (1.0 - st));
  let topSurf = -0.36 + (1.0 - st) * 0.352 + dip;
  let topMask = (1.0 - smoothstep(-0.004, 0.004, q.y)) * smoothstep(topSurf - 0.003, topSurf + 0.003, q.y);

  // Lower bulb: pile grows as b = 1 - st
  let b = 1.0 - st;
  let mound = 0.060 * max(0.0, 1.0 - abs(q.x) / 0.15) * smoothstep(0.0, 0.2, b) * (1.0 - smoothstep(0.9, 1.0, b));
  let pileSurf = 0.36 - 0.34 * b - mound;
  let botMask = smoothstep(0.0, 0.004, q.y) * smoothstep(pileSurf - 0.004, pileSurf + 0.003, q.y) * (1.0 - smoothstep(0.356, 0.362, q.y));

  let sandM = clamp(max(topMask, botMask), 0.0, 1.0) * gm;
  color = mix(color, sandC, sandM);

  // Falling stream through the neck
  let streamActive = smoothstep(0.0, 0.02, st) * (1.0 - smoothstep(0.985, 1.0, st));
  let wob = sin(q.y * 30.0 + t * 5.0) * 0.003;
  let sx = (q.x + wob) / 0.011;
  let streamLine = exp(-sx * sx)
    * smoothstep(-0.005, 0.010, q.y)
    * (1.0 - smoothstep(pileSurf - 0.012, pileSurf + 0.004, q.y));
  let grains = 0.6 + 0.4 * sin(q.y * 180.0 - t * 22.0);
  let stream = streamLine * grains * streamActive * gm;
  color = color + mix(COL_A, ACCENT, 0.6) * stream * 0.9;

  // Glass highlights + rim
  let hx = q.x + hw * 0.58;
  let hl = exp(-hx * hx * 900.0) * gm * 0.45;
  let rim = (1.0 - smoothstep(0.0, 0.010, max(hw - abs(q.x), 0.0))) * gm;
  color = color + mix(COL_A, vec3f(1.0), 0.6) * hl;
  color = color + mix(COL_A, vec3f(1.0), 0.4) * rim * 0.55;
  let hx2 = q.x - hw * 0.66;
  color = color + COL_A * exp(-hx2 * hx2 * 2200.0) * gm * 0.18;

  // Frame: two plates + two posts (rotates with the glass)
  let fTop = rbox(q, vec2f(0.0, -0.402), vec2f(0.285, 0.030), 0.02);
  let fBot = rbox(q, vec2f(0.0, 0.402), vec2f(0.285, 0.030), 0.02);
  let fPostL = rbox(q, vec2f(-0.252, 0.0), vec2f(0.012, 0.372), 0.01);
  let fPostR = rbox(q, vec2f(0.252, 0.0), vec2f(0.012, 0.372), 0.01);
  let frame = clamp(fTop + fBot + fPostL + fPostR, 0.0, 1.0);
  let frameCol = mix(COL_B * 0.40, vec3f(0.07, 0.05, 0.04), 0.45);
  let frameShade = 0.78 + 0.28 * clamp(-q.y / 0.44, -1.0, 1.0);
  color = mix(color, frameCol * frameShade, frame);
  let fHi = rbox(q, vec2f(0.0, -0.428), vec2f(0.265, 0.004), 0.002) + rbox(q, vec2f(0.0, 0.376), vec2f(0.265, 0.004), 0.002);
  color = color + mix(COL_A, vec3f(1.0), 0.3) * clamp(fHi, 0.0, 1.0) * 0.20;

  let vp = p * vec2f(1.0, 1.25);
  color = color * (1.0 - 0.28 * dot(vp, vp));
  color = color * INTENSITY;
  color = color + vec3f((hash21(uv * u.resolution) - 0.5) / 255.0);
  return vec4f(clamp(color, vec3f(0.0), vec3f(1.0)), 1.0);
}
