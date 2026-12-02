//! port: duel/lisp/hisagi.lisp — the Shikai's hooks (lines 849-1074): his kit's :tick / :ok / :command / :hit / :struck / :reset /
//! :hash / :link-ok / :dmg-mult / :clash / :min-reach, his moves' frame and tick hooks (the throw, the pulls, the windmill, the leap,
//! YOSE, AS1's hop), 餘電 (§27) and the cancel's unlock (§29, every form's). PACE is the gate's debug counter (`*pacing*`, not in B):
//! `crate::gate::pace`.
use super::chain::{anchor_point, hand_dist, n1_anchor, set_anchor};
use super::state::*;
use crate::cl::fmt_fixed_f32;
use crate::components::{Button, Contact, MoveId, Phase, State};
use crate::ecs::Entity;
use crate::fighter::{current_move, fighter, fighter_mut, id_of, mv, opp_of, pos_of, side_name, yaw_of};
use crate::kit::{Command, HitCx};
use crate::math::hypot;
use crate::state::Match;
use crate::vpad::Mod;
use duel_data::{Move, MoveClass};

/// E's current move (CURRENT-MOVE), as data.
pub(super) fn cur(m: &Match, e: Entity) -> Option<&'static Move> {
    current_move(fighter(m, e)).map(|id| mv(m, id))
}

/// Is MV E's FIGHTER-MOVE (the slot, whatever the state)?
pub(super) fn is_his_move(m: &Match, e: Entity, x: &Move) -> bool {
    fighter(m, e).mv == Some(id_of(m, x))
}

// ---------------------------------------------------------------- §29: a cancel unlocks the close range (every form's hooks)

/// port: HS-MIN-REACH — his :min-reach hook: the dead zone MN of his window now.
pub fn min_reach(m: &mut Match, e: Entity, mn: f32) -> Option<f32> {
    dead_zone(hs(m, e).kin, Some(mn))
}

/// port: HS-KIN-ON! — a cancel E took part in: his close range unlocked for the route out of it; the first step it turns on is logged.
pub fn kin_on(m: &mut Match, e: Entity) {
    let t = m.match_tick;
    let st = hs(m, e);
    if !st.kin {
        (st.kin, st.kin_t) = (true, t);
        crate::gate::pace(m, e, crate::gate::PaceKey::kw("KIN"), 1);
        crate::clog!(m, "{} KIN on (the cancel unlocks his close range) d {}", side_name(m, e), fmt_fixed_f32(fighter(m, e).dist, 2));
    }
}

/// port: HS-KIN-STEP! — the unlock off once he is out of a move.
pub fn kin_step(m: &mut Match, e: Entity, in_move: bool) {
    let st = hs(m, e);
    if st.kin && !kin_after(true, in_move) {
        st.kin = false;
        crate::clog!(m, "{} KIN off (neutral) d {}", side_name(m, e), fmt_fixed_f32(fighter(m, e).dist, 2));
    }
}

/// port: HS-KIN-D — ATT's centre-to-centre distance to its opponent.
fn kin_d(m: &Match, att: Entity) -> f32 {
    let (p, q) = (pos_of(m, att), pos_of(m, opp_of(m, att)));
    hypot(q[0] - p[0], q[2] - p[2])
}

/// port: HS-KIN-MULT — the damage x of ATT's hit of window HW: `*hs-kin-dmg*` when the unlock alone let it in, else 1.0 (§29.8).
pub fn kin_mult(m: &mut Match, att: Entity, min: Option<f32>) -> f32 {
    if hs(m, att).kin && kin_hit_p(true, min, kin_d(m, att)) { m.knobs.hs_kin_dmg } else { 1.0 }
}

/// port: HS-KIN-NOTE — a contact the unlock let in, logged with the window's written damage before / after the x.
pub(super) fn kin_note(m: &mut Match, cx: &HitCx) {
    let Some(res) = cx.res else { return };
    let att = cx.e;
    if hs(m, att).kin && kin_hit_p(true, cx.hw.min, kin_d(m, att)) {
        crate::gate::pace(m, att, crate::gate::PaceKey::kw("KIN-HIT"), 1);
        let x = m.knobs.hs_kin_dmg;
        crate::clog!(
            m,
            "{} KIN: {} inside its {} m dead zone at d {}, dmg {} -> {} (x{})",
            side_name(m, att),
            crate::combat::res_name(res),
            fmt_fixed_f32(cx.hw.min.unwrap(), 1),
            fmt_fixed_f32(kin_d(m, att), 2),
            cx.hw.dmg,
            crate::cl::round_f32(cx.hw.dmg as f32 * x),
            fmt_fixed_f32(x, 2)
        );
    }
}

/// port: HS-CLASH — the Shikai's and the ranged mode's :clash hook: the unlock.
pub fn clash(m: &mut Match, e: Entity, _o: Entity) {
    kin_on(m, e);
}

// ---------------------------------------------------------------- 餘電 (§27)

/// port: HS-ZAN-TICK — each step: 餘電 counts down; CHIKUDEN's pending charge is 放電's or, once any other move or none is in play, 餘電.
fn zan_tick(m: &mut Match, e: Entity, name: Option<&str>) {
    let frames = m.knobs.hs_zan_frames;
    let st = hs(m, e);
    if st.zan > 0 {
        st.zan -= 1;
    }
    if st.zan_pend {
        if name == Some("hs-sa-hoden") {
            st.zan_pend = false;
        } else if name != Some("hs-n3b") {
            (st.zan_pend, st.zan) = (false, frames);
            crate::clog!(m, "{} ZANDEN (no HODEN)", side_name(m, e));
        }
    }
}

/// port: HS-CORE-DMG-BASE — 放電 at its distance x (x`*hs-zan-hoden*` on 餘電); while 餘電 lasts his J / NS / AS hits +`*hs-zan-bonus*`.
fn core_dmg_base(m: &mut Match, cx: &HitCx) -> f32 {
    let att = cx.e;
    let zan = hs(m, att).zan > 0;
    let Some(x) = cx.mv.filter(|_| cx.hazard.is_none()) else { return 1.0 };
    if x.params.hoden {
        let k = &m.knobs;
        let r = hoden_x(k, fighter(m, att).dist) * if zan { k.hs_zan_hoden } else { 1.0 };
        crate::clog!(m, "{} HODEN x{}{}", side_name(m, att), fmt_fixed_f32(r, 2), if zan { " (zanden)" } else { "" });
        return r;
    }
    let cls = crate::kit::kit_class(crate::fighter::kit_of(m, att), Some(x));
    if zan && cx.hw.dmg > 0 && matches!(cls, Some(MoveClass::Na | MoveClass::Ns | MoveClass::As)) {
        let b = m.knobs.hs_zan_bonus;
        crate::clog!(m, "{} ZANDEN +{}", side_name(m, att), b);
        return 1.0 + b as f32 / cx.hw.dmg as f32;
    }
    1.0
}

/// port: HS-CORE-DMG-MULT — his Shikai's :dmg-mult hook: HS-CORE-DMG-BASE x the unlock's.
pub fn core_dmg_mult(m: &mut Match, cx: &HitCx, _d2: f32) -> f32 {
    core_dmg_base(m, cx) * kin_mult(m, cx.e, cx.hw.min)
}

// ---------------------------------------------------------------- the sickle's events

/// port: HS-THROW-OUT — a throw's S frame: the sickle OUT, whatever the result; its anchor still to write.
pub fn throw_out(m: &mut Match, e: Entity) {
    let t = m.match_tick;
    let st = hs(m, e);
    let n = if st.kstr { st.charge } else { 0 };
    (st.state, st.anchored, st.out_t, st.throw_t, st.throw_n) = (Sickle::Out, false, 0, t, n);
    let k = if slot_name(m, e).eq_ignore_ascii_case("hs-k1") { "THROW" } else { "MAKI" };
    crate::gate::pace(m, e, crate::gate::PaceKey::kw(k), 1);
    crate::clog!(m, "{} SICKLE OUT {}", side_name(m, e), cur_name(m, e));
}

/// E's FIGHTER-MOVE's name as `~a` prints it.
/// `(mv-name (fighter-move (fighter e)))` as the data spells it (no allocation: the PACE keys').
fn slot_name(m: &Match, e: Entity) -> &'static str {
    mv(m, fighter(m, e).mv.expect("a hook's move")).name.as_str()
}

fn cur_name(m: &Match, e: Entity) -> String {
    mv(m, fighter(m, e).mv.expect("a hook's move")).name.to_uppercase()
}

/// port: HS-SICKLE-IN — a pull's / MODOSHI's / SP1's S frame: the sickle IN.
pub fn sickle_in(m: &mut Match, e: Entity) {
    if hs(m, e).state != Sickle::In {
        let n = slot_name(m, e);
        let k = if n.eq_ignore_ascii_case("hs-modoshi") {
            "MODOSHI"
        } else if n.eq_ignore_ascii_case("hs-raiden") {
            "RAIDEN-IN"
        } else {
            "PULL"
        };
        crate::gate::pace(m, e, crate::gate::PaceKey::kw(k), 1);
        crate::clog!(m, "{} SICKLE IN {}", side_name(m, e), cur_name(m, e));
    }
    let st = hs(m, e);
    (st.state, st.out_t, st.ret_t) = (Sickle::In, 0, 0);
}

/// port: HS-RESET — his :reset hook (a Kikon / Soul Break reset): the sickle IN, §29's unlock off (the bind goes on).
pub fn reset(m: &mut Match, e: Entity) {
    let st = hs(m, e);
    (st.state, st.out_t, st.ret_t, st.anchored, st.charge, st.kstr, st.leapt) = (Sickle::In, 0, 0, false, 0, false, false);
    (st.zan, st.zan_pend, st.gather, st.kin) = (0, false, false, false);
}

/// port: HS-KAZA-START — the windmill's frame 0: no charge yet, no K string.
pub fn kaza_start(m: &mut Match, e: Entity) {
    let st = hs(m, e);
    (st.charge, st.kstr, st.kz_let) = (0, false, false);
    fighter_mut(m, e).ward_until = 0;
    if slot_name(m, e).eq_ignore_ascii_case("hs-kaza-j") {
        crate::gate::pace(m, e, crate::gate::PaceKey::kw("BRIDGE"), 1);
    }
}

/// port: HS-LEAP-TICK — J2K / J3K's :tick (S2): in the startup the leap toward the victim's position (the move step's velocity replaced).
pub fn leap_tick(m: &mut Match, e: Entity) {
    let f = fighter(m, e);
    let x = mv(m, f.mv.expect("a leap's move"));
    let (sf, s, d, ox, oz) = (f.sf, x.s as i64, f.dist, f.ox, f.oz);
    let sp = leap_speed(&m.knobs, d, x.reach, s, sf);
    if sf == 1 {
        crate::gate::pace(m, e, crate::gate::PaceKey::kw("LEAP"), 1);
        hs(m, e).leapt = true;
    }
    if sp > 0.0 {
        let p = pos_of(m, e);
        let (dx, dz) = (ox - p[0], oz - p[2]);
        let l = crate::cl::max_f32(1e-4, hypot(dx, dz));
        let v = &mut m.motion.get_mut(e).expect("a motion").vel;
        (v[0], v[2]) = (sp * (dx / l), sp * (dz / l));
    }
}

/// port: HS-TICK-BRAIN — the brain his windmill decides on: his own CPU's; None for a human or a switched-off brain or the masher.
fn tick_brain(m: &Match, e: Entity) -> bool {
    fighter(m, e).brain.as_ref().is_some_and(|b| !b.off && !b.masher)
}

/// port: HS-KAZA-K-FREE-P — may the windmill start its K string now (§25.24)?
fn kaza_k_free_p(m: &mut Match, e: Entity) -> bool {
    let u = fighter(m, e).ward_until;
    if u == 0 {
        return true;
    }
    if m.match_tick < u {
        return false;
    }
    let o = fighter(m, e).opp;
    let id = m.ents.alive(o).then(|| m.fighter.get(o)).flatten().filter(|fo| fo.state == State::Move).and_then(|fo| fo.mv);
    !id.is_some_and(|id| crate::fighter::chain_more_p(m, o, id))
}

/// port: HS-KAZA-TICK — the windmill, each frame: L held charges the next K string; from `*hs-kaza-k-from*` a human's K starts K1 at the
/// charge's reach; once up `*hs-kaza-min*` frames, L let go ends the hold; the clip follows (a look).
pub fn kaza_tick(m: &mut Match, e: Entity) {
    let f = fighter(m, e);
    let x = mv(m, f.mv.expect("the windmill"));
    let (sf, s) = (f.sf, x.s as i64);
    let top = s + x.a as i64;
    let held = m.pilot.get(e).expect("a pilot").vpad.down(Button::Sig as usize);
    let brain = tick_brain(m, e);
    let k_from = m.knobs.hs_kaza_k_from;
    let ch = {
        let st = hs_ref(m, e);
        charge_next(&m.knobs, st.charge, held, st.kz_let, sf, s, top)
    };
    let st = hs(m, e);
    st.charge = ch;
    if !held {
        st.kz_let = true;
    }
    // §25.25: while a catch holds the K, the hold's frame stands still (its clip with it: a look)
    if k_from <= sf && sf < top && !kaza_k_free_p(m, e) {
        fighter_mut(m, e).sf -= 1;
        // look: (decf (anim-time an) (/ 1f0 60f0)) — no look event yet (dormant: no L press under the core system)
    }
    if sf >= k_from
        && kaza_k_free_p(m, e)
        && !brain
        && m.pilot.get(e).expect("a pilot").vpad.command_pressed_p(Button::Flash as usize, Mod::No)
    {
        hs(m, e).kstr = true;
        if crate::fighter::try_kit_command(m, e, "f", Some(Button::Flash)) {
            m.pilot.get_mut(e).unwrap().vpad.consume(Button::Flash as usize);
            crate::gate::pace(m, e, crate::gate::PaceKey::kw("KAZA-K"), 1);
            crate::gate::pace(m, e, crate::gate::PaceKey::kw("CHARGE"), hs_ref(m, e).charge);
            let c = charge_scale(&m.knobs, hs_ref(m, e).charge);
            crate::clog!(m, "{} windmill -> K string x{}", side_name(m, e), fmt_fixed_f32(c, 2));
            return;
        }
        hs(m, e).kstr = false;
    }
    if kaza_release_p(&m.knobs, sf, s, top, held) {
        fighter_mut(m, e).sf = top;
        let clip = crate::kit::kit_move_clip(crate::fighter::kit_of(m, e), &x.clip);
        crate::fighter::play_clip_with(m, e, clip, 2.0, 1.0, top as f32 / 60.0, true); // look
    }
}

/// port: HS-YOSE — the SA 引寄 YOSE's frame 0: the chain drags E's opponent to `*hs-yose-to*` m, from within `*hs-core-chain*`.
pub fn yose(m: &mut Match, e: Entity) {
    if fighter(m, e).dist <= m.knobs.hs_core_chain {
        crate::fighter::pull_opp_to(m, e, m.knobs.hs_yose_to, 6);
    }
}

/// port: HS-AS1-HOP — AS1 TSUMUJI's frame 0: E leaps back from his opponent to `*hs-as1-hop-to*` m over `*hs-as1-hop-frames*`.
pub fn as1_hop(m: &mut Match, e: Entity) {
    let (p, q) = (pos_of(m, e), pos_of(m, opp_of(m, e)));
    let (dx, dz) = (p[0] - q[0], p[2] - q[2]);
    let d = hypot(dx, dz);
    let (to, n) = (m.knobs.hs_as1_hop_to, m.knobs.hs_as1_hop_frames);
    if d < to {
        let yaw = yaw_of(m, e);
        let (sx, sz) = if d > 1e-3 { (dx, dz) } else { (-crate::math::f_sin(yaw), -crate::math::f_cos(yaw)) };
        crate::fighter::set_slide(m, e, to - d, n, sx, sz);
        crate::gate::pace(m, e, crate::gate::PaceKey::kw("AS1-HOP"), 1);
    }
}

// ---------------------------------------------------------------- the kit's hooks

/// port: HS-COMMAND — his :command hook: the OUT graph's J1 / K while the sickle is out; :HOLD for K while it returns.
pub fn command(m: &mut Match, e: Entity, cmd: &str) -> Command {
    match command_for(hs(m, e).state, cmd) {
        Some(OutCmd::Hold) => Command::Hold,
        Some(OutCmd::Move(n)) => Command::Move(crate::kit::find_move(m.data, n).unwrap_or_else(|| panic!("unknown move {n}"))),
        None => Command::Entry,
    }
}

/// port: HS-LINK-OK — a leap J refused once he has leapt in this combo (§24.4).
pub fn link_ok(m: &mut Match, e: Entity, next: &Move) -> bool {
    !(m.knobs.hs_leaps.has(&next.name) && hs(m, e).leapt)
}

/// port: HS-OK — L and SP2 refused while the sickle is out or returning.
pub fn ok(m: &mut Match, e: Entity, cmd: &str) -> bool {
    !refused_p(hs(m, e).state, cmd)
}

/// port: HS-HIT — his :hit hook: a throw's first contact writes the anchor at the victim's centre; 餘電 on a real hit; §29's note.
pub fn hit(m: &mut Match, cx: &HitCx) {
    kin_note(m, cx);
    let (Some(x), Some(res), att) = (cx.mv, cx.res, cx.e) else { return };
    if throw_name_p(&m.knobs, &x.name) && is_his_move(m, att, x) && !hs(m, att).anchored {
        let q = pos_of(m, cx.other);
        set_anchor(m, att, q[0], q[2]);
        let k = if crate::rules::contact_of(Some(res)) == Some(Contact::Hit) { "THROW-HIT" } else { "THROW-TOUCH" };
        crate::gate::pace(m, att, crate::gate::PaceKey::kw(k), 1);
    }
    if m.knobs.hs_pulls.has(&x.name) {
        let k = if crate::rules::contact_of(Some(res)) == Some(Contact::Hit) { "PULL-HIT" } else { "PULL-TOUCH" };
        crate::gate::pace(m, att, crate::gate::PaceKey::kw(k), 1);
    }
    if crate::rules::contact_of(Some(res)) == Some(Contact::Hit) && is_his_move(m, att, x) {
        let k = std::sync::Arc::clone(&m.knobs);
        zan_hit(&k, hs(m, att), x);
    }
}

/// port: HS-STRUCK — his :struck hook: the windmill's counters only (PACE: a ranged hit warded, a crush).
pub fn struck(m: &mut Match, cx: &HitCx) {
    let def = cx.e;
    if cx.ranged && cx.res.is_some() && hs_ref(m, def).kaza {
        let f = fighter(m, def);
        let crush = f.state == crate::components::State::Stun && f.phase == Some(crate::components::Phase::GuardBreak);
        crate::gate::pace(m, def, crate::gate::PaceKey::kw(if crush { "WINDMILL-CRUSH" } else { "WINDMILL-BLOCK" }), 1);
    }
}

/// port: HS-TICK — his :tick hook in the Shikai (every step, after the hits).
pub fn tick(m: &mut Match, e: Entity) {
    let mut x = cur(m, e);
    kin_step(m, e, x.is_some());
    let o = opp_of(m, e);
    if hs(m, e).leapt && m.fighter.get(o).is_none_or(|fo| fo.combo_hits == 0) {
        hs(m, e).leapt = false;
    }
    let st = hs_ref(m, e);
    if !kstr_keep_p(&m.knobs, x.map(|v| v.name.as_str()), st.kstr) {
        let st = hs(m, e);
        (st.charge, st.kstr) = (0, false);
    } else if let Some(v) = x
        && st.kstr
        && m.knobs.hs_k_string.has(&v.name)
    {
        let id = scaled(m, &v.name, st.charge);
        if fighter(m, e).mv != Some(id) {
            fighter_mut(m, e).mv = Some(id);
            x = Some(mv(m, id));
        }
    }
    if let Some(v) = x
        && m.knobs.hs_at_foe.has(look_name(v))
    {
        if matches!(v.name.as_str(), "hs-n1b" | "hs-n1c") {
            n1_anchor(m, e, v);
        } else {
            let q = pos_of(m, o);
            set_anchor(m, e, q[0], q[2]);
        }
    }
    let f = fighter(m, e);
    if let Some(v) = x
        && f.phase == Some(Phase::Main)
        && throw_name_p(&m.knobs, &v.name)
        && hs_ref(m, e).state == Sickle::Out
        && !hs_ref(m, e).anchored
        && f.sf == (v.s + v.a - 1) as i64
    {
        let (p, yaw) = (pos_of(m, e), yaw_of(m, e));
        let (ax, az) = anchor_point(&m.knobs, p[0], p[2], yaw, v.params.throw.expect("a throw's :throw"));
        set_anchor(m, e, ax, az);
        crate::gate::pace(m, e, crate::gate::PaceKey::kw("THROW-WHIFF"), 1);
    }
    match hs_ref(m, e).state {
        Sickle::Out => {
            let far = x.is_none() && {
                let lim = m.knobs.hs_chain_max * charge_scale(&m.knobs, hs_ref(m, e).throw_n);
                hand_dist(m, e) > lim
            };
            let (s, n) = out_next(&m.knobs, Sickle::Out, hs_ref(m, e).out_t, x.is_some(), far);
            let ret = m.knobs.hs_return_frames;
            let st = hs(m, e);
            st.out_t = n;
            if s == Sickle::Ret {
                (st.state, st.ret_t) = (Sickle::Ret, ret);
                let k = if n >= m.knobs.hs_out_frames { "AUTO-RETURN" } else { "FAR-RETURN" };
                crate::gate::pace(m, e, crate::gate::PaceKey::kw(k), 1);
                crate::clog!(m, "{} SICKLE RETURNING", side_name(m, e));
            }
        }
        Sickle::Ret => {
            let st = hs(m, e);
            st.ret_t -= 1;
            if st.ret_t <= 0 {
                (st.state, st.out_t) = (Sickle::In, 0);
                crate::clog!(m, "{} SICKLE IN (returned)", side_name(m, e));
            }
        }
        Sickle::In => {}
    }
    let kaza = x.is_some_and(|v| m.knobs.hs_kazas.has(&v.name));
    hs(m, e).kaza = kaza;
    zan_tick(m, e, x.map(|v| v.name.as_str()));
    if m.pacing_log {
        if hs_ref(m, e).state != Sickle::In {
            crate::gate::pace(m, e, crate::gate::PaceKey::kw("OUT-FRAMES"), 1);
        }
        // port: HS-BAND (§6): :at-close < 1.8, :at-mid < 4, :at-far <= 6.5, else :at-out
        let d = fighter(m, e).dist;
        let band = if d < 1.8 { "AT-CLOSE" } else if d < 4.0 { "AT-MID" } else if d <= 6.5 { "AT-FAR" } else { "AT-OUT" };
        crate::gate::pace(m, e, crate::gate::PaceKey::kw(band), 1);
    }
}

/// port: HS-SCALED's K1 — the move K string move NAME plays at a charge of N frames: K1's copy (`var/hs-k1-scaled/hs-k1#n`, n 1-60;
/// 0 the move itself), K2 / K3 themselves.
pub fn scaled(m: &Match, name: &str, n: i64) -> MoveId {
    let n = n.min(m.knobs.hs_charge_max);
    let d = m.data;
    // ponytail: a scan of the data; only a windmill's K string reaches it (dormant under the core system: no L press)
    let x = if name == "hs-k1" && n > 0 {
        d.moves.iter().find(|x| x.id.strip_prefix("var/hs-k1-scaled/hs-k1#").and_then(|s| s.parse::<i64>().ok()) == Some(n))
    } else {
        crate::kit::find_move(d, name)
    };
    id_of(m, x.unwrap_or_else(|| panic!("no move {name} at charge {n}")))
}

/// port: HS-HASH — his :hash hook: the sickle's state, the anchor (cm), the timers, the bind, the charge, 餘電, the unlock.
pub fn hash(m: &Match, e: Entity, s: &mut String) {
    hash_into(&hs_ref(m, e), s);
}
