// fx.frag.wgsl — soft sprites: uv is a radial coordinate, |uv| = 0 opaque .. 1 transparent.
// Two entry points: fs_fx_alpha (alpha-blended batch) and fs_fx_add (additive batch, hot white core).
// A negative vertex alpha means |alpha| without the white core (flame particles past their hot phase).
// #include "fx-io.wgsl"
fn soft(i: FxV, core: f32) -> vec4f {   // radial falloff |uv| 0..1; CORE whitens the hot center
  var s = clamp(1.0 - length(i.uv), 0.0, 1.0);
  s = s * s * (3.0 - 2.0 * s);
  let k = select(core, 0.0, i.col.a < 0.0);
  return vec4f(mix(i.col.rgb, vec3f(1.0), k * s * s * s), abs(i.col.a) * s);
}
// The damp-paper wash (docs/style/STYLE_INKWASH.md §3-§4, alpha 2 + a): a small, near paper-white ground right behind an ink stamp
// (the user, 2026-12-14: 「改成更小更亮的紙白暈」), truly blended (not the toon batch's alpha-to-coverage screen door). Its outline is
// warped a little with fibres running outward (T2) and its body faintly grained (T6, coarse: no salt-and-pepper at 360 lines); no
// darker rim (that read as grey smoke). The noise lives in the billboard's uv, so the CPU turns each one's axes for variety.
fn h21(p: vec2f) -> f32 {
  let q = vec2u(vec2i(p)); var v = q.x * 747796405u + q.y * 2891336453u + 1442695041u;
  v = ((v >> ((v >> 28u) + 4u)) ^ v) * 277803737u; v = (v >> 22u) ^ v;
  return f32(v) / 4294967295.0;
}
fn vnoise(p: vec2f) -> f32 {
  let i = floor(p); let f = p - i; let u = f * f * (3.0 - 2.0 * f);
  return mix(mix(h21(i), h21(i + vec2f(1.0, 0.0)), u.x), mix(h21(i + vec2f(0.0, 1.0)), h21(i + vec2f(1.0, 1.0)), u.x), u.y);
}
fn wash(i: FxV) -> vec4f {
  let r = length(i.uv);
  let fib = vnoise(i.uv / max(r, 1e-4) * 7.0 + vec2f(1.1 * r, 3.0));
  let low = vnoise(i.uv * 2.1 + 11.0);
  let e = r + 0.1 * (fib - 0.5) + 0.06 * (low - 0.5);
  let body = 1.0 - smoothstep(0.62, 0.7, e);
  let gr = vnoise(i.uv * 13.0 + 5.0);
  return vec4f(i.col.rgb * (0.97 + 0.03 * gr), max(i.col.a - 2.0, 0.0) * body);
}
@fragment fn fs_fx_alpha(i: FxV) -> @location(0) vec4f {
  if (i.col.a >= 1.5) { return wash(i); }   // (the +2 wash flag, tested below it: fx.vert.wgsl)
  return soft(i, 0.0);
}
@fragment fn fs_fx_add(i: FxV) -> @location(0) vec4f { return soft(i, 0.6); }
