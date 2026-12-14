// composite-fx.frag.wgsl — RP_COMP_FX: composite.frag.wgsl's image (scene + bloom + vignette + desaturate +
// split, P[0] = its lane, P[4] = the cut: split.wgsl) followed by a screen punctuation mode (docs/style/STYLE_STORM_DESIGN.md §3.6), chosen by
// r_frame only while *GRADE-IMPACT* is not 0 (RP_COMP stays untouched for every other frame):
//   P[1] = mode, luma threshold, keep-saturation, keep-hue (degrees); P[2].rgb = ink, P[2].w = keep-hue-2;
//   P[3].rgb = paper
//   1 negative        1 - c
//   2 two-tone        ink below the threshold, paper above
//   3 manga page      two-tone, but pixels with HSV saturation > keep-sat (and value > 0.25) keep their colour
//   4 spot-keep       greyscale except saturated pixels within 25 degrees of keep-hue or keep-hue-2
// #include "fullscreen.vert.wgsl"
// #include "split.wgsl"
@group(3) @binding(0) var<uniform> P: array<vec4f, 5>;
@group(2) @binding(0) var t0: texture_2d<f32>;
@group(2) @binding(1) var s0: sampler;
@group(2) @binding(2) var t1: texture_2d<f32>;
@group(2) @binding(3) var s1: sampler;
@group(2) @binding(4) var t2: texture_2d<f32>;
@group(2) @binding(5) var s2: sampler;
fn hsv(c: vec3f) -> vec3f {
  let k = vec4f(0.0, -1.0 / 3.0, 2.0 / 3.0, -1.0);
  let p = mix(vec4f(c.bg, k.wz), vec4f(c.gb, k.xy), step(c.b, c.g));
  let q = mix(vec4f(p.xyw, c.r), vec4f(c.r, p.yzx), step(p.x, c.r));
  let d = q.x - min(q.w, q.y);
  return vec3f(abs(q.z + (q.w - q.y) / (6.0 * d + 1e-10)), d / (q.x + 1e-10), q.x);
}
fn h21(p: vec2f) -> f32 {
  let q = vec2u(vec2i(p)); var v = q.x * 747796405u + q.y * 2891336453u + 1442695041u;
  v = ((v >> ((v >> 28u) + 4u)) ^ v) * 277803737u; v = (v >> 22u) ^ v;
  return f32(v) / 4294967295.0;
}
fn vnoise(p: vec2f) -> f32 {
  let i = floor(p); let f = p - i; let u = f * f * (3.0 - 2.0 * f);
  return mix(mix(h21(i), h21(i + vec2f(1.0, 0.0)), u.x), mix(h21(i + vec2f(0.0, 1.0)), h21(i + vec2f(1.0, 1.0)), u.x), u.y);
}
// The ink-wash two-tone (mode 2 with a negative keep-sat W: the ink preset, STYLE_INKWASH §3 T10): the threshold boundary warped by
// two octaves of noise (a bleeding, fibrous front), the light side paper with grain and fibres, the dark side an ink wash: 焦 in a
// pooled rim along the front (T1: where the warped luma is still near the threshold) and a lighter 重 inside, granulated. PX the
// pixel, SC the scene height / 720 (the noise keeps its size on every screen).
fn ink_two(uv: vec2f, px: vec2f, sc: f32, w: f32) -> vec3f {
  let m = P[1];
  let lo = vnoise(px / (34.0 * sc)); let hi = vnoise(px / (5.0 * sc) + 17.0);
  let fib = vnoise(vec2f(px.x / (2.0 * sc), px.y / (11.0 * sc)) + 41.0);
  // the front is moved in space, not in value (a luma offset turns a floor near the threshold into speckle): the scene is read
  // at a domain-warped point, at most ~9 px (at 720 lines) away, plus a fine fibrous jitter
  let wv = vec2f(lo - 0.5, vnoise(px / (34.0 * sc) + 53.0) - 0.5) * 18.0 + vec2f(hi - 0.5, fib - 0.5) * 3.0;
  let dim = vec2f(textureDimensions(t0));
  let lw = dot(textureSample(t0, s0, uv + w * sc * wv / dim).rgb, vec3f(0.2126, 0.7152, 0.0722));
  let dark = lw > m.y;
  let paper = P[2].rgb * (0.93 + 0.05 * hi + 0.02 * fib) - vec3f(0.06 * step(0.86, fib) * w);
  let depth = clamp((lw - m.y) / 0.22, 0.0, 1.0);
  let wash = mix(P[3].rgb, vec3f(0.17, 0.17, 0.2), w * smoothstep(0.25, 0.9, depth) * (0.65 + 0.35 * lo));
  return select(paper, wash, dark);
}
@fragment fn fs_comp_fx(i: Post) -> @location(0) vec4f {
  let L = P[0];
  let dim = vec2f(textureDimensions(t0));
  let k = split_uv(i.uv, L.w, P[4], dim.x / dim.y);
  let uv = k.xy;
  let inside = f32(k.z == 1.0);
  var c = (textureSample(t0, s0, uv).rgb + (textureSample(t1, s1, uv).rgb * 0.6 + textureSample(t2, s2, uv).rgb) * L.x) * inside;
  let q = i.uv - 0.5;
  c *= 1.0 - L.y * dot(q, q) * 2.0;
  let luma0 = dot(c, vec3f(0.2126, 0.7152, 0.0722));
  c = clamp(mix(c, vec3f(luma0), L.z), vec3f(0.0), vec3f(1.0));
  c = select(c, vec3f(1.0), k.z > 1.5);   // the cut's white edges
  let luma = select(luma0, 1.0, k.z > 1.5);
  let m = P[1];
  let h = hsv(c);
  let spot = h.y > m.z && h.z > 0.25;
  let two = select(P[2].rgb, P[3].rgb, luma > m.y);
  var o = vec3f(1.0) - c;
  let near = min(abs(fract(h.x - m.w / 360.0 + 0.5) - 0.5), abs(fract(h.x - P[2].w / 360.0 + 0.5) - 0.5)) * 360.0;
  if (m.x > 3.5) { o = select(vec3f(luma), c, spot && near < 25.0); }
  else if (m.x > 2.5) { o = select(two, c, spot); }
  else if (m.x > 1.5) { o = select(two, ink_two(uv, i.uv * dim, dim.y / 720.0, -m.z), m.z < 0.0); }
  return vec4f(o, 1.0);
}
