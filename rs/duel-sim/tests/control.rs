//! M5 Task 10: tests/duel-control-test.lisp's checks outside its PRACTICE part (that part, lines 267-343, is `tests/practice.rs`), ported
//! check for check, each naming its Lisp line: the buffer window, consume and hold on the game's vpad (`*vpad-actions*`, `*input-buffer*`),
//! `*commands*`' priority and modifier combos, the stick and STICK-TOWARD-STRAFE, a device read through P1's / P2's bindings equal to
//! injection, CONTROLS' rebinds and codes, the flush, SETTINGS' rows and pages, ONE-HAND-ON-P, UP-FLICK-HOHO-P and the HUD's Konpaku at
//! stake. The recogniser-bound checks (226-264) are duel-look `tests/touch.rs` `control_lisp_touch`; KEY-PROMPT's and BIND-LABEL's
//! texts (141-143, 145's prompt half, 159's labels) duel-look `hud/webhud.rs`' tests.
use duel_data::Data;
use duel_sim::components::State;
use duel_sim::control::{konpaku_at_stake, one_hand_on_p, up_flick_hoho_p, Bindings, Dev, BIND_N};
use duel_sim::fighter::{Cmd, COMMANDS};
use duel_sim::keys::Keys;
use duel_sim::knobs::Knobs;
use duel_sim::math::deg;
use duel_sim::pads::Pads;
use duel_sim::rules::stick_toward_strafe;
use duel_sim::settings::{bind_from_code, setting_from_page};
use duel_sim::state::Match;
use duel_sim::vpad::{Mod, Vpad};

fn data() -> &'static Data {
    static D: std::sync::OnceLock<Data> = std::sync::OnceLock::new();
    D.get_or_init(Data::embedded)
}
fn knobs() -> Knobs {
    Knobs::from(data()).expect("knobs")
}
fn new_vpad() -> Vpad {
    Vpad::duel(data(), &knobs()).expect("vpad")
}
fn ix(vp: &Vpad, a: &str) -> usize {
    vp.index(a).expect("an action")
}
fn steps(vp: &mut Vpad, n: usize) {
    for _ in 0..n {
        vp.begin_step();
    }
}
/// The test's TAP: ACTION down for one step, released at the next.
fn tap(vp: &mut Vpad, a: usize) {
    vp.begin_step();
    vp.set(a, true);
    vp.begin_step();
    vp.set(a, false);
}
fn table() -> [(Cmd, usize, Mod); 6] {
    COMMANDS.map(|(c, b, m)| (c, b as usize, m))
}
/// The test's COMMAND: `(vpad-command vp *commands* allowed)` as (command, its button's name).
fn command(vp: &Vpad, allowed: &[Cmd]) -> Option<(Cmd, String)> {
    let t = table();
    vp.command(&t, allowed).map(|(c, b)| (*c, vp.actions[b].clone()))
}
fn cmd(c: Cmd, b: &str) -> Option<(Cmd, String)> {
    Some((c, b.to_string()))
}
/// The test's PRESSED: a fresh vpad, one step, ACTIONS down.
fn pressed(actions: &[&str]) -> Vpad {
    let mut vp = new_vpad();
    vp.begin_step();
    for a in actions {
        let i = ix(&vp, a);
        vp.set(i, true);
    }
    vp
}
fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn control_lisp_vpad_and_commands() {
    // 24: the nine actions
    let vp = new_vpad();
    assert!(vp.actions.len() == 9 && vp.press.len() == 9);
    // 26-51: the buffer window, consume, hold
    let mut vp = new_vpad();
    let (q, flash, guard) = (ix(&vp, "quick"), ix(&vp, "flash"), ix(&vp, "guard"));
    vp.begin_step();
    vp.set(q, true);
    assert!(vp.pressed(q, None) && vp.down(q) && vp.held_for(q) == 1, "30");
    vp.set(q, false);
    steps(&mut vp, 9);
    assert!(vp.pressed(q, None), "33: the 10th step, still buffered");
    steps(&mut vp, 1);
    assert!(!vp.pressed(q, None), "35: the 11th, gone");
    assert!(!vp.pressed(flash, None), "36");
    tap(&mut vp, flash);
    assert!(vp.pressed(flash, None) && !vp.pressed(flash, Some(1)), "38: WITHIN narrows it");
    vp.consume(flash);
    assert!(!vp.pressed(flash, None), "40");
    vp.begin_step();
    vp.set(guard, true);
    vp.consume(guard);
    steps(&mut vp, 3);
    vp.set(guard, true);
    assert!(vp.down(guard) && !vp.pressed(guard, None) && vp.held_for(guard) == 4, "45: a consumed hold needs a release");
    vp.set(guard, false);
    assert!(!vp.down(guard) && vp.held_for(guard) == 0, "47");
    vp.set(guard, true);
    assert!(vp.pressed(guard, None), "49");
    vp.clear();
    assert!(!vp.down(guard) && !vp.pressed(guard, None) && command(&vp, &[]).is_none(), "51");

    // 55-88: priority and modifier combos (DUEL_CORE's table)
    let c = |a: &[&str]| command(&pressed(a), &[]);
    assert_eq!(c(&["quick"]), cmd(Cmd::Q, "quick"), "60");
    assert_eq!(c(&["mod", "quick"]), cmd(Cmd::Sp, "quick"), "61");
    assert_eq!(c(&["step"]), cmd(Cmd::Step, "step"), "62");
    assert_eq!(c(&["mod", "step"]), cmd(Cmd::Hoho, "step"), "63");
    assert_eq!(c(&["awaken"]), cmd(Cmd::Burst, "awaken"), "64");
    assert_eq!(c(&["mod", "awaken"]), cmd(Cmd::Awaken, "awaken"), "65");
    assert_eq!(c(&["quick", "step"]), cmd(Cmd::Step, "step"), "66: escape first");
    assert_eq!(c(&["mod", "quick", "step"]), cmd(Cmd::Hoho, "step"), "67");
    assert_eq!(c(&["mod", "quick", "awaken"]), cmd(Cmd::Awaken, "awaken"), "68: the awakening before the SP");
    assert_eq!(c(&["flash"]), None, "69: K, L, U, I, O start nothing");
    assert!(["sig", "guard", "breaker", "kikon"].iter().all(|a| c(&[a]).is_none()), "70");
    let mut vp = new_vpad();
    vp.begin_step();
    let (q, md) = (ix(&vp, "quick"), ix(&vp, "mod"));
    vp.set(q, true);
    vp.set(md, true);
    assert_eq!(command(&vp, &[]), cmd(Cmd::Sp, "quick"), "74: the modifier at press time, any order in a step");
    let mut vp = pressed(&["quick"]);
    vp.begin_step();
    vp.set(md, true);
    assert_eq!(command(&vp, &[]), cmd(Cmd::Q, "quick"), "77: mod later, still an attack");
    let mut vp = pressed(&["mod", "quick"]);
    vp.begin_step();
    vp.set(md, false);
    assert_eq!(command(&vp, &[]), cmd(Cmd::Sp, "quick"), "80: mod released, still the SP");
    assert_eq!(command(&pressed(&["quick"]), &[Cmd::Sp, Cmd::Hoho]), None, "82: ALLOWED filters");
    assert_eq!(command(&pressed(&["quick", "mod"]), &[Cmd::Sp, Cmd::Hoho]), cmd(Cmd::Sp, "quick"), "83");
    assert_eq!(command(&pressed(&["mod", "quick"]), &[Cmd::Q]), None, "84: a modified press never falls back");
    let mut vp = pressed(&["quick", "step"]);
    let b = vp.command(&table(), &[]).unwrap().1;
    vp.consume(b);
    assert_eq!(command(&vp, &[]), cmd(Cmd::Q, "quick"), "88: nothing left under the consumed button");

    // 91-103: the stick, relative directions
    let mut vp = new_vpad();
    vp.stick(3.0, 4.0);
    assert!(near(vp.sx, 0.6) && near(vp.sy, 0.8), "93: clamped to unit length");
    vp.stick(0.3, 0.0);
    assert!(near(vp.sx, 0.3), "95");
    vp.stick(1.0, 0.0);
    let (to, st) = stick_toward_strafe(vp.sx, vp.sy, 0.0, 0.0, 0.0, 0.0, -5.0);
    assert!(near(to, 0.0) && near(st, 1.0), "99: the camera behind, right strafes right");
    vp.stick(0.0, 1.0);
    let (to, st) = stick_toward_strafe(vp.sx, vp.sy, deg(90.0), 0.0, 0.0, -5.0, 0.0);
    assert!(near(to, 1.0) && near(st, 0.0), "103: from a side camera, at the opponent");

    // 163-171: a refused top command doesn't hide the next; the flush
    let mut vp = new_vpad();
    vp.begin_step();
    let (aw, q) = (ix(&vp, "awaken"), ix(&vp, "quick"));
    vp.set(aw, true);
    vp.set(q, true);
    let walk: Vec<Cmd> = COMMANDS.iter().filter(|(_, b, m)| vp.command_pressed_p(*b as usize, *m)).map(|x| x.0).collect();
    assert_eq!(walk, [Cmd::Burst, Cmd::Q], "166");
    let mut vp = new_vpad();
    vp.begin_step();
    vp.set(guard, true);
    vp.set(q, true);
    vp.flush();
    assert!(vp.down(guard) && !vp.pressed(q, None) && command(&vp, &[]).is_none(), "171: presses forgotten, holds kept");
}

/// 107-136: a device read through the bindings (keys.rs `read_vpad_with`, VPAD-READ!) equals injection (VPAD-SET!), step by step.
#[test]
fn control_lisp_device_is_injection() {
    let d = data();
    let b = Bindings::defaults(d);
    let sc = |k: &str| duel_sim::control::scancode(d, k);
    let held = |ks: &[&str]| {
        let mut keys = Keys::default();
        for k in ks {
            keys.key(sc(k), true);
        }
        keys
    };
    let (mut dev, mut inj) = (new_vpad(), new_vpad());
    // (P1's defaults, `*p1-default-bindings*`: quick J, step SPACE, mod LSHIFT, awaken P; the other actions unbound)
    let bound = |a: &str| match a {
        "quick" => Some("j"),
        "step" => Some("space"),
        "mod" => Some("lshift"),
        "awaken" => Some("p"),
        _ => None,
    };
    let script: [&[&str]; 9] = [&["j"], &[], &["lshift", "j"], &["lshift"], &[], &["lshift", "p"], &[], &["space", "w", "d"], &[]];
    for frame in script {
        let keys = held(frame);
        dev.begin_step();
        keys.read_vpad(&b, 0, &mut dev);
        inj.begin_step();
        for i in (0..inj.actions.len()).rev() {
            // (any order)
            let on = bound(&inj.actions[i]).is_some_and(|k| frame.contains(&k));
            inj.set(i, on);
        }
        assert!(dev.downs == inj.downs && dev.press == inj.press && dev.modded == inj.modded, "120 {frame:?}");
        assert_eq!(command(&dev, &[]), command(&inj, &[]), "120 {frame:?}");
    }
    let aw = ix(&dev, "awaken");
    assert!(dev.pressed(aw, Some(4)), "125: Shift+P = the awakening");
    assert!(near(dev.sx, 0.0) && near(dev.sy, 0.0), "126: the last frame holds nothing");
    dev.begin_step();
    held(&["w", "d"]).read_vpad(&b, 0, &mut dev);
    assert!(near(dev.sx, std::f32::consts::FRAC_1_SQRT_2) && near(dev.sy, std::f32::consts::FRAC_1_SQRT_2), "129: W+D, the diagonal stick (the Lisp: 0.7071)");
    // 130-136: P2's numpad mod + the attack = the SP; the analog stick passes through
    let mut vp = new_vpad();
    vp.begin_step();
    held(&["kp-enter", "kp-1"]).read_vpad_with(&b, 1, &mut vp, &Pads::default(), 0.0, -1.0, |_| false);
    assert_eq!(command(&vp, &[]), cmd(Cmd::Sp, "quick"), "135");
    assert!(near(vp.sy, -1.0), "136");
}

/// 139-161: CONTROLS' rebinds (a swap; one keyboard over both players, a pad per player), the codes and the reset.
#[test]
fn control_lisp_rebinds() {
    let d = data();
    let list = |k: &str| -> Vec<&str> { d.tuning[k].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect() };
    let (keys, pads, acts) = (list("*BIND-KEYS*"), list("*BIND-PADS*"), list("*BIND-ACTIONS*"));
    let row = |a: &str| acts.iter().position(|x| *x == a).unwrap();
    let at = |l: &[&str], n: &str| l.iter().position(|x| *x == n).unwrap() as u8;
    let dflt = Bindings::defaults(d);
    let mut b = dflt;
    let n = |b: &Bindings, side: usize, a: &str, dev: Dev| match dev {
        Dev::Key => keys[b.key[side][row(a)] as usize],
        Dev::Pad => pads[b.pad[side][row(a)] as usize],
    };
    // 141-143: the default names the prompts are made of (the prompts' texts: duel-look webhud.rs)
    assert_eq!((n(&b, 0, "mod", Dev::Key), n(&b, 0, "quick", Dev::Key)), ("lshift", "j"), "141");
    assert_eq!(n(&b, 0, "awaken", Dev::Pad), "y", "142");
    assert_eq!(n(&b, 1, "quick", Dev::Key), "kp-1", "143");
    assert!(b.rebind(d, 0, row("quick"), Dev::Key, at(&keys, "k")), "144: J -> K, nobody else on K");
    assert_eq!(n(&b, 0, "quick", Dev::Key), "k", "145");
    assert!(!b.rebind(d, 0, row("quick"), Dev::Key, at(&keys, "k")), "146: the same key, nothing");
    assert!(b.rebind(d, 0, row("step"), Dev::Key, at(&keys, "up")), "147: P2's UP");
    assert!(n(&b, 0, "step", Dev::Key) == "up" && n(&b, 1, "up", Dev::Key) == "space", "148: P2 takes SPACE");
    assert!(b.rebind(d, 1, row("quick"), Dev::Pad, at(&pads, "a")), "149");
    assert_eq!(
        [n(&b, 1, "quick", Dev::Pad), n(&b, 1, "step", Dev::Pad), n(&b, 0, "quick", Dev::Pad), n(&b, 0, "step", Dev::Pad)],
        ["a", "x", "x", "a"],
        "150: P2's pad swaps, P1's untouched"
    );
    let code = b.code(&dflt, 0, row("quick"), Dev::Key);
    assert!(b.code(&dflt, 0, row("mod"), Dev::Key) == 0 && code == 1 + at(&keys, "k") as i64, "151: BIND-CODE");
    let m = Match::new(d);
    assert!(
        bind_from_code(&m, code, Dev::Key) == Some(at(&keys, "k")) && bind_from_code(&m, 0, Dev::Key).is_none()
            && bind_from_code(&m, 999, Dev::Pad).is_none(),
        "151: BIND-FROM-CODE"
    );
    assert_ne!(b, dflt);
    b = Bindings::defaults(d); // (RESET-BINDINGS, screens/set.rs)
    assert_eq!(b, dflt, "155");
    for side in 0..2 {
        for i in 0..BIND_N {
            assert!((b.key[side][i] as usize) < keys.len() && (b.pad[side][i] as usize) < pads.len(), "156");
        }
    }
    assert_eq!(acts.len(), list("*BIND-ROW-NAMES*").len(), "159's first half (its labels: webhud.rs)");
    // 161: every CONTROLS action is bound for both players (Bindings::defaults asserts each, "a bound action")
    for p in ["*P1-DEFAULT-BINDINGS*", "*P2-DEFAULT-BINDINGS*"] {
        let pl = d.tuning[p].as_array().unwrap();
        assert!(acts.iter().all(|a| pl.chunks(2).any(|kv| kv[0].as_str() == Some(a) && kv[1].as_array().is_some_and(|v| !v.is_empty()))), "161 {p}");
    }
}

/// 174-201: SETTINGS (the rows as data, tuning.json `*settings*`: what the look side's `apply_settings` and SET-SETTING read), the
/// page values, ONE-HAND-ON-P, UP-FLICK-HOHO-P.
#[test]
fn control_lisp_settings() {
    let d = data();
    let rows = d.tuning["*SETTINGS*"].as_array().unwrap();
    let pos = |k: &str| rows.iter().position(|r| r[0] == k).unwrap();
    let label = |r: usize, i: usize| rows[r][2][i].as_str().unwrap();
    let value = |r: usize, i: usize| rows[r][4][i].as_f64().unwrap();
    let m = Match::new(d);
    let ix = m.settings.ix;
    let labels: Vec<&str> = (0..rows.len()).map(|r| label(r, ix[r] as usize)).collect();
    assert_eq!(labels, ["AUTO", "RIGHT", "50%", "3", "BEHIND", "ON", "OFF", "OFF", "OFF", "OFF", "5", "ON"], "175 (+ PAINT FLAKES, 2026-12-20)");
    let (ts, fl, cam) = (pos("tap-split"), pos("flick"), pos("camera"));
    assert!(value(ts, ix[ts] as usize) == 0.5 && value(fl, ix[fl] as usize) == 28.0 && label(cam, ix[cam] as usize) == "BEHIND", "176");
    assert!(rows.iter().all(|r| r[4].is_null() || r[4].as_array().unwrap().len() == r[2].as_array().unwrap().len()), "178");
    assert!((3..=5).contains(&rows[fl][2].as_array().unwrap().len()), "179");
    let vol = pos("volume");
    let vs: Vec<f64> = rows[vol][4].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    assert!(vs[ix[vol] as usize] == 1.0 && vs[0] == 0.0 && vs.windows(2).all(|w| w[0] < w[1]), "180: VOLUME full by default, 0 mutes, rising");
    let (hand, p) = (pos("hand"), |r, v| setting_from_page(&m, r, v));
    assert!(
        p(hand, 2) == 1 && p(hand, 1) == 0 && p(hand, 0) == 1 && p(hand, 3) == 1 && p(hand, -1) == 1 && p(ts, 0) == 2 && p(ts, 5) == 4
            && p(ts, 6) == 2,
        "183: option index + 1; 0 or out of range, the default"
    );
    let table: Vec<Vec<bool>> =
        (0..3u8).map(|ch| [(true, true), (true, false), (false, true), (false, false)].iter().map(|&(c, pt)| one_hand_on_p(ch, c, pt)).collect()).collect();
    assert_eq!(table, [[true, false, false, false], [true, true, true, false], [false, false, false, false]], "188");
    let mut ix = m.settings.ix;
    (ix[fl], ix[hand]) = (4, 0);
    assert!(value(fl, ix[fl] as usize) == 18.0 && ix[hand] == 0 && label(hand, ix[hand] as usize) == "LEFT", "194: the value follows the index");
    // 201: what an up-flick is
    assert!(
        up_flick_hoho_p(State::Move, false, false) && !up_flick_hoho_p(State::Move, true, false) && !up_flick_hoho_p(State::Idle, false, false)
            && up_flick_hoho_p(State::Idle, false, true) && up_flick_hoho_p(State::Guard, false, true) && !up_flick_hoho_p(State::Stun, false, false),
        "201"
    );
}

/// 345-348: the HUD's Konpaku at stake: the attacker's form's Kikon worth, capped at what is left and at a Kikon's max.
#[test]
fn control_lisp_konpaku_at_stake() {
    let k = knobs();
    let max_event = data().tuning["*KIKON-MAX-EVENT*"].as_i64().unwrap();
    assert_eq!([2, 3, 4, 5].map(|c| konpaku_at_stake(&k, 9, c)), [2, 3, 4, 5.min(max_event)], "347");
    assert!(konpaku_at_stake(&k, 3, 4) == 3 && konpaku_at_stake(&k, 1, 2) == 1 && konpaku_at_stake(&k, 0, 3) == 0, "348");
}
