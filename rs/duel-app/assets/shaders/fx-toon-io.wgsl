// fx-toon-io.wgsl — shared by fx-toon.vert.wgsl and fx-toon.frag.wgsl (the toon fx batch, RP_FXT).
// col = the vertex's heat, seed, wobble; pk = palette + presence (flat: a toon call passes one value).
struct FxT {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f, @location(1) col: vec3f,
  @location(2) @interpolate(flat) pk: f32,
  @location(3) fog: f32,
}
// The pk lane (a toon call's palette argument carries the flags by addition): palette p 0..15 + presence k (the fraction)
// + 16 a fan shape + 32 g a glass level (g 0..3) + 128 the FLAME FLAG (STYLE_STORM_DESIGN §15.8: +TOON-FLAME+, fx-shapes.lisp;
// the Lisp side sets it only on the borderline tongue auras). PK_NOFLAG strips the flag: every decoder reads the glass from it.
// The INK-WASH flag +256 (docs/style/STYLE_INKWASH.md §3) sits above the flame flag: PK_INK strips it first, so every decoder
// below reads the rest exactly as before (an ink shape is never flame class; at a glass level it draws only through RP_FXT_G: INK_GLASS).
// Two bits above it (STYLE_INKWASH §5, the ink-stamp lane), out of reach of a doubled INK (256 + 256) and stripped first: +1024 MUL
// (T8: a wash multiplied onto the scene, drawn only by RP_FXT_M: the floor stains) and +2048 DROP (an ink drop: an fx_shard's fan
// field becomes a teardrop, its round head leading). PK_HI = those bits (1 MUL, 2 DROP).
fn pk_hi(pk: f32) -> u32 { return u32(floor(pk / 1024.0)); }
fn pk_ink(pk: f32) -> f32 { let q = pk - 1024.0 * floor(pk / 1024.0); return select(q, q - 256.0, q >= 256.0); }
// An ink shape at a glass level (pk +32 g, g 1..3; not MUL): drawn only by RP_FXT_G, truly blended at alpha g / 4 (no
// alpha-to-coverage screen door), so an ink aura's wash stays see-through (*REIATSU-GLASS*).
fn ink_glass(pk: f32) -> bool {
  let q = pk - 1024.0 * floor(pk / 1024.0);
  if (q < 256.0 || (pk_hi(pk) & 1u) != 0u) { return false; }
  let r = q - 256.0; let n = select(r, r - 128.0, r >= 128.0);
  return n >= 32.0;
}
fn pk_noflag(pk: f32) -> f32 { let q = pk_ink(pk); return select(q, q - 128.0, q >= 128.0); }
// Soft flame (docs/style/STYLE_STORM_DESIGN.md §15): the flame-class shapes that get the feathered fringe, the continuous
// flow and the flame layer (§15.6). PK = the vertex's pk lane, SEED = its seed lane (< 0: an along shape). The flame flag
// always (§15.8); the fire style (palettes 0 FIRE, 1 EMBER, 15 FLAME) always; REIATSU (2) only as an along shape (the
// aura's tongues and its ring: not Kenpachi's comet smear or the hit stamps).
fn soft_class(pk: f32, seed: f32) -> bool {
  if (pk >= 256.0) { return false; }
  let pk0 = pk - 32.0 * floor(pk / 32.0);
  let p = u32(select(pk0, pk0 - 16.0, pk0 >= 16.0));
  return pk >= 128.0 || p == 0u || p == 1u || p == 15u || (p == 2u && seed < 0.0);
}
