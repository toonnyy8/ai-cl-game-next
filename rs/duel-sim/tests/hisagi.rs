//! tests/duel-rules/hisagi.lisp, the same expected values (line numbers in the comments): M4a Task 3's Shikai part (§7-§8 lines 26-213,
//! S1 / S2 lines 225-358, §24.4 lines 943-963, §29 lines 1033-1089) and Review Focus 2's `hss_survives_a_rollout`; M4a Task 4's Bankai
//! part (lines 360-1029, 1049 / 1051's other halves, 1099-1107; the looks' and the HUD's checks: PORTED.md) and Review Focus 1's
//! `form_change_clears_the_chain`.
use duel_data::{Data, Kit, Move};
use duel_sim::combat::{hw_of, HwRef};
use duel_sim::components::{Button, Character, Form, MoveId, Phase, State};
use duel_sim::ecs::Entity;
use duel_sim::hisagi::chain::*;
use duel_sim::hisagi::hooks;
use duel_sim::hisagi::state::*;
use duel_sim::kit::*;
use duel_sim::math::deg;
use duel_sim::rules::{Res, DefState};
use duel_sim::state::Match;
use std::sync::OnceLock;

fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(Data::embedded)
}
fn kit(c: &str, f: &str) -> &'static Kit {
    &data().kits.kits[c][f]
}
fn base() -> &'static Kit {
    kit("hisagi", "base")
}
/// KIT-MOVE of his Shikai.
fn m(n: &str) -> &'static Move {
    kit_move(data(), base(), n).unwrap_or_else(|| panic!("no move {n}"))
}
/// FIND-MOVE.
fn fm(n: &str) -> &'static Move {
    find_move(data(), n).unwrap_or_else(|| panic!("unknown move {n}"))
}
fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}
/// An arc volume's width, degrees (`(/ (* 2 (aref v 2)) (deg 1))`).
fn arc_w(v: &[f32; 6]) -> f32 {
    2.0 * v[2] / deg(1.0)
}

/// T-PAIR: Hisagi (P1, his Shikai) vs C2 (both CPU seats, facing), the log on.
fn pair(c2: Character) -> (Match, Entity, Entity) {
    let mut mm = Match::new(data());
    mm.picks = [Character::Hisagi, c2];
    duel_sim::flow::spawn_pair(&mut mm, true, true);
    mm.log_on = true;
    let (a, b) = (mm.p1, mm.p2);
    (mm, a, b)
}
/// T-AT: E at (X 0 Z) facing YAW.
fn at(mm: &mut Match, e: Entity, x: f32, z: f32, yaw: f32) {
    let t = mm.transform.get_mut(e).unwrap();
    (t.pos, t.yaw) = ([x, 0.0, z], yaw);
}
fn id(mm: &Match, x: &Move) -> MoveId {
    duel_sim::fighter::id_of(mm, x)
}
/// E in move X (state :move, phase :main) at move frame SF.
fn put(mm: &mut Match, e: Entity, x: &Move, sf: i64) {
    let i = id(mm, x);
    let f = mm.fighter.get_mut(e).unwrap();
    (f.state, f.mv, f.phase, f.sf) = (State::Move, Some(i), Some(Phase::Main), sf);
}
fn idle(mm: &mut Match, e: Entity) {
    let f = mm.fighter.get_mut(e).unwrap();
    (f.state, f.mv) = (State::Idle, None);
}
fn st(mm: &Match, e: Entity) -> Hss {
    hs_ref(mm, e)
}
fn on_frame(x: &Move) -> Vec<(i64, String)> {
    x.on_frame.iter().map(|d| (d[0].as_f32().unwrap() as i64, d[1].as_str().unwrap().to_string())).collect()
}
fn hit_cx(mm: &Match, att: Entity, def: Entity, res: Res, x: &'static Move) -> HitCx {
    HitCx { e: att, other: def, res: Some(res), hw: hw_of(mm, HwRef::Move(id(mm, x), 0)), mv: Some(x), hazard: None, ranged: true }
}

/// core.lisp ROUTE: the links a string plays when every link makes contact (STRING-LATCH: the last allowed press wins).
fn route(k: &Kit, first: &str, presses: &[&[&str]]) -> Vec<String> {
    let mut x = kit_command_move(data(), k, first).unwrap();
    let mut out = vec![x.name.clone()];
    for ps in presses {
        let mut q = None;
        if string_link_p(data(), k, &x.name) {
            for c in ps.iter() {
                q = string_latch(data(), k, &x.name, c, q);
            }
        }
        let Some(q) = q else { break };
        x = kit_next(data(), k, &x.name, q).unwrap();
        out.push(x.name.clone());
    }
    out
}

/// core.lisp HIT-GAP: frames between the victim leaving hitstun and B's first active frame (< 0 = a combo).
fn hit_gap(mm: &Match, a: &Move, b: &Move) -> i64 {
    let w = &a.hits[0];
    let stun = w.stun.map_or_else(|| duel_sim::rules::hitstun(&mm.knobs, &w.react, false), i64::from);
    (a.s + a.a + (b.s - b.enter)) as i64 - (mv_first_hit(a) + 1 + stun)
}

/// hisagi.lisp 29-60: the roster slot, his stats, the K string's data (K1 NAGI a 90 deg sweep with its dead zone, K2 / K3 along
/// HS-FOE-SEG), the dormant moves out of his kit, the §8.2 table, the startups counted from :enter, J's arcs.
#[test]
fn shikai_data() {
    let d = data();
    let k = base();
    assert_eq!(d.kits.roster.iter().position(|c| c == "hisagi"), Some(7)); // 29
    assert!(!d.kits.retired.iter().any(|c| c == "hisagi"));
    assert!(near(k.mult, 1.15) && near(k.taken, 1.0) && near(k.walk, 3.8) && near(k.run, 9.0)); // 30
    assert!(near(k.push_reach.unwrap(), 6.0) && k.kikon_konpaku == 2 && k.awaken_form.as_deref() == Some("bankai")); // 31
    let k1 = m("hs-k1");
    let v = k1.hits[0].vols[0];
    assert!(k1.flags.iter().any(|f| f == "no-close") && k1.flags.iter().any(|f| f == "ranged")); // 34
    assert!(near(k1.params.melee_range.unwrap(), 2.0) && near(k1.track, 30.0)); // 35
    assert!(k1.params.throw.is_none() && k1.on_land.is_none() && k1.on_frame.is_empty()); // 36
    let kn = duel_sim::knobs::Knobs::from(d).unwrap();
    assert!(near(k1.hits[0].min.unwrap(), kn.hs_k_dead) && near(kn.hs_k_dead, 3.0)); // 37
    assert!(v[0] < 0.5 && near(v[1], 6.0) && near(arc_w(&v), 90.0)); // 38-39
    for n in ["hs-k2", "hs-k2j", "hs-k3"] {
        let w = &m(n).hits[0];
        assert!(w.seg.as_deref() == Some("HS-FOE-SEG") && w.vols.is_empty() && w.min.is_none() && m(n).flags.iter().any(|f| f == "ranged")); // 40-43
    }
    let (k2, k2j) = (m("hs-k2"), m("hs-k2j"));
    assert!(k2.s == k2j.s && k2.a == k2j.a && k2.r == k2j.r && k2.dmg == k2j.dmg && format!("{:?}", k2.hits) == format!("{:?}", k2j.hits) && k2.enter == k2j.enter); // 44
    assert!(m("hs-k2").hits[0].react == "stagger" && m("hs-k3").hits[0].react == "crumple"); // 45
    assert!(m("hs-k3").flags.iter().any(|f| f == "ender") && k2.on_land.is_none() && k2.on_frame.is_empty()); // 46
    assert_eq!(fm("hs-k3h").hits[0].seg.as_deref(), Some("HS-CHAIN-SEG")); // 47
    assert!(kit_move(d, k, "hs-k2s").is_none() && kit_move(d, k, "hs-k3h").is_none()); // 48
    // 50-57: S A R dmg guard block reach
    for (n, s, a, r, dmg, g, adv, reach) in [
        ("hs-j1", 14, 3, 12, 30, 8, -2, 1.7),
        ("hs-j2", 8, 3, 13, 30, 8, -2, 1.7),
        ("hs-j3", 9, 3, 18, 38, 12, -4, 1.7),
        ("hs-k1", 18, 4, 22, 62, 14, -3, 6.0),
        ("hs-k2", 20, 4, 24, 56, 14, -3, 6.0),
        ("hs-k3", 22, 5, 34, 80, 18, -20, 6.0),
    ] {
        let x = fm(n);
        assert!(
            x.s == s && x.a == a && x.r == r && x.dmg == dmg && x.hits[0].guard == Some(g)
                && x.adv_block == Some(duel_data::moves::AdvBlock::Frames(adv)) && near(x.reach, reach),
            "table {n}"
        );
    }
    assert!(m("hs-k2").s - m("hs-k2").enter == 14 && m("hs-k3").s - m("hs-k3").enter == 14); // 58
    assert!(near(m("hs-j1").slide, 0.3) && near(arc_w(&m("hs-j1").hits[0].vols[0]), 110.0)); // 59
    assert!(near(arc_w(&m("hs-j3").hits[0].vols[0]), 200.0)); // 60
    // (each :params key his hooks read is a float or a symbol in the data, never an integer token: MAKI's :throw)
    assert_eq!(fm("hs-k2s").params.throw, Some(3.2));
}

/// hisagi.lisp 64-93: the grid's routes, the leaps, the OUT graph's J string, the routes' damage, every link a combo, the O lane after
/// each ender.
#[test]
fn shikai_routes() {
    let mm = Match::new(data());
    let k = base();
    let r = |f: &str, p: &[&[&str]]| route(k, f, p);
    assert_eq!(r("q", &[&["q"], &["q"]]), ["hs-j1", "hs-j2", "hs-na3"]); // 64
    assert_eq!(r("q", &[&["q"], &["f"]]), ["hs-j1", "hs-j2", "hs-k3"]); // 65
    assert_eq!(r("q", &[&["f"], &["f"]]), ["hs-j1", "hs-k2j", "hs-k3"]); // 66
    assert_eq!(r("q", &[&["f"], &["q"]]), ["hs-j1", "hs-k2j"]); // 67
    assert_eq!(r("f", &[&["f"], &["f"]]), ["hs-k1", "hs-k2", "hs-k3"]); // 68
    assert_eq!(r("f", &[&["q"], &["q"]]), ["hs-k1", "hs-j2k", "hs-j3"]); // 69
    assert_eq!(r("f", &[&["q"], &["f"]]), ["hs-k1", "hs-j2k"]); // 70
    assert_eq!(r("f", &[&["f"], &["q"]]), ["hs-k1", "hs-k2", "hs-j3k"]); // 71
    let d = data();
    assert!(kit_next(d, k, "hs-k2j", "q").is_none() && kit_next(d, k, "hs-j2k", "f").is_none()); // 72
    assert!(kit_next(d, k, "hs-j1-1h", "q").map(|x| &x.name) == Some(&"hs-j2-1h".to_string()) && kit_next(d, k, "hs-j1-1h", "f").is_none());
    assert!(kit_next(d, k, "hs-j2-1h", "f").is_none() && string_latch(d, k, "hs-j1-1h", "f", None).is_none()); // 73-74
    assert!(m("hs-j3-1h").flags.iter().any(|f| f == "ender"));
    // 76-79: the routes on hit (before the x1.15; no combo scaling within three hits)
    let dmg = |ns: &[&str]| -> i64 {
        ns.iter().enumerate().map(|(i, n)| duel_sim::rules::hit_damage(&mm.knobs, m(n).dmg as i64, Default::default(), Default::default(), i as i64 + 1, false, false)).sum()
    };
    let got = [
        dmg(&["hs-j1", "hs-j2", "hs-j3"]),
        dmg(&["hs-j1", "hs-j2", "hs-k3"]),
        dmg(&["hs-j1", "hs-k2j", "hs-k3"]),
        dmg(&["hs-k1", "hs-k2", "hs-k3"]),
        dmg(&["hs-k1", "hs-j2k", "hs-j3"]),
        dmg(&["hs-k1", "hs-k2", "hs-j3k"]),
    ];
    assert_eq!(got, [98, 140, 166, 198, 130, 156]);
    // 83-88: the victim's stun outlasts every link's hit
    for (a, b) in [
        ("hs-j1", "hs-j2"), ("hs-j1", "hs-k2j"), ("hs-j2", "hs-j3"), ("hs-j2", "hs-k3"), ("hs-k1", "hs-k2"), ("hs-k2", "hs-k3"),
        ("hs-k2j", "hs-k3"), ("hs-k1", "hs-j2k"), ("hs-j2k", "hs-j3"), ("hs-k2", "hs-j3k"),
    ] {
        let (ma, mb) = (m(a), m(b));
        let w = &ma.hits[0];
        let hs = w.hs as i64;
        let stun = w.stun.map_or_else(|| duel_sim::rules::hitstun(&mm.knobs, &w.react, false), i64::from);
        let free = w.from as i64 + hs + 1 + stun;
        let hit = (ma.s + ma.a) as i64 + hs + (mb.s - mb.enter) as i64;
        assert!(hit < free && hit_gap(&mm, ma, mb) < 0, "link {a} -> {b}: hit {hit}, free {free}");
    }
    // 89-93: the O lane (no dash, S 20, cooldown 90) inside each ender's stagger / crumple
    let o = m("hs-kikon");
    assert!(o.params.dash_max == Some(0) && o.params.ender_dash == Some(0) && o.s == 20 && o.cooldown == 90); // 90
    for n in ["hs-j3", "hs-k3", "hs-j3k"] {
        let x = m(n);
        let w = &x.hits[0];
        assert!(mv_total(x) - w.from as i64 - x.r as i64 + (o.s as i64) < duel_sim::rules::hitstun(&mm.knobs, &w.react, false), "{n}"); // 92
    }
}

/// hisagi.lisp 96-112: the sickle's state machine, pure; the OUT graph; L / SP2 refused out; MODOSHI, MAKI, HODOKI, SP1's frame hooks.
#[test]
fn sickle_state_machine_pure() {
    let k = duel_sim::knobs::Knobs::from(data()).unwrap();
    assert_eq!(out_next(&k, Sickle::Out, 10, true, true), (Sickle::Out, 10)); // 96
    assert_eq!(out_next(&k, Sickle::Out, 10, false, false), (Sickle::Out, 11)); // 97
    assert_eq!(out_next(&k, Sickle::Out, 59, false, false), (Sickle::Ret, 60)); // 98
    assert_eq!(out_next(&k, Sickle::Out, 3, false, true), (Sickle::Ret, 4)); // 99
    assert_eq!(out_next(&k, Sickle::In, 3, false, true), (Sickle::In, 3)); // 100
    // 101-102: half the frames in moves, still 60
    let (mut o, mut n) = (0, 0);
    loop {
        let (s, o2) = out_next(&k, Sickle::Out, o, n % 2 == 0, false);
        if s == Sickle::Ret {
            assert_eq!(o2, 60);
            break;
        }
        (o, n) = (o2, n + 1);
    }
    assert!(command_for(Sickle::In, "q").is_none() && command_for(Sickle::In, "f").is_none()); // 103
    assert_eq!(command_for(Sickle::Out, "q"), Some(OutCmd::Move("hs-j1-1h")));
    assert_eq!(command_for(Sickle::Out, "f"), Some(OutCmd::Move("hs-modoshi"))); // 104
    assert_eq!(command_for(Sickle::Ret, "f"), Some(OutCmd::Hold));
    assert_eq!(command_for(Sickle::Ret, "q"), Some(OutCmd::Move("hs-j1-1h")));
    assert!(command_for(Sickle::Out, "sp1").is_none() && command_for(Sickle::Out, "breaker").is_none()); // 105
    assert!(refused_p(Sickle::Out, "sig") && refused_p(Sickle::Ret, "sp2") && !refused_p(Sickle::In, "sig") && !refused_p(Sickle::Out, "sp1")); // 106
    assert!(!refused_p(Sickle::Out, "breaker") && !refused_p(Sickle::Out, "kikon") && !refused_p(Sickle::Out, "q")); // 107
    let md = fm("hs-modoshi");
    assert!(md.hits.is_empty() && mv_total(md) == 12); // 108
    assert!(on_frame(md).contains(&(6, "HS-SICKLE-IN".into()))); // 109
    assert!(on_frame(fm("hs-k2s")).contains(&(20, "HS-THROW-OUT".into()))); // 110
    assert!(k.hs_throws.0 == ["hs-k2s"] && on_frame(fm("hs-k3h")).contains(&(22, "HS-SICKLE-IN".into()))); // 111
    assert!(on_frame(m("hs-raiden")).contains(&(20, "HS-SICKLE-IN".into()))); // 112
}

/// hisagi.lisp 114-137: on fighters: the 60 f timer frozen in moves, the far return, the return's arrival, the reset; the tick leaves
/// the awakening gauge alone.
#[test]
fn sickle_timer_on_fighters() {
    let (mut mm, a, b) = pair(Character::Kenpachi);
    at(&mut mm, a, 0.0, 0.0, 0.0);
    at(&mut mm, b, 0.0, -3.0, 0.0);
    (hs(&mut mm, a).state, hs(&mut mm, a).out_t) = (Sickle::Out, 0);
    set_anchor(&mut mm, a, 0.0, -3.0);
    put(&mut mm, a, m("hs-j1-1h"), 1);
    for _ in 0..100 {
        hooks::tick(&mut mm, a);
    }
    assert!(st(&mm, a).state == Sickle::Out && st(&mm, a).out_t == 0); // 121
    idle(&mut mm, a);
    for _ in 0..59 {
        hooks::tick(&mut mm, a);
    }
    assert!(st(&mm, a).state == Sickle::Out && st(&mm, a).out_t == 59); // 124
    hooks::tick(&mut mm, a);
    assert!(st(&mm, a).state == Sickle::Ret && st(&mm, a).ret_t == mm.knobs.hs_return_frames); // 126
    for _ in 0..7 {
        hooks::tick(&mut mm, a);
    }
    assert_eq!(st(&mm, a).state, Sickle::Ret); // 128
    hooks::tick(&mut mm, a);
    assert_eq!(st(&mm, a).state, Sickle::In); // 130
    (hs(&mut mm, a).state, hs(&mut mm, a).out_t) = (Sickle::Out, 0);
    at(&mut mm, a, 0.0, 4.0, 0.0);
    hooks::tick(&mut mm, a);
    assert_eq!(st(&mm, a).state, Sickle::Ret); // 133
    hs(&mut mm, a).state = Sickle::Out;
    hooks::reset(&mut mm, a);
    assert_eq!(st(&mm, a).state, Sickle::In); // 135
    let max = mm.knobs.awaken_max;
    mm.gauges.get_mut(a).unwrap().awaken = max;
    hooks::tick(&mut mm, a);
    assert_eq!(mm.gauges.get(a).unwrap().awaken, max); // 137
    assert_eq!(mm.fatal, None);
}

/// hisagi.lisp 141-170: the anchor (a throw's first contact writes the victim's centre; a whiff its line's end on its last active
/// frame, clamped into the arena); the pulls' chain; K2's window along HS-FOE-SEG.
#[test]
fn anchor_and_chain() {
    let (mut mm, a, b) = pair(Character::Kenpachi);
    let k = std::sync::Arc::clone(&mm.knobs);
    assert!(!throw_name_p(&k, "hs-k1") && throw_name_p(&k, "hs-k2s")); // 141
    let k2s = fm("hs-k2s");
    at(&mut mm, a, 0.0, 0.0, 0.0);
    at(&mut mm, b, 1.0, -2.0, 0.0);
    put(&mut mm, a, k2s, 20);
    hooks::throw_out(&mut mm, a);
    assert!(st(&mm, a).state == Sickle::Out && !st(&mm, a).anchored); // 145
    let cx = hit_cx(&mm, a, b, Res::Blocked, k2s);
    hooks::hit(&mut mm, &cx);
    assert!(st(&mm, a).anchored && near(st(&mm, a).anchor[0], 1.0) && near(st(&mm, a).anchor[1], -2.0)); // 147
    at(&mut mm, b, 2.0, -3.0, 0.0);
    let cx = hit_cx(&mm, a, b, Res::Hit, k2s);
    hooks::hit(&mut mm, &cx);
    assert!(near(st(&mm, a).anchor[0], 1.0)); // 149
    hooks::throw_out(&mut mm, a);
    mm.fighter.get_mut(a).unwrap().sf = 23;
    hooks::tick(&mut mm, a);
    assert!(st(&mm, a).anchored && near(st(&mm, a).anchor[0], 0.0) && near(st(&mm, a).anchor[1], -3.2)); // 152
    at(&mut mm, a, 0.0, -13.0, 0.0);
    hooks::throw_out(&mut mm, a);
    hooks::tick(&mut mm, a);
    let r = duel_sim::math::hypot(st(&mm, a).anchor[0], st(&mm, a).anchor[1]);
    assert!(near(r, k.arena_radius - 0.3)); // 154
    at(&mut mm, a, 0.0, 0.0, deg(90.0));
    put(&mut mm, a, k2s, 23);
    hooks::throw_out(&mut mm, a);
    hooks::tick(&mut mm, a);
    assert!(near(st(&mm, a).anchor[0], -3.2) && near(st(&mm, a).anchor[1], 0.0)); // 156
    let (x, z) = anchor_point(&k, 0.0, 0.0, 0.0, 6.0);
    assert!(near(x, 0.0) && near(z, -6.0)); // 157
    // 161-169: the pulls' :seg-fn, a cast check after NAGE hit at 6 m and the drag to 1.6 m; the same capsule as a :cap volume
    at(&mut mm, a, 0.0, 0.0, 0.0);
    set_anchor(&mut mm, a, 0.0, -6.0);
    let [ax, ay, az, bx, by, bz, r] = chain_seg(&mut mm, a);
    assert!(near(ax, 0.0) && near(az, -6.0) && near(ay, k.hs_anchor_up) && near(bz, -k.hs_hand_ahead) && near(by, k.hs_hand_up) && near(r, 0.35)); // 163
    use duel_sim::hitvol::{capsule_cyl_hit_p, vol_hit_p};
    assert!(capsule_cyl_hit_p(ax, ay, az, bx, by, bz, r, 0.0, 0.0, -1.6, 0.45, 2.0)); // 164
    assert!(!capsule_cyl_hit_p(ax, ay, az, bx, by, bz, r, 2.5, 0.0, -1.6, 0.36, 1.8)); // 165
    let v = [1.0, k.hs_hand_ahead, 6.0, 1.05, 0.35, 0.0];
    for (tx, tz) in [(0.0, -1.6), (0.6, -3.0), (0.9, -4.0), (2.5, -1.6), (0.0, -7.0), (0.0, -6.6)] {
        assert_eq!(
            capsule_cyl_hit_p(ax, ay, az, bx, by, bz, r, tx, 0.0, tz, 0.36, 1.8),
            vol_hit_p(&v, 0.0, 0.0, 0.0, 0.0, -1.0, tx, 0.0, tz, 0.36, 1.8, 0.0),
            "{tx} {tz}"
        ); // 167-169
    }
    let k2 = m("hs-k2");
    assert!(window_touches_p(&mut mm, k2, 0, a, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, -1.6, 0.38, 1.8)); // 170
    assert_eq!(mm.fatal, None);
}

/// hisagi.lisp 174-198: the windmill's data and hold, the ward, :ok refusing L / SP2 while out, :command's OUT graph and :HOLD.
#[test]
fn windmill_ok_command() {
    let (mut mm, a, _b) = pair(Character::Kenpachi);
    let k = std::sync::Arc::clone(&mm.knobs);
    let x = m("hs-kaza");
    let w = &x.hits[0];
    assert!(x.flags.iter().any(|f| f == "ranged-ward") && x.cooldown == 0); // 175
    assert!(x.s == 6 && x.a == 60 && x.r == 14); // 176
    assert!(x.hits.len() == 1 && w.from == 6 && w.to == 9 && w.dmg == 20 && near(w.kb, 1.5) && w.stun == Some(8)); // 177
    assert!(near(x.reach, 2.0) && near(arc_w(&w.vols[0]), 360.0)); // 178
    assert!(!kaza_release_p(&k, 25, 6, 66, false) && kaza_release_p(&k, 26, 6, 66, false) && !kaza_release_p(&k, 40, 6, 66, true)); // 179
    assert!(!kaza_release_p(&k, 66, 6, 66, false)); // 180
    use duel_sim::rules::{ranged_ward_p, resolve_contact, ContactKeys};
    assert!(ranged_ward_p(true, true, DefState::Neutral, true) && !ranged_ward_p(true, true, DefState::Neutral, false)); // 181
    let keys = ContactKeys { unguardable: true, ward: true, hazard: true, in_front: false, ..Default::default() };
    assert_eq!(resolve_contact(DefState::Guard, keys), Some(Res::Hit)); // 182
    let keys = ContactKeys { ward: true, hazard: true, in_front: false, ..Default::default() };
    assert_eq!(resolve_contact(DefState::Guard, keys), Some(Res::Blocked)); // 183
    hs(&mut mm, a).state = Sickle::Out;
    assert!(!hooks::ok(&mut mm, a, "sig") && !hooks::ok(&mut mm, a, "sp2") && hooks::ok(&mut mm, a, "sp1")); // 185
    assert!(hooks::ok(&mut mm, a, "breaker") && hooks::ok(&mut mm, a, "kikon"));
    hs(&mut mm, a).state = Sickle::In;
    assert!(hooks::ok(&mut mm, a, "sig") && hooks::ok(&mut mm, a, "sp2")); // 187
    hs(&mut mm, a).state = Sickle::Out;
    let cm = |mm: &mut Match, c: &str| match duel_sim::fighter::kit_command_move_e(mm, a, c) {
        Some(Command::Move(x)) => x.name.clone(),
        Some(Command::Hold) => "HOLD".into(),
        _ => "NIL".into(),
    };
    assert!(cm(&mut mm, "q") == "hs-j1-1h" && cm(&mut mm, "f") == "hs-modoshi"); // 190
    let d = data();
    assert!(kit_command_move(d, base(), "q").unwrap().name == "hs-j1" && kit_command_move(d, base(), "f").unwrap().name == "hs-k1"); // 191
    assert_eq!(cm(&mut mm, "sig"), "hs-kaza"); // 192
    hs(&mut mm, a).state = Sickle::Ret;
    assert_eq!(cm(&mut mm, "f"), "HOLD"); // 194
    idle(&mut mm, a);
    assert!(!duel_sim::fighter::try_kit_command(&mut mm, a, "f", Some(Button::Flash))); // 196
    assert_eq!(mm.fighter.get(a).unwrap().state, State::Idle); // 197
    assert_eq!(mm.fatal, None);
}

/// hisagi.lisp 203-213: the K enders' push from 6.0 m (Q6 B); after it the O lane and SP1 reach him, SP2's line chases him.
#[test]
fn ender_push() {
    let mm = Match::new(data());
    let k = base();
    assert!(near(ender_push_reach(k, m("hs-k3"), m("hs-k1")), 6.0) && near(ender_push_reach(k, fm("hs-k3h"), m("hs-k1")), 6.0)); // 203
    assert!(near(ender_push_reach(k, m("hs-j3"), m("hs-j1")), 1.7)); // 204
    for r in [0.34, 0.36, 0.38, 0.45] {
        let push = 6.0 + m("hs-k1").slide + r + mm.knobs.ender_push;
        let o = m("hs-kikon");
        let ov = o.hits[0].vols[0];
        let (sp1, sp2) = (m("hs-raiden"), m("hs-shibari"));
        assert!((6.39..=6.5).contains(&push) && push <= ov[2] + ov[4] + r && push <= sp1.reach + 0.3 + r); // 208-209
        let mut d = push;
        for left in (1..=sp2.s as i64).rev() {
            d -= duel_sim::rules::string_chase_speed(&mm.knobs, d, sp2.reach, left, mm.knobs.ender_chase_max) / 60.0;
        }
        assert!(d <= sp2.reach + 0.35 + r); // 211
    }
}

/// HS-CHARGE-NEXT-RUN: the windmill's charge after move frames 1..TO (HS-KAZA-TICK's order), L let go from LET-AT on.
fn charge_run(k: &duel_sim::knobs::Knobs, to: i64, let_at: Option<i64>) -> i64 {
    let (mut n, mut let_go) = (0, false);
    for sf in 1..=to {
        let held = let_at.is_none_or(|l| sf < l);
        n = charge_next(k, n, held, let_go, sf, 6, 66);
        if !held {
            let_go = true;
        }
    }
    n
}

/// hisagi.lisp 229-275 (S1): the bridge, both windmills, the combos into and out of them, the charge, K1's copies.
#[test]
fn s1_bridge_and_charge() {
    let mm = Match::new(data());
    let k = std::sync::Arc::clone(&mm.knobs);
    let kb = base();
    let d = data();
    let (kz, kj) = (m("hs-kaza"), m("hs-kaza-j"));
    for j in ["hs-j1", "hs-j2", "hs-j3", "hs-j2-1h", "hs-j3-1h"] {
        assert_eq!(kit_l_link(d, kb, j).map(|x| x.id.as_str()), Some(kj.id.as_str()), "{j}"); // 229
    }
    assert!(kit_l_link(d, kb, "hs-j1-1h").is_none()); // 230
    assert!(["hs-k1", "hs-k2", "hs-k2s", "hs-k3", "hs-k3h"].iter().all(|n| kit_l_link(d, kb, n).is_none())); // 231
    assert!(kit_next(d, kb, "hs-kaza-j", "q").is_none() && kit_next(d, kb, "hs-kaza-j", "f").is_none() && !string_link_p(d, kb, "hs-kaza-j")); // 232
    assert!(!string_link_p(d, kb, "hs-kaza") && kit_command_move(d, kb, "sig").map(|x| &x.id) == Some(&kz.id)); // 233
    assert!(kit("hisagi", "bankai").l_after_j.is_none() && kit("hisagi", "bankai-bind").l_after_j.is_none()); // 235
    assert!(kz.cooldown == 0 && kj.cooldown == 0 && kz.s == 6 && kj.s == 6 && kz.a == 60 && kj.a == 60 && kz.r == 14 && kj.r == 14); // 238
    assert!(kj.flags.iter().any(|f| f == "ranged-ward") && kz.tick == kj.tick); // 239
    assert!(on_frame(kz).contains(&(0, "HS-KAZA-START".into())) && on_frame(kj).contains(&(0, "HS-KAZA-START".into()))); // 240
    assert!(kj.hits[0].react == "stagger" && kj.hits[0].stun.is_none() && kz.hits[0].stun == Some(8) && kj.hits[0].dmg == 20); // 241-242
    for j in ["hs-j1", "hs-j2", "hs-j3"] {
        let ma = m(j);
        let w = &ma.hits[0];
        let hs_ = w.hs as i64;
        let free = w.from as i64 + hs_ + 1 + w.stun.map_or_else(|| duel_sim::rules::hitstun(&k, &w.react, false), i64::from);
        let hit = (ma.s + ma.a) as i64 + hs_ + (kj.s - kj.enter) as i64;
        assert!(hit < free, "S1 {j} -> L"); // 249
    }
    let k1_combos = |wm: &Move, kf: i64| {
        let w = &wm.hits[0];
        let hs_ = w.hs as i64;
        kf + hs_ + (m("hs-k1").s as i64) < w.from as i64 + hs_ + 1 + w.stun.map_or_else(|| duel_sim::rules::hitstun(&k, &w.react, false), i64::from)
    };
    assert!(k.hs_kaza_k_from == kj.hits[0].to as i64 && k1_combos(kj, 9) && k1_combos(kj, 14) && !k1_combos(kj, 15)); // 253
    assert!(!k1_combos(kz, k.hs_kaza_k_from) && charge_run(&k, 14, None) == 9); // 254-255
    assert!(near(charge_scale(&k, 0), 1.0) && near(charge_scale(&k, 1), 1.01) && near(charge_scale(&k, 37), 1.37) && near(charge_scale(&k, 60), 1.6)); // 257
    assert!(near(charge_scale(&k, 61), 1.6) && charge_run(&k, 90, None) == 60 && charge_run(&k, 90, Some(10)) == 4); // 258
    assert!(charge_run(&k, 90, Some(3)) == 0 && charge_next(&k, 0, false, false, 10, 6, 66) == 0 && charge_next(&k, 60, true, false, 30, 6, 66) == 60); // 259
    assert!(charge_next(&k, 5, true, false, 66, 6, 66) == 5 && charge_next(&k, 5, true, true, 20, 6, 66) == 5); // 260
    // 264-275: K1's copies by charge
    for n in [1, 9, 30, 59, 60] {
        let sc = charge_scale(&k, n);
        let (a, b) = (m("hs-k1"), duel_sim::fighter::mv(&mm, hooks::scaled(&mm, "hs-k1", n)));
        let v = b.hits[0].vols[0];
        assert!(a.name == b.name && a.s == b.s && a.a == b.a && a.r == b.r && a.dmg == b.dmg && a.flags == b.flags && near(a.track, b.track), "x{sc}");
        assert!(near(a.clip_speed, b.clip_speed) && kit_next(d, kb, "hs-k1", "f").map(|x| &x.id) == kit_next(d, kb, &b.name, "f").map(|x| &x.id));
        assert!(near(sc * 6.0, b.reach) && near(sc * 6.0, v[1]) && near(v[2], a.hits[0].vols[0][2]), "x{sc}");
        assert!(near(k.hs_k_dead, b.hits[0].min.unwrap()) && (scaled_tip(&k, 6.0, 6.0, n) - v[1]).abs() <= 0.15);
        assert!(hooks::scaled(&mm, "hs-k2", n) == id(&mm, m("hs-k2")) && hooks::scaled(&mm, "hs-k3", n) == id(&mm, m("hs-k3")));
    }
    assert!(id(&mm, m("hs-k1")) == hooks::scaled(&mm, "hs-k1", 0) && hooks::scaled(&mm, "hs-k1", 60) == hooks::scaled(&mm, "hs-k1", 99)); // 274
    assert!(near(9.6, duel_sim::fighter::mv(&mm, hooks::scaled(&mm, "hs-k1", 60)).reach)); // 275
}

/// hisagi.lisp 279-318 (S1): the charge's life on fighters (HS-TICK): a windmill keeps it; its K string plays each link's copy; any
/// other move, neutral, a hit taken: reset; the hash's charge columns; HS-KAZA-START.
#[test]
fn s1_charge_on_fighters() {
    let (mut mm, a, b) = pair(Character::Kenpachi);
    at(&mut mm, a, 0.0, 0.0, 0.0);
    at(&mut mm, b, 0.0, -3.0, 0.0);
    let kz = m("hs-kaza");
    put(&mut mm, a, kz, 20);
    (hs(&mut mm, a).charge, hs(&mut mm, a).kstr) = (25, false);
    hooks::tick(&mut mm, a);
    assert!(st(&mm, a).charge == 25 && mm.fighter.get(a).unwrap().mv == Some(id(&mm, kz))); // 286
    put(&mut mm, a, m("hs-kaza-j"), 20);
    hooks::tick(&mut mm, a);
    assert_eq!(st(&mm, a).charge, 25); // 288
    hs(&mut mm, a).kstr = true;
    for name in ["hs-k1", "hs-k2", "hs-k3"] {
        put(&mut mm, a, m(name), 1);
        at(&mut mm, b, 1.0, -4.0, 0.0);
        hooks::tick(&mut mm, a);
        let s = st(&mm, a);
        assert!(mm.fighter.get(a).unwrap().mv == Some(hooks::scaled(&mm, name, 25)) && s.charge == 25 && s.kstr, "S1 swap {name}"); // 292
        assert!(name == "hs-k1" || (near(s.anchor[0], 1.0) && near(s.anchor[1], -4.0)), "S1 swap {name}"); // 293
    }
    let [ax, ay, az, bx, by, bz, r] = foe_seg(&mut mm, a);
    let k = std::sync::Arc::clone(&mm.knobs);
    assert!(near(ax, 1.0) && near(az, -4.0) && near(ay, k.hs_anchor_up) && near(bz, -k.hs_hand_ahead) && near(by, k.hs_hand_up) && near(r, k.hs_seg_r)); // 296
    assert!(duel_sim::hitvol::capsule_cyl_hit_p(ax, ay, az, bx, by, bz, r, 1.0, 0.0, -4.0, 0.36, 1.8)); // 297
    put(&mut mm, a, m("hs-j2-1h"), 1);
    hooks::tick(&mut mm, a);
    assert!(st(&mm, a).charge == 0 && !st(&mm, a).kstr && mm.fighter.get(a).unwrap().mv == Some(id(&mm, m("hs-j2-1h")))); // 299
    hs(&mut mm, a).charge = 40;
    put(&mut mm, a, m("hs-k1"), 1);
    hooks::tick(&mut mm, a);
    assert!(mm.fighter.get(a).unwrap().mv == Some(id(&mm, m("hs-k1"))) && st(&mm, a).charge == 0); // 301
    (hs(&mut mm, a).charge, hs(&mut mm, a).kstr) = (40, true);
    put(&mut mm, a, m("hs-k2"), 1);
    mm.fighter.get_mut(a).unwrap().state = State::Stun;
    hooks::tick(&mut mm, a);
    assert!(st(&mm, a).charge == 0 && !st(&mm, a).kstr); // 303
    (hs(&mut mm, a).charge, hs(&mut mm, a).kstr) = (40, true);
    idle(&mut mm, a);
    hooks::tick(&mut mm, a);
    assert!(st(&mm, a).charge == 0 && !st(&mm, a).kstr); // 305
    (hs(&mut mm, a).state, hs(&mut mm, a).charge, hs(&mut mm, a).kstr) = (Sickle::In, 60, true);
    let k1 = m("hs-k1");
    put(&mut mm, a, k1, (k1.s + k1.a - 1) as i64);
    hooks::tick(&mut mm, a);
    hooks::tick(&mut mm, a);
    assert!(st(&mm, a).state == Sickle::In && mm.fighter.get(a).unwrap().mv == Some(hooks::scaled(&mm, "hs-k1", 60))); // 310
    hooks::reset(&mut mm, a);
    assert!(st(&mm, a).state == Sickle::In && st(&mm, a).charge == 0); // 312
    let hash = |mm: &Match| {
        let mut s = String::new();
        hooks::hash(mm, a, &mut s);
        s
    };
    assert!(hash(&mm).contains(" k0--0")); // 313
    (hs(&mut mm, a).charge, hs(&mut mm, a).kstr, hs(&mut mm, a).kz_let) = (12, true, true);
    assert!(hash(&mm).contains(" k12KL")); // 315
    put(&mut mm, a, kz, 0);
    hooks::kaza_start(&mut mm, a);
    assert!(st(&mm, a).charge == 0 && !st(&mm, a).kstr && !st(&mm, a).kz_let); // 317
    assert_eq!(mm.fatal, None);
}

/// hisagi.lisp 321-358 (S2): no :hit-only; K1's chain opens on a block; the leap copies; the leap's speed; the ender push uncharged.
#[test]
fn s2_leaps() {
    let mm = Match::new(data());
    let k = std::sync::Arc::clone(&mm.knobs);
    let d = data();
    assert!(d.moves.iter().all(|x| !x.flags.iter().any(|f| f == "hit-only"))); // 321
    let x = m("hs-k1");
    let (s, a, r) = (x.s as i64, x.a as i64, x.r as i64);
    let c = duel_sim::components::Contact::Block;
    assert!(duel_sim::rules::chain_open_p(&k, mv_total(x) - k.chain_lead, s, a, r, Some(c))); // 324
    assert!(!duel_sim::rules::chain_open_p(&k, mv_total(x) - k.chain_lead - 1, s, a, r, Some(c))); // 325
    for (c, o, cl) in [("hs-j2k", "hs-j2", "hs-s-tobi-kaeshi"), ("hs-j3k", "hs-j3", "hs-s-tobi-rin")] {
        let (x, y) = (m(c), m(o));
        assert!(x.s == 14 && x.a == y.a && x.r == y.r && x.dmg == y.dmg && x.flags == y.flags && x.clip == cl, "{c}"); // 332-333
        assert!(near(x.reach, y.reach) && near(x.reach, 1.7) && near(x.clip_speed, 1.0), "{c}");
        assert!(x.hits[0].react == y.hits[0].react && x.hits[0].from == 14 && x.adv_block == Some(duel_data::moves::AdvBlock::Frames(-6))); // 336-337
        assert!(x.tick.as_deref() == Some("HS-LEAP-TICK") && y.tick.is_none(), "{c}"); // 338
        assert_eq!(kit_l_link(d, base(), c).map(|z| z.id.as_str()), Some(m("hs-kaza-j").id.as_str())); // 339
    }
    assert!(d.moves.iter().all(|x| (x.tick.as_deref() == Some("HS-LEAP-TICK")) == matches!(x.name.as_str(), "hs-j2k" | "hs-j3k"))); // 341
    let leap = |d0: f32| {
        let (mut d, mut moved) = (d0, 0.0f32);
        for sf in 1..20 {
            let step = leap_speed(&k, d, 1.4, 14, sf) / 60.0;
            d -= step;
            moved += step;
        }
        (d, moved)
    };
    for d0 in [2.0, 3.0, 4.5, 6.0, 8.0, 9.6, 10.6] {
        let (dd, moved) = leap(d0);
        assert!((dd - 1.0).abs() < 0.01 && moved <= k.hs_leap_max + 0.001, "S2 leap from {d0}: {dd} (moved {moved})"); // 352
    }
    assert!(near(leap(0.9).0, 0.9) && leap(12.0).0 > 1.5 && (leap(12.0).1 - 9.6).abs() < 0.01); // 354
    assert!(leap_speed(&k, 6.0, 1.4, 14, 14) == 0.0 && leap_speed(&k, 6.0, 1.4, 14, 20) == 0.0); // 355
    assert!(near(leap_speed(&k, 9.6, 1.4, 14, 1), 60.0 * 8.6 / 13.0)); // 356
    let h60 = duel_sim::fighter::mv(&mm, hooks::scaled(&mm, "hs-k1", 60));
    assert!(near(ender_push_reach(base(), m("hs-k3"), h60), 6.0)); // 358
}

/// hisagi.lisp 943-963 (§24.4): his :link-ok refuses a second leap while the victim is still in the combo; cleared in neutral and by
/// the reset; no other kit has the hook (but Kenpachi's V3 Shikai).
#[test]
fn link_ok_one_leap() {
    let d = data();
    let k = duel_sim::knobs::Knobs::from(d).unwrap();
    assert!(base().hooks.get("link-ok").map(String::as_str) == Some("HS-LINK-OK") && k.hs_leaps.0 == ["hs-j2k", "hs-j3k"]); // 944
    assert!(near(k.hs_k_dead, 3.0) && near(m("hs-kaza-j").hits[0].kb, 2.5) && near(m("hs-kaza").hits[0].kb, 1.5)); // 945-946
    for (c, forms) in &d.kits.kits {
        for (f, kk) in forms {
            assert!(!kk.hooks.contains_key("link-ok") || c == "hisagi" || (c == "kenpachi" && f == "nozarashi"), "{c} {f}"); // 947
        }
    }
    let (mut mm, a, b) = pair(Character::Kenpachi);
    hs(&mut mm, a).leapt = false;
    assert!(hooks::link_ok(&mut mm, a, m("hs-j2k")) && hooks::link_ok(&mut mm, a, m("hs-j3k"))); // 951
    hs(&mut mm, a).leapt = true;
    assert!(!hooks::link_ok(&mut mm, a, m("hs-j2k")) && !hooks::link_ok(&mut mm, a, m("hs-j3k"))); // 953
    assert!(hooks::link_ok(&mut mm, a, m("hs-k2")) && hooks::link_ok(&mut mm, a, m("hs-j3")) && hooks::link_ok(&mut mm, a, m("hs-k3"))); // 954
    let fb = mm.fighter.get_mut(b).unwrap();
    (fb.state, fb.combo_hits) = (State::Stun, 2);
    hooks::tick(&mut mm, a);
    assert!(st(&mm, a).leapt); // 957
    let fb = mm.fighter.get_mut(b).unwrap();
    (fb.state, fb.combo_hits) = (State::Idle, 0);
    hooks::tick(&mut mm, a);
    assert!(!st(&mm, a).leapt); // 960
    hs(&mut mm, a).leapt = true;
    hooks::reset(&mut mm, a);
    assert!(!st(&mm, a).leapt); // 963
}

/// hisagi.lisp 1035-1089 (§29), the Shikai's part: the pure rules, the x0.5 of a hit the unlock let in (HS-CORE-DMG-MULT), every form's
/// :min-reach, the dead zones he can lift, the unlock on fighters (a cancel turns it on, a route keeps it, neutral and the reset end it).
#[test]
fn kin_unlock() {
    assert!(dead_zone(false, Some(3.0)) == Some(3.0) && dead_zone(true, Some(3.0)).is_none() && dead_zone(false, None).is_none()); // 1035
    assert!(dead_zone(true, None).is_none() && kin_after(true, true) && !kin_after(true, false) && !kin_after(false, true)); // 1036
    let d = data();
    let k = duel_sim::knobs::Knobs::from(d).unwrap();
    assert!(k.hs_kin_dmg == 0.5 && kin_hit_p(true, Some(3.0), 2.99) && !kin_hit_p(true, Some(3.0), 3.0) && !kin_hit_p(true, Some(3.0), 3.01)); // 1039
    assert!(!kin_hit_p(false, Some(3.0), 1.0) && !kin_hit_p(true, None, 1.0) && !kin_hit_p(false, None, 1.0)); // 1040
    // 1043-1053: the multiplier on fighters 2.0 m apart
    let (mut mm, h, o) = pair(Character::Kenpachi);
    at(&mut mm, h, 0.0, 0.0, 0.0);
    at(&mut mm, o, 0.0, 2.0, 0.0);
    let n1a = m("hs-n1a");
    let (n1, j1) = (&n1a.hits[0], &m("hs-j1").hits[0]);
    assert!(n1.min.is_some_and(|x| x > 2.0) && j1.min.is_none()); // 1047
    let x = |mm: &mut Match, w: usize| {
        let mv: &'static Move = if w == 0 { n1a } else { m("hs-j1") };
        let cx = HitCx { e: h, other: o, res: None, hw: hw_of(mm, HwRef::Move(id(mm, mv), 0)), mv: Some(n1a), hazard: None, ranged: false };
        hooks::core_dmg_mult(mm, &cx, 4.0)
    };
    hs(&mut mm, h).kin = false;
    assert!(near(x(&mut mm, 0), 1.0)); // 1049
    hs(&mut mm, h).kin = true;
    assert!(near(x(&mut mm, 0), 0.5) && near(x(&mut mm, 1), 1.0)); // 1051
    at(&mut mm, o, 0.0, n1.min.unwrap() + 0.1, 0.0);
    assert!(near(x(&mut mm, 0), 1.0)); // 1053
    for f in ["base", "bankai", "bankai-bind"] {
        assert_eq!(kit("hisagi", f).hooks.get("min-reach").map(String::as_str), Some("HS-MIN-REACH"), "{f}"); // 1055
    }
    assert_eq!(kit("hisagi", "base").hooks.get("hud-tag").map(String::as_str), Some("HS-HUD-TAG")); // 1056
    assert!(["bankai", "bankai-bind"].iter().all(|f| kit("hisagi", f).hooks.get("hud-tag").map(String::as_str) == Some("HS-BK-HUD-TAG")));
    let dz = |n: &str| fm(n).hits.first().and_then(|w| w.min);
    assert!(["hs-n1a", "hs-n1b", "hs-n1c"].iter().all(|n| dz(n) == Some(3.0))); // 1060
    let r = ["hs-r-j1", "hs-r-j2", "hs-r-na3", "hs-r-na4", "hs-r-j3", "hs-r-sa", "hs-r-n1b", "hs-r-n1c", "hs-r-as1"];
    assert!(r.iter().all(|n| dz(n) == Some(3.0))); // 1061-1062
    let g = ["hs-r-j2s", "hs-r-j3g", "hs-r-sa-g", "hs-r-n2a", "hs-r-n2c", "hs-r-as2", "hs-r-as2b"];
    assert!(g.iter().all(|n| dz(n) == Some(2.5))); // 1063
    let none = [
        "hs-j1", "hs-j2", "hs-na3", "hs-na4", "hs-j3", "hs-sa-kiri", "hs-sa", "hs-sa-hoden", "hs-n2a", "hs-n2b", "hs-n2c", "hs-n3a", "hs-n3b",
        "hs-as1", "hs-as2", "hs-as2b", "hs-as3", "hs-as3b", "hs-as3c", "hs-r-n1a", "hs-r-n2b", "hs-r-as3", "hs-r-as3b", "hs-r-as3c",
        "hs-b-na1", "hs-b-na2", "hs-b-na3", "hs-b-na4", "hs-b-na5", "hs-b-sa", "hs-b-n1a", "hs-b-n1b", "hs-b-n1c", "hs-b-n2a", "hs-b-n2b",
        "hs-b-n2c", "hs-b-as1", "hs-b-as2", "hs-b-as2b", "hs-b-as3", "hs-b-as3b", "hs-b-as3c",
    ];
    assert!(none.iter().all(|n| dz(n).is_none())); // 1064-1069
    // 1072-1089: on fighters
    let (mut mm, h, o) = pair(Character::Kenpachi);
    mm.match_tick = 300;
    put(&mut mm, h, n1a, 1);
    assert!(!st(&mm, h).kin && hooks::min_reach(&mut mm, h, 3.0) == Some(3.0) && hooks::min_reach(&mut mm, h, 2.5) == Some(2.5)); // 1075
    duel_sim::core_sim::core_clash(&mut mm, o, h);
    assert!(st(&mm, h).kin && st(&mm, h).kin_t == 300 && hooks::min_reach(&mut mm, h, 3.0).is_none()); // 1077
    assert!(hooks::min_reach(&mut mm, h, 2.5).is_none());
    hooks::kin_step(&mut mm, h, true);
    hooks::kin_step(&mut mm, h, true);
    assert!(st(&mm, h).kin); // 1080
    mm.match_tick = 320;
    duel_sim::core_sim::core_clash(&mut mm, h, o);
    assert!(st(&mm, h).kin && st(&mm, h).kin_t == 300); // 1082
    hooks::kin_step(&mut mm, h, false);
    assert!(!st(&mm, h).kin && hooks::min_reach(&mut mm, h, 3.0) == Some(3.0)); // 1084
    hooks::kin_step(&mut mm, h, true);
    assert!(!st(&mm, h).kin); // 1086
    mm.match_tick = 340;
    duel_sim::core_sim::core_clash(&mut mm, h, o);
    hooks::reset(&mut mm, h);
    assert!(!st(&mm, h).kin); // 1089
    assert_eq!(mm.fatal, None);
}

/// triangle.lisp 202-252 / 281: his core Shikai (the tells, the routes' segments and damage, AS1's four cuts and hop, the chain's
/// windows, NS3's SA 放電, 餘電, the five J) and AS1's steal values.
#[test]
fn triangle_core_shikai() {
    let d = data();
    let k = base();
    let mm = Match::new(d);
    let eff = |n: &str| (m(n).s - m(n).enter) as i64;
    let react = |n: &str| m(n).hits[0].react.clone();
    assert!(["hs-j1", "hs-n1a", "hs-n2a", "hs-n3a"].iter().all(|n| eff(n) >= 14)); // 202
    let e: Vec<i64> = ["hs-n1a", "hs-n1b", "hs-n1c", "hs-n2a", "hs-n2b", "hs-n2c", "hs-n3a", "hs-n3b", "hs-sa-hoden"].iter().map(|n| eff(n)).collect();
    assert_eq!(e, [20, 14, 16, 16, 12, 16, 18, 14, 10]); // 203
    let segs: Vec<Vec<String>> = k.core.ns.iter().map(|n| core_segments(d, n)).collect();
    assert_eq!(segs, [vec!["hs-n1a", "hs-n1b", "hs-n1c"], vec!["hs-n2a", "hs-n2b", "hs-n2c"], vec!["hs-n3a", "hs-n3b"]]); // 205
    let segs: Vec<Vec<String>> = k.core.as_segs.iter().map(|n| core_segments(d, n)).collect();
    assert_eq!(segs, [vec!["hs-as1"], vec!["hs-as2", "hs-as2b"], vec!["hs-as3", "hs-as3b", "hs-as3c"]]); // 207
    let dm: Vec<i32> = [
        "hs-n1a", "hs-n1b", "hs-n1c", "hs-n2a", "hs-n2b", "hs-n2c", "hs-n3a", "hs-n3b", "hs-as1", "hs-as2", "hs-as2b", "hs-as3", "hs-as3b",
        "hs-as3c", "hs-sa", "hs-sa-hoden",
    ]
    .iter()
    .map(|n| m(n).dmg)
    .collect();
    assert_eq!(dm, [62, 56, 80, 45, 50, 85, 40, 25, 16, 45, 60, 45, 35, 110, 40, 60]); // 208
    let r: Vec<String> = ["hs-n1c", "hs-n2c", "hs-n3b", "hs-as2b", "hs-as3c", "hs-sa-hoden"].iter().map(|n| react(n)).collect();
    assert_eq!(r, ["stagger", "knockdown", "stagger", "launch", "knockdown", "stagger"]); // 211
    let hs_ = &m("hs-as1").hits;
    assert!(hs_.len() == 4 && hs_.iter().map(|w| w.react.as_str()).eq(["flinch", "flinch", "flinch", "knockdown"])); // 215
    assert!(hs_.iter().all(|w| w.seg.as_deref() == Some("HS-CORE-SEG")) && on_frame(m("hs-as1")) == [(0, "HS-AS1-HOP".to_string())] && m("hs-as1").enter == 0);
    assert!(mm.knobs.hs_k_dead < mm.knobs.hs_as1_hop_to && mm.knobs.hs_as1_hop_to < 6.0); // 218
    assert_eq!(react("hs-n3a"), "bind"); // 219
    assert!(["hs-n3b", "hs-as1", "hs-as3b", "hs-sa-hoden"].iter().all(|n| m(n).hits[0].seg.as_deref() == Some("HS-CORE-SEG"))); // 220
    let v = &m("hs-n1a").hits[0].vols;
    assert!(["hs-n1b", "hs-n1c"].iter().all(|n| m(n).hits[0].seg.is_none() && &m(n).hits[0].vols == v)); // 223
    assert!(on_frame(m("hs-sa")) == [(0, "HS-YOSE".to_string())] && kit_class(k, Some(m("hs-sa"))) == Some(duel_data::MoveClass::Sa)); // 226
    assert_eq!(m("hs-as1").params.steal_fs, Some(5)); // 227
    assert!(m("hs-n3a").params.sa.as_deref() == Some("hs-sa") && m("hs-n3b").params.sa.as_deref() == Some("hs-sa-hoden")); // 229
    assert_eq!(kit_class(k, Some(m("hs-sa-hoden"))), Some(duel_data::MoveClass::Sa)); // 230
    assert!(k.core.sa == "hs-sa-kiri" && m("hs-sa-kiri").on_frame.is_empty() && kit_class(k, Some(m("hs-sa-kiri"))) == Some(duel_data::MoveClass::Sa)); // 232
    assert!(m("hs-sa-kiri").dmg == 40 && ["hs-n1a", "hs-n1b", "hs-n1c", "hs-n2a", "hs-n2b", "hs-n2c"].iter().all(|n| m(n).params.sa.is_none())); // 233-234
    assert!(["hs-n1a", "hs-n1b", "hs-n1c"].iter().all(|n| m(n).hits[0].min == Some(mm.knobs.hs_k_dead))); // 235
    assert!(m("hs-n3b").clip == "hs-chikuden" && m("hs-sa-hoden").clip == "hs-hoden"); // 238
    assert!(m("hs-n3b").clip_speed == 1.0 && m("hs-sa-hoden").clip_speed == 1.0 && m("hs-n3b").s == 20 && m("hs-sa-hoden").s == 10); // 239-240
    assert_eq!(look_name(m("hs-n3b")), "hs-k2"); // 240
    assert!(m("hs-as1").clip == "hs-tsumuji" && m("hs-as1").clip_speed == 1.0 && m("hs-as1").s == 14 && look_name(m("hs-as1")) == "hs-k2"); // 242-243
    let kn = &mm.knobs;
    assert!(hoden_x(kn, 1.0) == 2.0 && hoden_x(kn, 6.5) == 1.0 && (hoden_x(kn, 4.05) - 1.5).abs() < 1e-4 && hoden_x(kn, 9.0) == 1.0); // 244
    let mut s = Hss::default();
    zan_hit(kn, &mut s, m("hs-n3b"));
    assert!(s.zan_pend && s.zan == 0); // 246
    zan_hit(kn, &mut s, m("hs-as3c"));
    assert!(s.zan == kn.hs_zan_frames && s.zan == 480); // 247
    zan_hit(kn, &mut s, m("hs-sa-hoden"));
    assert_eq!(s.zan, 0); // 248
    assert!(k.core.stances.len() == 3 && k.core.kikon_cines.len() == 3 && k.core.as_by_press == Some(vec![1, 1, 2, 2, 3])); // 249
    let (mut x, mut n) = (kit_command_move(d, k, "q").unwrap(), 1);
    while let Some(nx) = kit_next(d, k, &x.name, "q").filter(|_| n < 9) {
        (x, n) = (nx, n + 1);
    }
    assert!(n == 5 && x.name == "hs-j3" && x.flags.iter().any(|f| f == "ender")); // 252
    let vals: Vec<i64> = m("hs-as1").hits.iter().map(|w| w.steal.map_or(m("hs-as1").params.steal_fs.unwrap() as i64, i64::from)).collect();
    assert_eq!(vals, [5, 10, 15, 20]); // 281
}

/// 餘電 on fighters (HS-ZAN-TICK, HS-CORE-DMG-BASE): CHIKUDEN's pending charge becomes 餘電 once neither it nor 放電 is in play; 放電 at
/// its distance x, x1.6 on 餘電 (logged); a J hit under 餘電 +8 (logged); a hazard's x1.0.
#[test]
fn zanden_on_fighters() {
    let (mut mm, a, b) = pair(Character::Kenpachi);
    at(&mut mm, a, 0.0, 0.0, 0.0);
    at(&mut mm, b, 0.0, -4.05, 0.0);
    mm.fighter.get_mut(a).unwrap().dist = 4.05;
    hs(&mut mm, a).zan_pend = true;
    put(&mut mm, a, m("hs-n3b"), 21);
    hooks::tick(&mut mm, a);
    assert!(st(&mm, a).zan_pend && st(&mm, a).zan == 0);
    idle(&mut mm, a);
    mm.log.clear();
    hooks::tick(&mut mm, a);
    assert!(!st(&mm, a).zan_pend && st(&mm, a).zan == 480);
    assert_eq!(mm.log, ["[     0] P1 ZANDEN (no HODEN)"]);
    hooks::tick(&mut mm, a);
    assert_eq!(st(&mm, a).zan, 479);
    mm.log.clear();
    let ho = m("hs-sa-hoden");
    let cx = HitCx { e: a, other: b, res: None, hw: hw_of(&mm, HwRef::Move(id(&mm, ho), 0)), mv: Some(ho), hazard: None, ranged: false };
    let x = hooks::core_dmg_mult(&mut mm, &cx, 0.0);
    assert!((x - 1.5 * 1.6).abs() < 1e-4, "{x}");
    let j1 = m("hs-j1");
    let cx = HitCx { e: a, other: b, res: None, hw: hw_of(&mm, HwRef::Move(id(&mm, j1), 0)), mv: Some(j1), hazard: None, ranged: false };
    assert_eq!(hooks::core_dmg_mult(&mut mm, &cx, 0.0), 1.0 + 8.0 / 30.0);
    assert_eq!(mm.log, ["[     0] P1 HODEN x2.40 (zanden)", "[     0] P1 ZANDEN +8"]);
    let cx = HitCx { hazard: Some(b), ..cx };
    assert_eq!(hooks::core_dmg_mult(&mut mm, &cx, 0.0), 1.0);
}

/// Review Focus 2: a rollout while his state is live. Human P1 Hisagi 2 m from an idle Kenpachi (debug 83000), his HSS made non-default
/// (餘電, the unlock, the charge, the sickle out and anchored); a snapshot; 40 steps with J pressed every other step (his state moves:
/// 餘電 counts down, the unlock goes off in neutral, the out timer runs); the restore gives back the B line (every HSS slot) and H.
#[test]
fn hss_survives_a_rollout() {
    struct Mash(u32);
    impl duel_sim::screens::ScreenInput for Mash {}
    impl duel_sim::flow::PilotInput for Mash {
        fn read(&mut self, mm: &mut Match, side: usize) {
            if side == 0 {
                let p = mm.p1;
                self.0 += 1;
                mm.pilot.get_mut(p).unwrap().vpad.set(Button::Quick as usize, self.0.is_multiple_of(2));
            }
        }
        fn step_end(&mut self, _: &mut Match, _: &mut duel_sim::cpu::Search) {}
        fn rollout_read(&mut self, _: &mut Match, _: usize) {}
    }
    let mut mm = Match::new(data());
    let mut s = duel_sim::cpu::Search::new();
    duel_sim::flow::go_title(&mut mm);
    duel_sim::debug::debug_command(&mut mm, &mut s, 83000);
    assert_eq!(mm.fatal, None);
    let p1 = mm.p1;
    let t = mm.match_tick;
    let h = hs(&mut mm, p1);
    (h.zan, h.zan_pend, h.kin, h.kin_t, h.charge, h.state, h.out_t, h.throw_t) = (100, false, true, t, 7, Sickle::Out, 3, t);
    set_anchor(&mut mm, p1, 1.5, -2.0);
    let (b0, h0) = (duel_sim::hashline::bits_line(&mm), duel_sim::hashline::state_hash_line(&mm));
    assert!(h0.contains("sO 150 -200 o3 r0 b0--- k7--0 z100- n1"), "{h0}");
    let snap = mm.clone();
    let mut inp = Mash(0);
    for _ in 0..40 {
        duel_sim::flow::sim_step_lean(&mut mm, &mut s, &mut inp);
    }
    assert_eq!(mm.fatal, None);
    let moved = hs_ref(&mm, p1);
    assert!(moved.zan < 100 && moved != hs_ref(&snap, p1), "{moved:?}");
    assert_ne!(duel_sim::hashline::bits_line(&mm), b0);
    mm.clone_from(&snap);
    assert_eq!(duel_sim::hashline::bits_line(&mm), b0);
    assert_eq!(duel_sim::hashline::state_hash_line(&mm), h0);
    assert_eq!(hs_ref(&mm, p1), hs_ref(&snap, p1));
}

/// HS-RESET clears what a Kikon / Soul Break reset clears and keeps the bind; HS-HASH prints every column.
#[test]
fn reset_and_hash() {
    let (mut mm, a, _) = pair(Character::Kenpachi);
    let h = hs(&mut mm, a);
    (h.state, h.out_t, h.ret_t, h.anchored, h.charge, h.kstr, h.leapt, h.zan, h.zan_pend, h.gather, h.kin) =
        (Sickle::Ret, 5, 3, true, 9, true, true, 40, true, true, true);
    (h.bound, h.bind_arm, h.unbind, h.kz_let, h.throw_n, h.anchor) = (true, true, true, true, 4, [1.234, -0.005]);
    let mut s = String::new();
    hooks::hash(&mm, a, &mut s);
    assert_eq!(s, "sR 123 0 o5 r3 b1AUG k9KL4 z40P n1");
    hooks::reset(&mut mm, a);
    let h = st(&mm, a);
    assert!(h.state == Sickle::In && h.out_t == 0 && h.ret_t == 0 && !h.anchored && h.charge == 0 && !h.kstr && !h.leapt);
    assert!(h.zan == 0 && !h.zan_pend && !h.gather && !h.kin && h.bound && h.bind_arm && h.unbind && h.kz_let && h.throw_n == 4);
    let _ = Form::Base;
}

/// M1_NOTES §10's carry: `E core-start`'s key (TR-MOVE-KEY prints the move's name as a keyword, `:HS-N1A`) lower-cased finds the same move
/// in every form of his (duel-tools replay's lookup: `kit_move` by the lower-cased key).
#[test]
fn core_start_keys() {
    for f in ["base", "bankai", "bankai-bind"] {
        let k = kit("hisagi", f);
        for (n, _) in &k.move_ix {
            let key = format!(":{}", n.to_uppercase());
            let got = kit_move(data(), k, &key[1..].to_lowercase()).unwrap_or_else(|| panic!("{f}: no move for {key}"));
            assert_eq!(&got.name, n, "{f} {key}");
        }
    }
}

/// His Shikai debug scenes (HISAGI-TEST 83000+k, 83100+k / 83200+k, 83900): each runs with no Lisp error (`halt`) and ends with the two probe
/// lines; 4 / 6 / 8 / 9 / 19 start NAGI / J1 / the windmill / NAGI with J or K latched; 2 leaves the sickle out, anchored 3 m ahead;
/// 83125 / 83230 set his Shikai's damage dealt / taken x in this match only. (No trace keys these lines: their values are the Lisp's
/// formats, read off HISAGI-PROBE-LINE.)
#[test]
fn shikai_debug_scenes() {
    let mut mm = Match::new(data());
    let mut s = duel_sim::cpu::Search::new();
    duel_sim::flow::go_title(&mut mm);
    let name = |mm: &Match| mm.fighter.get(mm.p1).unwrap().mv.map(|i| duel_sim::fighter::mv(mm, i).name.clone());
    for (k, mv) in [(0, None), (1, None), (2, None), (4, Some("hs-k1")), (5, None), (6, Some("hs-j1")), (8, Some("hs-kaza")), (9, Some("hs-k1")), (19, Some("hs-k1"))] {
        mm.log.clear();
        duel_sim::debug::debug_command(&mut mm, &mut s, 83000 + k);
        assert_eq!(mm.fatal, None, "83000+{k}");
        let n = mm.log.len();
        assert!(mm.log[n - 2].starts_with(&format!("duel probe hisagi test {k} t ")) && mm.log[n - 1].starts_with(&format!("duel probe hisagi-bind test {k} t ")), "{:?}", &mm.log[n - 2..]);
        assert_eq!(name(&mm).as_deref(), mv, "83000+{k}");
        if k == 2 {
            let (h, p, yaw) = (hs_ref(&mm, mm.p1), duel_sim::fighter::pos_of(&mm, mm.p1), duel_sim::fighter::yaw_of(&mm, mm.p1));
            assert!(h.state == Sickle::Out && h.anchored && h.out_t == 0 && h.throw_t == mm.match_tick);
            assert!(near(h.anchor[0], p[0] + 3.0 * duel_sim::math::fwd_x(yaw)) && near(h.anchor[1], p[2] + 3.0 * duel_sim::math::fwd_z(yaw)));
            assert!(mm.log[n - 2].contains(" sickle OUT anchor "), "{}", mm.log[n - 2]);
        }
    }
    let q = mm.fighter.get(mm.p1).unwrap().queued;
    assert_eq!(q, Some(duel_sim::components::Queued::F)); // (19: K latched)
    let mm0 = mm.clone();
    duel_sim::debug::debug_command(&mut mm, &mut s, 83125);
    duel_sim::debug::debug_command(&mut mm, &mut s, 83230);
    let k = duel_sim::fighter::kit_of(&mm, mm.p1);
    assert!(near(k.mult, 0.75) && near(k.taken, 0.8));
    assert!(near(duel_sim::fighter::kit_of(&mm0, mm0.p1).mult, 1.15), "the snapshot keeps the old kit");
    duel_sim::debug::debug_command(&mut mm, &mut s, 83900);
    assert!(mm.log.last().unwrap().starts_with("duel probe hisagi-bind probe t "));
    duel_sim::debug::debug_command(&mut mm, &mut s, 83010);
    assert_eq!(mm.fatal, None); // (the Bankai's scenes: M4a Task 4, `bankai_debug_scenes`)
}

/// HISAGI-TEST 3: Hisagi 8 m from Ichigo (the frozen code's `(setup :ichigo 8.0)`; its docstring's Yamamoto is stale), Ichigo's L
/// (TSUKI) then his windmill started, both gauges full, the probe lines.
#[test]
fn debug_83003_windmill_against_ichigo() {
    let mut mm = Match::new(data());
    let mut s = duel_sim::cpu::Search::new();
    duel_sim::flow::go_title(&mut mm);
    duel_sim::debug::debug_command(&mut mm, &mut s, 83003);
    assert_eq!(mm.fatal, None);
    let name = |mm: &Match, e: Entity| mm.fighter.get(e).unwrap().mv.map(|i| duel_sim::fighter::mv(mm, i).name.clone());
    let (p1, p2) = (mm.p1, mm.p2);
    assert_eq!(mm.fighter.get(p2).unwrap().character, Some(Character::Ichigo));
    assert_eq!((name(&mm, p1).as_deref(), mm.fighter.get(p1).unwrap().state), (Some("hs-kaza"), State::Move));
    assert_eq!((name(&mm, p2).as_deref(), mm.fighter.get(p2).unwrap().state), (Some("ic-tsuki"), State::Move));
    assert!(near(duel_sim::fighter::pos_of(&mm, p2)[0] - duel_sim::fighter::pos_of(&mm, p1)[0], 8.0)); // (PLACE: 8 m on the x axis)
    assert!(mm.log.iter().rev().nth(1).unwrap().starts_with("duel probe hisagi test 3 t "));
}

/// HISAGI-TEST 7: 2 m from Kenpachi, J1 started with L latched (`(setf (fighter-queued f) :sig)`); MOVE-COMMANDS' L release (fighter.lisp
/// 804-805) then starts the J bridge windmill off J1 once its chain opens (here J1 whiffs: the release waits for `landed`, so the latch
/// holds through J1 and J1 ends; with J1's hit forced the bridge starts, chained).
#[test]
fn debug_83007_bridge_latch() {
    let mut mm = Match::new(data());
    let mut s = duel_sim::cpu::Search::new();
    duel_sim::flow::go_title(&mut mm);
    duel_sim::debug::debug_command(&mut mm, &mut s, 83007);
    assert_eq!(mm.fatal, None);
    let p1 = mm.p1;
    let f = mm.fighter.get(p1).unwrap();
    assert_eq!(f.queued, Some(duel_sim::components::Queued::Sig));
    assert_eq!(f.mv.map(|i| duel_sim::fighter::mv(&mm, i).name.as_str()), Some("hs-j1"));
    assert!(mm.log.iter().rev().nth(1).unwrap().starts_with("duel probe hisagi test 7 t "));
    // the release: J1 landed a hit, its chain open → the bridge (HS-KAZA-J) starts as a chained follow-up
    let j1 = m("hs-j1");
    let f = mm.fighter.get_mut(p1).unwrap();
    (f.contact, f.land_sf, f.sf) = (Some(duel_sim::components::Contact::Hit), j1.hits[0].from as i64, (j1.s + j1.a) as i64);
    let id = f.mv.unwrap();
    let sf = f.sf;
    duel_sim::fighter::move_commands(&mut mm, p1, id, sf);
    let f = mm.fighter.get(p1).unwrap();
    assert_eq!(f.mv.map(|i| duel_sim::fighter::mv(&mm, i).name.as_str()), Some("hs-kaza-j"));
    assert!(f.chained && f.queued.is_none() && mm.fatal.is_none());
}

// ================================================================ M4a Task 4: the Bankai (hisagi.lisp 360-938, 968-1029, 1099-1107)

use duel_sim::hisagi::bankai;

fn kr() -> &'static Kit {
    kit("hisagi", "bankai")
}
fn kb() -> &'static Kit {
    kit("hisagi", "bankai-bind")
}
fn knobs() -> duel_sim::knobs::Knobs {
    duel_sim::knobs::Knobs::from(data()).unwrap()
}
/// A tuning value as a number (a knob no sim reader holds).
fn tun(n: &str) -> f32 {
    data().tuning[n].as_f64().unwrap_or_else(|| panic!("{n}")) as f32
}
/// E's kit and form set directly (the Lisp's `(setf (fighter-kit f) k (fighter-form f) form)`).
fn kit_form(mm: &mut Match, e: Entity, form: Form) {
    let f = mm.fighter.get_mut(e).unwrap();
    (f.kit, f.form) = (Some(duel_sim::components::KitId { character: Character::Hisagi, form }), form);
}
fn cx_at(mm: &Match, att: Entity, def: Entity, res: Option<Res>, x: &'static Move, i: usize) -> HitCx {
    HitCx { e: att, other: def, res, hw: hw_of(mm, HwRef::Move(id(mm, x), i)), mv: Some(x), hazard: None, ranged: false }
}
fn has_flag(x: &Move, f: &str) -> bool {
    x.flags.iter().any(|g| g == f)
}
/// A window's far edge (an arc's r, a line's end + its r).
fn edge(x: &Move) -> f32 {
    let v = x.hits[0].vols[0];
    if v[0] > 0.5 { v[2] + v[4] } else { v[1] }
}

/// hisagi.lisp 384, 391, 395, 404, 408, 415, 418, 420, 421, 423 (400, `fboundp` of removed functions, not ported): both forms awakened (Kikon 3), their stats, the Shikai awakening into the ranged mode; no bind / P / KUBIKAKE hooks
/// on either form, the clash / link-move / min-reach hooks his alone; the ranged pointers' cinematics; the grammar of both forms (two
/// pointers, AS3 the switch with no pointer and no Kikon, five J ending in an ender, S - enter >= 14 for the openers); the segments.
#[test]
fn bankai_kits() {
    let d = data();
    let (r, b, base) = (kr(), kb(), base());
    assert!(r.awakening && b.awakening && r.kikon_konpaku == 3 && b.kikon_konpaku == 3);
    assert!(near(r.walk, 2.8) && near(r.run, 8.5) && near(b.walk, 3.8) && near(b.run, 9.0));
    assert!(base.awaken_form.as_deref() == Some("bankai"));
    for k in [r, b] {
        for h in ["bind", "bind-damage", "bind-pool", "bind-heal", "bind-step", "bind-resolve", "bind-snapshot", "p", "p-label", "ok", "command"] {
            assert!(!k.hooks.contains_key(h), "{} {h}", k.form);
        }
    }
    fn hk<'a>(k: &'a Kit, h: &str) -> Option<&'a str> {
        k.hooks.get(h).map(String::as_str)
    }
    assert_eq!((hk(b, "clash"), hk(r, "clash"), hk(base, "clash")), (Some("HS-BK-CLASH"), Some("HS-CLASH"), Some("HS-CLASH")));
    assert_eq!((hk(r, "link-move"), hk(b, "link-move")), (Some("HS-R-LINK-MOVE"), None));
    for (c, forms) in &d.kits.kits {
        if c != "hisagi" {
            for k in forms.values() {
                assert!(["clash", "link-move", "min-reach"].iter().all(|h| !k.hooks.contains_key(*h)), "{c} {}", k.form);
            }
        }
    }
    assert_eq!(r.core.kikon_cines, ["HS-KUSARI-AME-CINE", "HS-KOSA-CINE"]);
    let (mm, a, _) = pair(Character::Kenpachi);
    for k in [r, b] {
        let c = &k.core;
        assert!(c.ns.len() == 2 && c.as_segs.len() == 3 && c.as_writes == Some(vec![Some(1), Some(2), None]));
        assert!(c.as_by_press == Some(vec![1, 1, 2, 2, 3]) && c.stances.len() == 2 && c.kikon_cines.len() == 2 && near(c.mult, 1.7));
        assert_eq!(c.ns.iter().map(|n| core_segments(d, n).len()).collect::<Vec<_>>(), [3, 3]);
        assert_eq!(c.as_segs.iter().map(|n| core_segments(d, n).len()).collect::<Vec<_>>(), [1, 2, 3]);
        let mut x = kit_command_move(d, k, "q").unwrap(); // (five J, the last an ender)
        let mut n = 1;
        while let Some(nx) = kit_next(d, k, &x.name, "q").filter(|_| n < 9) {
            (x, n) = (nx, n + 1);
        }
        assert!(n == 5 && has_flag(x, "ender"), "{}", k.form);
        for seg in core_segments(d, &c.as_segs[2]) {
            let x = kit_move(d, k, &seg).unwrap();
            assert!(x.params.no_kikon && kit_class(k, Some(x)) == Some(duel_data::MoveClass::As), "{seg}");
        }
        let mut mm = mm.clone();
        let form = if std::ptr::eq(k, r) { Form::Bankai } else { Form::BankaiBind };
        kit_form(&mut mm, a, form);
        for seg in core_segments(d, &c.as_segs[2]) {
            assert!(!duel_sim::core_sim::core_kikon_p(&mm, a, kit_move(d, k, &seg)));
        }
        assert!(duel_sim::core_sim::core_kikon_p(&mm, a, kit_core_move(d, k, Role::As, 1)));
        let opener = |n: &str| kit_move(d, k, n).map(|x| x.s - x.enter).unwrap();
        assert!(std::iter::once(k.commands["q"].as_deref().unwrap()).chain(c.ns.iter().map(String::as_str)).all(|n| opener(n) >= 14));
    }
    let segs = |_: &Kit, v: &[String]| v.iter().map(|n| core_segments(d, n)).collect::<Vec<_>>();
    assert_eq!(segs(r, &r.core.ns), [vec!["hs-r-n1a", "hs-r-n1b", "hs-r-n1c"], vec!["hs-r-n2a", "hs-r-n2b", "hs-r-n2c"]]);
    assert_eq!(segs(r, &r.core.as_segs), [vec!["hs-r-as1"], vec!["hs-r-as2", "hs-r-as2b"], vec!["hs-r-as3", "hs-r-as3b", "hs-r-as3c"]]);
    assert_eq!(segs(b, &b.core.ns), [vec!["hs-b-n1a", "hs-b-n1b", "hs-b-n1c"], vec!["hs-b-n2a", "hs-b-n2b", "hs-b-n2c"]]);
    assert_eq!(segs(b, &b.core.as_segs), [vec!["hs-b-as1"], vec!["hs-b-as2", "hs-b-as2b"], vec!["hs-b-as3", "hs-b-as3b", "hs-b-as3c"]]);
}

/// hisagi.lisp 430, 434, 442, 450, 468; 781, 805, 859, 860, 906 (the clips each move names: data): §28.3's effective startups, damage and reactions; the ranged volumes' bands (§28.7), the close-in pushes, the
/// switch's 7 m line, the links along the chain; the SA by its state, the 聚 flag, the gathered J's strings, the switch flags.
#[test]
fn bankai_moves() {
    let d = data();
    let (r, b) = (kr(), kb());
    let eff = |n: &str| fm(n).s - fm(n).enter;
    let names = ["hs-r-j1", "hs-r-j2", "hs-r-na3", "hs-r-na4", "hs-r-j3", "hs-r-j2s", "hs-r-j3g", "hs-r-sa", "hs-r-sa-g", "hs-r-n1a", "hs-r-n1b",
        "hs-r-n1c", "hs-r-n2a", "hs-r-n2b", "hs-r-n2c", "hs-r-as3", "hs-b-na1", "hs-b-na2", "hs-b-na5", "hs-b-sa", "hs-b-n1a", "hs-b-n1b",
        "hs-b-n1c", "hs-b-n2a", "hs-b-n2b", "hs-b-n2c"];
    assert_eq!(names.map(eff), [14, 10, 10, 10, 10, 19, 19, 10, 13, 14, 17, 14, 25, 21, 23, 18, 14, 8, 9, 10, 18, 12, 14, 20, 16, 18]);
    let dmg = ["hs-r-j1", "hs-r-j2", "hs-r-na3", "hs-r-na4", "hs-r-j3", "hs-r-j2s", "hs-r-j3g", "hs-r-sa", "hs-r-sa-g", "hs-r-n1a", "hs-r-n1b",
        "hs-r-n1c", "hs-r-n2a", "hs-r-n2b", "hs-r-n2c", "hs-r-as1", "hs-r-as2", "hs-r-as2b", "hs-r-as3", "hs-r-as3b", "hs-r-as3c", "hs-b-na1",
        "hs-b-na2", "hs-b-na3", "hs-b-na4", "hs-b-na5", "hs-b-sa", "hs-b-n1a", "hs-b-n1b", "hs-b-n1c", "hs-b-n2a", "hs-b-n2b", "hs-b-n2c",
        "hs-b-as1", "hs-b-as2", "hs-b-as2b", "hs-b-as3", "hs-b-as3b", "hs-b-as3c"];
    assert_eq!(
        dmg.map(|n| fm(n).dmg as i64),
        [19, 16, 16, 16, 22, 29, 39, 30, 45, 26, 31, 48, 50, 57, 86, 43, 57, 70, 30, 30, 40, 32, 32, 32, 32, 40, 40, 35, 45, 75, 40, 60, 95, 55, 55, 70,
            40, 40, 100]
    );
    let react = |n: &str| fm(n).hits.last().unwrap().react.clone();
    let kd = ["hs-r-n1c", "hs-r-n2c", "hs-r-as1", "hs-r-as2b", "hs-b-n1c", "hs-b-n2c", "hs-b-as1", "hs-b-as2b", "hs-b-as3c"];
    let sg = ["hs-r-n1a", "hs-r-n2a", "hs-r-as2", "hs-r-as3", "hs-r-as3c", "hs-b-n1a", "hs-b-n2a", "hs-b-as3", "hs-b-as3b"];
    assert_eq!(kd.map(react), ["knockdown", "knockdown", "knockdown", "knockdown", "knockdown", "knockdown", "knockdown", "launch", "knockdown"]);
    assert!(sg.iter().all(|n| react(n) == "stagger"));
    let w = |n: &str| &fm(n).hits[0];
    for n in ["hs-r-j1", "hs-r-j2", "hs-r-na3", "hs-r-na4", "hs-r-j3", "hs-r-n1b", "hs-r-n1c", "hs-r-as1", "hs-r-sa"] {
        assert!(w(n).min == Some(3.0) && near(edge(fm(n)), 6.0) && w(n).seg.is_none(), "{n}");
    }
    for n in ["hs-r-j2s", "hs-r-j3g", "hs-r-n2a", "hs-r-n2c", "hs-r-as2", "hs-r-as2b", "hs-r-sa-g"] {
        assert!(w(n).min == Some(2.5) && near(edge(fm(n)), 4.5) && w(n).seg.is_none(), "{n}");
    }
    for n in ["hs-r-n1a", "hs-r-n2b"] {
        assert!(w(n).min.is_none() && near(edge(fm(n)), 3.0) && fm(n).params.no_tip, "{n}");
    }
    assert_eq!((fm("hs-r-n1a").on_land.as_deref(), fm("hs-r-n2b").on_land.as_deref()), (Some("HS-R-WA-PUSH"), Some("HS-R-TATAKI-PUSH")));
    assert_eq!((fm("hs-r-n1a").params.ns_next.as_deref(), fm("hs-r-n1b").params.ns_next.as_deref()), (Some("hs-r-n1b"), Some("hs-r-n1c")));
    assert!(near(fm("hs-r-as3").reach, 7.0) && w("hs-r-as3").min.is_none());
    assert_eq!((w("hs-r-as2").stun, w("hs-r-n2a").stun, w("hs-r-n2b").stun), (Some(36), Some(38), Some(40)));
    for (n, s) in [("hs-r-as3b", "HS-R-LINK-SEG"), ("hs-r-as3c", "HS-R-LINK-SEG"), ("hs-b-n1a", "HS-B-HOOK-SEG"), ("hs-b-as1", "HS-B-HOOK-SEG")] {
        assert_eq!(w(n).seg.as_deref(), Some(s));
    }
    assert!(near(edge(fm("hs-b-as3b")), 3.0));
    assert_eq!(on_frame(fm("hs-b-sa")), [(0, "HS-B-YOSE".to_string())]);
    assert_eq!(fm("hs-b-sa").enter, 0);
    assert_eq!((fm("hs-b-n1a").on_land.as_deref(), fm("hs-b-n2a").on_land.as_deref()), (Some("HS-B-HOOK"), Some("HS-B-DRAG")));
    assert!(fm("hs-r-n1b").on_land.is_none() && fm("hs-r-as3").on_frame.is_empty() && fm("hs-r-as3c").on_land.is_none());
    // 468: the SA, the 聚 flag, the gathered J's strings, the AS pointers, the switch flags
    assert!(r.core.sa == "hs-r-sa" && b.core.sa == "hs-b-sa");
    assert_eq!(mv_sa_move(d, r, fm("hs-r-n2a")).map(|x| x.id.as_str()), Some(fm("hs-r-sa-g").id.as_str()));
    assert_eq!(mv_sa_move(d, r, fm("hs-r-n2b")).map(|x| x.id.as_str()), Some(fm("hs-r-sa-g").id.as_str()));
    assert!(mv_sa_move(d, r, fm("hs-r-n1a")).is_none() && kit_class(r, Some(fm("hs-r-sa-g"))) == Some(duel_data::MoveClass::Sa));
    assert!(["hs-r-n2a", "hs-r-n2b", "hs-r-n2c", "hs-r-as2", "hs-r-as2b"].iter().all(|n| fm(n).params.gather));
    assert!(["hs-r-n1a", "hs-r-n1b", "hs-r-n1c", "hs-r-as1", "hs-r-as3", "hs-r-sa"].iter().all(|n| !fm(n).params.gather));
    let next = |a: &str| kit_next(d, r, a, "q").map(|x| x.name.as_str());
    assert_eq!((next("hs-r-sa"), next("hs-r-sa-g"), next("hs-r-j2s"), next("hs-r-j3g")), (Some("hs-r-j2"), Some("hs-r-j2"), Some("hs-r-j3g"), None));
    assert!(["hs-r-j2s", "hs-r-j3g"].iter().all(|n| kit_class(r, Some(fm(n))) == Some(duel_data::MoveClass::Na)));
    assert_eq!(["hs-r-sa-g", "hs-r-j2s", "hs-r-j3g"].map(|n| fm(n).params.as_ptr), [Some(1), Some(2), Some(3)]);
    assert!(["hs-r-sa", "hs-r-j1", "hs-r-j2", "hs-r-na3", "hs-r-na4", "hs-r-j3"].iter().all(|n| fm(n).params.as_ptr.is_none()));
    for x in &d.moves {
        let named = matches!(x.name.as_str(), "hs-r-as3c" | "hs-b-as3c");
        assert!(named || !(x.params.bind_start || x.params.bind_end), "{}", x.id);
    }
    assert!(fm("hs-r-as3c").params.bind_start && fm("hs-b-as3c").params.bind_end);
    // 781, 805: the five J and the gathered SA / J2 / J3 each on its own clip; 859, 860: the bind's stances and its segments' clips; 906
    let clips = |ns: &[&str]| ns.iter().map(|n| fm(n).clip.clone()).collect::<std::collections::BTreeSet<_>>().len();
    assert_eq!(clips(&["hs-r-j1", "hs-r-j2", "hs-r-na3", "hs-r-na4", "hs-r-j3"]), 5);
    assert_eq!(clips(&["hs-r-sa", "hs-r-sa-g", "hs-r-j2s", "hs-r-j3g"]), 4);
    assert_eq!(b.core.stances, ["hs-kb-stance", "hs-kb-st-shibori"]);
    assert_eq!(
        ["hs-b-n1a", "hs-b-n1b", "hs-b-n1c", "hs-b-as1", "hs-b-n2a", "hs-b-n2b", "hs-b-n2c", "hs-b-as2", "hs-b-as2b"].map(|n| fm(n).clip.as_str()),
        ["hs-kb-kagiyose", "hs-kb-makigiri", "hs-kb-juji", "hs-kb-kagiyose-giri", "hs-kb-matoi", "hs-kb-shime", "hs-kb-shibori", "hs-kb-shime", "hs-kb-tsuri"]
    );
    assert_eq!(b.core.kikon_cines, ["HS-KAGI-GARI-CINE", "HS-KOSHU-CINE"]);
}

/// hisagi.lisp 485: HS-BIND-EVEN — the gap -25 %, half from each side, the total kept exactly, either order, clamped at the lower's
/// max, nothing on an even pair (CL ROUND: 112.5 -> 112).
#[test]
fn bind_even_pure() {
    use duel_sim::cl::Num::I;
    let k = knobs();
    assert!(k.hs_bind_even == 0.25);
    let e = |a, b, ma, mb| bankai::bind_even(I(a), I(b), ma, mb, 0.25);
    assert_eq!(e(1300, 400, 1300, 1300), (I(1188), I(512)));
    assert_eq!(e(400, 1300, 1300, 1300), (I(512), I(1188)));
    assert_eq!(e(1000, 200, 1300, 1300), (I(900), I(300)));
    assert_eq!(e(1000, 200, 1300, 250), (I(950), I(250)));
    assert_eq!(e(700, 700, 1300, 1300), (I(700), I(700)));
    for (a, b) in [(1300, 1), (999, 3), (5, 1290), (640, 641), (1, 2)] {
        let (a2, b2) = e(a, b, 1300, 1300);
        let (a2, b2) = (a2.int().unwrap(), b2.int().unwrap());
        assert!(a + b == a2 + b2 && (a2 - b2).abs() <= (a - b).abs());
    }
}

/// hisagi.lisp 502-559 (20 checks) on stand-ins, Hisagi in the ranged mode against Kenpachi: the 聚 flag and the J link it swaps; the bind armed only by
/// a real hit of the ranged AS3's KAKE (the yank), started out of the move (the bind mode); no grey (a K.O. inside); a clash's balance
/// once an exchange; a Kikon reset keeps the bind; the release at the bind AS3c's end; outside the bind no balance; the mirror's one balance.
#[test]
fn bankai_switch_on_stand_ins() {
    use duel_sim::cl::Num::I;
    let (mut mm, h, o) = pair(Character::Kenpachi);
    mm.match_tick = 100;
    kit_form(&mut mm, h, Form::Bankai);
    mm.gauges.get_mut(h).unwrap().awakened = true;
    at(&mut mm, h, 0.0, 0.0, 0.0);
    at(&mut mm, o, 0.0, -5.0, 0.0);
    let x = |n: &str| kit_move(data(), kr(), n).or_else(|| kit_move(data(), kb(), n)).unwrap_or_else(|| fm(n));
    let swap = |mm: &mut Match, n: &str| bankai::r_link_move(mm, h, x(n)).name.clone();
    put(&mut mm, h, x("hs-r-n2a"), 10);
    bankai::bk_tick(&mut mm, h);
    assert!(st(&mm, h).gather && swap(&mut mm, "hs-r-j2") == "hs-r-j2s" && swap(&mut mm, "hs-r-na4") == "hs-r-na4");
    assert_eq!(swap(&mut mm, "hs-r-j2s"), "hs-r-j2s");
    for n in ["hs-r-sa-g", "hs-r-j2s"] {
        put(&mut mm, h, x(n), 5);
        bankai::bk_tick(&mut mm, h);
    }
    assert!(st(&mm, h).gather);
    idle(&mut mm, h);
    bankai::bk_tick(&mut mm, h);
    assert!(!st(&mm, h).gather && swap(&mut mm, "hs-r-j2") == "hs-r-j2");
    put(&mut mm, h, x("hs-r-n1a"), 5);
    bankai::bk_tick(&mut mm, h);
    assert!(!st(&mm, h).gather);
    // the arm: a block, another segment: nothing; KAKE's hit: armed and the yank
    put(&mut mm, h, x("hs-r-as3c"), 25);
    let cx = cx_at(&mm, h, o, Some(Res::Blocked), x("hs-r-as3c"), 0);
    bankai::bk_hit(&mut mm, &cx);
    assert!(!st(&mm, h).bind_arm);
    put(&mut mm, h, x("hs-r-as3b"), 25);
    let cx = cx_at(&mm, h, o, Some(Res::Hit), x("hs-r-as3b"), 0);
    bankai::bk_hit(&mut mm, &cx);
    assert!(!st(&mm, h).bind_arm);
    put(&mut mm, h, x("hs-r-as3c"), 25);
    let cx = cx_at(&mm, h, o, Some(Res::Hit), x("hs-r-as3c"), 0);
    bankai::bk_hit(&mut mm, &cx);
    assert!(st(&mm, h).bind_arm && !st(&mm, h).bound && mm.motion.get(o).unwrap().kb_left > 0);
    bankai::bk_tick(&mut mm, h); // (still in the move)
    assert!(st(&mm, h).bind_arm && !st(&mm, h).bound && mm.fighter.get(h).unwrap().form == Form::Bankai);
    idle(&mut mm, h);
    bankai::bk_tick(&mut mm, h);
    let f = mm.fighter.get(h).unwrap();
    assert!(st(&mm, h).bound && !st(&mm, h).bind_arm && f.form == Form::BankaiBind && f.kit.unwrap().form == Form::BankaiBind);
    // no grey: BIND-OF NIL, real damage, a Soul Break
    mm.gauges.get_mut(o).unwrap().reishi = I(50);
    mm.soul_breaks.clear();
    assert!(duel_sim::gauges::bind_of(&mm, h).is_none() && duel_sim::gauges::bind_of(&mm, o).is_none());
    assert!(duel_sim::combat::deal_damage(&mut mm, h, o, 60, 0) && mm.gauges.get(o).unwrap().reishi == I(0));
    assert_eq!(mm.soul_breaks.iter().collect::<Vec<_>>(), [(h, o)]);
    mm.soul_breaks.clear();
    // the clash's balance: one a step, once an exchange
    mm.gauges.get_mut(h).unwrap().reishi = I(400);
    mm.gauges.get_mut(o).unwrap().reishi = I(1300);
    duel_sim::core_sim::core_clash(&mut mm, h, o);
    duel_sim::core_sim::core_clash(&mut mm, o, h);
    let rei = |mm: &Match| (mm.gauges.get(h).unwrap().reishi, mm.gauges.get(o).unwrap().reishi);
    assert_eq!(rei(&mm), (I(512), I(1188)));
    mm.match_tick = 101;
    duel_sim::core_sim::core_clash(&mut mm, o, h);
    assert_eq!(rei(&mm), (I(512), I(1188)));
    mm.match_tick = 102;
    mm.fighter.get_mut(h).unwrap().cls_t = 102;
    duel_sim::core_sim::core_clash(&mut mm, o, h);
    assert_eq!(rei(&mm), (I(596), I(1104)));
    hooks::reset(&mut mm, h);
    assert!(st(&mm, h).bound);
    // the release: the bind AS3's last segment, once it ends
    put(&mut mm, h, x("hs-b-as3b"), 5);
    bankai::bk_tick(&mut mm, h);
    assert!(st(&mm, h).bound && !st(&mm, h).unbind);
    put(&mut mm, h, x("hs-b-as3c"), 5);
    bankai::bk_tick(&mut mm, h);
    assert!(st(&mm, h).bound && st(&mm, h).unbind && mm.fighter.get(h).unwrap().form == Form::BankaiBind);
    idle(&mut mm, h);
    bankai::bk_tick(&mut mm, h);
    assert!(!st(&mm, h).bound && !st(&mm, h).unbind && mm.fighter.get(h).unwrap().form == Form::Bankai);
    // outside the bind no balance
    mm.match_tick = 103;
    mm.fighter.get_mut(h).unwrap().cls_t = 103;
    duel_sim::core_sim::core_clash(&mut mm, h, o);
    mm.fighter.get_mut(h).unwrap().cls_t = 104;
    bankai::bk_clash(&mut mm, h, o);
    assert_eq!(rei(&mm), (I(596), I(1104)));
    assert_eq!(mm.fatal, None);
    // the mirror, both bound: one balance a step for the pair
    let (mut mm, a, b) = pair(Character::Hisagi);
    mm.match_tick = 200;
    kit_form(&mut mm, a, Form::BankaiBind);
    kit_form(&mut mm, b, Form::BankaiBind);
    (hs(&mut mm, a).bound, hs(&mut mm, b).bound) = (true, true);
    mm.gauges.get_mut(a).unwrap().reishi = I(1300);
    mm.gauges.get_mut(b).unwrap().reishi = I(500);
    duel_sim::core_sim::core_clash(&mut mm, a, b);
    duel_sim::core_sim::core_clash(&mut mm, b, a);
    assert_eq!((mm.gauges.get(a).unwrap().reishi, mm.gauges.get(b).unwrap().reishi), (I(1200), I(600)));
}

/// hisagi.lisp 565, 568, 572, 577, 579: SET-FORM clamps the pointer to the ranged mode's two NS; AS3 keeps the pointer and the SP profile; the gathered
/// route's AS by the move he is in (SA -> AS1, J2 -> AS2, J3 -> AS3).
#[test]
fn bankai_pointer_and_as() {
    let (mut mm, a, _) = pair(Character::Kenpachi);
    mm.fighter.get_mut(a).unwrap().ptr = 3;
    duel_sim::gauges::set_form(&mut mm, a, Form::Bankai);
    let f = mm.fighter.get(a).unwrap();
    assert!(f.ptr == 2 && f.kit.unwrap().form == Form::Bankai);
    let mv_name = |mm: &Match| duel_sim::fighter::mv(mm, mm.fighter.get(a).unwrap().mv.unwrap()).name.clone();
    let f = mm.fighter.get_mut(a).unwrap();
    (f.presses, f.ptr) = (5, 1);
    duel_sim::core_sim::core_as_start(&mut mm, a);
    let f = mm.fighter.get(a).unwrap();
    assert!(f.ptr == 1 && f.sp_ptr == 1 && mv_name(&mm) == "hs-r-as3", "{} {} {}", f.ptr, f.sp_ptr, mv_name(&mm));
    idle(&mut mm, a);
    let f = mm.fighter.get_mut(a).unwrap();
    (f.presses, f.as_done) = (3, false);
    duel_sim::core_sim::core_as_start(&mut mm, a);
    let f = mm.fighter.get(a).unwrap();
    assert!(f.ptr == 2 && f.sp_ptr == 1 && mv_name(&mm) == "hs-r-as2");
    for (from, n, to) in [("hs-r-sa-g", 1, "hs-r-as1"), ("hs-r-j2s", 2, "hs-r-as2"), ("hs-r-j3g", 3, "hs-r-as3")] {
        put(&mut mm, a, kit_move(data(), kr(), from).unwrap(), 5);
        let f = mm.fighter.get_mut(a).unwrap();
        (f.presses, f.as_done) = (1, false);
        assert_eq!(duel_sim::core_sim::core_next_as(&mm, a), n);
        duel_sim::core_sim::core_as_start(&mut mm, a);
        assert_eq!(mv_name(&mm), to);
    }
    assert_eq!(mm.fatal, None);
}

/// hisagi.lisp 588, 593, 599, 611, 614, 620: B4a's dead zones (the ranged openers' only, no other move of the game but §28's bands and the Shikai's K1 / NS1);
/// the :dmg-mult hook his alone; J1's annulus 3.0-6.0 m 100 deg; J1 / J2 / J3's clip speeds; no placement, J3's ender push; the knobs.
#[test]
fn bankai_dead_zones_and_annulus() {
    let d = data();
    let dz = ["hs-r-j1", "hs-r-k1", "hs-r-sp1", "hs-r-kikon", "hs-r-kubikake", "hs-r-kubikake-c"];
    for n in dz {
        let want = match n {
            "hs-r-j1" => 3.0,
            "hs-r-k1" => 2.5,
            _ => 2.0,
        };
        assert!(!fm(n).hits.is_empty() && fm(n).hits.iter().all(|w| w.min == Some(want)), "{n}");
    }
    let banded = ["hs-k1", "hs-n1a", "hs-n1b", "hs-n1c", "hs-r-n1b", "hs-r-n1c", "hs-r-as1", "hs-r-sa", "hs-r-n2a", "hs-r-n2c", "hs-r-as2",
        "hs-r-as2b", "hs-r-sa-g", "hs-r-j2", "hs-r-j3", "hs-r-na3", "hs-r-na4", "hs-r-j2s", "hs-r-j3g"];
    for x in &d.moves {
        assert!(dz.contains(&x.name.as_str()) || banded.contains(&x.name.as_str()) || x.hits.iter().all(|w| w.min.is_none()), "{}", x.id);
    }
    for (c, forms) in &d.kits.kits {
        for (f, k) in forms {
            let want = match c.as_str() {
                "hisagi" if f == "bankai" || f == "bankai-bind" => Some("HS-DMG-MULT"),
                "hisagi" => Some("HS-CORE-DMG-MULT"),
                "kenpachi" => Some("KEN-DMG-MULT"),
                "yamamoto" => Some("YAMA-DMG-MULT"),
                "rukia" if f == "base" => Some("RU-FROST-DMG-MULT"), // the frost layers (R30)
                "rukia" => Some("RU-DMG-MULT"), // absolute zero and the Bankai (DUEL_RUKIA_CORE §15.1)
                "barro" => Some("BR-DMG-MULT"), // the spent pip's +40 % (DUEL_LILLE_CORE §12)
                _ => None,
            };
            assert_eq!(k.hooks.get("dmg-mult").map(String::as_str), want, "{c} {f}");
        }
    }
    let reach_p = |n: &str, dd: f32, behind: bool| {
        let w = &fm(n).hits[0];
        dd >= w.min.unwrap() && duel_sim::hitvol::vol_hit_p(&w.vols[0], 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, if behind { dd } else { -dd }, 0.36, 1.8, 0.0)
    };
    assert!(!reach_p("hs-r-j1", 2.9, false) && reach_p("hs-r-j1", 3.0, false) && reach_p("hs-r-j1", 6.35, false));
    assert!(!reach_p("hs-r-j1", 6.4, false) && !reach_p("hs-r-j1", 4.0, true) && near(fm("hs-r-j1").hits[0].vols[0][2], deg(50.0)));
    assert!(fm("hs-r-j1").s == 14 && fm("hs-r-j2").s == 10 && near(fm("hs-r-j1").clip_speed, 12.0 / 14.0));
    assert!(near(fm("hs-r-j2").clip_speed, 1.0) && near(fm("hs-r-j3").clip_speed, 1.0));
    for n in ["hs-r-j1", "hs-r-j2", "hs-r-k1", "hs-r-j2s", "hs-r-k2", "hs-r-k2s", "hs-r-k3", "hs-r-k3g"] {
        assert!(fm(n).on_land.is_none(), "{n}");
    }
    assert!(fm("hs-r-j3").on_land.as_deref() == Some("HS-R-J3-PUSH") && fm("hs-r-j3g").on_land.as_deref() == Some("HS-R-J3-PUSH"));
    let k = knobs();
    assert!(near(k.hs_r_link_reach, 7.0) && near(k.hs_r_j3_push, 6.6) && near(tun("*HS-R-J-DEAD*"), 3.0) && near(k.hs_r_j_reach, 6.0));
    assert!(near(tun("*HS-R-K-DEAD*"), 2.5) && near(k.hs_r_k_reach, 4.5));
    assert!(k.hs_r_j3_push > k.hs_r_j_reach + 0.45 + k.ender_push && k.hs_r_j3_push + 0.45 < 9.0);
}

/// hisagi.lisp 629, 636, 647, 657, 662, 664, 666, 668, 671, 684, 686; 977, 989-997, 1004: the tip (HS-DIST-MULT) and the bind's close x; the K string on the tip; HS-DMG-MULT on stand-ins (an
/// opener's read, its links carrying it, §28.7's classes), HS-SP-GAIN-MULT's factor, the lines' tips, the bind's x1.3; the tip table.
#[test]
fn bankai_tip() {
    let k = knobs();
    let dm = |f, cap, e: Option<f32>, dd, al| bankai::dist_mult(&k, f, cap, e, dd, al);
    let (bk, bb) = (Form::Bankai, Form::BankaiBind);
    assert!(near(k.hs_r_tip, 0.5) && near(dm(bk, false, Some(4.5), 4.0, 0.0), 1.71) && near(dm(bk, false, Some(4.5), 3.99, 0.0), 1.0));
    assert!(near(dm(bk, false, Some(4.5), 4.8, 0.0), 1.71) && near(dm(bk, true, Some(9.0), 3.0, 8.5), 1.71));
    assert!(near(dm(bk, true, Some(9.0), 3.0, 8.4), 1.0) && near(dm(bk, true, Some(9.0), 8.5, 7.9), 1.0) && near(dm(bk, false, None, 7.0, 7.0), 1.0));
    assert!(near(dm(bb, false, None, 1.2, 0.0), 1.3) && near(dm(bb, false, None, 1.21, 0.0), 1.0) && near(dm(Form::Base, false, Some(4.5), 4.0, 4.0), 1.0));
    assert!(near(k.hs_r_tip_mult, 1.71) && near(k.hs_b_close_mult, 1.3));
    assert!(near(dm(bk, false, Some(6.0), 5.5, 0.0), 1.71) && near(dm(bk, false, Some(4.5), 3.95, 0.0), 1.0) && near(dm(bk, false, Some(6.0), 5.45, 0.0), 1.0));
    let sum: i64 = ["hs-r-k1", "hs-r-k2", "hs-r-k3g"].iter().flat_map(|n| fm(n).hits.iter()).map(|w| duel_sim::cl::round_f32(w.dmg as f32 * k.hs_r_tip_mult)).sum();
    assert!(sum as f32 >= 1.3 * 240.3);
    let (mut mm, h, o) = pair(Character::Kenpachi);
    kit_form(&mut mm, h, Form::Bankai);
    at(&mut mm, h, 0.0, 0.0, 0.0);
    at(&mut mm, o, 0.0, -4.0, 0.0);
    let mv = |n: &str| kit_move(data(), kr(), n).or_else(|| kit_move(data(), kb(), n)).unwrap_or_else(|| fm(n));
    let x = |mm: &mut Match, n: &str, d2: f32, i: usize| {
        if ["hs-r-j1", "hs-r-k1", "hs-r-sp1", "hs-r-sp2", "hs-r-kubikake", "hs-r-kikon"].contains(&n) {
            hs(mm, h).route_tip = false;
        }
        let cx = cx_at(mm, h, o, None, mv(n), i);
        bankai::dmg_mult(mm, &cx, d2)
    };
    for (n, d2, i, want) in [("hs-r-j1", 33.0625, 0, 1.71), ("hs-r-j3", 1.0, 0, 1.71), ("hs-r-k3", 1.0, 0, 1.71), ("hs-r-j1", 29.0, 0, 1.0),
        ("hs-r-j3", 25.0, 0, 1.0), ("hs-r-k2s", 25.0, 0, 1.0), ("hs-r-k1", 18.0625, 0, 1.71), ("hs-r-k2", 1.0, 1, 1.71), ("hs-r-j2s", 1.0, 0, 1.71),
        ("hs-r-k3g", 1.0, 0, 1.71), ("hs-r-k1", 4.0, 0, 1.0), ("hs-r-j3g", 9.0, 0, 1.0), ("hs-r-l", 4.0, 0, 1.0), ("hs-breaker", 1.0, 0, 1.0),
        ("hs-r-sp1", 16.0, 0, 1.0)]
    {
        assert!(near(x(&mut mm, n, d2, i), want), "{n} {d2}");
    }
    let nomv = HitCx { e: h, other: o, res: None, hw: hw_of(&mm, HwRef::Perfect), mv: None, hazard: Some(o), ranged: true };
    assert!(near(bankai::dmg_mult(&mut mm, &nomv, 16.0), 1.0)); // (a mark: no move)
    let sx = |mm: &mut Match, n: &str, d2: f32| {
        x(mm, n, d2, 0);
        bankai::sp_gain_mult(mm, h)
    };
    for (n, d2, want) in [("hs-r-j1", 33.0625, 1.69), ("hs-r-j3", 1.0, 1.69), ("hs-r-j1", 29.0, 1.3), ("hs-r-j3", 25.0, 1.3), ("hs-r-k1", 18.0625, 1.3),
        ("hs-r-j2s", 1.0, 1.3), ("hs-r-k1", 4.0, 1.0), ("hs-r-j3g", 9.0, 1.0), ("hs-r-l", 4.0, 1.0), ("hs-breaker", 1.0, 1.0)]
    {
        assert!(near(sx(&mut mm, n, d2), want), "{n} {d2}");
    }
    assert!(near(k.hs_r_tip_sp_mult, 1.3) && near(k.hs_r_spread_sp_mult, 1.3) && kr().hooks["sp-gain-mult"] == "HS-SP-GAIN-MULT");
    at(&mut mm, o, 0.0, -9.0, 0.0);
    assert!(near(x(&mut mm, "hs-r-sp1", 81.0, 0), 1.71) && near(x(&mut mm, "hs-r-kubikake", 81.0, 0), 1.71) && near(x(&mut mm, "hs-r-sp2", 81.0, 1), 1.0));
    at(&mut mm, o, 0.0, -4.25, 0.0);
    assert!(near(x(&mut mm, "hs-r-k1", 18.0625, 0), 1.71) && near(x(&mut mm, "hs-r-k1", 20.25, 0), 1.71));
    at(&mut mm, o, 0.0, -3.9, 0.0);
    assert!(near(x(&mut mm, "hs-r-k1", 15.21, 0), 1.0) && near(x(&mut mm, "hs-r-k1", 12.25, 0), 1.0));
    at(&mut mm, o, 0.0, -10.5, 0.0);
    assert!(near(x(&mut mm, "hs-r-sp2", 110.25, 1), 1.71) && near(x(&mut mm, "hs-r-kikon", 110.25, 0), 1.71));
    at(&mut mm, o, 0.0, -1.0, 0.0);
    mm.fighter.get_mut(h).unwrap().form = Form::BankaiBind;
    for (n, d2, want) in [("hs-b-j1", 1.0, 1.3), ("hs-b-l", 1.0, 1.3), ("hs-b-sp2", 1.0, 1.0), ("hs-b-j1", 1.96, 1.0), ("hs-breaker", 1.0, 1.0)] {
        assert!(near(x(&mut mm, n, d2, 0), want), "{n}");
    }
    mm.fighter.get_mut(h).unwrap().form = Form::Bankai;
    let at_ = |mm: &mut Match, dd: f32, n: &str, last: bool| {
        hs(mm, h).route_tip = last;
        at(mm, o, 0.0, -dd, 0.0);
        x(mm, n, dd * dd, 0)
    };
    for (want, dd, n, last) in [(1.0, 2.75, "hs-r-n1a", false), (1.71, 4.0, "hs-r-n1a", true), (1.71, 5.75, "hs-r-n1b", false), (1.71, 4.0, "hs-r-n1c", true),
        (1.0, 4.0, "hs-r-n1b", false), (1.71, 5.75, "hs-r-n1c", false), (1.0, 2.75, "hs-r-n2b", false), (1.71, 4.25, "hs-r-n2c", false),
        (1.71, 2.75, "hs-r-n2b", true), (1.71, 4.25, "hs-r-n2a", false), (1.0, 3.9, "hs-r-n2a", false), (1.0, 5.75, "hs-r-as1", false),
        (1.71, 4.0, "hs-r-as1", true), (1.71, 3.0, "hs-r-as2", true), (1.71, 3.0, "hs-r-as3", true), (1.0, 4.0, "hs-r-sa", true), (1.71, 5.75, "hs-r-sa", false),
        (1.71, 4.25, "hs-r-sa-g", false), (1.0, 3.0, "hs-r-sa-g", true), (1.71, 5.75, "hs-r-j1", false)]
    {
        assert!(near(at_(&mut mm, dd, n, last), want), "{n} {dd} {last}");
    }
    let then = |mm: &mut Match, dd: f32, n: &str| {
        at(mm, o, 0.0, -dd, 0.0);
        x(mm, n, dd * dd, 0)
    };
    at_(&mut mm, 5.75, "hs-r-j1", false);
    assert!(near(then(&mut mm, 3.5, "hs-r-j2"), 1.71));
    at_(&mut mm, 4.0, "hs-r-sa", true);
    assert!(near(then(&mut mm, 4.0, "hs-r-na3"), 1.0));
    at_(&mut mm, 4.25, "hs-r-sa-g", false);
    assert!(near(then(&mut mm, 3.0, "hs-r-j2s"), 1.71));
    // 989-997: the tip table with the :hit hook after each (each a new combo)
    at(&mut mm, o, 0.0, -4.5, 0.0);
    let try_ = |mm: &mut Match, n: &str, d2: f32| {
        hs(mm, h).route_tip = false;
        let cx = cx_at(mm, h, o, None, mv(n), 0);
        let v = bankai::dmg_mult(mm, &cx, d2);
        let cx = cx_at(mm, h, o, Some(Res::Hit), mv(n), 0);
        bankai::bk_hit(mm, &HitCx { ranged: true, ..cx });
        v
    };
    assert!(near(try_(&mut mm, "hs-r-k1", 18.0625), 1.71) && near(try_(&mut mm, "hs-r-k1", 9.0), 1.0));
    at(&mut mm, o, 0.0, -3.0, 0.0);
    assert!(near(try_(&mut mm, "hs-r-k2", 9.0), 1.0));
    at(&mut mm, o, 0.0, -5.75, 0.0);
    assert!(near(try_(&mut mm, "hs-r-j1", 33.0625), 1.71));
    at(&mut mm, o, 0.0, -5.0, 0.0);
    assert!(near(try_(&mut mm, "hs-r-j1", 25.0), 1.0) && near(try_(&mut mm, "hs-r-k2s", 9.0), 1.0));
    assert!(near(tun("*HS-R-GATHER-GUARD-MULT*"), 1.3));
    for (n, g0) in [("hs-r-k1", 14), ("hs-r-k2", 14), ("hs-r-j2s", 8), ("hs-r-k3g", 18), ("hs-r-j3g", 12)] {
        assert!(fm(n).hits.iter().all(|w| w.guard == Some(duel_sim::cl::round_f32(g0 as f32 * 1.3) as i32)), "{n}");
    }
    assert_eq!(mm.fatal, None);
}

/// hisagi.lisp 691 (its `fboundp` half not ported), 704, 708, 717, 732, 735: the openers' volumes and the route links along the chain (HS-R-LINK-SEG out to 7 m); K1's annulus, the bind's
/// rain from his feet, gathered K2's two windows; its launch carries K3G / J3G; the block gaps of the J links.
#[test]
fn bankai_links_and_volumes() {
    let (mut mm, h, o) = pair(Character::Kenpachi);
    kit_form(&mut mm, h, Form::Bankai);
    for n in ["hs-r-j1", "hs-r-k1"] {
        assert!(fm(n).on_frame.is_empty() && !fm(n).hits.is_empty() && fm(n).hits.iter().all(|w| w.seg.is_none()), "{n}");
    }
    for n in ["hs-r-k2s", "hs-r-k3", "hs-r-k2", "hs-r-k3g"] {
        let x = fm(n);
        assert!(x.on_frame.is_empty() && !x.hits.is_empty() && near(x.reach, 7.0), "{n}");
        assert!(x.hits.iter().all(|w| w.seg.as_deref() == Some("HS-R-LINK-SEG") && w.min.is_none()), "{n}");
    }
    at(&mut mm, h, 0.0, 0.0, 0.0);
    at(&mut mm, o, 0.0, -5.0, 0.0);
    let s = bankai::r_link_seg(&mut mm, h);
    assert!(near(s[0], 0.0) && near(s[2], -5.0));
    at(&mut mm, o, 0.0, -9.0, 0.0);
    let s = bankai::r_link_seg(&mut mm, h);
    assert!(near(s[0], 0.0) && near(s[2], -7.0));
    let in_p = |n: &str, dd: f32, i: usize, side: f32, behind: bool| {
        let w = &fm(n).hits[i];
        (dd * dd + side * side).sqrt() >= w.min.unwrap_or(0.0)
            && duel_sim::hitvol::vol_hit_p(&w.vols[0], 0.0, 0.0, 0.0, 0.0, -1.0, side, 0.0, if behind { dd } else { -dd }, 0.36, 1.8, 0.0)
    };
    assert!(!in_p("hs-r-k1", 0.5, 0, 0.0, false) && !in_p("hs-r-k1", 2.4, 0, 0.0, true) && in_p("hs-r-k1", 2.5, 0, 0.0, false));
    assert!(in_p("hs-r-k1", 3.0, 0, 0.0, true) && in_p("hs-r-k1", 4.8, 0, 0.0, false) && !in_p("hs-r-k1", 4.9, 0, 0.0, false));
    assert!(in_p("hs-r-k1", 0.0, 0, 3.5, false) && fm("hs-r-k1").hits[0].min == Some(2.5));
    assert!(in_p("hs-r-sp2", 0.3, 0, 0.0, false) && in_p("hs-r-sp2", 0.8, 1, 0.0, false) && in_p("hs-r-sp2c", 1.0, 0, 0.0, false));
    assert!(in_p("hs-r-sp2", 10.3, 1, 0.0, false) && fm("hs-r-sp2").hits.iter().chain(&fm("hs-r-sp2c").hits).all(|w| w.min.is_none()));
    let k2 = fm("hs-r-k2");
    assert!(fm("hs-r-k1").hits[0].react == "stagger");
    assert_eq!(k2.hits.iter().map(|w| (w.from, w.to, w.react.as_str())).collect::<Vec<_>>(), [(27, 31, "stagger"), (33, 37, "launch")]);
    assert_eq!(k2.s + k2.a, 37);
    let kn = knobs();
    let (vy, g) = (kn.air_vy.get("launch"), kn.gravity);
    let air = (60.0 * (2.0 * vy / g)).ceil();
    for n in ["hs-r-k3g", "hs-r-j3g"] {
        let tl = ((k2.s + k2.a + (fm(n).s - fm(n).enter)) - k2.hits[1].from) as f32 / 60.0;
        let y = vy * tl - 0.5 * g * tl * tl;
        assert!(60.0 * tl < air && 0.2 < y && y < 1.6, "{n} {y}");
    }
    // 735: the block gaps (core.lisp BLOCKED-GAP: FREE-STEPS' defender)
    let free_def = |x: &Move| {
        use duel_sim::rules::blockstun;
        let enter = x.enter as i64;
        let h = mv_first_hit(x) - enter;
        let adv = match x.adv_block {
            Some(duel_data::moves::AdvBlock::Frames(n)) => n as i64,
            _ => panic!("{} has no block advantage", x.name),
        };
        let stun = blockstun(mv_total(x), mv_first_hit(x), adv);
        (h + 1..).zip(1..).find(|&(_, sf)| sf >= stun).map(|(step, _)| step + 1).unwrap()
    };
    let gap = |a: &str, b: &str| (mv_total(fm(a)) - fm(a).enter as i64 - kn.chain_lead) + (fm(b).s - fm(b).enter) as i64 - free_def(fm(a));
    assert_eq!(
        [gap("hs-r-j1", "hs-r-j2"), gap("hs-r-j2", "hs-r-j3"), gap("hs-r-k1", "hs-r-j2s"), gap("hs-r-j2s", "hs-r-j3g"), gap("hs-r-k2", "hs-r-j3g")],
        [8, 8, 18, 17, 18]
    );
}

/// hisagi.lisp 968 (§25.5, §25.10): the ranged L's and the bind's SENGEN's recovery cancels, no other move's.
#[test]
fn bankai_r_cancel() {
    assert_eq!(fm("hs-r-l").params.r_cancel.as_deref(), Some(&["q".to_string(), "f".to_string()][..]));
    assert_eq!(fm("hs-b-sj").params.r_cancel.as_deref(), Some(&["q".to_string()][..]));
    assert!(data().moves.iter().all(|x| matches!(x.name.as_str(), "hs-r-l" | "hs-b-sj") || x.params.r_cancel.is_none()));
}

/// hisagi.lisp 1012 (§25.32): the ranged Step lands on a chain tip (HS-STEP-LENGTH): forward the nearest band inward, back the
/// nearest outward, 1.75-2.5 m; a side Step or no band in reach 2.5; the hook on the ranged mode only.
#[test]
fn bankai_step_length() {
    let k = knobs();
    let l = |d0: f32, c: f32| bankai::step_length(&k, d0, c, k.step_distance);
    let land = |d0: f32, c: f32, l: f32| (d0 * d0 + -2.0 * l * d0 * c + l * l).sqrt();
    assert!(near(k.hs_step_min, 1.75) && kr().hooks.get("step-dist").map(String::as_str) == Some("HS-STEP-DIST") && !kb().hooks.contains_key("step-dist"));
    assert!(near(l(8.0, 1.0), 2.25) && near(l(6.5, 1.0), 2.25) && near(l(7.0, 1.0), 2.5));
    assert!(near(l(2.0, -1.0), 2.25) && near(l(3.0, -1.0), 2.5) && near(l(3.5, -1.0), 2.25) && near(l(3.9, -1.0), 1.85));
    assert!(near(l(5.0, 0.0), 2.5) && near(l(5.0, 0.6), 2.5) && near(l(10.0, 1.0), 2.5) && near(l(4.25, -1.0), 2.5));
    assert!(near(bankai::step_length(&k, 8.0, 1.0, 1.5), 1.5) && (5.75 - land(7.4, 0.8, l(7.4, 0.8))).abs() < 0.01);
    let (k0, j0) = (k.hs_r_k_reach - k.hs_r_tip, k.hs_r_j_reach - k.hs_r_tip);
    for i in 0..=100 {
        let d0 = 0.1 * i as f32;
        for c in [1.0, 0.8, -0.8, -1.0] {
            let x = l(d0, c);
            let dd = land(d0, c, x);
            let ok = x == k.step_distance
                || ((1.75..=2.5).contains(&x)
                    && ((k0 + 0.04..=k.hs_r_k_reach - 0.04).contains(&dd) || (j0 + 0.04..=k.hs_r_j_reach - 0.04).contains(&dd)));
            assert!(ok, "d0 {d0} c {c}: hop {x} lands {dd}");
        }
    }
}

/// hisagi.lisp 1049 / 1051 (their HS-DMG-MULT halves), 1099, 1101, 1105, 1107 (§29's Bankai; 1053's hooks again): the unlock's x0.5 through the Bankai's hook;
/// every form's :min-reach / :hud-tag hook; the ranged tick ends the unlock in neutral; inside the bind the clash unlocks and balances
/// (400 / 1300 -> 512 / 1188) and a move keeps it.
#[test]
fn bankai_kin() {
    use duel_sim::cl::Num::I;
    let (mut mm, h, o) = pair(Character::Kenpachi);
    let (p, n1a) = (duel_sim::fighter::pos_of(&mm, h), m("hs-n1a"));
    at(&mut mm, o, p[0], p[2] + 2.0, 0.0);
    let x = |mm: &mut Match| {
        let cx = cx_at(mm, h, o, None, n1a, 0);
        bankai::dmg_mult(mm, &cx, 4.0)
    };
    hs(&mut mm, h).kin = false;
    assert!(near(x(&mut mm), 1.0));
    hs(&mut mm, h).kin = true;
    assert!(near(x(&mut mm), 0.5));
    for k in [base(), kr(), kb()] {
        assert_eq!(k.hooks.get("min-reach").map(String::as_str), Some("HS-MIN-REACH"));
    }
    assert_eq!((base().hooks["hud-tag"].as_str(), kr().hooks["hud-tag"].as_str(), kb().hooks["hud-tag"].as_str()), ("HS-HUD-TAG", "HS-BK-HUD-TAG", "HS-BK-HUD-TAG"));
    let (mut mm, h, o) = pair(Character::Kenpachi);
    mm.match_tick = 400;
    kit_form(&mut mm, h, Form::Bankai);
    mm.gauges.get_mut(h).unwrap().awakened = true;
    put(&mut mm, h, kit_move(data(), kr(), "hs-r-n2a").unwrap(), 5);
    mm.match_tick = 401;
    duel_sim::core_sim::core_clash(&mut mm, h, o);
    bankai::bk_tick(&mut mm, h);
    assert!(st(&mm, h).kin && hooks::min_reach(&mut mm, h, 2.5).is_none());
    idle(&mut mm, h);
    bankai::bk_tick(&mut mm, h);
    assert!(!st(&mm, h).kin);
    hs(&mut mm, h).bound = true;
    kit_form(&mut mm, h, Form::BankaiBind);
    put(&mut mm, h, kit_move(data(), kb(), "hs-b-n1a").unwrap(), 5);
    mm.gauges.get_mut(h).unwrap().reishi = I(400);
    mm.gauges.get_mut(o).unwrap().reishi = I(1300);
    mm.fighter.get_mut(h).unwrap().cls_t = 410;
    mm.match_tick = 410;
    duel_sim::core_sim::core_clash(&mut mm, o, h);
    assert!(st(&mm, h).kin && mm.gauges.get(h).unwrap().reishi == I(512) && mm.gauges.get(o).unwrap().reishi == I(1188));
    bankai::bk_tick(&mut mm, h);
    assert!(st(&mm, h).kin && mm.fatal.is_none());
}

/// HSS as hisagi-oracle prints it: the slots in order and HS-HASH's string (tests/fixtures/hisagi-oracle.lisp's DUMP: the frozen
/// Lisp's oracle).
fn hss_dump(mm: &Match, tag: &str, e: Entity) -> String {
    use duel_sim::cl::fmt_fixed_f32 as fx;
    let (h, f) = (hs_ref(mm, e), mm.fighter.get(e).unwrap());
    let b = |x: bool| if x { "T" } else { "NIL" };
    let mut hash = String::new();
    hooks::hash(mm, e, &mut hash);
    format!(
        "{tag} form {} state {} | {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} | {hash}",
        f.form, f.state, h.state.name(), fx(h.anchor[0], 4), fx(h.anchor[1], 4), b(h.anchored), h.out_t, h.ret_t, h.throw_t, b(h.kaza), h.charge,
        b(h.kstr), b(h.kz_let), b(h.leapt), h.zan, b(h.zan_pend), b(h.route_tip), b(h.tip_hit), b(h.tip_now), fx(h.sp_x, 3), h.throw_n, b(h.bound),
        b(h.bind_arm), b(h.unbind), b(h.gather), h.even_a, h.even_b, b(h.kin), h.kin_t, h.bind_from, fx(h.aim_yaw, 4)
    )
}

/// Review Focus 1: a form change while the chain is busy — the awakening (its cinematic played), the Bankai's AS3 switch, the bind's end,
/// a Kikon / round reset in the Shikai, in the ranged mode with the bind armed, inside the bind — each with the sickle out, the windmill's
/// charge, 餘電 ticking, the unlock on. Every HSS slot and the :hash string equal to the frozen Lisp's after each
/// (tests/fixtures/hisagi-oracle.lisp on build/simgate/duel.fas, its lines below); then each case against a fresh fighter in the new form: the slots the Lisp clears are the
/// fresh ones; the ones it keeps (the Shikai's sickle, charge, 餘電 across the awakening and the bind's switches; the marks HS-RESET
/// leaves) are DIVERGENCES §1's row "Hisagi's HSS across his form changes" (to rule on).
#[test]
fn form_change_clears_the_chain() {
    let want = [
        "a0 form BASE state IDLE | OUT 1.5000 -2.0000 T 3 2 9 T 7 T T T 100 T T T T 1.690 4 NIL NIL NIL T -1 -1 T 5 -1 0.0000 | sO 150 -200 o3 r2 b0--G k7KL4 z100P n1",
        "a1 form BANKAI state CINE | OUT 1.5000 -2.0000 T 3 2 9 T 7 T T T 100 T T T T 1.690 4 NIL NIL NIL T -1 -1 T 5 -1 0.0000 | sO 150 -200 o3 r2 b0--G k7KL4 z100P n1",
        "a2 form BANKAI state IDLE | IN 1.5000 -2.0000 T 3 2 9 T 7 T T T 100 T NIL T T 1.690 4 NIL NIL NIL NIL -1 -1 NIL 5 -1 0.0000 | sI 150 -200 o3 r2 b0--- k7KL4 z100P n0",
        "b0 form BANKAI state IDLE | OUT 1.5000 -2.0000 T 3 2 9 T 7 T T T 100 T T T T 1.690 4 NIL T NIL T -1 -1 T 5 -1 0.0000 | sO 150 -200 o3 r2 b0A-G k7KL4 z100P n1",
        "b1 form BANKAI-BIND state IDLE | IN 1.5000 -2.0000 T 3 2 9 T 7 T T T 100 T NIL T T 1.690 4 T NIL NIL NIL -1 -1 NIL 5 176 0.0000 | sI 150 -200 o3 r2 b1--- k7KL4 z100P n0",
        "c0 form BANKAI-BIND state MOVE | OUT 1.5000 -2.0000 T 3 2 9 T 7 T T T 100 T T T T 1.690 4 T NIL NIL T -1 -1 T 5 177 0.0000 | sO 150 -200 o3 r2 b1--G k7KL4 z100P n1",
        "c1 form BANKAI-BIND state IDLE | IN 1.5000 -2.0000 T 3 2 9 T 7 T T T 100 T NIL T T 1.690 4 T NIL NIL NIL -1 -1 NIL 5 177 0.0000 | sI 150 -200 o3 r2 b1--- k7KL4 z100P n0",
        "d1 form BASE state IDLE | IN 1.5000 -2.0000 NIL 0 0 9 T 0 NIL T NIL 0 NIL T T T 1.690 4 NIL NIL NIL NIL -1 -1 NIL 5 177 0.0000 | sI 150 -200 o0 r0 b0--- k0-L4 z0- n0",
        "d2 form BASE state IDLE | IN 1.5000 -2.0000 NIL 0 0 9 NIL 0 NIL T NIL 0 NIL T T T 1.690 4 NIL NIL NIL NIL -1 -1 NIL 5 177 0.0000 | sI 150 -200 o0 r0 b0--- k0-L4 z0- n0",
        "e1 form BANKAI state IDLE | IN 1.5000 -2.0000 NIL 0 0 9 T 0 NIL T NIL 0 NIL T T T 1.690 4 NIL T NIL NIL -1 -1 NIL 5 177 0.0000 | sI 150 -200 o0 r0 b0A-- k0-L4 z0- n0",
        "e2 form BANKAI-BIND state IDLE | IN 1.5000 -2.0000 NIL 0 0 9 T 0 NIL T NIL 0 NIL NIL T T 1.690 4 T NIL NIL NIL -1 -1 NIL 5 300 0.0000 | sI 150 -200 o0 r0 b1--- k0-L4 z0- n0",
        "f1 form BANKAI-BIND state IDLE | IN 1.5000 -2.0000 NIL 0 0 9 T 0 NIL T NIL 0 NIL T T T 1.690 4 T NIL NIL NIL -1 -1 NIL 5 301 0.0000 | sI 150 -200 o0 r0 b1--- k0-L4 z0- n0",
        "f2 form BANKAI-BIND state IDLE | IN 1.5000 -2.0000 NIL 0 0 9 T 0 NIL T NIL 0 NIL NIL T T 1.690 4 T NIL NIL NIL -1 -1 NIL 5 301 0.0000 | sI 150 -200 o0 r0 b1--- k0-L4 z0- n0",
    ];
    struct Still;
    impl duel_sim::screens::ScreenInput for Still {}
    impl duel_sim::flow::PilotInput for Still {
        fn read(&mut self, _: &mut Match, _: usize) {}
        fn step_end(&mut self, _: &mut Match, _: &mut duel_sim::cpu::Search) {}
        fn rollout_read(&mut self, _: &mut Match, _: usize) {}
    }
    let mut mm = Match::new(data());
    let mut s = duel_sim::cpu::Search::new();
    duel_sim::flow::go_title(&mut mm);
    let dirty = |mm: &mut Match| {
        let p1 = mm.p1;
        let h = hs(mm, p1);
        (h.state, h.out_t, h.ret_t, h.anchored, h.charge, h.kstr, h.kz_let, h.leapt, h.zan, h.zan_pend) = (Sickle::Out, 3, 2, true, 7, true, true, true, 100, true);
        (h.gather, h.kin, h.kin_t, h.throw_n, h.route_tip, h.tip_hit, h.tip_now, h.sp_x, h.kaza, h.throw_t) = (true, true, 5, 4, true, true, true, 1.69, true, 9);
        set_anchor(mm, p1, 1.5, -2.0);
    };
    let steps = |mm: &mut Match, s: &mut duel_sim::cpu::Search, n| {
        for _ in 0..n {
            duel_sim::flow::sim_step_lean(mm, s, &mut Still);
        }
    };
    let dbg = |mm: &mut Match, s: &mut duel_sim::cpu::Search, c| duel_sim::hisagi::debug::hisagi_debug(mm, s, c);
    let mut got = Vec::new();
    let mut snap = |mm: &Match, tag: &str| got.push(hss_dump(mm, tag, mm.p1));
    dbg(&mut mm, &mut s, 83000);
    dirty(&mut mm);
    snap(&mm, "a0");
    let (p1, p2) = (mm.p1, mm.p2); // (the match keeps its fighters through the scenes: ENSURE-BATTLE)
    duel_sim::gauges::awaken(&mut mm, p1);
    snap(&mm, "a1");
    steps(&mut mm, &mut s, 175);
    snap(&mm, "a2");
    let after_awaken = mm.clone();
    dbg(&mut mm, &mut s, 83011);
    dirty(&mut mm);
    hs(&mut mm, p1).bind_arm = true;
    snap(&mm, "b0");
    steps(&mut mm, &mut s, 2);
    snap(&mm, "b1");
    let after_bind_start = mm.clone();
    dbg(&mut mm, &mut s, 83014);
    dirty(&mut mm);
    hs(&mut mm, p1).bound = true;
    snap(&mm, "c0");
    steps(&mut mm, &mut s, 120);
    snap(&mm, "c1");
    let after_bind_end = mm.clone();
    dbg(&mut mm, &mut s, 83000);
    dirty(&mut mm);
    duel_sim::round::reset_round(&mut mm, p1, p2);
    snap(&mm, "d1");
    steps(&mut mm, &mut s, 2);
    snap(&mm, "d2");
    let after_reset = mm.clone();
    dbg(&mut mm, &mut s, 83011);
    dirty(&mut mm);
    hs(&mut mm, p1).bind_arm = true;
    duel_sim::round::reset_round(&mut mm, p1, p2);
    snap(&mm, "e1");
    steps(&mut mm, &mut s, 2);
    snap(&mm, "e2");
    let after_armed_reset = mm.clone();
    dbg(&mut mm, &mut s, 83012);
    dirty(&mut mm);
    duel_sim::round::reset_round(&mut mm, p1, p2);
    snap(&mm, "f1");
    steps(&mut mm, &mut s, 2);
    snap(&mm, "f2");
    let after_bind_reset = mm.clone();
    assert_eq!(mm.fatal, None);
    for (g, w) in got.iter().zip(want) {
        assert_eq!(g, w);
    }
    assert_eq!(got.len(), want.len());
    // against a fresh fighter in the new form: what the transition clears is the fresh value
    let fresh = Hss::default();
    let a = hs_ref(&after_awaken, after_awaken.p1); // the awakening, then his Bankai ticks
    assert!(a.state == fresh.state && a.kin == fresh.kin && a.gather == fresh.gather && a.route_tip == fresh.route_tip && a.bound == fresh.bound);
    let kept = (a.out_t, a.ret_t, a.anchored, a.charge, a.kstr, a.kz_let, a.leapt, a.zan, a.zan_pend, a.throw_n); // (DIVERGENCES §1)
    assert_eq!(kept, (3, 2, true, 7, true, true, true, 100, true, 4));
    // the bind's start / end and the resets in the Bankai: the slots HS-BK-TICK clears are the fresh ones, the bind flag carried
    for (tag, mmx, bound) in [("b1", &after_bind_start, true), ("c1", &after_bind_end, true), ("e2", &after_armed_reset, true), ("f2", &after_bind_reset, true)] {
        let x = hs_ref(mmx, mmx.p1);
        assert!(x.state == fresh.state && x.kin == fresh.kin && x.gather == fresh.gather && x.route_tip == fresh.route_tip, "{tag}");
        assert!(x.bound == bound && x.bind_arm == fresh.bind_arm && x.unbind == fresh.unbind, "{tag}");
        assert_eq!(mmx.fighter.get(mmx.p1).unwrap().form, Form::BankaiBind, "{tag}");
    }
    let r = hs_ref(&after_reset, after_reset.p1); // HS-RESET, then his Shikai ticks
    assert!(r.state == fresh.state && r.out_t == 0 && r.ret_t == 0 && !r.anchored && r.charge == 0 && !r.kstr && !r.leapt && !r.kaza);
    assert!(r.zan == 0 && !r.zan_pend && !r.gather && !r.kin);
    let kept = (r.kz_let, r.throw_n, r.route_tip, r.tip_hit, r.tip_now, r.sp_x, r.anchor); // (HS-RESET leaves them: DIVERGENCES §1)
    assert_eq!(kept, (true, 4, true, true, true, 1.69, [1.5, -2.0]));
}

/// The user's ruling of 2026-11-30 (「卍解後就清除」, DIVERGENCES §1; `Rulings::hs_clear_shikai`, the page's): the awakening, then his
/// Bankai ticks, leave none of the Shikai's run state (餘電 included); without the ruling (the key's, `form_change_clears_the_chain`) the
/// Lisp's stale slots stay. The slots with no reader the ruling did not name keep the Lisp's values.
#[test]
fn awakening_clears_the_shikai_when_ruled() {
    struct Still;
    impl duel_sim::screens::ScreenInput for Still {}
    impl duel_sim::flow::PilotInput for Still {
        fn read(&mut self, _: &mut Match, _: usize) {}
        fn step_end(&mut self, _: &mut Match, _: &mut duel_sim::cpu::Search) {}
        fn rollout_read(&mut self, _: &mut Match, _: usize) {}
    }
    for ruled in [false, true] {
        let mut mm = Match::new(data());
        if ruled {
            mm.rulings = duel_sim::state::Rulings::ALL;
        }
        let mut s = duel_sim::cpu::Search::new();
        duel_sim::flow::go_title(&mut mm);
        duel_sim::hisagi::debug::hisagi_debug(&mut mm, &mut s, 83000);
        let p1 = mm.p1;
        let h = hs(&mut mm, p1);
        (h.state, h.out_t, h.ret_t, h.anchored, h.charge, h.kstr, h.kz_let, h.leapt, h.zan, h.zan_pend) = (Sickle::Out, 3, 2, true, 7, true, true, true, 100, true);
        (h.kaza, h.throw_n) = (true, 4);
        set_anchor(&mut mm, p1, 1.5, -2.0);
        duel_sim::gauges::awaken(&mut mm, p1);
        for _ in 0..175 {
            duel_sim::flow::sim_step_lean(&mut mm, &mut s, &mut Still);
        }
        assert_eq!(mm.fatal, None);
        let a = hs_ref(&mm, p1);
        let shikai = (a.out_t, a.ret_t, a.anchored, a.kaza, a.charge, a.kstr, a.leapt, a.zan, a.zan_pend);
        if ruled {
            assert_eq!(shikai, (0, 0, false, false, 0, false, false, 0, false));
        } else {
            assert_eq!(shikai, (3, 2, true, true, 7, true, true, 100, true));
        }
        assert_eq!((a.state, a.kz_let, a.throw_n, a.anchor), (Sickle::In, true, 4, [1.5, -2.0]), "ruled {ruled}");
    }
}

/// The awakening's and the Bankai's cinematics (Reg.cines): every one of his nine named, with its `:len` / `:hold`; HS-KG-HAUL-D's ends.
#[test]
fn bankai_cinematics() {
    use duel_sim::cine::CineName;
    for (s, len, hold) in [("HS-AWAKEN-CINE", 168, 150), ("HS-KARE-CINE", 180, 160), ("HS-KOSA-CINE", 150, 130), ("HS-KOSHU-CINE", 180, 150),
        ("HS-KUBIKAKE-CINE", 150, 125), ("HS-RAIDEN-CINE", 150, 128), ("HS-KARI-CINE", 150, 128), ("HS-KAGI-GARI-CINE", 150, 128),
        ("HS-KUSARI-AME-CINE", 150, 128)]
    {
        let c = CineName::from_lisp(s).unwrap_or_else(|| panic!("{s}"));
        assert_eq!((c.lisp(), c.frames(), c.hold_frame()), (s, len, hold));
    }
    for k in [base(), kr(), kb()] {
        for c in k.core.kikon_cines.iter().chain(k.cine.iter()) {
            assert!(CineName::from_lisp(c).is_some(), "{c}");
        }
    }
    use duel_sim::hisagi::cine::haul_d;
    assert!(near(haul_d(8, 8, 3.0, 0.75, 3, 7), 3.0) && near(haul_d(29, 8, 3.0, 0.75, 3, 7), 0.75) && near(haul_d(50, 32, 4.5, 1.4, 3, 6), 1.4));
    assert!(near(haul_d(15, 8, 3.0, 0.75, 3, 7), 2.25)); // (one full jerk of three: 3.0 - 2.25 / 3)
}

/// His Bankai's debug scenes (HISAGI-TEST 83010-83099, 83300+k / 83400+k, the switch routes 83600+d / 83700+d, the steal scene 83815 /
/// 83816, the fallback line). 83010's and 83012's probe lines are the key's (`$ORACLE/draw/quiet-83010.log`, `quiet-83012.log`: Task 1's
/// scenes, the frozen page's lines copied here); the others run with no Lisp error, their probe lines and their state.
#[test]
fn bankai_debug_scenes() {
    let mut mm = Match::new(data());
    let mut s = duel_sim::cpu::Search::new();
    duel_sim::flow::go_title(&mut mm);
    let mut run = |mm: &mut Match, c: i64| {
        mm.log.clear();
        duel_sim::debug::debug_command(mm, &mut s, c);
        assert_eq!(mm.fatal, None, "{c}");
        mm.log.iter().filter(|l| !l.starts_with('[')).cloned().collect::<Vec<_>>()
    };
    let key = [
        (83010, "duel probe hisagi test 10 t 0 p1 BANKAI IDLE sickle IN anchor 0.00 0.00 out 0 ret 0 charge 0 | p2 IDLE r1300 gg 100 | d 0.00",
            "duel probe hisagi-bind test 10 t 0 form BANKAI bound NIL arm NIL unbind NIL gather NIL ptr 1 kin NIL | p1 rei 1300 k 9 | p2 rei 1300 k 9 IDLE"),
        (83012, "duel probe hisagi test 12 t 0 p1 BANKAI-BIND IDLE sickle IN anchor 0.00 0.00 out 0 ret 0 charge 0 | p2 IDLE r1300 gg 100 | d 0.00",
            "duel probe hisagi-bind test 12 t 0 form BANKAI-BIND bound T arm NIL unbind NIL gather NIL ptr 1 kin NIL | p1 rei 400 k 9 | p2 rei 1300 k 9 IDLE"),
    ];
    for (c, a, b) in key {
        let mut fresh = Match::new(data());
        duel_sim::flow::go_title(&mut fresh);
        let l = run(&mut fresh, c);
        assert_eq!(&l[l.len() - 2..], [a, b], "{c}");
    }
    let name = |mm: &Match, e: Entity| mm.fighter.get(e).unwrap().mv.map(|i| duel_sim::fighter::mv(mm, i).name.clone());
    let form = |mm: &Match, e: Entity| mm.fighter.get(e).unwrap().form;
    let gap = |mm: &Match| duel_sim::fighter::pos_of(mm, mm.p2)[0] - duel_sim::fighter::pos_of(mm, mm.p1)[0];
    for k in [10, 11, 12, 13, 14, 15, 16, 17, 18, 20, 21, 22, 23, 24, 25, 40, 41, 42, 43, 44, 45, 46, 47, 48, 50, 75, 99] {
        let l = run(&mut mm, 83000 + k);
        let n = l.len();
        assert!(l[n - 2].starts_with(&format!("duel probe hisagi test {k} t ")) && l[n - 1].starts_with(&format!("duel probe hisagi-bind test {k} t ")), "{k}: {l:?}");
        let (p1, p2) = (mm.p1, mm.p2);
        let h = hs_ref(&mm, p1);
        match k {
            10 | 11 | 16 | 17 | 22 | 23 | 18 => assert!(form(&mm, p1) == Form::Bankai && mm.gauges.get(p1).unwrap().awakened, "{k}"),
            12 | 13 => assert!(h.bound && form(&mm, p1) == Form::BankaiBind && mm.gauges.get(p1).unwrap().reishi == 400, "{k}"),
            14 => assert_eq!(name(&mm, p1).as_deref(), Some("hs-b-as3")),
            15 | 24 => assert!(form(&mm, p1) == Form::Bankai && form(&mm, p2) == Form::Bankai),
            40 | 41 => assert_eq!(name(&mm, p1).as_deref(), Some("hs-n1a")),
            42 | 47 => assert_eq!(name(&mm, p1).as_deref(), Some("hs-r-n1b")),
            43 | 44 => assert_eq!(name(&mm, p1).as_deref(), Some("hs-r-n2a")),
            45 => {
                let (f1, f2) = (mm.fighter.get(p1).unwrap(), mm.fighter.get(p2).unwrap());
                let s1 = duel_sim::fighter::mv(&mm, f1.mv.unwrap()).s as i64 - duel_sim::fighter::mv(&mm, f2.mv.unwrap()).s as i64;
                assert_eq!(f1.sf, s1);
            }
            48 | 50 | 75 | 99 => assert!(mm.hs_trace && form(&mm, p1) == Form::Bankai && mm.fighter.get(p1).unwrap().ptr == 2),
            _ => {}
        }
        if matches!(k, 40 | 42 | 43) {
            assert_eq!(name(&mm, p2).as_deref(), Some("ke-z-j1"), "{k}");
        }
        if k == 13 {
            assert!(mm.gauges.get(p2).unwrap().konpaku == 1 && mm.gauges.get(p2).unwrap().reishi == 10);
        }
        if matches!(k, 20 | 21 | 25) {
            assert_eq!(n, 2, "{k}: the probe lines only");
        }
    }
    // the trace line, then 30 / 31: P2 starts his NS1 / J1 in the scene as it is
    run(&mut mm, 83050);
    duel_sim::flow::sim_step_lean(&mut mm, &mut duel_sim::cpu::Search::new(), &mut NoInput);
    assert!(mm.log.iter().any(|l| l.starts_with(&format!("duel trace t {} p1 IDLE - sf ", mm.match_tick))), "{:?}", mm.log);
    run(&mut mm, 83031);
    assert_eq!(name(&mm, mm.p2).as_deref(), Some("ke-z-j1"));
    assert!(!mm.hs_trace);
    run(&mut mm, 83000);
    run(&mut mm, 83030);
    assert_eq!(mm.fighter.get(mm.p2).unwrap().cls, Some(duel_sim::components::Cls::Ns));
    // 83300+k / 83400+k: the ranged mode's damage dealt / taken x, in this match only
    run(&mut mm, 83010);
    run(&mut mm, 83325);
    run(&mut mm, 83430);
    let k = duel_sim::fighter::kit_of(&mm, mm.p1);
    assert!(near(k.mult, 0.75) && near(k.taken, 0.8));
    // the switch routes: HISAGI-TEST 1's lines, then d / 10 m, pointer 1, the switch line
    let l = run(&mut mm, 83625);
    assert!(l[l.len() - 2].starts_with("duel probe hisagi switch 83625 t ") && l.iter().any(|x| x.starts_with("duel probe hisagi test 1 t ")));
    assert!(near(gap(&mm), 2.5) && form(&mm, mm.p1) == Form::Base && near(mm.gauges.get(mm.p1).unwrap().sub, 60.0));
    let l = run(&mut mm, 83740);
    assert!(l[l.len() - 1].starts_with("duel probe hisagi-bind switch 83740 t ") && l[l.len() - 1].contains(" form BANKAI "));
    assert!(near(gap(&mm), 4.0) && near(mm.gauges.get(mm.p1).unwrap().drive, 60.0) && mm.fighter.get(mm.p1).unwrap().ptr == 1);
    let l = run(&mut mm, 83555); // ((mod -45 100) = 55: 5.5 m, the Shikai's route)
    assert!(near(gap(&mm), 5.5) && l.last().unwrap().starts_with("duel probe hisagi-bind switch 83555 t "));
    // the steal scene: HISAGI-TEST 0, P1's flash-step 100, P2's 300; its end line
    let l = run(&mut mm, 83815);
    assert_eq!(l.last().unwrap(), &format!("duel steal tsumuji t {} fs p1 100.0 p2 300.0", mm.match_tick));
    let l = run(&mut mm, 83816);
    assert_eq!(l, [format!("duel steal end t {} fs p1 100.0 p2 300.0", mm.match_tick)]);
    assert_eq!(run(&mut mm, 83899), ["duel hisagi: no debug command 83899"]);
    // PRACTICE's 83811 (HS-J1-CANCEL-SCENE, M5 Task 2: the dummy on GUARD ALL, 2.2 m; P1 in the ranged mode); 83800-83810 are Task 5's
    // range scenes (tests/cpu.rs `range_scenes`)
    let mut m2 = Match::new(mm.data); // (a match of its own: the PRACTICE options are shared by every clone, ruling M5-R3)
    duel_sim::flow::go_title(&mut m2);
    duel_sim::debug::debug_command(&mut m2, &mut duel_sim::cpu::Search::new(), 83811);
    assert!(m2.fatal.is_none() && m2.mode == duel_sim::state::Mode::Practice && near(gap(&m2), 2.2));
    assert_eq!((m2.practice.get().dummy, m2.fighter.get(m2.p1).unwrap().form), (duel_sim::practice::Dummy::GuardAll, Form::Bankai));
    for c in [83500, 83901, 83946, 83980, 83994] { // (hisagi-stills.lisp's: stills.rs, Task 9)
        let mut m2 = mm.clone();
        duel_sim::debug::debug_command(&mut m2, &mut duel_sim::cpu::Search::new(), c);
        assert!(m2.fatal.is_none(), "{c}: ported");
    }
    // the cinematics' stills (Task 8, hisagi-stills.lisp HISAGI-CINE-DEBUG): 83966 plays 刈れ; 83972 holds it at its beat 2's middle
    // frame (*hs-cine-beats* (12 40 64 …): 64); 83976 lets go
    let mut m2 = mm.clone();
    let mut s2 = duel_sim::cpu::Search::new();
    duel_sim::debug::debug_command(&mut m2, &mut s2, 83966);
    let c = m2.cine.as_ref().expect("刈れ playing");
    assert_eq!((c.name.lisp(), c.cf, c.hold, m2.hs_cine_k, m2.fatal), ("HS-KARE-CINE", 0, None, 1, None));
    duel_sim::debug::debug_command(&mut m2, &mut s2, 83972);
    assert_eq!((m2.cine.as_ref().map(|c| (c.name.lisp(), c.hold)), m2.cine_hold), (Some(("HS-KARE-CINE", Some(64))), true));
    duel_sim::debug::debug_command(&mut m2, &mut s2, 83976);
    assert!(m2.cine.is_none() && !m2.cine_hold && m2.fatal.is_none());
}

struct NoInput;
impl duel_sim::screens::ScreenInput for NoInput {}
impl duel_sim::flow::PilotInput for NoInput {
    fn read(&mut self, _: &mut Match, _: usize) {}
    fn step_end(&mut self, _: &mut Match, _: &mut duel_sim::cpu::Search) {}
    fn rollout_read(&mut self, _: &mut Match, _: usize) {}
}

/// 首掛 (HS-KUBIKAKE-CINE): no kit plays it, so no trace keys its step events (the staging, HS-KUBI-ARC's heave f58-81 with the victim's
/// height, f100's FACE-EACH-OTHER). Played from 83000's scene, both actors' x y z yaw after each such frame equal the frozen image's
/// (tests/fixtures/hisagi-oracle.lisp, lines k<cf>).
#[test]
fn kubikake_cine_step_events() {
    use duel_sim::cl::fmt_fixed_f32 as fx;
    use duel_sim::cine::CineName;
    let want = [
        "k0 -2.40000 0.00000 0.00000 -1.57080 | 1.00000 0.00000 0.00000 1.57080",
        "k58 -2.40000 0.00000 0.00000 -1.57080 | 1.00000 0.00000 0.00000 1.57080",
        "k59 -2.40000 0.00000 0.00000 -1.57080 | 0.76957 0.50112 0.00000 1.57080",
        "k60 -2.40000 0.00000 0.00000 -1.57080 | 0.53913 0.96099 0.00000 1.57080",
        "k61 -2.40000 0.00000 0.00000 -1.57080 | 0.30870 1.37962 0.00000 1.57080",
        "k62 -2.40000 0.00000 0.00000 -1.57080 | 0.07826 1.75700 0.00000 1.57080",
        "k63 -2.40000 0.00000 0.00000 -1.57080 | -0.15217 2.09314 0.00000 1.57080",
        "k64 -2.40000 0.00000 0.00000 -1.57080 | -0.38261 2.38804 0.00000 1.57080",
        "k65 -2.40000 0.00000 0.00000 -1.57080 | -0.61304 2.64169 0.00000 1.57080",
        "k66 -2.40000 0.00000 0.00000 -1.57080 | -0.84348 2.85410 0.00000 1.57080",
        "k67 -2.40000 0.00000 0.00000 -1.57080 | -1.07391 3.02526 0.00000 1.57080",
        "k68 -2.40000 0.00000 0.00000 -1.57080 | -1.30435 3.15518 0.00000 1.57080",
        "k69 -2.40000 0.00000 0.00000 -1.57080 | -1.53478 3.24386 0.00000 1.57080",
        "k70 -2.40000 0.00000 0.00000 -1.57080 | -1.76522 3.29129 0.00000 1.57080",
        "k71 -2.40000 0.00000 0.00000 -1.57080 | -1.99565 3.29623 0.00000 1.57080",
        "k72 -2.40000 0.00000 0.00000 -1.57080 | -2.22609 3.24386 0.00000 1.57080",
        "k73 -2.40000 0.00000 0.00000 -1.57080 | -2.45652 3.12987 -0.00000 1.57080",
        "k74 -2.40000 0.00000 0.00000 -1.57080 | -2.68696 2.95428 -0.00000 1.57080",
        "k75 -2.40000 0.00000 0.00000 -1.57080 | -2.91739 2.71708 -0.00000 1.57080",
        "k76 -2.40000 0.00000 0.00000 -1.57080 | -3.14783 2.41826 -0.00000 1.57080",
        "k77 -2.40000 0.00000 0.00000 -1.57080 | -3.37826 2.05783 -0.00000 1.57080",
        "k78 -2.40000 0.00000 0.00000 -1.57080 | -3.60870 1.63579 -0.00000 1.57080",
        "k79 -2.40000 0.00000 0.00000 -1.57080 | -3.83913 1.15214 -0.00000 1.57080",
        "k80 -2.40000 0.00000 0.00000 -1.57080 | -4.06957 0.60688 -0.00000 1.57080",
        "k81 -2.40000 0.00000 0.00000 -1.57080 | -4.30000 0.00000 -0.00000 1.57080",
        "k100 -2.90000 0.00000 -0.00000 1.57080 | -4.30000 0.00000 -0.00000 -1.57080"
    ];
    let mut mm = Match::new(data());
    let mut s = duel_sim::cpu::Search::new();
    duel_sim::flow::go_title(&mut mm);
    duel_sim::hisagi::debug::hisagi_debug(&mut mm, &mut s, 83000);
    let actors = |mm: &Match, tag: &str| {
        let (p, q) = (duel_sim::fighter::pos_of(mm, mm.p1), duel_sim::fighter::pos_of(mm, mm.p2));
        let (a, b) = (duel_sim::fighter::yaw_of(mm, mm.p1), duel_sim::fighter::yaw_of(mm, mm.p2));
        format!("{tag} {} {} {} {} | {} {} {} {}", fx(p[0], 5), fx(p[1], 5), fx(p[2], 5), fx(a, 5), fx(q[0], 5), fx(q[1], 5), fx(q[2], 5), fx(b, 5))
    };
    let c = CineName::from_lisp("HS-KUBIKAKE-CINE").unwrap();
    let (p1, p2) = (mm.p1, mm.p2);
    duel_sim::cine::start_cine(&mut mm, c, p1, p2, None);
    let mut got = vec![actors(&mm, "k0")];
    for cf in 1..=101 {
        duel_sim::flow::sim_step_lean(&mut mm, &mut s, &mut NoInput);
        if (58..=81).contains(&cf) || cf == 100 {
            got.push(actors(&mm, &format!("k{cf}")));
        }
    }
    assert_eq!(mm.fatal, None);
    assert_eq!(got, want);
}
