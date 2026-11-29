//! port: duel/lisp/yama.lisp YAMA-DEBUG (87000-87999, docs/duel/DUEL_GAMEPLAY.md "Debug commands"): Task 2's sim scenes — 87000+k
//! human P1 Yamamoto vs an idle Kenpachi k / 10 m apart, 87200+n vs Ichigo (n 0) / Hisagi, 87301-87303 P1's pointer, 87400 / 87401 his
//! NS / J1, 87410-87419 and 87460-87479 a Shikai / 爆炎 segment on its own (CORE-START!), 87490 P2 moved 3 m to P1's right, 87500+h his
//! heat, 87700+r / 87800+r P1's / P2's Reishi, 87900 the probe line, 87901 the phone's deck setting. The Bankai's, the looks' and the
//! cinematics' commands (87420-87459, 87480-87487, 87601-87699, 87910-87999) stop `unported!` until Tasks 3, 6 and 7 port them; any
//! other number logs "no debug command", as the Lisp. Every command ends with the probe line.
use super::fire::live_hz;
use super::state::ys;
use crate::cl::fmt_fixed_f32 as f2;
use crate::components::{Button, Character, HazardKind};
use crate::cpu::Search;
use crate::debug::{ensure_battle, force_cmd, full_gauges, place};
use crate::fighter::{fighter, id_of, kit_of};
use crate::state::Match;

/// The command's scene, then the probe line.
pub fn yama_debug(m: &mut Match, s: &mut Search, c: i64) {
    let unp = |m: &mut Match| -> () { crate::unported!(m, Box::leak(format!("debug {c}").into_boxed_str())) };
    let p1 = m.p1;
    match c {
        87000..=87199 => scene(m, s, Character::Kenpachi, (c - 87000) as f32 / 10.0),
        87200..=87299 => scene(m, s, if c == 87200 { Character::Ichigo } else { Character::Hisagi }, 2.0),
        87301..=87303 => m.fighter.get_mut(p1).expect("P1").ptr = c - 87300,
        87400 => {
            crate::core_sim::core_sp_start(m, p1);
        }
        87401 => force_cmd(m, p1, "q"),
        87410..=87419 | 87460..=87465 => {
            let names = ["ya-n1a", "ya-n1b", "ya-n1c", "ya-n2a", "ya-n2b", "ya-n2c", "ya-n3a", "ya-n3b", "ya-n3c", "ya-sa"];
            let n = if c < 87460 { names[(c - 87410) as usize] } else { ["ya-as1", "ya-as2", "ya-as2b", "ya-as3", "ya-as3b", "ya-as3c"][(c - 87460) as usize] };
            let x = crate::kit::find_move(m.data, n).expect("his move"); // (FIND-MOVE: the Shikai's, whatever P1's kit)
            let id = id_of(m, x);
            crate::core_sim::core_start(m, p1, id, Some(Button::Quick));
        }
        87470..=87479 => {
            let n = [
                "ya-b-n1a", "ya-b-n1b", "ya-b-n1c", "ya-b-n2a", "ya-b-n2b", "ya-b-n2c", "ya-b-n3a", "ya-b-n3b", "ya-b-n3c", "ya-b-sa",
            ][(c - 87470) as usize];
            let Some(x) = crate::kit::kit_move(m.data, kit_of(m, p1), n) else { return unp(m) }; // (P1 not in 爆炎: the Lisp's error)
            let id = id_of(m, x);
            crate::core_sim::core_start(m, p1, id, Some(Button::Quick));
        }
        87490 => {
            let yaw = crate::fighter::yaw_of(m, p1);
            let q = &mut m.transform.get_mut(m.p2).expect("P2").pos;
            q[0] += 3.0 * libm::cosf(yaw);
            q[2] -= 3.0 * libm::sinf(yaw);
        }
        87420..=87443 | 87445..=87452 | 87456 | 87457 | 87480..=87487 | 87601..=87699 | 87910..=87999 => unp(m),
        87500..=87600 => m.gauges.get_mut(p1).expect("gauges").meter = (c - 87500) as f32,
        87701..=87799 => m.gauges.get_mut(p1).expect("gauges").reishi = (c - 87700).into(),
        87801..=87899 => {
            let p2 = m.p2;
            m.gauges.get_mut(p2).expect("gauges").reishi = (c - 87800).into();
        }
        87900 => {}
        87901 => m.settings.one_hand = m.settings.one_hand_effective_p(), // (the phone's deck: its look is Task 5's)
        _ => m.log.push(format!("duel yamamoto: no debug command {c}")), // log-msg
    }
    probe_line(m, &format!("cmd {c}"));
}

/// The scene of 87000+k / 87200+n: Yamamoto P1 vs C2 (both CPUs off) DIST m apart, full gauges.
fn scene(m: &mut Match, s: &mut Search, c2: Character, dist: f32) {
    ensure_battle(m, s, Character::Yamamoto, c2, false);
    place(m, dist);
    let (p1, p2) = (m.p1, m.p2);
    full_gauges(m, p1, None);
    full_gauges(m, p2, None);
}

/// port: YAMA-PROBE-LINE — a `duel probe yamamoto` line (log-msg): P1's form, state, move, pointer, flash-step, heat, Reishi, the marks,
/// 西's charge x and garb level, his live ring; P2's state and Reishi; the distance. (YS attaches P1's YSS.)
pub fn probe_line(m: &mut Match, tag: &str) {
    let (p1, p2) = (m.p1, m.p2);
    let ring = live_hz(m, p1, HazardKind::YaRing).map_or("-".to_string(), |r| {
        let z = m.hazard.get(r).unwrap();
        format!("{} {} age {}", f2(z.x, 2), f2(z.z, 2), z.age)
    });
    let y = ys(m, p1).clone();
    let f = fighter(m, p1);
    let (g1, g2) = (m.gauges.get(p1).expect("gauges"), m.gauges.get(p2).expect("gauges"));
    let mvn = f.mv.map_or("NIL".to_string(), |id| crate::fighter::mv(m, id).name.to_uppercase());
    let st = |e| crate::fighter::state_of(m, e).map_or("NIL".to_string(), |s| s.to_string());
    let l = format!(
        "duel probe yamamoto {tag} t {} p1 {} {} {mvn} ptr {} fs {} heat {} r{} marks {} charge {} garb {} ring {ring} | p2 {} r{} | d {}",
        m.match_tick,
        f.form,
        st(p1),
        f.ptr,
        f2(g1.fs, 1),
        f2(g1.meter, 1),
        g1.reishi,
        y.marks,
        f2(f.charge_mult, 1),
        y.garb,
        st(p2),
        g2.reishi,
        f2(f.dist, 2)
    );
    m.log.push(l);
}
