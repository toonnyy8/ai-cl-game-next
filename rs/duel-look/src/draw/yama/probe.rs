//! port: duel/lisp/yama.lisp YAMA-DEBUG's look halves (`LookEvent::KitProbe` of Yamamoto): YAMA-CINE-AT's STAMPS-CLEAR (87450-87452,
//! 87482-87487), YAMA-TOPDOWN-CAM (87480) and the footprints' toggle (87481).
use crate::scene::Scene;
use duel_sim::math::{fwd_x, fwd_z};
use duel_sim::state::Match;

/// The look half of his debug command CODE.
pub fn probe(sc: &mut Scene, m: &Match, code: i64) {
    match code {
        87480 => topdown_cam(sc, m),
        87481 => sc.fl.kits.ya.footprints = !sc.fl.kits.ya.footprints,
        // YAMA-CINE-AT: (stamps-clear), the last still's stamps
        _ => sc.fx.stamps.clear(),
    }
}

/// port: yama.lisp YAMA-TOPDOWN-CAM — a camera looking down on the stage 4.5 m ahead of P1 from 9.5 m up, or the game's camera again
/// (a shot outside a cinematic: the next cinematic drops it).
fn topdown_cam(sc: &mut Scene, m: &Match) {
    if sc.cine.cam {
        sc.cine.cam = false;
    } else {
        let (p, yaw) = (duel_sim::fighter::pos_of(m, m.p1), duel_sim::fighter::yaw_of(m, m.p1));
        let (cx, cz) = (p[0] + 4.5 * fwd_x(yaw), p[2] + 4.5 * fwd_z(yaw));
        sc.cine_cam(cx - 1.2 * fwd_x(yaw), 9.5, cz - 1.2 * fwd_z(yaw), cx, 0.0, cz);
    }
}
