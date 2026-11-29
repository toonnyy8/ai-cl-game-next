//! port: duel/lisp/hisagi.lisp — the chain's geometry (sim points, lines 741-744, 817-848, 892-915): his sim hand, the anchor, the
//! :seg-fn capsules (HS-CHAIN-SEG, HS-FOE-SEG, HS-CORE-SEG).
use super::state::hs;
use crate::ecs::Entity;
use crate::fighter::{opp_of, pos_of, yaw_of};
use crate::knobs::Knobs;
use crate::math::{fwd_x, fwd_z, hypot};
use crate::state::Match;
use duel_data::Move;

/// port: HS-ANCHOR-POINT — the whiffed throw's anchor: LEN m from (X Z) along facing YAW, clamped into the arena.
pub fn anchor_point(k: &Knobs, x: f32, z: f32, yaw: f32, len: f32) -> (f32, f32) {
    crate::rules::clamp_to_circle(x + len * fwd_x(yaw), z + len * fwd_z(yaw), k.arena_radius - k.hs_arena_in)
}

/// port: HS-HAND — x y z of E's sim hand: the chain's near end.
pub fn hand(m: &Match, e: Entity) -> [f32; 3] {
    let (p, yaw, k) = (pos_of(m, e), yaw_of(m, e), &m.knobs);
    [p[0] + k.hs_hand_ahead * fwd_x(yaw), p[1] + k.hs_hand_up, p[2] + k.hs_hand_ahead * fwd_z(yaw)]
}

/// port: HS-CHAIN-SEG — the pulls' :seg-fn: the chain from E's anchor to his hand this frame, its radius.
pub fn chain_seg(m: &mut Match, e: Entity) -> [f32; 7] {
    let a = hs(m, e).anchor;
    let h = hand(m, e);
    [a[0], m.knobs.hs_anchor_up, a[1], h[0], h[1], h[2], m.knobs.hs_seg_r]
}

/// port: HS-FOE-SEG — S1's K2 / K3 :seg-fn: the chain from E's sim hand to his opponent's centre.
pub fn foe_seg(m: &mut Match, e: Entity) -> [f32; 7] {
    let q = pos_of(m, opp_of(m, e));
    let h = hand(m, e);
    [q[0], q[1] + m.knobs.hs_anchor_up, q[2], h[0], h[1], h[2], m.knobs.hs_seg_r]
}

/// port: HS-CHAIN-SEG-TO — the chain from E's sim hand toward his opponent's centre, its far end there or REACH m from E's feet on
/// that line, whichever is nearer.
pub fn chain_seg_to(m: &Match, e: Entity, reach: f32) -> [f32; 7] {
    let (p, q) = (pos_of(m, e), pos_of(m, opp_of(m, e)));
    let (dx, dz) = (q[0] - p[0], q[2] - p[2]);
    let d = hypot(dx, dz);
    let kk = if d > reach { reach / d } else { 1.0 };
    let h = hand(m, e);
    [p[0] + kk * dx, q[1] + m.knobs.hs_anchor_up, p[2] + kk * dz, h[0], h[1], h[2], m.knobs.hs_seg_r]
}

/// port: HS-CORE-SEG — the core system's link segments' :seg-fn (§26): the chain to the victim within `*hs-core-chain*`.
pub fn core_seg(m: &mut Match, e: Entity) -> [f32; 7] {
    chain_seg_to(m, e, m.knobs.hs_core_chain)
}

/// port: HS-HAND-DIST — how far E's sim hand is from his anchor, on the ground.
pub fn hand_dist(m: &mut Match, e: Entity) -> f32 {
    let a = hs(m, e).anchor;
    let h = hand(m, e);
    hypot(h[0] - a[0], h[2] - a[1])
}

/// port: HS-ANCHOR! — E's anchor := (X Z), clamped into the arena.
pub fn set_anchor(m: &mut Match, e: Entity, x: f32, z: f32) {
    let (x, z) = crate::rules::clamp_to_circle(x, z, m.knobs.arena_radius - m.knobs.hs_arena_in);
    let st = hs(m, e);
    (st.anchor, st.anchored) = ([x, z], true);
}

/// port: HS-N1-ANCHOR! — NS1b / NS1c's anchor (a look, §27.9): on the victim while he is inside the sweep (MV's reach, NAGI's arc,
/// outside the dead zone unless a cancel unlocked it), else NAGI's far end along E's facing.
pub fn n1_anchor(m: &mut Match, e: Entity, mv: &Move) {
    let (p, q, yaw) = (pos_of(m, e), pos_of(m, opp_of(m, e)), yaw_of(m, e));
    let (dx, dz) = (q[0] - p[0], q[2] - p[2]);
    let d = hypot(dx, dz);
    let lo = super::hooks::min_reach(m, e, m.knobs.hs_k_dead).unwrap_or(0.0);
    let half = libm::cosf(m.knobs.hs_k1_arc as f32 * 0.5 * 0.017453292);
    if lo <= d && d <= mv.reach && dx * fwd_x(yaw) + dz * fwd_z(yaw) >= d * half {
        set_anchor(m, e, q[0], q[2]);
    } else {
        let (x, z) = anchor_point(&m.knobs, p[0], p[2], yaw, mv.reach);
        set_anchor(m, e, x, z);
    }
}
