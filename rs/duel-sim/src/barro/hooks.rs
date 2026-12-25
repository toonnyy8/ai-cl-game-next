//! Lille Barro's base-form hooks (DUEL_LILLE_CORE §12): the pips, pointer 2's flash-step restore, the snipe's hold, the back-slides.
use super::state::{
    armor_cost, charge_skip, pointer2_p, volley_tier, OWL_WING_EVERY, REFLECT_SHARE, WING_MAX,
    br_mut, br_ref, eye_open_p, pip_load, pips_load, pips_spend, restores_more_p, restores_p, snipe_level, snipe_move, white_back, white_cap,
    white_charge, white_charge_raw, BACK_3, BACK_6, EYE_INVULN, EYE_MAX, FS_HIT, FS_SPEND, NEAR_M, PIP_DMG, PIP_MAX, SNIPE_L2, SNIPE_L3, SNIPE_MIN, WHITE_WAIT,
};
use crate::cl::Num;
use crate::components::{Burst, Form, MoveId, Phase, SpHeld, State};
use crate::ecs::Entity;
use crate::fighter::{enter_main, fighter, fighter_mut, id_of, kit_of, opp_of, pos_of, set_slide, side_name, turn_to_opp, yaw_of};
use crate::kit::{kit_move, HitCx};
use crate::rules::Res;
use crate::state::Match;

/// His pips now (0..=3): the HUD reads this.
pub fn pips(m: &Match, e: Entity) -> i64 {
    m.gauges.get(e).map_or(0, |g| (g.meter.round() as i64).clamp(0, cap(m, e)))
}

/// His meter's cap: 3 pips, 8 wings once awakened.
pub fn cap(m: &Match, e: Entity) -> i64 {
    if awakened_form(m, e) { WING_MAX } else { PIP_MAX }
}

/// His wings (the pips of the awakened forms).
pub fn wings(m: &Match, e: Entity) -> i64 {
    pips(m, e)
}

fn awakened_form(m: &Match, e: Entity) -> bool {
    matches!(fighter(m, e).form, Form::Jilliel | Form::Shin)
}

/// Debug (82050..): the meter set to N (capped for the form).
pub fn set_wings(m: &mut Match, e: Entity, n: i64) {
    set_pips(m, e, n);
}

fn set_pips(m: &mut Match, e: Entity, n: i64) {
    let c = cap(m, e);
    m.gauges.get_mut(e).expect("gauges").meter = n.clamp(0, c) as f32;
}

/// `BR-SPEND` (a segment's frame 1): spend a pip if he has one; its damage then carries `PIP_DMG`. At 0 pips: no bonus, no cost.
pub fn spend(m: &mut Match, e: Entity) {
    let (left, spent) = pips_spend(pips(m, e));
    if !spent {
        return;
    }
    set_pips(m, e, left);
    let t = fighter(m, e).cls_t;
    br_mut(m, e).spent_t = Some(t);
    crate::clog!(m, "{} pip spent ({} left)", side_name(m, e), left);
}

/// The landed move's name when it is his own move in play (no hazard).
fn own_move(m: &Match, cx: &HitCx) -> Option<&'static str> {
    let x = cx.mv?;
    (cx.hazard.is_none() && fighter(m, cx.e).mv == Some(id_of(m, x))).then_some(x.name.as_str())
}

/// Did the segment in play spend a pip?
fn spent_p(m: &Match, e: Entity) -> bool {
    br_ref(m, e).and_then(|b| b.spent_t) == Some(fighter(m, e).cls_t)
}

/// `BR-DMG-MULT`: +40 % on a segment that spent a pip.
pub fn dmg_mult(m: &mut Match, cx: &HitCx, _d2: f32) -> f32 {
    if own_move(m, cx).is_none() {
        return 1.0;
    }
    let x = if spent_p(m, cx.e) { 1.0 + PIP_DMG } else { 1.0 };
    x * if owl_p2(m, cx.e) { 1.75 / 1.5 } else { 1.0 } // (the kit's x1.5 is in `mult`)
}

/// `BR-HIT`: a landed hit of his own move loads pips (pointer 1, the SA) or restores flash step (pointer 2); a miss, a cancel and a
/// hazard do nothing.
pub fn hit(m: &mut Match, cx: &HitCx) {
    let Some(name) = own_move(m, cx) else { return };
    if !matches!(cx.res, Some(Res::Hit | Res::Counter | Res::Blocked)) {
        return;
    }
    let near = fighter(m, cx.e).dist < NEAR_M;
    let n = pip_load(name, near);
    if n > 0 {
        let now = pips_load(pips(m, cx.e), n, cap(m, cx.e));
        set_pips(m, cx.e, now);
        crate::clog!(m, "{} pips +{} ({})", side_name(m, cx.e), n, now);
    }
    let fs = if restores_p(name) { FS_HIT } else if restores_more_p(name) && spent_p(m, cx.e) { FS_SPEND } else { 0.0 };
    if fs > 0.0 {
        crate::gauges::pay_gauges(m, cx.e, fs);
    }
}

/// `BR-HASH`: the segment that spent a pip (his state-hash line).
pub fn hash(m: &Match, e: Entity, out: &mut String) {
    use std::fmt::Write;
    let b = br_ref(m, e).copied().unwrap_or_default();
    let _ = write!(out, " br({} {}.{} w{}.{}.{} r{}", b.spent_t.unwrap_or(-1), b.eyes, b.eye_left, b.white, b.quiet, b.back_n, b.last_r);
    if awakened_form(m, e) {
        let _ = write!(out, " o{}.{}.{}", b.owl_t, u8::from(b.sealed), u8::from(b.out)); // (the awakened forms only: the base's line is unchanged)
    }
    out.push(')');
}

/// A slide of DIST metres over FRAMES straight away from his opponent.
fn back_slide(m: &mut Match, e: Entity, (dist, frames): (f32, i64)) {
    let (p, q) = (pos_of(m, e), pos_of(m, opp_of(m, e)));
    let (dx, dz) = (p[0] - q[0], p[2] - q[2]);
    let (dx, dz) = if crate::math::hypot(dx, dz) > 1e-3 {
        (dx, dz)
    } else {
        let y = yaw_of(m, e);
        (-crate::math::fwd_x(y), -crate::math::fwd_z(y))
    };
    set_slide(m, e, dist, frames, dx, dz);
}

/// `BR-BACK-3` (TAISHA's frame 1): the 3 m back-slide.
pub fn back_3(m: &mut Match, e: Entity) {
    back_slide(m, e, BACK_3);
}

/// `BR-BACK-6` (HIRENKYAKU's frame 1): the 6 m low back-slide.
pub fn back_6(m: &mut Match, e: Entity) {
    back_slide(m, e, BACK_6);
}

/// `BR-AIM` (the frame before each of SANREN's shots): turn the muzzle on the opponent where he stands now (the shoulder turns).
pub fn aim(m: &mut Match, e: Entity) {
    turn_to_opp(m, e, std::f32::consts::PI); // (a full turn: the whole step, not one frame's 6 degrees)
}

/// `BR-CRACK` (each of his shots' frames): the rifle's crack.
pub fn crack(m: &mut Match, e: Entity) {
    m.emit(crate::look::Event::Sfx { key: "lb-crack", e }); // look: emit :sfx :lb-crack
}

/// `BR-SNIPE-TICK` (the snipe's tick, every Hold-phase step): the SP button let go (the phone: the thumb out of the SP zone) after
/// `SNIPE_MIN` frames fires it, at the level the hold reached; a tap is up long before (R2). The generic hold ends it at 90 f.
pub fn snipe_tick(m: &mut Match, e: Entity) {
    let f = fighter(m, e);
    if f.phase == Some(Phase::Hold) && matches!(f.hold, SNIPE_L2 | SNIPE_L3) {
        m.emit(crate::look::Event::Sfx { key: "lb-lock", e }); // look: emit :sfx :lb-lock (a level reached)
    }
    let f = fighter(m, e);
    if f.phase != Some(Phase::Hold) || f.hold < SNIPE_MIN || crate::core_sim::core_held_p(m, e) {
        return;
    }
    fighter_mut(m, e).charge = f.hold;
    snipe_release(m, e);
    if fighter(m, e).phase == Some(Phase::Hold) {
        enter_main(m, e);
    }
}

/// The charge's hold is not the Kikon's (R2: the two holds must read apart). Once the shot is on its way the old hold counts for nothing,
/// the 90 f cap's included; SP let go and pressed again, held as the shot lands, is the Kikon.
fn snipe_rearm(m: &mut Match, e: Entity) {
    let f = fighter(m, e);
    let firing = f.phase == Some(Phase::Main) && f.mv.is_some_and(|id| super::state::snipe_p(&crate::fighter::mv(m, id).name));
    if !firing {
        if br_ref(m, e).is_some_and(|b| b.rearm) {
            br_mut(m, e).rearm = false;
        }
        return;
    }
    let (down, armed) = (crate::core_sim::core_held_p(m, e), br_ref(m, e).is_some_and(|b| b.rearm));
    if !down {
        br_mut(m, e).rearm = true;
    }
    fighter_mut(m, e).sp_held = if down && armed { SpHeld::Held } else { SpHeld::No };
}

/// `BR-SNIPE-RELEASE` (the hold's end): level 2 / 3 swap the move in play for its copy (the same frames, 90 / 120 damage, level 3 knocks
/// down) and enter its startup; level 1 is the move itself (the generic hold enters it).
pub fn snipe_release(m: &mut Match, e: Entity) {
    let held = fighter(m, e).hold - 1; // (the step that saw the let-go is not a held one)
    let level = snipe_level(held);
    if level == 1 {
        return;
    }
    let Some(to) = kit_move(m.data, kit_of(m, e), snipe_move(level)).map(|x| id_of(m, x)) else { return };
    let f = fighter_mut(m, e);
    let old = f.mv;
    if f.dead_mv == old {
        f.dead_mv = Some(to);
    }
    f.mv = Some(to);
    enter_main(m, e);
    crate::clog!(m, "{} snipe level {} (held {})", side_name(m, e), level, held);
}

// ---------------------------------------------------------------- white Reishi (R5, DUEL_LILLE_CORE §7.2)

/// His white Reishi now: the part of his bar a cancelled line took that is still to return (the HUD's pale band).
pub fn white(m: &Match, e: Entity) -> i64 {
    br_ref(m, e).map_or(0, |b| b.white)
}

fn reishi_i(m: &Match, e: Entity) -> i64 {
    let r = m.gauges.get(e).expect("gauges").reishi;
    r.int().unwrap_or_else(|| r.f().floor() as i64)
}

fn set_reishi(m: &mut Match, e: Entity, v: i64) {
    m.gauges.get_mut(e).expect("gauges").reishi = Num::I(v);
}

/// His Reishi against the last check: a drop is real damage (a hit, a blocked chip, a hazard, a burn: anything but his own white),
/// which turns all the outstanding white into real loss and restarts the wait. Returns his Reishi now.
fn sync(m: &mut Match, e: Entity) -> i64 {
    let r = reishi_i(m, e);
    let b = br_mut(m, e);
    let (hurt, white) = (b.last_r > 0 && r < b.last_r, b.white);
    if hurt {
        (b.white, b.quiet, b.back_n) = (0, 0, 0);
    }
    b.last_r = r;
    if hurt && white > 0 {
        crate::clog!(m, "{} white {} made real (reishi {})", side_name(m, e), white, r);
    }
    r
}

/// `BR-TICK` (every step, after the hits): real damage first; then the white returns at `WHITE_RATE` a second once `WHITE_WAIT`
/// frames have passed without real damage, never above the bar; the eye's invulnerability counts down.
pub fn tick(m: &mut Match, e: Entity) {
    snipe_rearm(m, e);
    owl_tick(m, e);
    let r = sync(m, e);
    let mx = m.gauges.get(e).expect("gauges").reishi_max;
    let b = br_mut(m, e);
    b.eye_left = (b.eye_left - 1).max(0);
    b.quiet = (b.quiet + 1).min(WHITE_WAIT + 1);
    b.white = white_cap(b.white, r, mx);
    if b.white == 0 {
        b.back_n = 0;
        return;
    }
    if b.quiet <= WHITE_WAIT {
        return;
    }
    let give = white_back(mx, b.back_n).min(b.white);
    b.back_n += 1;
    b.white -= give;
    let left = b.white;
    b.last_r = r + give;
    set_reishi(m, e, r + give);
    if left == 0 {
        br_mut(m, e).back_n = 0;
        crate::clog!(m, "{} white recovered (reishi {})", side_name(m, e), r + give);
    }
}

/// What the line's window would have dealt now: its damage x the form's mult, the pip's +40 % and the SP price's scale; no combo
/// scaling, no defender mods.
fn line_dmg(m: &Match, e: Entity, mvd: &duel_data::Move, dmg: i64) -> i64 {
    let f = fighter(m, e);
    let x = if spent_p(m, e) { 1.0 + PIP_DMG } else { 1.0 };
    let px = crate::rules::hit_px(
        &m.knobs,
        crate::core_sim::core_charge_mult(f, Some(mvd), true, false),
        crate::gauges::sub_of(m, e),
        x,
        crate::sp::sp_scale(f.sp_paid, f.sp_cost),
    );
    let lost = m.knobs.konpaku_max - m.gauges.get(e).expect("gauges").konpaku;
    let atk = crate::kit::kit_atk_mods(&m.knobs, kit_of(m, e), lost, px, None);
    crate::rules::hit_damage(&m.knobs, dmg, atk, crate::rules::DefMods::default(), 1, false, false)
}

/// `BR-CANCEL` (his move took part in a triangle cancel, once per side per cancel): when it is one of his instant lines (the move's
/// window now or next is `ranged`), he loses `WHITE_SHARE` of that window's damage as white, once for the pair of segments (the hook
/// can run twice for one cancel, and a SANREN's later shots are dead after the first). A melee segment charges nothing.
pub fn cancel(m: &mut Match, e: Entity, other: Entity, mv: Option<MoveId>, hz: Option<Entity>) {
    let Some(id) = mv.filter(|&id| hz.is_none() && fighter(m, e).mv == Some(id)) else { return };
    let r = sync(m, e);
    let (sf, key) = (fighter(m, e).sf, (fighter(m, e).cls_t, fighter(m, other).cls_t));
    let mvd = crate::fighter::mv(m, id);
    let Some(w) = mvd.hits.iter().find(|w| sf < w.to as i64) else { return };
    if !w.flags.iter().any(|f| f == "ranged") || br_ref(m, e).and_then(|b| b.charged) == Some(key) {
        return;
    }
    if mvd.name == "lbo-n3b" {
        return reflect(m, e, other, key, line_dmg(m, e, mvd, w.dmg as i64)); // (Trompete: no white, the reflect instead)
    }
    let take = white_charge(r, line_dmg(m, e, mvd, w.dmg as i64));
    br_mut(m, e).charged = Some(key);
    add_white(m, e, r, take);
}

/// TAKE Reishi off his bar (now R) and hold it as white: the wait runs from the first white. Nothing at 0.
fn add_white(m: &mut Match, e: Entity, r: i64, take: i64) {
    if take == 0 {
        return;
    }
    let b = br_mut(m, e);
    if b.white == 0 {
        (b.quiet, b.back_n) = (0, 0);
    }
    b.white += take;
    b.last_r = r - take;
    let white = b.white;
    set_reishi(m, e, r - take);
    crate::clog!(m, "{} white +{} ({} white, reishi {})", side_name(m, e), take, white, r - take);
}

/// Debug (82030): N Reishi of his bar become white at once (never below 1 Reishi).
pub fn give_white(m: &mut Match, e: Entity, n: i64) {
    let r = sync(m, e);
    add_white(m, e, r, white_charge_raw(r, n));
}

/// Debug (82020..): the eye's openings set to N (0..=3), closed.
pub fn set_eyes(m: &mut Match, e: Entity, n: i64) {
    let b = br_mut(m, e);
    (b.eyes, b.eye_left) = (n.clamp(0, EYE_MAX), 0);
}

/// `BR-RESET` (a Kikon / Soul Break reset put him back): the white is gone; the eyes are kept (a new match clears them).
pub fn reset(m: &mut Match, e: Entity) {
    let r = reishi_i(m, e);
    let b = br_mut(m, e);
    (b.white, b.quiet, b.back_n, b.last_r, b.charged) = (0, 0, 0, r, None);
}

// ---------------------------------------------------------------- the left eye (R4, DUEL_LILLE_CORE §7.1)

/// The eye's openings so far (0..=3).
pub fn eyes(m: &Match, e: Entity) -> i64 {
    br_ref(m, e).map_or(0, |b| b.eyes)
}

/// Is the eye open now: in the 40 f after an opening, and for good after the third.
pub fn eye_open(m: &Match, e: Entity) -> bool {
    br_ref(m, e).is_some_and(|b| eye_open_p(b.eyes, b.eye_left))
}

/// `BR-BURST` (his burst of MODE started): a BLUE one opens the eye (up to three): he is untouchable `EYE_INVULN` f (at least the
/// burst's own). Later BLUE bursts and WHITE / ORANGE ones are plain.
pub fn burst(m: &mut Match, e: Entity, mode: Burst) {
    if mode != Burst::Blue || eyes(m, e) >= EYE_MAX {
        return;
    }
    let b = br_mut(m, e);
    (b.eyes, b.eye_left) = (b.eyes + 1, EYE_INVULN);
    let n = b.eyes;
    let f = fighter_mut(m, e);
    f.invuln = f.invuln.max(EYE_INVULN);
    crate::clog!(m, "{} eye opens ({}/{}): invulnerable {} f", side_name(m, e), n, EYE_MAX, EYE_INVULN);
}

/// `BR-AWAKEN-GATE`: the awakening needs the third opening, whatever the gauge; not in PRACTICE (the user, 2026-12-25:
/// 「在練習模式時請解鎖利捷的覺醒限制」).
pub fn awaken_gate(m: &Match, e: Entity) -> bool {
    m.mode == crate::state::Mode::Practice || eyes(m, e) >= EYE_MAX
}

// ---------------------------------------------------------------- Jilliel and the owl (DUEL_LILLE_CORE 13, batches 2-3)

fn cur_name(m: &Match, e: Entity) -> Option<&'static str> {
    fighter(m, e).mv.map(|id| crate::fighter::mv(m, id).name.as_str())
}

/// `BRW-ARMOR` (the 4-wing armour): in an attack of his own, through its startup and active frames, with the wings the move's price
/// asks (4; pointer 2 half; the owl 2 / 1): the hit lands for its damage and does not stagger him. `Res::Armored` already refuses
/// breakers, unguardables and rends (a throw is unguardable), so those and a Kikon go through.
pub fn armor(m: &mut Match, e: Entity, mvd: &'static duel_data::Move) -> bool {
    let f = fighter(m, e);
    if f.phase != Some(Phase::Main) || f.sf >= (mvd.s + mvd.a) as i64 || matches!(mvd.kind.as_str(), "breaker" | "kikon") {
        return false;
    }
    pips(m, e) >= armor_cost(f.form == Form::Shin, &mvd.name)
}

/// `BRW-STRUCK` (the defender's kit): an armoured hit pays the wings of the move in play.
pub fn struck(m: &mut Match, cx: &HitCx) {
    if cx.res != Some(Res::Armored) {
        return;
    }
    let Some(name) = cur_name(m, cx.e) else { return };
    let cost = armor_cost(fighter(m, cx.e).form == Form::Shin, name);
    let left = pips(m, cx.e) - cost;
    set_pips(m, cx.e, left);
    crate::clog!(m, "{} wing armour -{} ({} left)", side_name(m, cx.e), cost, left.max(0));
}

/// `BRW-UNSCALED`: the owl's wing-spending segments (and the full volley) ignore the combo's scaling (§31).
pub fn unscaled(m: &mut Match, e: Entity) -> bool {
    fighter(m, e).form == Form::Shin && (spent_p(m, e) || cur_name(m, e).is_some_and(|n| n.starts_with("lbo-as3-")))
}

/// `BRW-AS-PICK`: SANREN fires five lines at 8 wings; the owl's AS3 is the full volley of the tier his wings reach.
pub fn as_pick(m: &mut Match, e: Entity, n: i64) -> Option<(MoveId, Option<i64>)> {
    const VOLLEY: [&str; 5] = ["lbo-as3-0", "lbo-as3-1", "lbo-as3-2", "lbo-as3-3", "lbo-as3-4"];
    let name = match (fighter(m, e).form, n) {
        (Form::Jilliel, 1) if pips(m, e) >= WING_MAX => "lbw-as1x",
        (Form::Shin, 3) => VOLLEY[volley_tier(pips(m, e))],
        _ => return None,
    };
    let x = kit_move(m.data, kit_of(m, e), name)?;
    Some((id_of(m, x), Some(n)))
}

/// `BR-RECALL` (the volley's frame 1): every wing spent.
pub fn recall(m: &mut Match, e: Entity) {
    let w = pips(m, e);
    set_pips(m, e, 0);
    crate::clog!(m, "{} volley: {} wings spent", side_name(m, e), w);
}

/// `BRW-CUT` (pointer 3 a's frame 1): the ring's charge is cut by the wings (8: none, 4-7: half).
pub fn charge_cut(m: &mut Match, e: Entity) {
    let skip = charge_skip(pips(m, e));
    fighter_mut(m, e).sf += skip;
}

/// `BRO-SEAL` (the trumpet's frame 1): once Trompete was reflected the halo is gone for this owl form: the press plays nothing and its
/// price comes back (simpler than falling to the first segment).
pub fn seal(m: &mut Match, e: Entity) {
    if br_ref(m, e).is_some_and(|b| b.sealed) {
        let paid = fighter(m, e).sp_paid;
        crate::fighter::to_idle(m, e, 0.0);
        crate::gauges::pay_gauges(m, e, paid);
    }
}

/// Trompete was cancelled (once per cancel): half its damage returns to him and the halo breaks for the rest of the owl form (L13).
fn reflect(m: &mut Match, e: Entity, other: Entity, key: (i64, i64), dmg: i64) {
    if br_ref(m, e).and_then(|b| b.charged) == Some(key) {
        return;
    }
    let back = crate::cl::round_f32(dmg as f32 * REFLECT_SHARE);
    let b = br_mut(m, e);
    (b.charged, b.sealed) = (Some(key), true);
    crate::combat::deal_damage(m, other, e, back, 1);
    crate::clog!(m, "{} Trompete reflected: -{} and sealed", side_name(m, e), back);
}

/// `BRW-BURST`: a burst of any colour in Jilliel turns him into the owl, no cinematic, until it ends; in the owl a new one only keeps it.
pub fn awakened_burst(m: &mut Match, e: Entity, _mode: Burst) {
    br_mut(m, e).out = false;
    if fighter(m, e).form == Form::Jilliel {
        let b = br_mut(m, e);
        (b.owl_t, b.sealed) = (0, false);
        crate::gauges::set_form(m, e, Form::Shin);
    }
}

/// `BRW-BURST-END`: the owl turns back once no move is in play (a move in play finishes first).
pub fn burst_end(m: &mut Match, e: Entity) {
    if fighter(m, e).form == Form::Shin {
        br_mut(m, e).out = true;
    }
}

/// The owl's clock (in `tick`): a wing back every `OWL_WING_EVERY` frames; the turn back to Jilliel once the burst ended and no move is in play.
fn owl_tick(m: &mut Match, e: Entity) {
    if fighter(m, e).form != Form::Shin {
        return;
    }
    let b = br_mut(m, e);
    b.owl_t += 1;
    let (t, out) = (b.owl_t, b.out);
    if t % OWL_WING_EVERY == 0 {
        let w = pips(m, e);
        set_pips(m, e, w + 1);
    }
    if out && fighter(m, e).state != State::Move && fighter(m, e).state != State::Cine {
        br_mut(m, e).out = false;
        crate::gauges::set_form(m, e, Form::Jilliel);
    }
}

/// Is the line's pointer 2 (re-exported for the dmg hook): the owl's pointer-2 segments deal x1.75 in place of x1.5.
pub fn owl_p2(m: &Match, e: Entity) -> bool {
    fighter(m, e).form == Form::Shin && cur_name(m, e).is_some_and(pointer2_p)
}
