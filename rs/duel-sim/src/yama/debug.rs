//! port: duel/lisp/yama.lisp YAMA-DEBUG (87000-87999, docs/duel/DUEL_GAMEPLAY.md "Debug commands"): 87000+k human P1 Yamamoto vs an
//! idle Kenpachi k / 10 m apart, 87200+n vs Ichigo (n 0) / Hisagi, 87301-87303 P1's pointer, 87400 / 87401 his NS / J1, 87410-87419
//! and 87460-87479 a Shikai / 爆炎 segment on its own (CORE-START!), the Bankai's 87420-87436 / 87438 (a segment, an AS segment, 南's SA
//! on its own), 87437 (an :armored event), 87440 (the awakening), 87441-87443 (a mark), 87445 (marks and garb cleared), 87446 (the
//! Bankai at once), 87447 (the `duel yamamoto switch` line), 87456 / 87457 (西's garb level), 87450-87452 / 87482-87487 (a Kikon
//! cinematic from frame 0: YAMA-CINE-AT), 87601-87699 / 87910-87999 (the running cinematic held), 87490 P2 moved 3 m to P1's right,
//! 87500+h his heat, 87700+r / 87800+r P1's / P2's Reishi, 87900 the probe line, 87901 the phone's deck setting. The looks' own
//! commands (87448 / 87449's consing lines, 87480's camera, 87481's footprints) go to the look (`LookEvent::KitProbe`, draw/yama/probe.rs);
//! a 爆炎 / Bankai segment with P1 not in that form (the Lisp's error) halts (`Match.fatal`, M5-R4 a); any other number logs "no debug command", as
//! the Lisp. Every command ends with the probe line.
use super::fire::live_hz;
use super::state::ys;
use crate::cl::fmt_fixed_f32 as f2;
use super::cine::YaCine;
use crate::cine::CineName;
use crate::components::{Button, Character, Form, HazardKind};
use crate::cpu::Search;
use crate::debug::{ensure_battle, force_cmd, full_gauges, place};
use crate::fighter::{fighter, id_of, kit_of};
use crate::look::{Event, LookEvent};
use crate::state::Match;

/// The command's scene, then the probe line.
pub fn yama_debug(m: &mut Match, s: &mut Search, c: i64) {
    let unp = |m: &mut Match| crate::debug::scenes::fatal(m, "yama-debug: P1 not in that segment's form");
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
        87420..=87436 => {
            let n = if c < 87430 {
                ["ya-e-n1a", "ya-e-n1b", "ya-e-n1c", "ya-e-n2a", "ya-e-n2b", "ya-e-n2c", "ya-e-n3a", "ya-e-n3b", "ya-e-n3c", "ya-e-as4"][(c - 87420) as usize]
            } else {
                ["ya-e-as1", "ya-e-as2", "ya-e-as2b", "ya-e-as3", "ya-e-as3b", "ya-e-as3c", "ya-e-as4"][(c - 87430) as usize]
            };
            // (KM: P1's kit's move, else the plain one: no error)
            let x = crate::kit::kit_move(m.data, kit_of(m, p1), n).or_else(|| crate::kit::find_move(m.data, n)).expect("his move");
            let id = id_of(m, x);
            crate::core_sim::core_start(m, p1, id, Some(Button::Quick));
        }
        87437 => {
            // (西's armour look, L9: an event only)
            let p = crate::fighter::pos_of(m, p1);
            m.emit(Event::Armored { def: p1, x: p[0], y: 1.2, z: p[2] });
        }
        87438 => {
            let Some(x) = crate::kit::kit_move(m.data, kit_of(m, p1), "ya-e-sa3") else { return unp(m) }; // (P1 not in the Bankai: the Lisp's error)
            let id = id_of(m, x);
            crate::core_sim::core_start(m, p1, id, Some(Button::Quick));
        }
        87440 => crate::gauges::awaken(m, p1),
        87441..=87443 => super::bankai::mark_bang(m, p1, c - 87440),
        87445 => {
            let y = ys(m, p1);
            (y.marks, y.as4, y.garb) = (0, false, 0);
        }
        87456 | 87457 => ys(m, p1).garb = c - 87455,
        87446 => {
            m.gauges.get_mut(p1).expect("gauges").awakened = true;
            crate::gauges::set_form(m, p1, Form::Bankai);
            crate::fighter::to_idle(m, p1, 0.0);
        }
        87450..=87452 => cine_at(m, s, c, [YaCine::Higashi, YaCine::Nishi, YaCine::Minami][(c - 87450) as usize], Form::Bankai),
        87482..=87487 => {
            let k = [YaCine::Shiranui, YaCine::Ennetsu, YaCine::Nadegiri][((c - 87482) % 3) as usize];
            cine_at(m, s, c, k, if c < 87485 { Form::Base } else { Form::Blaze });
        }
        87601..=87699 | 87910..=87999 => {
            if let Some(cn) = m.cine.as_mut() {
                cn.hold = Some(2 * (c - if c < 87700 { 87600 } else { 87810 }));
            }
        }
        87447 => {
            let open = if crate::core_sim::core_switch_open_p(m, p1) { "T" } else { "NIL" };
            let l = format!("duel yamamoto switch t {} open {open} form {}", m.match_tick, fighter(m, p1).form);
            m.log.push(l); // log-msg
        }
        // (looks: the consing probes and their lines, the top-down camera, the footprints)
        87448 | 87449 | 87480 | 87481 => m.look(LookEvent::KitProbe { who: Character::Yamamoto, code: c }),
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

/// port: YAMA-CINE-AT — (debug C) the Kikon cinematic K from frame 0, P1 Yamamoto in FORM 3 m from an idle Kenpachi, both set down
/// mid-stage first (CINE-STAGE); no AFTER. Nothing when K already runs in FORM (87601+ holds it).
fn cine_at(m: &mut Match, s: &mut Search, c: i64, k: YaCine, form: Form) {
    let p1 = m.p1;
    if m.cine.as_ref().is_some_and(|cn| cn.name == CineName::Yama(k)) && fighter(m, p1).form == form {
        return;
    }
    crate::cine::abort_cine(m);
    m.look(LookEvent::KitProbe { who: Character::Yamamoto, code: c }); // look: (stamps-clear): the last one's stamps
    m.cine_hold = false;
    scene(m, s, Character::Kenpachi, 3.0);
    let (p1, p2) = (m.p1, m.p2);
    if fighter(m, p1).form != form {
        m.gauges.get_mut(p1).expect("gauges").awakened = form == Form::Bankai;
        crate::gauges::set_form(m, p1, form);
        crate::fighter::to_idle(m, p1, 0.0);
        if form != Form::Bankai {
            m.look(LookEvent::ClearWords); // look: (setf *words* nil): the form's callout left out of the stills
        }
    }
    if form == Form::Blaze {
        m.gauges.get_mut(p1).expect("gauges").meter = 100.0;
    }
    crate::cine::cine_stage(m, p1, p2);
    crate::cine::start_cine(m, CineName::Yama(k), p1, p2, None);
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
    let y = ys(m, p1);
    let (marks, garb) = (y.marks, y.garb);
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
        marks,
        f2(f.charge_mult, 1),
        garb,
        st(p2),
        g2.reishi,
        f2(f.dist, 2)
    );
    m.log.push(l);
}
