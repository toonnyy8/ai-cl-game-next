//! port: duel/lisp/yama.lisp — his state component YSS (`Yss`, `Match.yss`) and his pure rules (lines 402-494, 767-771): plain functions
//! of their arguments, host-tested (tests/yamamoto.rs).
use crate::cl::{expt2, max_f32, min_f32, round_f32};
use crate::components::{Cls, Form};
use crate::ecs::Entity;
use crate::knobs::Knobs;
use crate::math::{fwd_x, fwd_z, hypot};
use crate::state::Match;
use duel_data::{Data, Move};

/// port: yama.lisp DEFCOMPONENT YSS — Yamamoto's own state on his fighter entity, every slot in its order (the B line prints them so):
/// the NS segment that last spent (its start tick SEG-T, what it PAID, its damage X, whether a cancel gave it BACK), the start tick of the
/// move or segment that last gained heat (GAIN-T), the last cancel burn's tick (BURN-T), the Bankai's MARKS (bits 東 1 / 西 2 / 南 4), AS4
/// used since his last neutral, 西's GARB level.
#[derive(Clone, Debug, PartialEq)]
pub struct Yss {
    pub seg_t: i64,
    pub paid: f32,
    pub x: f32,
    pub back: bool,
    pub gain_t: i64,
    pub burn_t: i64,
    pub marks: i64,
    pub as4: bool,
    pub garb: i64,
}

impl Default for Yss {
    /// MAKE-YSS's slot defaults.
    fn default() -> Yss {
        Yss { seg_t: -1, paid: 0.0, x: 1.0, back: false, gain_t: -1, burn_t: -1, marks: 0, as4: false, garb: 0 }
    }
}

/// port: YS — E's YSS, attached on the first call (a new match's fighter gets a fresh one; the B line shows it from then on).
pub fn ys(m: &mut Match, e: Entity) -> &mut Yss {
    if !m.yss.has(e) {
        m.yss.insert(e, Yss::default());
    }
    m.yss.get_mut(e).unwrap()
}

/// port: the YSS reader — E's YSS if attached, without attaching it.
pub fn yss(m: &Match, e: Entity) -> Option<&Yss> {
    m.yss.get(e)
}

/// port: YA-BEARING-POINT — where his fire lands at the victim's bearing: from (PX PZ) toward (QX QZ), at the victim's distance clamped
/// to NEAR .. FAR m, kept inside the arena.
pub fn bearing_point(k: &Knobs, px: f32, pz: f32, qx: f32, qz: f32, near: f32, far: f32) -> (f32, f32) {
    let (dx, dz) = (qx - px, qz - pz);
    let d = hypot(dx, dz);
    let r = max_f32(near, min_f32(far, d));
    let (ux, uz) = if d > 1e-4 { (dx / d, dz / d) } else { (0.0, 1.0) };
    crate::rules::clamp_to_circle(px + r * ux, pz + r * uz, k.arena_radius - 0.5)
}

/// port: YA-RING-TOUCH-P — is a hurt cylinder at (TX TZ), radius TR, in the burning ring round (CX CZ) of radius R, BAND m either side
/// of the circle (Y8)?
pub fn ring_touch_p(cx: f32, cz: f32, r: f32, band: f32, tx: f32, tz: f32, tr: f32) -> bool {
    (libm::sqrtf(expt2(tx - cx) + expt2(tz - cz)) - r).abs() <= band + tr
}

/// `(getf *ya-heat-gain* cls 0.0)`.
fn gain_of(k: &Knobs, cls: Option<Cls>) -> f32 {
    cls.map_or(0.0, |c| k.ya_heat_gain.get_or(c.name(), 0.0))
}

/// port: YA-HEAT-GAIN — heat after a hit or a cancel of a move of class CLS (§3, Y1), capped at `*ya-heat-max*`.
pub fn heat_gain(k: &Knobs, heat: f32, cls: Option<Cls>) -> f32 {
    min_f32(k.ya_heat_max, heat + gain_of(k, cls))
}

/// Does a hit or a cancel of class CLS add heat (`(plusp (getf *ya-heat-gain* cls 0.0))`)?
pub fn gains_p(k: &Knobs, cls: Option<Cls>) -> bool {
    gain_of(k, cls) > 0.0
}

/// port: YA-NS-SPEND — an NS segment starting at HEAT: (heat it pays, its damage x) (§3, §7.4; Y2 / Y3 / Y9, §32's share in 爆炎).
pub fn ns_spend(k: &Knobs, heat: f32, hit_p: bool, blaze: bool) -> (f32, f32) {
    let cap = if blaze { k.ya_heat_ns * k.ya_blaze_ns_share } else { k.ya_heat_ns };
    let paid = if hit_p { max_f32(0.0, min_f32(cap, heat)) } else { 0.0 };
    (paid, if blaze { 1.0 } else { 1.0 + k.ya_heat_boost * (paid / k.ya_heat_ns) })
}

/// port: YA-HEAT-REFUND — heat after a cancelled NS segment gets back what it PAID, capped.
pub fn heat_refund(k: &Knobs, heat: f32, paid: f32) -> f32 {
    min_f32(k.ya_heat_max, heat + paid)
}

/// port: YA-BLAZE-DECAY — 爆炎's heat after one live sim step, never below 0.
pub fn blaze_decay(k: &Knobs, heat: f32) -> f32 {
    max_f32(0.0, heat - k.ya_blaze_decay / 60.0)
}

/// port: YA-FORM-NEXT — the form change due now (§7.4: latched to his next neutral, FREE): the Shikai at the top -> 爆炎, 爆炎 at 0 -> the
/// Shikai, else None.
pub fn form_next(k: &Knobs, form: Form, heat: f32, free: bool) -> Option<Form> {
    match form {
        _ if !free => None,
        Form::Base if heat >= k.ya_heat_max => Some(Form::Blaze),
        Form::Blaze if heat <= 0.0 => Some(Form::Base),
        _ => None,
    }
}

/// port: YA-BURN-AMOUNT — 爆炎's cancel burn of his cancelled move's BASE damage, at least 1 (Y10).
pub fn burn_amount(k: &Knobs, base: i64) -> i64 {
    1.max(round_f32(k.ya_blaze_burn * base as f32))
}

/// port: YA-MARK-ADD — MARKS with mark N (1 東, 2 西, 3 南) set.
pub fn mark_add(marks: i64, n: i64) -> i64 {
    marks | (1 << (n - 1))
}

/// port: YA-CHARGE-LEVEL — 西's garb charge carried by a string whose charged SA's x is CM: 2 at x1.7, 1 at x1.4, else 0.
pub fn charge_level(cm: f32) -> i64 {
    if cm >= 1.65 {
        2
    } else if cm >= 1.35 {
        1
    } else {
        0
    }
}

/// port: YA-REACH-COPY — move NAME (one of `*ya-reach-moves*`) at 西's charge level LV (1 / 2): its copy with the level's reach
/// (`*ya-reach-copies*`, the data's `var/ya-reach-copies/NAME#<LV-1>`), or None.
pub fn reach_copy<'d>(d: &'d Data, k: &Knobs, name: &str, lv: i64) -> Option<&'d Move> {
    if !k.ya_reach_moves.has(name) || !(1..=2).contains(&lv) {
        return None;
    }
    copy_of(d, "var/ya-reach-copies/", name, lv)
}

/// `(svref *ya-garb-copies* (1- lv))` — NS1c under 西's garb level LV (1 / 2): its copy (`var/ya-garb-copies/ya-e-n1c#<LV-1>`), or None.
pub fn garb_copy(d: &Data, lv: i64) -> Option<&Move> {
    if !(1..=2).contains(&lv) {
        return None;
    }
    copy_of(d, "var/ya-garb-copies/", "ya-e-n1c", lv)
}

/// Is X the copy `<TABLE>NAME#<LV-1>`? (No allocation; YAMA-REACH-SWAP's per-step test before it looks one up.)
pub fn copy_p(x: &Move, table: &str, name: &str, lv: i64) -> bool {
    let tag = if lv == 1 { "#0" } else { "#1" };
    x.id.strip_prefix(table).and_then(|r| r.strip_prefix(name)) == Some(tag)
}

fn copy_of<'d>(d: &'d Data, table: &str, name: &str, lv: i64) -> Option<&'d Move> {
    // ponytail: a scan of the moves (no allocation); YAMA-REACH-SWAP calls it only when the move in play is not the copy yet (once a move)
    d.moves.iter().find(|m| copy_p(m, table, name, lv))
}

/// port: YA-GARB-X — the damage x of 西's garb level GARB (0 / 1 / 2).
pub fn garb_x(k: &Knobs, garb: i64) -> f32 {
    match garb {
        1 => k.ya_garb_x.0,
        2 => k.ya_garb_x.1,
        _ => 1.0,
    }
}

/// port: YA-GARB-SIZE — the size x of 西's garb level GARB.
pub fn garb_size(k: &Knobs, garb: i64) -> f32 {
    match garb {
        1 => k.ya_garb_size.0,
        2 => k.ya_garb_size.1,
        _ => 1.0,
    }
}

/// port: YA-TOWER-HEIGHT — 南's tower's height (m) at level LV under garb level GARB.
pub fn tower_height(k: &Knobs, lv: i64, garb: i64) -> f32 {
    k.ya_tower_h * if lv >= 2 { k.ya_tower_l2 } else { 1.0 } * garb_size(k, garb)
}

/// port: YA-TOPPLE-DIR — the way 南's tower at (BX BZ) falls: toward the victim at (QX QZ), or along YAW when he is within 0.5 m of its
/// base. The unit vector x z.
pub fn topple_dir(bx: f32, bz: f32, qx: f32, qz: f32, yaw: f32) -> (f32, f32) {
    let (dx, dz) = (qx - bx, qz - bz);
    let d = hypot(dx, dz);
    if d > 0.5 { (dx / d, dz / d) } else { (fwd_x(yaw), fwd_z(yaw)) }
}

/// port: YA-AS4-X — AS4's damage x by the MARKS held: 1 + `*ya-as4-mark-x*` per mark.
pub fn as4_x(k: &Knobs, marks: i64) -> f32 {
    1.0 + k.ya_as4_mark_x * marks.count_ones() as f32
}

/// port: YA-AS4-KONPAKU — AS4's Kikon by the MARKS held (`*ya-as4-konpaku*`'s entry for their count; N, the profile's, ignored).
pub fn as4_konpaku(k: &Knobs, marks: i64, _n: i64) -> i64 {
    k.ya_as4_konpaku.0[marks.count_ones() as usize]
}
