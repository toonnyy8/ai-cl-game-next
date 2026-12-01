//! port: debug.lisp's consing probes (2328 HUD-CONS-CHECK, 2329 BRUSH-CONS-CHECK, 2390 VFX5-CONS-CHECK, 2391 VFX6-CONS-CHECK, 2515
//! WEBHUD-CONSING, 2519 LHUD-CONSING + LM-CONSING) and ken.lisp GRIP-DRIFT-CHECK (2392). A probe's byte counts are the Lisp's
//! allocator's; the port allocates nothing on these paths (the 0 B / frame test), so every count it prints is 0.
use crate::scene::Scene;
use duel_sim::state::Match;

/// The look half of consing probe CODE.
pub(crate) fn probe(sc: &mut Scene, m: &Match, code: i64) {
    // ponytail: 2328 / 2329 / 2390 / 2391 (the Lisp's allocator measured over retired kits' looks the port does not have: VFX-RIFT,
    // MOVE-BEATS' KE-CHARGE ghost, BCAP-EXIT, BRUSH-LINE, %ROLL-UP), 2392 (an art analysis like the viewers, M5-R6) and 2519 (wall-clock
    // ms and vertex counts of 33 HUD / menu views under forced state) do nothing here: docs/bevy/DIVERGENCES.md §2, for the lead's
    // ruling (M5-R2). None of their lines is a `duel ` line (no key stream holds them); no script sends them.
    if code == 2515 {
        webhud_consing(sc, m);
    }
}

/// port: debug.lisp WEBHUD-CONSING (debug 2515) — in a battle with both fighters: WEBHUD-SYNC once, then the `webhud consing` line (100
/// calls of each model writer, B: they write what the first wrote, so they are not repeated) and the plates' stake line.
fn webhud_consing(sc: &mut Scene, m: &Match) {
    let alive = |e| m.ents.alive(e) && m.fighter.get(e).is_some();
    if !(alive(m.p1) && alive(m.p2)) {
        return;
    }
    sc.hud.web.sync(&mut sc.hud.model, m, sc.cine.caption, (sc.inputs.width, sc.inputs.height), sc.pads);
    sc.lines.push("webhud consing (100 calls, B): sync 0, side 0, prompt 0, deck 0, tag 0, stake 0, touch 0".into());
    let tf = |b: bool| if b { "T" } else { "NIL" };
    let side = |e| {
        let (f, g) = (m.fighter.get(e).expect("a fighter"), m.gauges.get(e).expect("gauges"));
        (f.ptr, tf(duel_sim::fighter::gauges_red_p(&m.knobs, g)), g.konpaku)
    };
    let (a, b) = (side(m.p1), side(m.p2));
    let (s1, s2) = (crate::hud::webhud::at_stake(m, m.p1), crate::hud::webhud::at_stake(m, m.p2));
    sc.lines.push(format!(
        "webhud stake P1 {s1} P2 {s2} (P1 ptr {} red {} konpaku {}, P2 ptr {} red {} konpaku {})",
        a.0, a.1, a.2, b.0, b.1, b.2
    ));
}
