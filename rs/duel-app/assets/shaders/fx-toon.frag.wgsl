// fx-toon.frag.wgsl — fs_fx_toon: drawn effect shapes, one hard layer each (docs/style/STYLE_STORM_DESIGN.md §3.2-§3.5).
// A vertex carries uv (shape-local: |uv| 0 at the centre / spine .. 1 at the edge), heat, seed, wobble
// and pk = palette + presence k (0.01..0.98; the silhouette is the field's level set d = k, so k < 1
// erodes the shape). Flags: seed < 0 = an "along" shape (ribbon: the along coordinate is the heat, the
// tip erodes first; its field is |uv.x|, and uv.y only moves the noise: 0 for ribbons, the distance along
// a wall); |seed| >= 1000 = the charcoal style; pk >= 16 = a fan shape (stars, polygons,
// shards: the field is the heat lane, 0 at the centre .. 1 exactly on the straight outline); pk >= 32: a glass level
// g = floor(pk / 32) (1..3; pk >= 128 = the flame flag, stripped first: fx-toon-io.wgsl PK_NOFLAG) makes the shape see-through: its alpha is the coverage x g / 4, so alpha-to-coverage keeps g of
// every 4 MSAA samples (without MSAA it stays opaque; g 0, every shape before it, is unchanged).
// Output: the palette colour, alpha = coverage (alpha-to-coverage with MSAA; F.clk.y = the discard
// threshold, 0.5 without MSAA). Noise is PCG-hashed (the same on every GPU) and steps on the fx clock
// (F.clk.x, 24 Hz ticks): energy and fire change on twos, matter (styles 1, 3) on threes; fire scrolls
// up for two drawings and reseeds on the third.
// Soft flame (§15, the prototype of batch F1): with F.clk.w (the feather, px at 720 lines) > 0 the flame-class shapes
// (SOFT_CLASS, fx-toon-io.wgsl) stop their opaque cut a band inside the silhouette, and FS_FX_TOON_F (RP_FXT_F, blended, depth
// test only, drawn right after this pass) fills that band with the same colours and an alpha falling to 0 on the silhouette:
// the edge feathers inward and never grows. With F.clk.z >= 0 (the fx clock in unfloored 24 Hz ticks, wrapped) their noise
// scrolls up continuously with no reseed (it still freezes with the fx clock). Both lanes 0 / -1: every pixel as before.
// #include "frame.wgsl"
@group(3) @binding(0) var<uniform> F: Frame;
// #include "fx-toon-io.wgsl"
// #include "fx-toon-pal.wgsl"
fn pcg(v: u32) -> u32 { let s = v * 747796405u + 2891336453u; let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u; return (w >> 22u) ^ w; }
fn h21(p: vec2f) -> f32 { let q = vec2i(p); return f32(pcg(bitcast<u32>(q.x) ^ pcg(bitcast<u32>(q.y)))) / 4294967295.0; }
fn vnoise(p: vec2f) -> f32 {          // value noise on the integer lattice, smoothstep-interpolated
  let i = floor(p); let f = p - i; let u = f * f * (3.0 - 2.0 * f);
  return mix(mix(h21(i), h21(i + vec2f(1.0, 0.0)), u.x), mix(h21(i + vec2f(0.0, 1.0)), h21(i + vec2f(1.0, 1.0)), u.x), u.y);
}
// The ink-wash shading (pk +256, docs/style/STYLE_INKWASH.md §3; docs/research/inkwash/notes.md §5 T1-T6), opaque under
// alpha-to-coverage: every pale value is a colour, never a see-through alpha. D0 is the shape's field as fxt_shade made it (its
// wobble, the along tip erosion) and AA its fwidth (taken there, in uniform control flow). The load (1 wet .. 0 dry) rides the
// along lane on ribbons and crescents (x the presence: a stroke dries as it fades), the presence on fan shapes, and the free heat
// lane on discs and blobs (the CPU writes it: a stain dries over seconds). +3 vnoise at most (fibres, granulation, bristles).
// MUL (T8, RP_FXT_M): the edge is not cut at the alpha-to-coverage threshold but kept as a coverage ramp (the caller lerps to white
// by it), and fog lerps toward white too, never toward the fog colour (a fogged multiply would print a fog-coloured stain).
fn fxt_ink(i: FxT, p: u32, k: f32, fan: bool, along: bool, s: vec2f, q: vec2f, d0: f32, aa: f32, n1: f32, n2: f32, n3: f32, grain: f32, mul: bool, glass: f32) -> vec4f {
  let core = IPAL[4u * p]; let body = IPAL[4u * p + 1u]; let shade = IPAL[4u * p + 2u]; let edge = IPAL[4u * p + 3u];
  let heat = i.col.x;
  let load = select(select(heat, k, fan), heat * smoothstep(0.05, 0.9, k), along);
  // T2: a fibrous bleed edge. The fibres run outward, so the noise is fine along the edge and coarse across it: round shapes take
  // it on the direction (a circle of radius 8 in noise space, seamless), strokes along their length.
  let r = length(i.uv);
  let fq = select(i.uv / max(r, 1e-4) * 8.0 + vec2f(0.9 * r, 0.0), vec2f(heat * 34.0, abs(i.uv.x) * 1.3), along) + q.yx * 0.11;
  let fib = vnoise(fq);
  let d = d0 + edge.w * (fib - 0.5) * 2.0;
  var cover = 1.0 - smoothstep(k - aa, k, d);
  if (cover <= select(F.clk.y, 0.0, mul || glass > 0.0)) { discard; }   // (glass: RP_FXT_G blends the ramp)
  let t = d / k;                                                       // 0 centre / spine .. 1 on the silhouette
  // T4: the density ladder 焦 -> 淡 by dryness, the distance in and a low turbulence (n1)
  let lad = clamp((1.0 - load) * 0.9 + 0.22 * t + 0.45 * n1, 0.0, 1.0);
  var c = mix(shade.rgb, body.rgb, lad);
  // two values for the dark stage: a paper-white core (strokes: along the spine; blots: a separate inner shape)
  let hc = select(t + 0.7 * n2, abs(i.uv.x) / max(k, 0.05) + 0.5 * n2, along);
  let incore = hc < core.w * (0.55 + 0.45 * load);
  // T5: dry brush (飛白) on strokes: bristle strands across the stroke open as the load falls; inside a stroke a gap shows the
  // paper core, at the split tail (load < 0.3) the stroke itself breaks
  var gap = false;
  if (along) {
    let lane = floor(i.uv.x * 4.5 + 9.0);
    let st = 0.55 * h21(vec2f(lane, floor(abs(i.col.y)) + 7.0)) + 0.45 * vnoise(vec2f(i.uv.x * 9.0, heat * 2.5 + q.x * 0.2));
    gap = st < (1.0 - load) * 0.95 - 0.08;
    if (gap && load < 0.3) { discard; }
  }
  c = select(c, core.rgb * (0.95 + 0.05 * grain), (incore || gap) && core.w > 0.0);
  // T6: granulation, pigment settled in the paper's hollows: dark specks on the pale washes
  let gr = vnoise(q * 9.5 + 17.0);
  c = select(c, mix(c, shade.rgb, shade.w), gr > 0.68 && lad > 0.35 && !(incore && core.w > 0.0));
  // T1: the pooled rim, the same ink denser on the boundary, wider as it dries, broken like a brush lift
  let rw = body.w * 1.8 * F.scr.w * (0.5 + 0.5 * (1.0 - load)) * step(0.12, n3);
  c = select(c, edge.rgb, d > k - rw * aa);
  c = mix(c, select(pow(F.fog.rgb, vec3f(1.0 / 2.2)), vec3f(1.0), mul), 0.6 * i.fog);
  return vec4f(c, cover * select(1.0, 0.25 * glass, glass > 0.0));   // glass g: alpha g / 4, blended by RP_FXT_G
}
// DROP: an fx_shard's diamond (uv: tip (0, 1) leading 0.6 of the length, back (0, -1) 0.4, sides (+-1, 0) 0.3) as a teardrop field,
// 1 on its outline: a round head of radius 0.2 centred 0.15 ahead, then a tail tapering to the back point (notes §6 "Ink splats").
fn fxt_tear(uv: vec2f) -> f32 {
  let p = vec2f(0.3 * uv.x, uv.y * select(0.4, 0.6, uv.y > 0.0));
  let head = length(p - vec2f(0.0, 0.15)) / 0.2;
  let tail = abs(p.x) / (0.2 * pow(clamp((p.y + 0.4) / 0.55, 0.0, 1.0), 0.8) + 1e-4);
  return select(tail, head, p.y >= 0.15);
}
fn fxt_shade(i: FxT, fringe: bool) -> vec4f {   // FRINGE: the soft band only (RP_FXT_F)
  let pkn = pk_noflag(i.pk);                                           // (the flame flag only selects: §15.8)
  let glass = floor(pkn / 32.0);
  let pk0 = pkn - 32.0 * glass;
  let fan = pk0 >= 16.0;
  let hi = pk_hi(i.pk);
  let ink = i.pk - 1024.0 * f32(hi) >= 256.0;                          // the ink-wash flag (fx-toon-io.wgsl PK_INK)
  let mul = (hi & 1u) != 0u;
  let drop = fan && (hi & 2u) != 0u;
  let pk = select(pk0, pk0 - 16.0, fan);
  let p = min(u32(pk), 15u);
  let k = clamp(fract(pk), 0.01, 0.98);
  let core = PAL[4u * p]; let body = PAL[4u * p + 1u]; let shade = PAL[4u * p + 2u]; let edge = PAL[4u * p + 3u];
  let along = i.col.y < 0.0;
  let charcoal = abs(i.col.y) >= 1000.0;
  let seed = select(abs(i.col.y), abs(i.col.y) - 1000.0, charcoal);
  let style = select(core.w, 3.0, charcoal);
  let matter = style == 1.0 || style == 3.0;
  let fire = style == 2.0;
  let heat = i.col.x;
  let s = select(i.uv, vec2f(i.uv.x, 1.0 - 2.0 * heat), along);        // shape coords: y -1 base .. +1 tip
  let tick = floor(F.clk.x / select(2.0, 3.0, matter));                // this material's drawing number
  let soft = soft_class(i.pk, i.col.y);
  let flow = soft && F.clk.z >= 0.0;                                   // soft flame: a continuous upward scroll, no reseed
  let tf = select(select(tick, floor(tick / 3.0), fire), 0.0, flow || ink);   // ink: paper does not boil (no reseed)
  let scroll = select(select(0.0, (tick - 3.0 * tf) * 0.35, fire), F.clk.z * 0.175, flow);
  let q = vec2f(s.x + select(0.0, i.uv.y, along), s.y - scroll) * 2.6     // along: uv.y = a free along-coordinate (walls)
        + vec2f(fract(seed * 0.618034) * 97.0 + fract(tf * 0.618034) * 37.0, fract(seed * 0.381966) * 61.0 + fract(tf * 0.414214) * 23.0);
  let n1 = vnoise(q) - 0.5; let n2 = vnoise(q * 1.7 + 13.0) - 0.5; let n3 = vnoise(q * 3.1 + 29.0);
  let grain = vnoise(q * 6.0 + 5.0); let holes = vnoise(q * 0.8 + 71.0);
  var d = select(select(select(length(i.uv), abs(i.uv.x), along), heat, fan), fxt_tear(i.uv), drop) + n1 * i.col.z;   // silhouette field (wobbled)
  if (along) { d = max(d, (1.0 - k - heat) * 4.0 + k); }               // the tip erodes first
  let aa = max(fwidth(d), 1e-4);                                       // (uniform control flow)
  if (ink) { return fxt_ink(i, p, k, fan, along, s, q, d, aa, n1, n2, n3, grain, mul, select(glass, 0.0, mul)); }
  let feather = soft && F.clk.w > 0.0;
  let kc = select(k, k - min(F.clk.w * F.scr.w * aa, 0.5 * k), feather);   // soft flame: the opaque cut a band inside (<= half)
  var cover = 1.0 - smoothstep(kc - aa, kc, d);
  if (matter) { cover *= step(1.0 - k, holes); }                       // matter perforates as it fades
  if (fringe) {                                                        // the band kc..k: alpha 1 -> 0 on the silhouette
    if (!feather || d < kc - aa) { discard; }
    cover = 1.0 - smoothstep(kc, k, d);
    if (cover <= 0.0) { discard; }
  } else if (cover <= F.clk.y) { discard; }
  var c = body.rgb;
  if (style == 1.0) {                                                  // puff: sphere-lit, light:shadow ~ 7:3
    let nz = sqrt(max(1.0 - min(dot(s, s), 1.0), 0.0));
    let l = dot(vec3f(s, nz), vec3f(-0.45, 0.60, 0.66));
    c = select(select(shade.rgb, body.rgb, l > -0.05), core.rgb, l > 0.55);
  } else {
    let hc = length(s - vec2f(0.15, -0.35)) + 0.6 * n2;               // a separate core shape inside the body
    c = select(c, core.rgb, hc < select(0.42, 0.2, body.r + body.g + body.b < 0.6) * k);   // dark bodies: a thin core
    c = select(c, shade.rgb, d / k + 0.3 * s.x > 0.82);                // shadow on the side away from the light
    if (style == 3.0) { c = select(c, shade.rgb, grain > 0.55); }      // charcoal grain
  }
  let wdir = clamp(dot(normalize(s + vec2f(1e-4)), vec2f(0.35, -0.94)), 0.0, 1.0);   // heavy under and behind
  var ew = 1.8 * edge.w * F.scr.w * (0.7 + 0.8 * wdir) * step(0.2, n3);   // px (x1.8: read at 720p), broken like a brush lift
  c = select(c, edge.rgb, d > k - ew * aa);
  c = mix(c, pow(F.fog.rgb, vec3f(1.0 / 2.2)), 0.6 * i.fog);           // fog tints the colour, not the coverage
  return vec4f(c, select(cover, cover * 0.25 * glass, glass > 0.0));
}
@fragment fn fs_fx_toon(i: FxT) -> @location(0) vec4f { return fxt_shade(i, false); }
@fragment fn fs_fx_toon_f(i: FxT) -> @location(0) vec4f { return fxt_shade(i, true); }
// RP_FXT_M (T8 multiply, blend src x dst, the alpha kept): the ink wash lerped to white by its coverage, so overlapping stains
// darken like glazes and a pale wash darkens the floor under it without a halo. 「疊到一定深度就停」 (the user, 2026-12-14): the
// multiply is lifted into [STAIN_CAP^(1 / n), 1], n the stain's overlap tier's count (pk + 32 t, duel-look fx/splat.rs TIER_N and
// overlap_tiers), so a pile stops at STAIN_CAP x the floor and a lone stain dries no darker than it.
const STAIN_CAP = 0.5;   // the knob: the darkest any pile of stains multiplies the floor by
var<private> STAIN_TIER_N: array<f32, 8> = array<f32, 8>(1.0, 2.0, 3.0, 4.0, 6.0, 9.0, 16.0, 32.0);
@fragment fn fs_fx_toon_m(i: FxT) -> @location(0) vec4f {
  let o = fxt_shade(i, false);
  let fl = pow(STAIN_CAP, 1.0 / STAIN_TIER_N[min(u32(pk_ink(i.pk) / 32.0), 7u)]);
  return vec4f(mix(vec3f(fl), vec3f(1.0), mix(vec3f(1.0), o.rgb, o.a)), 1.0);
}
// The flame layer's cut (RP_FXT_L, §15.6): alpha-to-coverage by hand. The coverage picks round(4 a) of the samples and each
// one stores alpha 1, so the resolved layer is premultiplied (colour x share, share). The glass lane is ignored here (the
// coverage alone, not x g / 4): every flame shows at exactly *FLAME-ALPHA* (the lead, 2026-11-21: the user asked for 80 %, not
// 60 / 40 %). Without MSAA the one sample is kept when the cover >= 1/8 (the cut already discards below F.clk.y).
struct FxTL { @location(0) c: vec4f, @builtin(sample_mask) m: u32 }
@fragment fn fs_fx_toon_l(i: FxT) -> FxTL {
  let o = fxt_shade(i, false);
  let pkn = pk_noflag(i.pk);
  let a = select(o.a, o.a * 4.0 / floor(pkn / 32.0), pkn >= 32.0);     // undo the glass scale: the cover
  let n = u32(clamp(floor(a * 4.0 + 0.5), 0.0, 4.0));
  return FxTL(vec4f(o.rgb, 1.0), (1u << n) - 1u);
}
// The fringe in the flame layer (RP_FXT_FL): FS_FX_TOON_F with the glass scale undone, like the cut above.
@fragment fn fs_fx_toon_fl(i: FxT) -> @location(0) vec4f {
  let o = fxt_shade(i, true);
  let pkn = pk_noflag(i.pk);
  return vec4f(o.rgb, select(o.a, o.a * 4.0 / floor(pkn / 32.0), pkn >= 32.0));
}
