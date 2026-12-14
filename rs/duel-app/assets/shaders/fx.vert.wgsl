// fx.vert.wgsl — the fx batches (vertex = position, uv, rgba). Fog fades the vertex alpha.
// #include "frame.wgsl"
@group(1) @binding(0) var<uniform> F: Frame;
// #include "fx-io.wgsl"
@vertex fn vs_fx(@location(0) p: vec3f, @location(1) uv: vec2f, @location(2) c: vec4f) -> FxV {
  var o: FxV;
  o.pos = F.vp * vec4f(p, 1.0); o.uv = uv;
  let wash = c.a >= 1.5;                                  // fx.frag's damp-paper wash flag (+2) survives the fog fade (tested at 1.5: no other fx alpha is above 1; a wash at presence 0 sits on 2.0 exactly)
  let a = select(c.a, c.a - 2.0, wash) * (1.0 - fog_amount(p));
  o.col = vec4f(c.rgb, select(a, a + 2.0, wash));
  return o;
}
