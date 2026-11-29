//! M4a Task 3: the Shikai's part of tests/duel-rules/hisagi.lisp (§7-§8 lines 26-213, S1 / S2 lines 225-358, §24.4 lines 943-963,
//! §29 lines 1033-1089 but the Bankai's clauses), the same expected values (line numbers in the comments; the Bankai's checks and
//! the HUD tags are Task 4's / Task 6's: PORTED.md), and Review Focus 2's `hss_survives_a_rollout`.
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
    assert_eq!(mm.unported, None);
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
    assert_eq!(mm.unported, None);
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
    assert_eq!(mm.unported, None);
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
    assert_eq!(mm.unported, None);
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
    assert_eq!(mm.unported, None);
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
    assert_eq!(mm.unported, None);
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
    assert_eq!(mm.unported, None);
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

/// His Shikai debug scenes (HISAGI-TEST 83000+k, 83100+k / 83200+k, 83900): each runs with nothing unported and ends with the two probe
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
        assert_eq!(mm.unported, None, "83000+{k}");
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
    assert_eq!(mm.unported, Some("debug 83010")); // (the Bankai's scenes: Task 4)
}

/// HISAGI-TEST 3: Hisagi 8 m from Ichigo (the frozen code's `(setup :ichigo 8.0)`; its docstring's Yamamoto is stale), Ichigo's L
/// (TSUKI) then his windmill started, both gauges full, the probe lines.
#[test]
fn debug_83003_windmill_against_ichigo() {
    let mut mm = Match::new(data());
    let mut s = duel_sim::cpu::Search::new();
    duel_sim::flow::go_title(&mut mm);
    duel_sim::debug::debug_command(&mut mm, &mut s, 83003);
    assert_eq!(mm.unported, None);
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
    assert_eq!(mm.unported, None);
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
    assert!(f.chained && f.queued.is_none() && mm.unported.is_none());
}
