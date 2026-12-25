// mix.wgsl — NPR + PBR: the toon draws shaded by material (F.mx.x: 0 off = the plain cel look of toon.frag.wgsl, 1 cel-led,
// 2 half and half, 3 light-led). Drawn features, skin and hair stay designed; cloth, metal, leather and stone take light as their
// real counterparts do. Materials (duel-look mesh/material.rs, packed in the vertex colour): 0 cloth, 1 skin, 2 hair, 3 metal,
// 4 leather and lacquer, 5 drawn (flat), 6 ice, 7 bone and porcelain, 8 paint (the flakes: untouched). No texture: the grain is noise in the part's own space.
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
// How much of light K reaches WP (1 all): SOFT texels of blur.
fn shadow(k: i32, wp: vec3f, n: vec3f, soft: f32) -> f32 {
  let q = F.slv[k] * vec4f(wp + n * 0.025, 1.0);
  let uv = vec2f(q.x * 0.5 + 0.5, 0.5 - q.y * 0.5);
  if (any(uv < vec2f(0.01)) || any(uv > vec2f(0.99)) || q.z > 1.0) { return 1.0; }
  let px = soft / vec2f(textureDimensions(sm));
  let o = vec2f((uv.x + f32(k)) * 0.5, uv.y);
  var s = 0.0;
  for (var j = -1; j <= 1; j++) { for (var i = -1; i <= 1; i++) {
    s += textureSampleCompareLevel(sm, sc, o + vec2f(f32(i), f32(j)) * px, q.z);
  } }
  return s / 9.0;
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

struct Surf { n: vec3f, ao: f32, tan: vec3f, grain: f32 }
// The material's relief in the part's own space: cloth folds and weave, hair strands, brushed steel. PX = metres a pixel.
fn relief(m: i32, i: ToonV, n0: vec3f, px: f32, k: f32) -> Surf {
  let p = i.lp.xyz;
  let mm = mat3x3f(i.m0, i.m1, i.m2);
  var g = vec3f(0.0); var ao = 1.0; var grain = 0.0;
  if (m == 0) {
    // folds: ridges that hang long in y and wander a little, a finer set across them
    let f = vec3f(8.0, 0.9, 8.0); let f2 = vec3f(27.0, 4.0, 27.0);
    let a = noised(p * f + 3.0); let b = noised(p * f2 + 7.0);
    let ra = 1.0 - abs(2.0 * a.w - 1.0); let rb = 1.0 - abs(2.0 * b.w - 1.0);   // (a crease where the noise crosses its middle)
    g = -(a.xyz * f * 0.030 * clamp(5.0 * (2.0 * a.w - 1.0), -1.0, 1.0) + b.xyz * f2 * 0.0085 * clamp(3.0 * (2.0 * b.w - 1.0), -1.0, 1.0)) * k;
    ao = 1.0 - min(k, 1.0) * (0.30 * smoothstep(0.30, 1.0, ra) + 0.14 * smoothstep(0.4, 1.0, rb));
    let w = p * 1570.0;                                                 // the weave, a 4 mm twill: only close up
    g += vec3f(cos(w.x + w.y), cos(w.y - w.z), cos(w.z + w.x)) * 0.10 * clamp(1.0 - px / 0.0010, 0.0, 1.0) * k;
    grain = ra;
  } else if (m == 2) {
    let a = noised(p * vec3f(95.0, 9.0, 95.0));
    g = a.xyz * vec3f(1.0, 0.1, 1.0) * 0.28 * k * clamp(1.6 - px / 0.004, 0.25, 1.0);
    grain = a.w; ao = mix(1.0, 0.7 + 0.6 * a.w, 0.6 * k);
  } else if (m == 3) {
    let a = noised(p * vec3f(300.0, 6.0, 300.0)); let b = noised(p * vec3f(5.0, 5.0, 2.2) + 11.0);
    g = a.xyz * vec3f(0.03, 0.0, 0.03) * clamp(1.0 - px / 0.003, 0.0, 1.0) + b.xyz * 0.16;   // brushed, and a face never quite flat
    grain = a.w;
  } else if (m == 4 || m == 7) {
    let a = noised(p * 60.0);
    g = a.xyz * 0.09 * k * clamp(1.5 - px / 0.006, 0.0, 1.0);
    grain = a.w;
  }
  var gw = mm * g; gw -= n0 * dot(gw, n0);
  let up = mm * vec3f(0.0, 1.0, 0.0);
  return Surf(normalize(n0 - gw), ao, normalize(up - n0 * dot(up, n0) + vec3f(1e-5)), grain);
}
// The hair's band of light: Kajiya-Kay along the strands, broken by the grain
fn strand(s: Surf, l: vec3f, v: vec3f, e: f32) -> f32 {
  let t = normalize(s.tan + s.n * (0.22 * (s.grain - 0.5) - 0.08));
  let th = dot(t, normalize(l + v));
  return pow(max(sqrt(max(1.0 - th * th, 0.0)), 0.0), e);
}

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
// Woven cloth, matte: the look of mix 2. Plastic is a smooth face with a smooth highlight, so there is neither: the light falls in three
// flat tones whose edges the threads break, folds are two faces that meet in a line, and the only shine is loose fibre at the rim.
fn cloth_matte(i: ToonV, n0: vec3f, v: vec3f, px: f32, key: f32) -> vec3f {
  let p = i.lp.xyz; let mm = mat3x3f(i.m0, i.m1, i.m2); let ln = n0 * mm; let an = abs(ln);
  let alb = i.col * i.tint.rgb; let dark = pow(1.0 - lum(alb), 6.0); let th = F.key.w;
  let f = vec3f(7.0, 0.8, 7.0); let f2 = vec3f(22.0, 3.0, 22.0);
  let a = noised(p * f + 3.0); let b = noised(p * f2 + 7.0); let q = noised(p * vec3f(5.0, 2.6, 5.0) + 21.0);
  let hang = 1.0 - smoothstep(0.35, 0.65, an.y);                           // (a face that lies flat has nothing to hang: the lines would close into rings)
  let k1 = crease(vec4f(a.xyz * f, a.w), hang * smoothstep(0.36, 0.68, q.w), 0.008, 0.040, px);
  let k2 = crease(vec4f(b.xyz * f2, b.w), hang * smoothstep(0.55, 0.82, 1.0 - q.w), 0.005, 0.014, px);
  var gw = mm * (k1.xyz * 0.62 + k2.xyz * 0.40); gw -= n0 * dot(gw, n0);
  let n = normalize(n0 - gw);
  // the threads run along the part and across it; slubs of 2 mm and of 6 mm, each set gone before it is smaller than a pixel
  var t = vec2f(p.y, select(p.x, p.z, an.x > an.z));
  if (an.y > max(an.x, an.z)) { t = p.zx; }
  let fine = (vn(t * vec2f(60.0, 520.0)) + vn(t * vec2f(520.0, 60.0)) - 1.0) * clamp(1.6 - px / 0.0011, 0.0, 1.0);
  let slub = (vn(t * vec2f(20.0, 165.0)) + vn(t * vec2f(165.0, 20.0)) - 1.0) * clamp(1.6 - px / 0.0040, 0.0, 1.0);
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

fn mix_char(i: ToonV, n0: vec3f, v: vec3f, px: f32) -> vec3f {
  let mode = F.mx.x; let m = i32(round(i.lp.w));
  let alb = i.col * i.tint.rgb; let L = F.key.xyz;
  let s = relief(m, i, n0, px, select(1.5, 0.75, mode < 1.5));
  let n = s.n; let ndv = max(dot(n, v), 0.0); let r = reflect(-v, n); let fr = 1.0 - ndv;
  let key = shadow(0, i.wpos, n0, select(1.4, 0.8, mode < 1.5));
  let moon = normalize(F.moon_dir.xyz + vec3f(0.0, 0.35, 0.0));
  let hl = dot(n, L) * 0.5 + 0.5;
  let th = F.key.w;
  let warm = alb * i.warm;
  let room = 1.0 - 0.85 * lum(alb);                                      // what a pale colour has left before it burns out
  // the drawn face: palette colours, the same light side as the skin around them
  if (m == 5) {
    let lit = smoothstep(th - 0.03, th + 0.03, dot(n0, L) * 0.5 + 0.5) * smoothstep(0.35, 0.65, key);
    return mix(i.shade + warm, alb, max(lit, 0.35));
  }
  var c = vec3f(0.0);
  let half2 = mode > 1.5 && mode < 2.5;
  if (half2 && (m <= 2 || m == 4 || m == 7)) {
    // 2: everything but steel and ice in flat tones, without a gloss of its own
    let hl0 = dot(n0, L) * 0.5 + 0.5; let sh = smoothstep(0.35, 0.65, key);
    if (m == 0) { c = cloth_matte(i, n0, v, px, key); }
    else if (m == 1) {
      let lit = smoothstep(th - 0.016, th + 0.016, hl0) * sh;              // two clean tones, a thin warm line where they meet
      c = mix(mix(i.shade, alb * vec3f(0.66, 0.46, 0.41), 0.6) + warm, alb, lit);
      c += alb * vec3f(0.06, -0.01, -0.03) * smoothstep(0.035, 0.0, abs(hl0 - th)) * sh;
    } else if (m != 2) {
      // leather, horn, porcelain: a fine grain, and one small hard glint
      let g = noised(i.lp.xyz * select(vec3f(38.0, 5.0, 38.0), vec3f(110.0), m == 4)).w;
      c = mix(i.shade + warm, alb * mix(0.88, 1.0, smoothstep(th + 0.17, th + 0.23, hl0)), smoothstep(th - 0.03, th + 0.03, hl0) * sh);
      c = c * (0.95 + 0.10 * g) + vec3f(0.06) * smoothstep(0.80, 0.95, ggx(n0, v, L, 0.32)) * sh;
    } else {
      let lit = smoothstep(th - 0.03, th + 0.03, hl) * sh;
      let g = noised(i.lp.xyz * vec3f(150.0, 8.0, 150.0)).w;               // locks: lighter and darker strands
      c = mix(i.shade + warm, alb, lit) * mix(1.0, 0.80 + 0.40 * g, clamp(1.6 - px / 0.004, 0.3, 1.0));
      let b = strand(s, L, v, 130.0) * (0.30 + 0.95 * g);
      c += (mix(alb, vec3f(lum(alb)), 0.25) * 0.20 + 0.026) * (0.75 * smoothstep(0.56, 0.66, b) + 0.25 * smoothstep(0.34, 0.50, b)) * mix(0.3, 1.0, lit);
    }
    var acc = Lit(vec3f(0.0), vec3f(0.0));
    let nq = i32(F.spec.z);
    for (var k = 0; k < nq; k++) { point_light(k, i.wpos, n0, v, 0.0, &acc); }
    return c + (alb + 0.01) * min(acc.dif, vec3f(2.0)) * 0.22;
  }
  if (mode < 1.5) {
    // 1: cel-led. Two flat tones as before; what the material does with light is added as flat, hard-edged shapes.
    let lit = smoothstep(th - F.toon.x, th + F.toon.x, hl) * smoothstep(0.4, 0.6, key);
    c = mix(i.shade + warm, alb, lit);
    if (m == 0) { c += room * room * (alb * 0.5 + haze() * 0.16) * smoothstep(0.70, 0.73, fr) * step(0.0, dot(n, moon) + 0.35); }
    if (m == 1) { c += alb * vec3f(0.07, -0.02, -0.03) * smoothstep(0.05, 0.0, abs(hl - th)); }
    if (m == 2) { c += (alb * 0.35 + 0.035) * smoothstep(0.66, 0.72, strand(s, L, v, 110.0) * (0.45 + 0.75 * s.grain)) * lit; }
    if (m == 3 || m == 6) {
      let e = lum(env(r, 0.18)); let base = alb;
      c = base * (0.6 + 0.4 * step(0.12, e)) + (base * 0.5 + vec3f(0.010, 0.013, 0.022)) * step(0.24, e) + vec3f(0.85, 0.9, 1.0) * 0.5 * step(0.6, e);
    }
    if (m == 4 || m == 7) { c += vec3f(0.28) * smoothstep(0.5, 0.6, ggx(n, v, L, 0.35)); }
  } else {
    let lled = mode > 2.5;
    let wrap = select(0.0, 0.25, m == 1 || m == 2);
    let nl = clamp((dot(n, L) + wrap) / (1.0 + wrap), 0.0, 1.0);
    // the light on a designed ramp (2) or as it falls (3): skin and hair keep a painted edge in both
    let w = select(vec2f(0.24, 0.045), vec2f(0.42, 0.12), lled);
    let soft = select(w.x, w.y, m == 1 || m == 2);
    var ramp = smoothstep(th - soft, th + soft, hl) * key;
    let amb = mix(F.amb_ground.rgb, F.amb_sky.rgb, n.y * 0.5 + 0.5);
    var shade = select(i.shade, alb * (amb * 0.75 + vec3f(0.055, 0.06, 0.085)), lled);
    if (m == 1) { shade = mix(shade, alb * vec3f(0.62, 0.43, 0.38), select(0.6, 0.75, lled)); }   // skin glows a little in its own shadow
    var sun = vec3f(1.0);
    if (lled) { sun = vec3f(0.92, 0.94, 1.0) * (0.55 + 0.5 * nl); } else if (m == 0) { sun = vec3f(0.74 + 0.30 * nl); }
    c = mix(shade * s.ao + warm, alb * sun * mix(1.0, s.ao, 0.6), ramp);
    if (m == 1) { c += alb * vec3f(0.10, 0.0, -0.02) * smoothstep(0.10, 0.0, abs(hl - th + 0.02)) * mix(0.5, 1.0, key); }   // the blood under the skin
    var spec = vec3f(0.0);
    var f0 = 0.04; var rough = 0.55;
    if (m == 0) {
      // cloth: no gloss, but its fibres catch the light at the edge
      let sheen = pow(fr, 3.5);
      spec = (alb * 0.6 + haze() * 0.5) * sheen * room * (0.35 + 0.9 * max(dot(n, moon) * 0.5 + 0.5, 0.0)) * s.ao;
      spec += vec3f(0.018) * ggx(n, v, L, 0.6) * key;
    } else if (m == 1) {
      spec = vec3f(0.014) * ggx(n, v, L, 0.45) * key + alb * F.moon_col.rgb * 0.22 * pow(fr, 4.0);
    } else if (m == 2) {
      let b = strand(s, L, v, 140.0) * (0.15 + 1.1 * s.grain) + 0.18 * strand(s, L, v, 24.0);
      spec = (mix(alb, vec3f(lum(alb)), 0.35) * 0.32 + 0.035) * b * mix(0.25, 1.0, ramp) + (alb * 0.5 + haze() * 0.5) * 0.5 * pow(fr, 3.0);
    } else if (m == 3) {
      // steel: its own colour only in what it mirrors
      let f = alb + 0.11 * (0.60 + 0.40 * alb / max(max(alb.r, alb.g), max(alb.b, 1e-3))); let fz = f + (1.0 - f) * pow(fr, 5.0);
      let rg = 0.24;
      c = f * 0.10; spec = fz * (env(r, rg) * (0.80 + 0.70 * s.grain) + ggx(n, v, L, rg) * 1.2 * key + F.moon_col.rgb * ggx(n, v, moon, rg) * 0.8);
    } else {
      if (m == 6) { f0 = 0.10; rough = 0.16; } else if (m == 7) { rough = 0.45; } else { rough = 0.52; }
      let fz = f0 + (1.0 - f0) * pow(fr, 5.0);
      spec = fz * env(r, rough) * select(0.4, 1.0, m == 6) + vec3f(f0 * select(2.5, 6.0, m == 6)) * ggx(n, v, L, rough) * key;
      if (m == 6) { c = mix(c, alb * vec3f(0.55, 0.75, 1.0), 0.35 * fr); }
    }
    // the moon behind: a rim of its light on everything but the drawn parts
    let back = pow(fr, 2.5) * smoothstep(-0.1, 0.6, dot(n, moon)) * shadow(1, i.wpos, n0, 1.0);
    spec += (alb * 0.55 + 0.045) * F.moon_col.rgb * back * select(0.55, 1.0, lled);
    c += spec * select(room, 1.0, m == 3);
    // fires and flashes light the body itself
    var acc = Lit(vec3f(0.0), vec3f(0.0));
    let nq = i32(F.spec.z);
    for (var k = 0; k < nq; k++) { point_light(k, i.wpos, n, v, select(0.0, 1.0, m != 1), &acc); }
    c += alb * min(acc.dif, vec3f(2.0)) * select(0.22, 0.4, lled) + min(acc.spc, vec3f(1.0)) * select(0.05, 0.5, m == 3);
  }
  return c;
}

fn mix_stage(i: ToonV, n0: vec3f, v: vec3f, px: f32) -> vec3f {
  let mode = F.mx.x; let p = i.wpos; let alb0 = i.col * i.tint.rgb;
  let floorish = smoothstep(0.7, 0.95, n0.y);
  let k = select(0.55, 1.0, mode > 2.5) * step(1.5, mode);
  // stone: broad stains, a fine grain that fades with distance
  let a = noised(p * 0.55); let b = noised(p * 3.1 + 5.0); let g = noised(p * 34.0);
  // paving: courses of 1.3 m, slabs of 2.6 m laid in bond, each a little lighter or darker, a joint between
  let row = floor(p.z / 1.3); let u = vec2f(p.x / 2.6 + 0.5 * (row - 2.0 * floor(row * 0.5)), p.z / 1.3); let cell = floor(u);
  let e = (0.5 - abs(u - cell - 0.5)) * vec2f(2.6, 1.3) + 0.012 * (b.w - 0.5);
  let joint = floorish * (1.0 - smoothstep(0.008, 0.02 + px, min(e.x, e.y))) * clamp(1.25 - px / 0.05, 0.0, 1.0);
  let slab = (hash1(vec3f(cell, 3.0)) - 0.5) * floorish;
  let near = clamp(1.4 - px / 0.02, 0.0, 1.0);
  let damp = smoothstep(0.45, 0.75, a.w * 0.65 + b.w * 0.35) * floorish;
  let alb = alb0 * (1.0 + k * (0.34 * (a.w - 0.5) + 0.26 * (b.w - 0.5) + 0.30 * (g.w - 0.5) * near + 0.20 * slab)) * (1.0 - 0.30 * k * damp) * (1.0 - 0.5 * k * joint);
  var gr = b.xyz * 0.012 + g.xyz * 0.10 * near; gr -= n0 * dot(gr, n0);
  let n = normalize(n0 - gr * k * (1.0 - 0.75 * damp));
  let sun = shadow(1, p, n0, select(2.2, 1.0, mode < 1.5));
  let L = F.moon_dir.xyz; let ls = F.sdir.xyz;
  let lit0 = smoothstep(0.5 - F.toon.x, 0.5 + F.toon.x, dot(n0, L) * 0.5 + 0.5);
  var c = mix(mix(i.shade, alb0, F.shd.w), alb, lit0);
  if (mode < 1.5) {
    c *= mix(0.34, 1.0, smoothstep(0.4, 0.6, sun));
    var acc = Lit(i.dif, vec3f(0.0));
    let np = min(i32(F.spec.w), i32(F.spec.z));
    for (var q = 0; q < np; q++) { point_light(q, p, n0, v, 0.0, &acc); }
    let pi = lum(acc.dif);
    return c + alb0 * (acc.dif / max(pi, 1e-3)) * floor(min(pi, 1.0) * 2.0 + 0.35) * 0.5 * F.toon.w;
  }
  let lled = mode > 2.5;
  let amb = mix(F.amb_ground.rgb, F.amb_sky.rgb, n.y * 0.5 + 0.5);
  let wash = 0.62 + 0.38 * smoothstep(-0.2, 0.9, dot(n, ls));
  c = select(c * wash, alb * (amb * 0.8 + 0.12 + 1.05 * max(dot(n, ls), 0.0)), lled);
  c *= mix(select(0.36, 0.26, lled), 1.0, sun);
  let fr = pow(1.0 - max(dot(n, v), 0.0), 5.0);
  let rough = mix(0.70, 0.36, damp);
  let f = 0.04 + 0.96 * fr * (1.0 - 0.6 * rough);
  c += f * env(reflect(-v, n), rough) * k * mix(0.5, 1.0, damp) * mix(0.6, 1.0, sun);
  c += F.moon_col.rgb * ggx(n, v, normalize(L + vec3f(0.0, 0.05, 0.0)), max(rough, 0.3)) * 0.10 * k * sun;
  var acc = Lit(i.dif, vec3f(0.0));
  let nq = i32(F.spec.z);
  for (var q = 0; q < nq; q++) { point_light(q, p, n, v, 1.0, &acc); }
  return c + alb * acc.dif * F.toon.w * 1.1 + acc.spc * mix(0.03, 0.16, damp) * k;
}
