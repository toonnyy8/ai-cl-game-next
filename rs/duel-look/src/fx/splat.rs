//! HF8 ink spatter and HF10 lasting stains (docs/duel/DUEL_HITFEEL.md §4). An unblocked hit flings brush splats along the hit
//! direction: toon shards in the particle pool (PAL_INK: a near-black body with its white edge; on a counter every third one
//! PAL_BLOOD, the counter red). Each splat's landing is solved when it is flung: one that reaches the floor within its life dies
//! there and leaves a small stain born at that moment. Hits of 60 damage or more leave a stain by damage. The stains are one pool
//! of `STAIN_N` a round (in `StageFx`, cleared with the marks), drawn as flat rimmed ink blobs and rays into the toon batch; once it is full, the
//! oldest `FADE_RANKS` erode by their age rank before they are overwritten. Cosmetic only: `CosRng`, never the sim stream.
use super::shapes::{f_clamp, ground_seg, hash01, toon_a, PAL_BLOOD, PAL_INK, INK};

/// The ink-stamp lane's pk bits above INK (fx-toon-io.wgsl PK_HI): MUL, a wash multiplied onto the floor (T8, RP_FXT_M: the stains);
/// DROP, a flying splat's shard drawn as a teardrop, its round head leading.
pub const MUL: f32 = 1024.0;
pub const DROP: f32 = 2048.0;
use super::{vtx, Ctx, Em, Mode, P_T_SHARD};
use duel_sim::math::{f_abs, f_cos, f_max, f_min, f_sin, f_sqrt};

/// The stain pool's size (one round's) and stride: x z r born pal ux uz alpha.
pub const STAIN_N: usize = 32;
const STAIN_STRIDE: usize = 8; // + the eased alpha
const A_IN: f32 = 1.0 / 0.15; // alpha per second: fade in over 0.15 s
const A_OUT: f32 = 1.0 / 0.4; // fade down over 0.4 s
/// How many of the oldest stains erode once the pool is full.
const FADE_RANKS: usize = 6;
/// ponytail: the splats' gravity (m/s²) and the cone axis' dip below the horizon (rad, 20°) are constants, not knobs: they make a
/// splat flung from chest height land inside its 0.25-0.4 s life (`most_splats_land`). Retune them with that test.
const GRAV: f32 = 18.0;
const DIP: f32 = 0.35;
/// The plaza's radius: no stain outside it (as STAGE-MARK).
const PLAZA_R: f32 = 14.5;

/// The HF8 / HF10 knobs (tuning.json `*HF-SPLAT-…*`, `*HF-STAIN-…*`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplatKnobs {
    /// Splats for a light, a heavy, a breaker-or-counter hit.
    pub n: [usize; 3],
    /// The cone's full angle (degrees).
    pub cone: f32,
    /// Speed (m/s) and life (s) ranges.
    pub speed: [f32; 2],
    pub life: [f32; 2],
    /// A hit stain: the damage range mapped onto the radius range (no stain under the first damage).
    pub stain_dmg: [f32; 2],
    pub stain_r: [f32; 2],
    /// A landed splat's stain radius range.
    pub splat_r: [f32; 2],
    /// STYLE_INKWASH §4 (「變大加疊色混合」): `*INK-STAMP-STAIN-R*` x every stain's drawn size (blob and rays), so the bleed and the
    /// drying read at the battle camera (the pool's radii, `stain_r`, stay the HF10 knobs').
    pub stain_scale: f32,
}

impl SplatKnobs {
    pub fn new(d: &duel_data::Data) -> SplatKnobs {
        let arr = |k: &str| d.tuning[k].as_array().unwrap_or_else(|| panic!("tuning {k}"));
        let f = |k: &str| d.tuning[k].as_f64().unwrap_or_else(|| panic!("tuning {k}")) as f32;
        let pair = |k: &str| {
            let a = arr(k);
            [0, 1].map(|i| a[i].as_f64().unwrap_or_else(|| panic!("tuning {k}")) as f32)
        };
        let n = arr("*HF-SPLAT-N*");
        SplatKnobs {
            n: [0, 1, 2].map(|i| n[i].as_u64().expect("tuning *HF-SPLAT-N*") as usize),
            cone: f("*HF-SPLAT-CONE*"),
            speed: pair("*HF-SPLAT-SPEED*"),
            life: pair("*HF-SPLAT-LIFE*"),
            stain_dmg: pair("*HF-STAIN-DMG*"),
            stain_r: pair("*HF-STAIN-R*"),
            splat_r: pair("*HF-STAIN-SPLAT-R*"),
            stain_scale: f("*INK-STAMP-STAIN-R*"),
        }
    }
}

/// The stain pool: a ring of `STAIN_N`, `n` stains added this round.
pub struct Stains {
    s: [f32; STAIN_N * STAIN_STRIDE],
    n: usize,
    /// The fx clock of the last `ease` (negative: none yet this round).
    last: f32,
}

impl Default for Stains {
    fn default() -> Self {
        Stains { s: [0.0; STAIN_N * STAIN_STRIDE], n: 0, last: -1.0 }
    }
}

impl Stains {
    /// A new round: no stains.
    pub fn clear(&mut self) {
        self.n = 0;
        self.last = -1.0;
    }
    /// The stains alive.
    pub fn live(&self) -> usize {
        self.n.min(STAIN_N)
    }
    /// A stain of radius R at (x z), shown from BORN (fx clock), PAL its palette, (ux uz) the unit direction it is drawn out along;
    /// inside the plaza only. When full it overwrites the oldest.
    #[allow(clippy::too_many_arguments)]
    pub fn add(&mut self, x: f32, z: f32, r: f32, born: f32, pal: f32, ux: f32, uz: f32) {
        if x * x + z * z < PLAZA_R * PLAZA_R {
            let o = (self.n % STAIN_N) * STAIN_STRIDE;
            self.s[o..o + STAIN_STRIDE].copy_from_slice(&[x, z, r, born, pal, ux, uz, 0.0]);
            self.n += 1;
        }
    }
    /// Slot I's alpha target: 1, or once the pool is full, the oldest `FADE_RANKS` eroding by their age rank (0 the oldest: gone).
    pub fn fade(&self, i: usize) -> f32 {
        if self.n < STAIN_N {
            return 1.0;
        }
        let rank = (i + STAIN_N - self.n % STAIN_N) % STAIN_N;
        if rank < FADE_RANKS { rank as f32 / FADE_RANKS as f32 } else { 1.0 }
    }
}

impl Stains {
    /// Ease every live stain's alpha toward its `fade` target on the fx clock TM (up in 0.15 s, down in 0.4 s); one not born yet
    /// stays 0. Call once a frame, before drawing.
    pub fn ease(&mut self, tm: f32) {
        let dt = if self.last < 0.0 { 0.0 } else { (tm - self.last).clamp(0.0, 0.1) };
        self.last = tm;
        for i in 0..self.live() {
            let (t, a) = (self.fade(i), self.s[i * STAIN_STRIDE + 7]);
            if tm < self.s[i * STAIN_STRIDE + 3] {
                continue;
            }
            self.s[i * STAIN_STRIDE + 7] = if a < t { (a + A_IN * dt).min(t) } else { (a - A_OUT * dt).max(t) };
        }
    }
}

/// How many splats a hit of LOOK (`show_hit`'s look) flings.
pub fn count(look: &str, k: &SplatKnobs) -> usize {
    match look {
        "cut" => k.n[0],
        "breaker" | "counter" => k.n[2],
        _ => k.n[1],
    }
}

/// A hit stain's radius for DMG (a breaker always leaves one), or none.
pub fn stain_r(dmg: i64, breaker: bool, k: &SplatKnobs) -> Option<f32> {
    let (d0, d1) = (k.stain_dmg[0], k.stain_dmg[1]);
    let d = dmg as f32;
    (d >= d0 || breaker).then(|| k.stain_r[0] + (k.stain_r[1] - k.stain_r[0]) * f_clamp((d - d0) / (d1 - d0), 0.0, 1.0))
}

/// The seconds until a splat at height Y0 rising at VY under gravity G reaches the floor (y 0.03, the particles' floor).
pub fn land_t(y0: f32, vy: f32, g: f32) -> f32 {
    (vy + f_sqrt(vy * vy + 2.0 * g * f_max(0.0, y0 - 0.03))) / g
}

/// One splat's launch: the velocity in the cone round the hit direction (dx dz) from three uniform draws (yaw, pitch, speed).
fn launch(dx: f32, dz: f32, u: [f32; 3], k: &SplatKnobs) -> [f32; 3] {
    let half = 0.5 * k.cone * 0.017453292;
    let yaw = half * (2.0 * u[0] - 1.0);
    let pitch = half * (2.0 * u[1] - 1.0) - DIP;
    let sp = k.speed[0] + (k.speed[1] - k.speed[0]) * u[2];
    let (cy, sy, cp) = (f_cos(yaw), f_sin(yaw), sp * f_cos(pitch));
    [cp * (dx * cy - dz * sy), sp * f_sin(pitch), cp * (dx * sy + dz * cy)]
}

/// HF8 + HF10 for a hit at (x y z) along (dx dz): the splats (LOOK picks the count; a counter's every third red) and the hit's stain
/// (DMG; a fire hit's scorch, still made by `show_hit`, is its stain).
#[allow(clippy::too_many_arguments)]
pub fn on_hit(c: &mut Em, x: f32, y: f32, z: f32, dx: f32, dz: f32, look: &str, dmg: i64) {
    let k = c.fx.knobs.splat;
    let red = look == "counter";
    for i in 0..count(look, &k) {
        let u = [c.rnd(), c.rnd(), c.rnd()];
        let v = launch(dx, dz, u, &k);
        let life = c.rr(k.life[0], k.life[1]);
        let (size, wob) = (c.rr(0.2, 0.32), c.rr(0.3, 0.45));
        let pal = if red && i % 3 == 0 { PAL_BLOOD } else { PAL_INK };
        let t = land_t(y, v[1], GRAV);
        let lands = t <= life;
        // (STYLE_INKWASH: the splat in flight is an ink-wash teardrop, DROP + INK + its palette; the stain keeps the bare palette)
        c.fx.emit_a(P_T_SHARD, x, y, z, v[0], v[1], v[2], if lands { t } else { life }, size, GRAV, wob, 0.0, 0.0, DROP + INK + pal);
        if lands {
            let r = c.rr(k.splat_r[0], k.splat_r[1]);
            let l = f_max(1e-4, f_sqrt(v[0] * v[0] + v[2] * v[2]));
            c.fx.stage.stains.add(x + t * v[0], z + t * v[2], r, c.clock + t, pal, v[0] / l, v[2] / l);
        }
    }
    if look != "fire"
        && let Some(r) = stain_r(dmg, look == "breaker", &k)
    {
        c.fx.stage.stains.add(x, z, r, c.clock, PAL_INK, dx, dz);
    }
}

/// STYLE_INKWASH §4 (the user, 2026-12-14: 「疊到一定深度就停」): piled stains stop darkening at a mid grey. A stain's overlap
/// tier t (pk + 32 t, its MUL shape's free glass / flame bits) says it lies under at most `TIER_N[t]` stains anywhere, and
/// fs_fx_toon_m lifts its multiply into [STAIN_CAP^(1 / TIER_N[t]), 1] (fx-toon.frag.wgsl; STAIN_CAP 0.5 the knob), so any pixel
/// under m stains, each counting at least m, multiplies the floor by at least STAIN_CAP: never black.
pub const TIER_N: [usize; 8] = [1, 2, 3, 4, 6, 9, 16, 32];
/// A drawn stain's reach in its drawn radius x `*INK-STAIN-SHAPE*`[0]: its blob's (x 1.25 the largest point, x 1.5 stretched).
/// ponytail: the blob only, not the rays (up to 2.45 radii): counting the rays' reach made every stain in a fight's pile a neighbour
/// of every other and washed them all out; a thin ray crossing a stain it does not count can still go under the cap (about 0.25).
const REACH: f32 = 1.875;

/// The smallest tier whose count covers N stains.
pub fn stain_tier(n: usize) -> usize {
    TIER_N.iter().position(|&t| t >= n).unwrap_or(TIER_N.len() - 1)
}

/// The overlap tier of each of the N stains at (x z) with reach R (`None`: not drawn): the count of drawn stains whose reach
/// meets its own, itself included.
pub fn overlap_tiers(st: &[Option<[f32; 3]>; STAIN_N], n: usize) -> [usize; STAIN_N] {
    let mut t = [0; STAIN_N];
    for i in 0..n {
        let Some([xi, zi, ri]) = st[i] else { continue };
        let m = (0..n).filter(|&j| st[j].is_some_and(|[xj, zj, rj]| (xi - xj) * (xi - xj) + (zi - zj) * (zi - zj) < (ri + rj) * (ri + rj))).count();
        t[i] = stain_tier(m);
    }
    t
}

/// The stains, under the stage's marks (y 0.006-0.014): an ink-wash blob drawn out along the stain's direction, and tapering ink
/// rays from its edge, longest along the direction, all multiplied onto the floor (MUL, T8: overlaps darken like glazes, a pale wash
/// darkens the stone without a halo). A stain's alpha eases (`Stains::ease`) from 0 at its birth and is its presence (the shape
/// erodes as it fades: coverage, so it holds under the multiply); one not born yet (a splat still flying) is not drawn.
#[allow(clippy::approx_constant)] // 6.2831855 as the other toon shapes write it
pub fn draw_stains(c: &mut Ctx) {
    let tm = c.clock;
    c.fx.stage.stains.ease(tm);
    let (live, reach) = (c.fx.stage.stains.live(), REACH * c.fx.knobs.ink_stain[0] * c.fx.knobs.splat.stain_scale);
    let mut at = [None; STAIN_N];
    for (i, a) in at.iter_mut().enumerate().take(live) {
        let v = &c.fx.stage.stains.s[i * STAIN_STRIDE..];
        if tm >= v[3] && v[7] > 0.001 {
            *a = Some([v[0], v[1], reach * v[2]]);
        }
    }
    let tiers = overlap_tiers(&at, live);
    for (i, &tier) in tiers.iter().enumerate().take(live) {
        let o = i * STAIN_STRIDE;
        let v: [f32; STAIN_STRIDE] = c.fx.stage.stains.s[o..o + STAIN_STRIDE].try_into().unwrap();
        let (x, z, r0, born, pal, ux, uz, alpha) = (v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7]);
        let r = r0 * c.fx.knobs.splat.stain_scale; // (the rays keep the pool radius' width: wider read as planks)
        if tm < born || alpha <= 0.001 {
            continue;
        }
        // STYLE_INKWASH: the ink lands as a small dark blot and bleeds out to its size along sqrt(t) (T3: the quad is drawn at the
        // final size, the presence grows), then dries over `*INK-STAIN-DRY*` s (the load in the heat lane: the interior lightens
        // toward 淡 and the pooled rim widens)
        let (age, [k0, tb], dry, [br, rw, h0, g0, h1, g1]) = (tm - born, c.fx.knobs.ink_bleed, c.fx.knobs.ink_dry, c.fx.knobs.ink_stain);
        let grow = k0 + (1.0 - k0) * f_sqrt(f_min(1.0, age / tb));
        let (k, load) = (0.98 * alpha * grow, 1.0 - f_min(1.0, age / dry));
        let (sd, y, pal) = (3.7 * x + 1.3 * z + 0.37, 0.006 + 0.0011 * (i % 8) as f32, MUL + INK + pal + 32.0 * tier as f32);
        ground_blob(c, x, y, z, br * r, ux, uz, f_abs(sd), load, toon_a(pal, k)); // (a seed < 0 would read as a stroke)
        let rays = if r < 0.3 { 3 } else { 6 };
        let step = 6.2831855 / rays as f32;
        for j in 0..rays {
            let fj = j as f32;
            let a = step * fj + 0.7 * step * (hash01(fj, sd) - 0.5);
            let (ca, sa) = (f_cos(a), f_sin(a));
            let l = r * (0.7 + 0.6 * hash01(fj + 9.0, sd)) * (1.0 + 0.8 * f_max(0.0, ca * ux + sa * uz));
            let w = r0 * (0.16 + 0.08 * hash01(fj + 3.0, sd));
            let (x0, z0) = (x + 0.55 * r * ca, z + 0.55 * r * sa);
            ground_seg(c, x0, z0, x + l * ca, z + l * sa, y - 0.0005, rw * w, h0 + g0 * load, h1 + g1 * load, sd + fj, 0.14, toon_a(pal, k));
        }
    }
}

/// A flat irregular ink blob on the floor at Y: a fan of `BLOB_N` triangles, uv 0 at the centre and the unit direction on the
/// outline (the ink-wash disc field |uv|; the heat lane carries LOAD), radius R x 0.75-1.25 per point, stretched up to x 1.5 along
/// (ux uz).
const BLOB_N: usize = 10;
#[allow(clippy::too_many_arguments, clippy::approx_constant)]
fn ground_blob(c: &mut Ctx, x: f32, y: f32, z: f32, r: f32, ux: f32, uz: f32, sd: f32, load: f32, pk: f32) {
    let Some(v) = c.verts(Mode::Toon, 3 * BLOB_N) else { return };
    let step = 6.2831855 / BLOB_N as f32;
    let pt = |j: usize| {
        let (fj, a) = (j as f32, step * j as f32);
        let (ca, sa) = (f_cos(a), f_sin(a));
        let l = r * (0.75 + 0.5 * hash01(fj + 31.0, sd)) * (1.0 + 0.5 * f_max(0.0, ca * ux + sa * uz));
        (x + l * ca, z + l * sa, ca, sa)
    };
    let mut p = pt(0);
    for j in 1..=BLOB_N {
        let q = pt(j % BLOB_N);
        vtx(v, x, y, z, 0.0, 0.0, load, sd, 0.18, pk);
        vtx(v, p.0, y, p.1, p.2, p.3, load, sd, 0.18, pk);
        vtx(v, q.0, y, q.1, q.2, q.3, load, sd, 0.18, pk);
        p = q;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn knobs() -> SplatKnobs {
        SplatKnobs::new(&duel_data::Data::embedded())
    }

    /// 「疊到一定深度就停」: on random piles of 32 stains, every floor point lies under stains whose tiers' shares 1 / TIER_N sum to
    /// at most 1, so the product of their lifted multiplies (each at least CAP^(1 / TIER_N)) stays at least CAP.
    #[test]
    fn piled_stains_stop_at_the_cap() {
        let mut rng = crate::rng::CosRng::default();
        for _ in 0..50 {
            let mut at = [None; STAIN_N];
            for a in at.iter_mut() {
                *a = Some([3.0 * rng.rnd01() - 1.5, 3.0 * rng.rnd01() - 1.5, 0.3 + 1.5 * rng.rnd01()]);
            }
            let t = overlap_tiers(&at, STAIN_N);
            for gx in 0..40 {
                for gz in 0..40 {
                    let (px, pz) = (0.1 * gx as f32 - 2.0, 0.1 * gz as f32 - 2.0);
                    let share: f32 = (0..STAIN_N)
                        .filter(|&i| at[i].is_some_and(|[x, z, r]| (px - x) * (px - x) + (pz - z) * (pz - z) < r * r))
                        .map(|i| 1.0 / TIER_N[t[i]] as f32)
                        .sum();
                    assert!(share <= 1.0 + 1e-5, "share {share} at ({px}, {pz})");
                }
            }
        }
        assert_eq!([1, 2, 5, 9, 10, 32].map(stain_tier), [0, 1, 4, 5, 6, 7]);
    }

    #[test]
    fn counts_by_look() {
        let k = knobs();
        assert_eq!(k.n, [3, 6, 9]);
        assert_eq!([count("cut", &k), count("heavy", &k), count("fire", &k), count("breaker", &k), count("counter", &k)], [3, 6, 6, 9, 9]);
    }

    #[test]
    fn stain_radius_by_damage() {
        let k = knobs();
        assert_eq!(stain_r(59, false, &k), None);
        assert_eq!(stain_r(60, false, &k), Some(0.35));
        assert_eq!(stain_r(300, false, &k), Some(0.9));
        assert_eq!(stain_r(900, false, &k), Some(0.9));
        assert_eq!(stain_r(20, true, &k), Some(0.35)); // a breaker always stains
        let mid = stain_r(180, false, &k).unwrap();
        assert!(mid > 0.35 && mid < 0.9);
    }

    /// A splat flung from chest height (1.1 m) in the cone at the shipped speeds lands inside its life most of the time, so most of
    /// them leave a stain; and every launch stays inside the cone's half angle round the hit direction.
    #[test]
    fn most_splats_land() {
        let k = knobs();
        let mut rng = crate::rng::CosRng::default();
        let (mut landed, n) = (0, 2000);
        for _ in 0..n {
            let u = [rng.rnd01(), rng.rnd01(), rng.rnd01()];
            let v = launch(0.6, 0.8, u, &k);
            let h = f_sqrt(v[0] * v[0] + v[2] * v[2]);
            let along = (0.6 * v[0] + 0.8 * v[2]) / h;
            assert!(along >= f_cos(0.5 * k.cone * 0.017453292) - 1e-4, "outside the cone: {v:?}");
            let life = k.life[0] + (k.life[1] - k.life[0]) * rng.rnd01();
            landed += (land_t(1.1, v[1], GRAV) <= life) as usize;
        }
        assert!(landed * 10 >= n * 7, "{landed} of {n} landed");
    }

    /// A counter at chest height flings 9 splats, every third counter red (PAL_BLOOD in the shard's palette lane), the rest ink; the
    /// ones that land and the hit's own stain (180 damage) go to the pool, born when they land; a cut flings 3 and leaves no stain
    /// under 60 damage; a fire hit's stain is its scorch (none here).
    #[test]
    fn a_counter_flings_nine_a_third_red() {
        let d = duel_data::Data::embedded();
        let mut fx = super::super::FxState::new(&d);
        let mut cos = crate::rng::CosRng::default();
        let pal_of = |fx: &super::super::FxState, pal: f32| {
            (0..super::super::PMAX).filter(|&i| fx.parts[i * super::super::PSTRIDE + 6] > 0.0 && fx.parts[i * super::super::PSTRIDE + 14] == pal).count()
        };
        on_hit(&mut Em { cos: &mut cos, fx: &mut fx, clock: 5.0 }, 0.0, 1.1, 0.0, 1.0, 0.0, "counter", 180);
        assert_eq!((pal_of(&fx, DROP + INK + PAL_BLOOD), pal_of(&fx, DROP + INK + PAL_INK)), (3, 6));
        let st = &fx.stage.stains;
        let n = st.live();
        assert!((2..=10).contains(&n), "{n} stains");
        let last = (n - 1) * STAIN_STRIDE;
        assert_eq!((st.s[last + 2], st.s[last + 3]), (stain_r(180, false, &fx.knobs.splat).unwrap(), 5.0)); // the hit's stain, born now
        assert!((0..n - 1).all(|i| st.s[i * STAIN_STRIDE + 3] > 5.0 && st.s[i * STAIN_STRIDE] > 0.0), "splat stains land ahead, later");
        fx.clear();
        fx.stage.clear_marks();
        on_hit(&mut Em { cos: &mut cos, fx: &mut fx, clock: 6.0 }, 0.0, 1.1, 0.0, 1.0, 0.0, "cut", 32);
        assert_eq!((pal_of(&fx, DROP + INK + PAL_BLOOD), pal_of(&fx, DROP + INK + PAL_INK)), (0, 3));
        assert!(fx.stage.stains.live() <= 3);
        fx.stage.clear_marks();
        on_hit(&mut Em { cos: &mut cos, fx: &mut fx, clock: 7.0 }, 0.0, 4.0, 0.0, 1.0, 0.0, "fire", 200);
        assert_eq!(fx.stage.stains.live(), 0, "no ink stain for fire; from 4 m up no splat lands in its 0.4 s");
    }

    #[test]
    fn land_time_matches_the_fall() {
        // from rest at 1.1 m: sqrt(2 x 1.07 / 18)
        assert!((land_t(1.1, 0.0, 18.0) - f_sqrt(2.0 * 1.07 / 18.0)).abs() < 1e-6);
        assert!(land_t(1.1, -2.0, 18.0) < land_t(1.1, 2.0, 18.0));
        assert_eq!(land_t(0.0, 0.0, 18.0), 0.0);
    }

    #[test]
    fn the_pool_keeps_32_and_fades_the_oldest() {
        let mut s = Stains::default();
        for i in 0..31 {
            s.add(i as f32 * 0.1, 0.0, 0.2, 0.0, PAL_INK, 1.0, 0.0);
        }
        assert_eq!(s.live(), 31);
        assert!((0..31).all(|i| s.fade(i) == 1.0), "not full: nothing fades");
        s.add(5.0, 0.0, 0.2, 0.0, PAL_INK, 1.0, 0.0);
        assert_eq!((s.live(), s.fade(0), s.fade(31)), (32, 0.0, 1.0)); // full: slot 0 the oldest
        for _ in 0..5 {
            s.add(6.0, 0.0, 0.2, 0.0, PAL_INK, 1.0, 0.0);
        }
        assert_eq!(s.live(), 32);
        assert_eq!((s.fade(5), s.fade(10), s.fade(4)), (0.0, 5.0 / 6.0, 1.0)); // slots 0-4 overwritten: 5 is the oldest
        s.add(20.0, 0.0, 0.5, 0.0, PAL_INK, 1.0, 0.0); // outside the plaza
        assert_eq!(s.n, 37);
        s.clear();
        assert_eq!(s.live(), 0);
    }

    #[test]
    fn a_new_stain_fades_in_and_the_33rd_does_not_pop() {
        let mut s = Stains::default();
        s.add(1.0, 0.0, 0.2, 0.0, PAL_INK, 1.0, 0.0);
        s.ease(0.0);
        assert_eq!(s.s[7], 0.0);
        s.ease(0.05);
        assert!(s.s[7] > 0.0 && s.s[7] < 1.0, "rising: {}", s.s[7]);
        let mut t = 0.05;
        for i in 1..31 {
            s.add(i as f32 * 0.1, 1.0, 0.2, 0.0, PAL_INK, 1.0, 0.0);
        }
        while t < 1.0 {
            t += 1.0 / 60.0;
            s.ease(t);
        }
        assert!((0..31).all(|i| s.s[i * STAIN_STRIDE + 7] == 1.0));
        s.add(2.0, 2.0, 0.2, 0.0, PAL_INK, 1.0, 0.0); // the 32nd: the pool is full, the oldest six start to erode
        let before: Vec<f32> = (0..31).map(|i| s.s[i * STAIN_STRIDE + 7]).collect();
        t += 1.0 / 60.0;
        s.ease(t);
        for (k, b) in before.iter().enumerate() {
            let a = s.s[k * STAIN_STRIDE + 7];
            assert!((b - a).abs() <= A_OUT / 60.0 + 1e-5, "slot {k} popped {b} -> {a}");
        }
        assert!(s.s[31 * STAIN_STRIDE + 7] <= A_IN / 60.0 + 1e-5, "the new stain starts from 0");
    }
}
