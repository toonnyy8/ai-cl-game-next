// mix.wgsl — the NPR + PBR look (docs/style/STYLE_MIX.md; F.mx.x 1, 0 = the plain cel look of toon.frag.wgsl). Every toon draw is shaded by
// what it is made of. Cloth, skin, hair, leather, horn: flat tones with a surface on them and no gloss (a smooth face with a smooth highlight
// reads as plastic); steel, ice and damp stone mirror and shine. Materials (duel-look mesh/material.rs, packed in the vertex colour): 0 cloth,
// 1 skin, 2 hair, 3 metal, 4 leather and lacquer, 5 drawn, 6 ice, 7 horn and porcelain, 8 paint (the flakes: as the cel look lights them).
// No texture: the grain is noise in the part's own space. F.mx.y 1 = the render-scale ladder's low rungs: the fine grain and the soft shadow
// edges left out.
@group(2) @binding(0) var sm: texture_depth_2d;          // the shadow maps side by side: 0 key light, 1 moon
@group(2) @binding(1) var sc: sampler_comparison;

fn hash1(p: vec3f) -> f32 {
  let q = fract(p * 0.3183099 + vec3f(0.11, 0.17, 0.13)) * 17.0;
  return fract(q.x * q.y * q.z * (q.x + q.y + q.z));
}
// value noise and its gradient: xyz d/dx, w value 0..1
fn noised(x: vec3f) -> vec4f {
  let i = floor(x); let w = x - i;
  let u = w * w * (3.0 - 2.0 * w); let du = 6.0 * w * (1.0 - w);
  let a = hash1(i); let b = hash1(i + vec3f(1.0, 0.0, 0.0)); let c = hash1(i + vec3f(0.0, 1.0, 0.0)); let d = hash1(i + vec3f(1.0, 1.0, 0.0));
  let e = hash1(i + vec3f(0.0, 0.0, 1.0)); let f = hash1(i + vec3f(1.0, 0.0, 1.0)); let g = hash1(i + vec3f(0.0, 1.0, 1.0)); let h = hash1(i + vec3f(1.0));
  let k0 = a; let k1 = b - a; let k2 = c - a; let k3 = e - a;
  let k4 = a - b - c + d; let k5 = a - c - e + g; let k6 = a - b - e + f; let k7 = -a + b + c - d + e - f - g + h;
  return vec4f(du * vec3f(k1 + k4 * u.y + k6 * u.z + k7 * u.y * u.z, k2 + k5 * u.z + k4 * u.x + k7 * u.z * u.x, k3 + k6 * u.x + k5 * u.y + k7 * u.x * u.y),
               k0 + k1 * u.x + k2 * u.y + k3 * u.z + k4 * u.x * u.y + k5 * u.y * u.z + k6 * u.z * u.x + k7 * u.x * u.y * u.z);
}
// How much of light K reaches WP (1 all): four compared taps SOFT texels apart (one on the low rungs).
fn shadow(k: i32, wp: vec3f, n: vec3f, soft: f32) -> f32 {
  let q = F.slv[k] * vec4f(wp + n * 0.025, 1.0);
  let uv = vec2f(q.x * 0.5 + 0.5, 0.5 - q.y * 0.5);
  if (any(uv < vec2f(0.01)) || any(uv > vec2f(0.99)) || q.z > 1.0) { return 1.0; }
  let d = soft / vec2f(textureDimensions(sm)); let o = vec2f((uv.x + f32(k)) * 0.5, uv.y);
  if (F.mx.y > 0.5) { return textureSampleCompareLevel(sm, sc, o, q.z); }
  return 0.25 * (textureSampleCompareLevel(sm, sc, o + d * vec2f(-1.0, -0.4), q.z) + textureSampleCompareLevel(sm, sc, o + d * vec2f(0.4, -1.0), q.z)
               + textureSampleCompareLevel(sm, sc, o + d * vec2f(1.0, 0.4), q.z) + textureSampleCompareLevel(sm, sc, o + d * vec2f(-0.4, 1.0), q.z));
}
// GGX with Karis' mobile visibility: the lobe times n.l
fn ggx(n: vec3f, v: vec3f, l: vec3f, rough: f32) -> f32 {
  let h = normalize(l + v); let a = rough * rough; let ndh = max(dot(n, h), 0.0);
  let q = a / max(ndh * ndh * (a * a - 1.0) + 1.0, 1e-4);
  return min(q * q * (0.25 * rough + 0.25), 24.0) * max(dot(n, l), 0.0);
}
// The horizon's haze as the bodies see it: no brighter than a night's (a cinematic's white card sets the fog white, and a black blade would
// mirror it as silver).
fn haze() -> vec3f { return F.fog.rgb * min(1.0, 0.05 / max(dot(F.fog.rgb, vec3f(0.2126, 0.7152, 0.0722)), 1e-4)); }
// What a surface of roughness ROUGH mirrors along R: the night sky, the horizon's haze, the floor, the moon and the key's soft box.
fn env(r: vec3f, rough: f32) -> vec3f {
  let t = mix(0.03, 0.7, rough);
  let sky = mix(haze() * 2.6, min(F.sky_top.rgb * 1.5, vec3f(0.06)), sqrt(clamp(r.y, 0.0, 1.0)));
  var c = mix(haze() * 0.45, sky, smoothstep(-t, t, r.y));
  c += haze() * 3.0 * exp(-r.y * r.y / (0.004 + 0.12 * rough)) * (1.0 - 0.7 * rough);
  let e = mix(180.0, 3.0, sqrt(rough));
  c += F.moon_col.rgb * (0.9 * pow(max(dot(r, normalize(F.moon_dir.xyz + vec3f(0.0, 0.25, 0.0))), 0.0), e * 0.4));
  c += vec3f(1.0, 0.98, 0.95) * (0.9 * pow(max(dot(r, F.key.xyz), 0.0), e * 0.25));
  return c;
}
fn lum(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }

fn vn(x: vec2f) -> f32 {   // value noise on a plane
  let i = floor(x); let w = x - i; let u = w * w * (3.0 - 2.0 * w);
  return mix(mix(hash1(vec3f(i, 7.0)), hash1(vec3f(i + vec2f(1.0, 0.0), 7.0)), u.x), mix(hash1(vec3f(i + vec2f(0.0, 1.0), 7.0)), hash1(vec3f(i + vec2f(1.0), 7.0)), u.x), u.y);
}
// One set of creases: where the noise A (its gradient in metres) crosses its middle. xyz the tilt of the two faces that meet there,
// w the crease's own line. ON where the set is present, W its width, R how far a face reaches.
fn crease(a: vec4f, on: f32, w: f32, r: f32, px: f32) -> vec4f {
  let g = max(length(a.xyz), 0.6); let d = abs(a.w - 0.5) / g;             // metres to the crease
  let line = on * (1.0 - smoothstep(w * on * 0.4, w * on + px, d));
  return vec4f(a.xyz / g * sign(a.w - 0.5) * exp(-d / r) * on, line);
}
// Woven cloth: the light falls in three flat tones whose edges the threads break, folds are two faces that meet in a line, and the only
// shine is loose fibre at the rim.
fn cloth_matte(i: ToonV, n0: vec3f, v: vec3f, px: f32, key: f32) -> vec3f {
  let p = i.lp.xyz; let mm = mat3x3f(i.m0, i.m1, i.m2); let ln = n0 * mm; let an = abs(ln);
  let alb = i.col * i.tint.rgb; let dark = pow(1.0 - lum(alb), 6.0); let th = F.key.w;
  let f = vec3f(7.0, 0.8, 7.0); let f2 = vec3f(22.0, 3.0, 22.0);
  let a = noised(p * f + 3.0); let q = noised(p * vec3f(5.0, 2.6, 5.0) + 21.0);
  let hang = 1.0 - smoothstep(0.35, 0.65, an.y);                           // (a face that lies flat has nothing to hang: the lines would close into rings)
  let k1 = crease(vec4f(a.xyz * f, a.w), hang * smoothstep(0.36, 0.68, q.w), 0.008, 0.040, px);
  var k2 = vec4f(0.0);
  if (px < 0.008 && F.mx.y < 0.5) { let b = noised(p * f2 + 7.0); k2 = crease(vec4f(b.xyz * f2, b.w), hang * smoothstep(0.55, 0.82, 1.0 - q.w), 0.005, 0.014, px); }
  var gw = mm * (k1.xyz * 0.62 + k2.xyz * 0.40); gw -= n0 * dot(gw, n0);
  let n = normalize(n0 - gw);
  // the threads run along the part and across it; slubs of 2 mm and of 6 mm, each set gone before it is smaller than a pixel
  var t = vec2f(p.y, select(p.x, p.z, an.x > an.z));
  if (an.y > max(an.x, an.z)) { t = p.zx; }
  var fine = 0.0; var slub = 0.0;
  if (px < 0.00176) { fine = (vn(t * vec2f(60.0, 520.0)) + vn(t * vec2f(520.0, 60.0)) - 1.0) * clamp(1.6 - px / 0.0011, 0.0, 1.0); }
  if (px < 0.0064) { slub = (vn(t * vec2f(20.0, 165.0)) + vn(t * vec2f(165.0, 20.0)) - 1.0) * clamp(1.6 - px / 0.0040, 0.0, 1.0); }
  let thread = 0.75 * fine + 0.65 * slub;                                  // about -1..1
  let hl = dot(n, F.key.xyz) * 0.5 + 0.5 + 0.018 * thread;
  let lit = smoothstep(th - 0.03, th + 0.03, hl) * smoothstep(0.35, 0.65, key + 0.05 * thread);
  let high = smoothstep(th + 0.17, th + 0.23, hl);
  var c = mix(i.shade, alb * mix(0.85, 1.0, high), lit);
  c += vec3f(0.0085, 0.0088, 0.0108) * dark * lit * (0.55 + 0.45 * high + 0.8 * thread);   // black cloth: what its threads scatter
  c *= (1.0 + mix(0.055, 0.12, dark) * thread) * (1.0 + 0.10 * (q.w - 0.5)) * (1.0 - 0.30 * max(k1.w, 0.7 * k2.w));
  let fr = 1.0 - max(dot(n0, v), 0.0);
  c += haze() * 0.30 * pow(fr, 5.0) * (1.0 - 0.9 * lum(alb)) * (0.6 + 0.8 * thread);
  return max(c, vec3f(0.0)) + alb * i.warm;
}

// The hair's band of light: Kajiya-Kay along the strands, bent and broken by the locks' grain G
fn strand(tan: vec3f, n: vec3f, l: vec3f, v: vec3f, g: f32) -> f32 {
  let th = dot(normalize(tan + n * (0.22 * (g - 0.5) - 0.08)), normalize(l + v));
  return pow(max(1.0 - th * th, 0.0), 65.0);
}

fn mix_char(i: ToonV, n0: vec3f, v: vec3f, px: f32) -> vec3f {
  let m = i32(round(i.lp.w)); let p = i.lp.xyz;
  let alb = i.col * i.tint.rgb; let L = F.key.xyz; let th = F.key.w;
  var key = shadow(0, i.wpos, n0, 0.9);                                     // (eight taps: the tones cut its edge sharp)
  if (F.mx.y < 0.5) { key = 0.5 * (key + shadow(0, i.wpos, n0, -2.0)); }
  let sh = smoothstep(0.35, 0.65, key);
  let hl = dot(n0, L) * 0.5 + 0.5; let lit = smoothstep(th - 0.03, th + 0.03, hl) * sh;
  let warm = alb * i.warm;
  if (m == 5) { return mix(i.shade + warm, alb, max(lit, 0.35)); }          // the drawn face: palette colours, the skin's own light side
  var c = vec3f(0.0);
  if (m == 3 || m == 6) {
    // steel and ice: what they mirror, and the lights' own glints
    let mm = mat3x3f(i.m0, i.m1, i.m2);
    let b = noised(p * vec3f(5.0, 5.0, 2.2) + 11.0); var g = b.xyz * select(0.0, 0.16, m == 3); var brush = 0.5;   // (a face never quite flat)
    if (px < 0.012 && m == 3) { let a = noised(p * vec3f(300.0, 6.0, 300.0)); g += a.xyz * vec3f(0.03, 0.0, 0.03) * clamp(1.0 - px / 0.003, 0.0, 1.0); brush = mix(0.5, a.w, 1.0 - px / 0.012); }
    var gw = mm * g; gw -= n0 * dot(gw, n0);
    let n = normalize(n0 - gw); let r = reflect(-v, n); let fr = 1.0 - max(dot(n, v), 0.0);
    let moon = normalize(F.moon_dir.xyz + vec3f(0.0, 0.35, 0.0)); let room = 1.0 - 0.85 * lum(alb);
    if (m == 3) {
      let f = alb + 0.11 * (0.60 + 0.40 * alb / max(max(alb.r, alb.g), max(alb.b, 1e-3))); let fz = f + (1.0 - f) * pow(fr, 5.0);
      c = f * 0.10 + fz * (env(r, 0.24) * (0.80 + 0.70 * brush) + ggx(n, v, L, 0.24) * 1.2 * key + F.moon_col.rgb * ggx(n, v, moon, 0.24) * 0.8);
    } else {
      c = mix(mix(i.shade + warm, alb, lit), alb * vec3f(0.55, 0.75, 1.0), 0.35 * fr);
      c += (0.10 + 0.90 * pow(fr, 5.0)) * room * env(r, 0.16) + vec3f(0.6) * room * ggx(n, v, L, 0.16) * key;
    }
    c += (alb * 0.55 + 0.045) * F.moon_col.rgb * pow(fr, 2.5) * smoothstep(-0.1, 0.6, dot(n, moon)) * 0.55 * select(room, 1.0, m == 3);
  } else if (m == 0) {
    c = cloth_matte(i, n0, v, px, key);
  } else if (m == 1) {
    // skin: two clean tones, warm in the shade, a thin warm line where they meet
    c = mix(mix(i.shade, alb * vec3f(0.66, 0.46, 0.41), 0.6) + warm, alb, smoothstep(th - 0.016, th + 0.016, hl) * sh);
    c += alb * vec3f(0.06, -0.01, -0.03) * smoothstep(0.035, 0.0, abs(hl - th)) * sh;
  } else if (m == 2) {
    // hair: lighter and darker locks, a stepped band of light
    let g = noised(p * vec3f(150.0, 8.0, 150.0)).w;
    c = mix(i.shade + warm, alb, lit) * mix(1.0, 0.80 + 0.40 * g, clamp(1.6 - px / 0.004, 0.3, 1.0));
    let up = mat3x3f(i.m0, i.m1, i.m2) * vec3f(0.0, 1.0, 0.0);
    let b = strand(normalize(up - n0 * dot(up, n0) + vec3f(1e-5)), n0, L, v, g) * (0.30 + 0.95 * g);
    c += (mix(alb, vec3f(lum(alb)), 0.25) * 0.20 + 0.026) * (0.75 * smoothstep(0.56, 0.66, b) + 0.25 * smoothstep(0.34, 0.50, b)) * mix(0.3, 1.0, lit);
  } else {
    // leather, horn, porcelain: a fine grain, and one small hard glint
    let g = noised(p * select(vec3f(38.0, 5.0, 38.0), vec3f(110.0), m == 4)).w;
    c = mix(i.shade + warm, alb * mix(0.88, 1.0, smoothstep(th + 0.17, th + 0.23, hl)), lit);
    c = c * (0.95 + 0.10 * g) + vec3f(0.06) * smoothstep(0.80, 0.95, ggx(n0, v, L, 0.32)) * sh;
  }
  // fires and flashes light the body itself
  var acc = Lit(vec3f(0.0), vec3f(0.0));
  let nq = i32(F.spec.z);
  for (var k = 0; k < nq; k++) { point_light(k, i.wpos, n0, v, select(0.0, 1.0, m == 3), &acc); }
  return c + (alb + 0.01) * min(acc.dif, vec3f(2.0)) * 0.22 + min(acc.spc, vec3f(1.0)) * 0.5;
}

// The arena: stone paving with broad stains, a fine grain that fades with distance, and damp patches that mirror the sky; the moon's shadows.
fn mix_stage(i: ToonV, n0: vec3f, v: vec3f, px: f32) -> vec3f {
  let p = i.wpos; let alb0 = i.col * i.tint.rgb; let floorish = smoothstep(0.7, 0.95, n0.y);
  let a = noised(p * 0.55); let b = noised(p * 3.1 + 5.0);
  let near = clamp(1.4 - px / 0.02, 0.0, 1.0) * (1.0 - F.mx.y);
  var g = vec4f(0.0, 0.0, 0.0, 0.5); if (near > 0.0) { g = noised(p * 34.0); }
  // courses of 1.3 m, slabs of 2.6 m laid in bond, each a little lighter or darker, a joint between
  let row = floor(p.z / 1.3); let u = vec2f(p.x / 2.6 + 0.5 * (row - 2.0 * floor(row * 0.5)), p.z / 1.3); let cell = floor(u);
  let e = (0.5 - abs(u - cell - 0.5)) * vec2f(2.6, 1.3) + 0.012 * (b.w - 0.5);
  let joint = floorish * (1.0 - smoothstep(0.008, 0.02 + px, min(e.x, e.y))) * clamp(1.25 - px / 0.05, 0.0, 1.0);
  let slab = (hash1(vec3f(cell, 3.0)) - 0.5) * floorish;
  let damp = smoothstep(0.45, 0.75, a.w * 0.65 + b.w * 0.35) * floorish;
  let tone = 1.0 + 0.187 * (a.w - 0.5) + 0.143 * (b.w - 0.5) + 0.165 * (g.w - 0.5) * near + 0.11 * slab;
  let alb = alb0 * tone * (1.0 - 0.165 * damp) * (1.0 - 0.275 * joint);
  var gr = b.xyz * 0.012 + g.xyz * 0.10 * near; gr -= n0 * dot(gr, n0);
  let n = normalize(n0 - gr * 0.55 * (1.0 - 0.75 * damp));
  let sun = shadow(1, p, n0, 1.8); let L = F.moon_dir.xyz;
  let lit = smoothstep(0.5 - F.toon.x, 0.5 + F.toon.x, dot(n0, L) * 0.5 + 0.5);
  var c = mix(mix(i.shade, alb0, F.shd.w), alb, lit) * (0.62 + 0.38 * smoothstep(-0.2, 0.9, dot(n, F.sdir.xyz))) * mix(0.36, 1.0, sun);
  let rough = mix(0.70, 0.36, damp);
  let f = 0.04 + 0.96 * pow(1.0 - max(dot(n, v), 0.0), 5.0) * (1.0 - 0.6 * rough);
  c += f * env(reflect(-v, n), rough) * 0.55 * mix(0.5, 1.0, damp) * mix(0.6, 1.0, sun);
  c += F.moon_col.rgb * ggx(n, v, normalize(L + vec3f(0.0, 0.05, 0.0)), rough) * 0.055 * sun;
  var acc = Lit(i.dif, vec3f(0.0));
  let nq = i32(F.spec.z);
  for (var q = 0; q < nq; q++) { point_light(q, p, n, v, 1.0, &acc); }
  return c + alb * acc.dif * F.toon.w * 1.1 + acc.spc * mix(0.016, 0.088, damp);
}
