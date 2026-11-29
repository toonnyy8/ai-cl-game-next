//! tests/duel-rules/yamamoto.lisp, the same expected values (line numbers in the comments): M4b Task 2's part, the Shikai's (stage A,
//! lines 7-104) and the heat / 爆炎's (stage B, lines 107-289) but line 144 (YAMA-HUD-LABEL, a look: Task 5's duel-look); Review Focus 2's
//! `yss_survives_a_rollout`. The Bankai's checks (stage C, lines 293-652) are Task 3's.
use duel_data::{Data, Kit, Move, MoveClass};
use duel_sim::combat::{hw_of, HwRef};
use duel_sim::components::{Burst, Button, Character, Cls, Form, HazardKind, HzData, Phase, State, YaData};
use duel_sim::ecs::Entity;
use duel_sim::hazards::{spawn_hazard, HzArgs};
use duel_sim::kit::*;
use duel_sim::knobs::Knobs;
use duel_sim::rules::Res;
use duel_sim::state::Match;
use duel_sim::yama::{fire, heat, state::*};
use std::sync::OnceLock;

fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(Data::embedded)
}
fn knobs() -> &'static Knobs {
    static K: OnceLock<Knobs> = OnceLock::new();
    K.get_or_init(|| Knobs::from(data()).unwrap())
}
fn kit(c: &str, f: &str) -> &'static Kit {
    &data().kits.kits[c][f]
}
fn base() -> &'static Kit {
    kit("yamamoto", "base")
}
fn blaze() -> &'static Kit {
    kit("yamamoto", "blaze")
}
fn m(k: &Kit, n: &str) -> &'static Move {
    kit_move(data(), k, n).unwrap_or_else(|| panic!("no move {n} in {} {}", k.character, k.form))
}
fn cls(k: &Kit, n: &str) -> Option<MoveClass> {
    kit_class(k, Some(m(k, n)))
}
/// The move's react: its :params :react, else its first window's.
fn react(k: &Kit, n: &str) -> String {
    let x = m(k, n);
    x.params.react.clone().unwrap_or_else(|| x.hits[0].react.clone())
}
fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}
fn names(v: Vec<String>) -> Vec<String> {
    v
}
fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| x.to_string()).collect()
}
fn on_frame(x: &Move) -> Vec<(i64, String)> {
    x.on_frame.iter().map(|d| (d[0].as_f32().unwrap() as i64, d[1].as_str().unwrap().to_string())).collect()
}
fn segs_of(routes: &[String]) -> Vec<Vec<String>> {
    routes.iter().map(|r| core_segments(data(), r)).collect()
}
fn big(r: &str) -> bool {
    matches!(r, "knockdown" | "launch" | "crumple")
}

/// T-PAIR: Yamamoto (P1, his Shikai) vs C2 (both CPU seats, facing), the log on.
fn pair(c2: Character) -> (Match, Entity, Entity) {
    let mut mm = Match::new(data());
    mm.picks = [Character::Yamamoto, c2];
    duel_sim::flow::spawn_pair(&mut mm, true, true);
    mm.log_on = true;
    let (a, b) = (mm.p1, mm.p2);
    (mm, a, b)
}
/// T-AT: E at (X 0 Z).
fn at(mm: &mut Match, e: Entity, x: f32, z: f32) {
    mm.transform.get_mut(e).unwrap().pos = [x, 0.0, z];
}
/// E in KIT's move N (state :move, phase :main, its class, not a follow-up) at frame SF, the segment started on TICK.
fn put(mm: &mut Match, e: Entity, k: &Kit, n: &str, sf: i64, tick: i64) -> &'static Move {
    let x = m(k, n);
    let id = duel_sim::fighter::id_of(mm, x);
    let c = kit_class(k, Some(x)).map(Cls::from);
    let f = mm.fighter.get_mut(e).unwrap();
    (f.state, f.mv, f.cls, f.cls_t, f.sf, f.phase, f.follow) = (State::Move, Some(id), c, tick, sf, Some(Phase::Main), false);
    x
}
fn idle(mm: &mut Match, e: Entity) {
    let f = mm.fighter.get_mut(e).unwrap();
    (f.state, f.mv, f.lock) = (State::Idle, None, 0);
}
fn hit_cx(mm: &Match, att: Entity, def: Entity, res: Res, x: &'static Move) -> HitCx {
    let id = duel_sim::fighter::id_of(mm, x);
    HitCx { e: att, other: def, res: Some(res), hw: hw_of(mm, HwRef::Move(id, 0)), mv: Some(x), hazard: None, ranged: false }
}
fn meter(mm: &Match, e: Entity) -> f32 {
    mm.gauges.get(e).unwrap().meter
}
fn set_meter(mm: &mut Match, e: Entity, v: f32) {
    mm.gauges.get_mut(e).unwrap().meter = v;
}
fn reishi(mm: &Match, e: Entity) -> i64 {
    match mm.gauges.get(e).unwrap().reishi {
        duel_sim::cl::Num::I(n) => n,
        duel_sim::cl::Num::F(x) => panic!("a float reishi {x}"),
    }
}
fn set_reishi(mm: &mut Match, e: Entity, v: i64) {
    mm.gauges.get_mut(e).unwrap().reishi = duel_sim::cl::Num::I(v);
}
fn count(mm: &Match, k: HazardKind) -> usize {
    mm.hazard.iter().filter(|(_, h)| h.kind == Some(k)).count()
}
fn first(mm: &Match, k: HazardKind) -> Entity {
    mm.hazard.iter().find(|(_, h)| h.kind == Some(k)).map(|(e, _)| e).unwrap_or_else(|| panic!("no {k:?}"))
}
fn ya(mm: &Match, h: Entity) -> YaData {
    match mm.hazard.get(h).unwrap().data {
        HzData::Ya(d) => d,
        d => panic!("not his fire's data: {d:?}"),
    }
}

/// yama.lisp 11-71: the roster, the kit, every class tag, the routes, the openers' tells, §7.1's damage, the reactions, the hazard
/// segments' Kikon strikes, NS2a's melee slash (§30.1), NS1b's delayed column, AS1's steal, NADEGIRI, the SA, the stances.
#[test]
fn shikai_data() {
    let d = data();
    let k = base();
    let core = &k.core;
    assert!(d.kits.roster.iter().position(|c| c == "yamamoto") == Some(0) && !d.kits.retired.iter().any(|c| c == "yamamoto")); // 11
    assert!(k.awaken_form.as_deref() == Some("bankai") && near(core.mult, 1.0)); // 12
    assert!(["ya-j1", "ya-j2", "ya-j3"].iter().all(|n| cls(k, n) == Some(MoveClass::Na))); // 14
    let ns = segs_of(&core.ns);
    assert_eq!(ns, vec![s(&["ya-n1a", "ya-n1b", "ya-n1c"]), s(&["ya-n2a", "ya-n2b", "ya-n2c"]), s(&["ya-n3a", "ya-n3b", "ya-n3c"])]); // 15
    assert!(ns.iter().flatten().all(|n| cls(k, n) == Some(MoveClass::Ns))); // 16
    let as_ = segs_of(&core.as_segs);
    assert_eq!(as_, vec![s(&["ya-as1"]), s(&["ya-as2", "ya-as2b"]), s(&["ya-as3", "ya-as3b", "ya-as3c"])]); // 17
    assert_eq!(as_.iter().map(Vec::len).collect::<Vec<_>>(), [1, 2, 3]); // 18
    assert!(as_.iter().flatten().all(|n| cls(k, n) == Some(MoveClass::As))); // 19
    assert!(core.sa == "ya-sa" && cls(k, "ya-sa") == Some(MoveClass::Sa)); // 20
    assert_eq!(kit_next(d, k, "ya-sa", "q").map(|x| &x.id), Some(&m(k, "ya-j2").id));
    assert_eq!(core.as_by_press.as_deref(), Some(&[1, 2, 3][..])); // 21
    let bp: Vec<i64> = core.as_by_press.as_ref().unwrap().iter().map(|&x| x as i64).collect();
    assert_eq!((1..=3).map(|p| duel_sim::core::core_as_pointer(knobs(), p, &bp)).collect::<Vec<_>>(), [1, 2, 3]); // 22
    let openers = ["ya-j1", "ya-n1a", "ya-n2a", "ya-n3a"];
    assert_eq!(openers.iter().map(|n| m(k, n).s).collect::<Vec<_>>(), [14, 22, 20, 18]); // 24
    assert!(openers.iter().all(|n| m(k, n).s - m(k, n).enter >= 14)); // 25
    let all = [
        "ya-j1", "ya-j2", "ya-j3", "ya-n1a", "ya-n1b", "ya-n1c", "ya-n2a", "ya-n2b", "ya-n2c", "ya-n3a", "ya-n3b", "ya-n3c", "ya-as1",
        "ya-as2", "ya-as2b", "ya-as3", "ya-as3b", "ya-as3c", "ya-sa",
    ];
    assert_eq!(
        all.iter().map(|n| mv_sp_damage(m(k, n))).collect::<Vec<_>>(),
        [34, 34, 42, 70, 70, 90, 40, 0, 80, 40, 50, 110, 50, 40, 60, 40, 50, 110, 55]
    ); // 27-30
    for r in ns.iter().chain(&as_) {
        for n in &r[..r.len() - 1] {
            let x = m(k, n);
            assert!(!x.params.react.as_deref().is_some_and(big) && !x.hits.iter().any(|w| big(&w.react)), "{n}"); // 36
        }
    }
    assert!(!big(&react(k, "ya-j3"))); // 38
    assert_eq!(
        ["ya-n1c", "ya-n2c", "ya-n3c", "ya-as1", "ya-as2b", "ya-as3c"].map(|n| react(k, n)),
        ["knockback", "crumple", "crumple", "knockdown", "launch", "knockdown"]
    ); // 39
    let n2a = m(k, "ya-n2a");
    assert!(n2a.hits.len() == 1 && n2a.hits[0].dmg == 40 && near(n2a.reach, 2.4) && react(k, "ya-n2a") == "stagger"); // 45
    assert!(n2a.params.kikon_strike.is_none() && n2a.params.speed.is_none()); // 46
    assert_eq!(mv_ns_next(d, k, n2a).map(|x| &x.id), Some(&m(k, "ya-n2b").id));
    assert_eq!(on_frame(n2a), [(0, "YAMA-NS-START".to_string())]); // 47
    assert_eq!(["ya-n2b", "ya-n2c", "ya-as2b"].map(|n| m(k, n).params.far), [Some(3.0), Some(3.0), Some(8.0)]); // 48
    assert!(near(m(k, "ya-as2b").reach, 8.0)); // 49
    assert_eq!(core.ns_range.as_deref(), Some(&[Some([3.0, 7.0]), None, None][..]));
    let hz = ["ya-n1a", "ya-n1b", "ya-n1c", "ya-n2b", "ya-n2c", "ya-as2", "ya-as2b"];
    for n in hz {
        let x = m(k, n);
        let sm = kit_move(d, k, x.params.kikon_strike.as_deref().unwrap()).unwrap();
        assert!(kit_class(k, Some(sm)) == kit_class(k, Some(x)) && sm.params.follow_cap.unwrap() >= 40.0, "{n}"); // 53
        assert_eq!(sm.params.look.as_deref(), Some("flash-step"), "{n}"); // 54
    }
    assert!(cls(k, "ya-ns-strike") == Some(MoveClass::Ns) && cls(k, "ya-as-strike") == Some(MoveClass::As)); // 55
    assert!(hz.iter().filter(|n| **n != "ya-as2").all(|n| m(k, n).hits.is_empty())); // 57
    let n1b = m(k, "ya-n1b");
    let delay = n1b.params.delay.unwrap();
    assert_eq!(on_frame(n1b), [(0, "YAMA-NS-START".to_string()), (16, "YAMA-COLUMN-FIRE".to_string())]); // 61
    assert!(delay == 13 && 16 + 12 == n1b.s + delay - 1 && 16 + 12 < n1b.s + n1b.a); // 61-62
    assert_eq!(m(k, "ya-as1").params.steal_fs, Some(30)); // 64
    let n3c = m(k, "ya-n3c");
    assert_eq!((n3c.hits[0].from, on_frame(n3c)), (14, vec![(0, "YAMA-NS-START".to_string()), (14, "YAMA-NADE-SPLIT".to_string())])); // 65
    assert!(near(m(k, "ya-sa").reach, 2.4) && m(k, "ya-sa").s == 16); // 66
    assert_eq!(core.stances, s(&["ya-shiranui", "ya-st-enjo", "ya-st-cane"])); // 68
    assert_eq!((1..=3).map(|p| fighter_stance_clip(k, p).to_string()).collect::<Vec<_>>(), names(s(&["ya-shiranui", "ya-st-enjo", "ya-st-cane"]))); // 70
}

/// yama.lisp 73-104: the stage-B seam (a fighter with no heat state: x 1.0), the bearing point, the ring's band, one ring at a time,
/// the dome on the ring.
#[test]
fn shikai_fire() {
    let k = knobs();
    let (mut mm, a, b) = pair(Character::Kenpachi);
    assert!(near(heat::seg_x(&mm, a, Some(m(base(), "ya-n1a"))), 1.0)); // 73
    let pt = |px, pz, qx, qz, lo, hi| bearing_point(k, px, pz, qx, qz, lo, hi);
    let close = |(x, z): (f32, f32), (wx, wz): (f32, f32)| near(x, wx) && near(z, wz);
    assert!(close(pt(0.0, 0.0, 0.0, 2.0, 4.0, 7.0), (0.0, 4.0))); // 76
    assert!(close(pt(0.0, 0.0, 0.0, 5.0, 4.0, 7.0), (0.0, 5.0))); // 77
    assert!(close(pt(0.0, 0.0, 9.0, 0.0, 4.0, 7.0), (7.0, 0.0))); // 78
    let (x, z) = pt(0.0, 13.0, 0.0, 14.9, 3.0, 8.0);
    assert!((x * x + z * z).sqrt() < k.arena_radius); // 79
    assert!(!ring_touch_p(0.0, 0.0, 1.6, 0.25, 0.0, 0.0, 0.36)); // 80
    assert!(ring_touch_p(0.0, 0.0, 1.6, 0.25, 1.6, 0.0, 0.36)); // 81
    assert!(ring_touch_p(0.0, 0.0, 1.6, 0.25, 1.0, 0.0, 0.36)); // 82
    assert!(!ring_touch_p(0.0, 0.0, 1.6, 0.25, 3.0, 0.0, 0.36)); // 83
    duel_sim::hazards::clear_hazards(&mut mm);
    at(&mut mm, a, 0.0, 0.0);
    at(&mut mm, b, 0.0, 5.0);
    let sf = m(base(), "ya-n2b").s as i64;
    put(&mut mm, a, base(), "ya-n2b", sf, 0);
    fire::ring_fire(&mut mm, a);
    assert_eq!(count(&mm, HazardKind::YaRing), 1); // 93
    let h1 = first(&mm, HazardKind::YaRing);
    let hz = *mm.hazard.get(h1).unwrap();
    assert!(near(hz.z, 3.0) && hz.cls == Some(Cls::Ns) && near(hz.size, 1.6) && hz.life == 90); // 95
    assert!(hz.hw.unwrap().dmg == 20 && matches!(ya(&mm, h1), YaData::Fire { x, .. } if near(x, 1.0))); // 96
    at(&mut mm, b, 0.0, 2.0);
    fire::ring_fire(&mut mm, a);
    assert_eq!(count(&mm, HazardKind::YaRing), 1); // 98
    assert!(near(mm.hazard.get(first(&mm, HazardKind::YaRing)).unwrap().z, 2.0)); // 99
    at(&mut mm, b, 3.0, 6.0);
    let sf = m(base(), "ya-n2c").s as i64;
    put(&mut mm, a, base(), "ya-n2c", sf, 0);
    fire::dome_fire(&mut mm, a);
    assert_eq!(count(&mm, HazardKind::YaRing), 0); // 101
    let dz = *mm.hazard.get(first(&mm, HazardKind::YaDome)).unwrap();
    assert!(near(dz.x, 0.0) && near(dz.z, 2.0) && dz.cls == Some(Cls::Ns) && dz.hw.unwrap().dmg == 80); // 103
    assert_eq!(mm.unported, None);
}

/// yama.lisp 110-138: the pure heat rules (gains, the NS spend and its boost, the refund, the decay, the latch, the drain, the burn).
#[test]
fn heat_pure() {
    let k = knobs();
    let g = [Some(Cls::Na), Some(Cls::Sa), Some(Cls::As), Some(Cls::Ns), None].map(|c| heat_gain(k, 0.0, c));
    assert!(g.iter().zip([8.0, 10.0, 12.0, 0.0, 0.0]).all(|(a, b)| near(*a, b))); // 110
    assert!(near(heat_gain(k, 95.0, Some(Cls::As)), 100.0)); // 111
    let run = [Cls::Na, Cls::Na, Cls::Na, Cls::As, Cls::As, Cls::As].iter().fold(0.0, |h, c| heat_gain(k, h, Some(*c)));
    assert!(near(run, 60.0)); // 113
    let sp = |h, hit, b| ns_spend(k, h, hit, b);
    let eq = |(a, b): (f32, f32), (c, d): (f32, f32)| near(a, c) && near(b, d);
    assert!(eq(sp(40.0, true, false), (25.0, 1.3))); // 116
    assert!(eq(sp(10.0, true, false), (10.0, 1.12))); // 117
    assert!(eq(sp(0.0, true, false), (0.0, 1.0))); // 118
    assert!(eq(sp(40.0, false, false), (0.0, 1.0))); // 119
    assert!(eq(sp(60.0, true, true), (25.0 / 3.0, 1.0))); // 120
    assert!(eq(sp(7.0, true, true), (7.0, 1.0))); // 121
    assert!(eq(sp(40.0, false, true), (0.0, 1.0))); // 122
    assert!(near(heat_refund(k, 15.0, 25.0), 40.0) && near(heat_refund(k, 90.0, 25.0), 100.0)); // 123
    assert!(near(blaze_decay(k, 100.0), 100.0 - 10.0 / 60.0) && near(blaze_decay(k, 0.1), 0.0)); // 125
    assert!(near((0..601).fold(100.0, |h, _| blaze_decay(k, h)), 0.0)); // 126
    assert_eq!(form_next(k, Form::Base, 100.0, true), Some(Form::Blaze)); // 128
    assert_eq!(form_next(k, Form::Base, 100.0, false), None); // 129
    assert_eq!(form_next(k, Form::Base, 99.9, true), None); // 130
    assert_eq!(form_next(k, Form::Blaze, 0.0, true), Some(Form::Base)); // 131
    assert_eq!(form_next(k, Form::Blaze, 0.0, false), None); // 132
    assert_eq!(form_next(k, Form::Blaze, 0.5, true), None); // 133
    assert_eq!((0..60).map(|i| duel_sim::rules::burn_amount(1000, 0.02, i)).sum::<i64>(), 20); // 135
    let burn = |r: i64, n| duel_sim::rules::burn(r, n);
    assert!(burn(15, 20) == duel_sim::cl::Num::I(1) && burn(1, 3) == duel_sim::cl::Num::I(1) && burn(100, 20) == duel_sim::cl::Num::I(80)); // 136
    assert_eq!([91, 2, 0, 200].map(|b| burn_amount(k, b)), [23, 1, 1, 50]); // 138
}

/// yama.lisp 140-187: the kit :blaze (inherits the Shikai, bared, free SP, the drain), its copies' classes and chains, §7.2's numbers,
/// no mid-route knockdown, every NS segment spending at its start, ENNETSU, the strikes, free SP in 爆炎 only.
#[test]
fn blaze_data() {
    let d = data();
    let (k, kb) = (base(), blaze());
    let core = &kb.core;
    assert!(kb.inherit.as_deref() == Some("base") && kb.body == "yamamoto-bare" && near(kb.burn, 0.02)); // 140
    assert!(kb.awaken_form.as_deref() == Some("bankai") && core.sp_free && kit_sp_free_p(kb) && !kit_sp_free_p(k)); // 141
    assert!(kb.duration.is_none() && kb.form_name == "GOKUEN"); // 142
    assert_eq!(kb.meter.name.as_deref(), Some("HEAT")); // 143
    assert!(["ya-b-j1", "ya-b-j2", "ya-b-j3"].iter().all(|n| cls(kb, n) == Some(MoveClass::Na))); // 146
    let ns = segs_of(&core.ns);
    assert_eq!(ns, vec![s(&["ya-b-n1a", "ya-b-n1b", "ya-b-n1c"]), s(&["ya-b-n2a", "ya-b-n2b", "ya-b-n2c"]), s(&["ya-b-n3a", "ya-b-n3b", "ya-b-n3c"])]); // 147
    let as_ = segs_of(&core.as_segs);
    assert_eq!(as_, vec![s(&["ya-b-as1"]), s(&["ya-b-as2", "ya-b-as2b"]), s(&["ya-b-as3", "ya-b-as3b", "ya-b-as3c"])]); // 149
    assert!(ns.iter().flatten().all(|n| cls(kb, n) == Some(MoveClass::Ns))); // 150
    assert!(as_.iter().flatten().all(|n| cls(kb, n) == Some(MoveClass::As))); // 151
    let j2 = &m(kb, "ya-b-j2").id;
    assert!(cls(kb, "ya-b-sa") == Some(MoveClass::Sa) && kit_next(d, kb, "ya-b-sa", "q").map(|x| &x.id) == Some(j2)); // 152
    assert_eq!(kit_next(d, kb, "ya-b-j1", "q").map(|x| &x.id), Some(j2));
    assert_eq!(kit_command_move(d, kb, "q").map(|x| &x.id), Some(&m(kb, "ya-b-j1").id)); // 153
    assert_eq!(cls(kb, "ya-blaze-in"), None); // 154
    let bi = m(kb, "ya-blaze-in");
    assert!(bi.hits.is_empty() && mv_total(bi) == 24); // 155
    let all = [
        "ya-b-j1", "ya-b-j2", "ya-b-j3", "ya-b-n1a", "ya-b-n1b", "ya-b-n1c", "ya-b-n2a", "ya-b-n2b", "ya-b-n2c", "ya-b-n3a", "ya-b-n3b",
        "ya-b-n3c", "ya-b-as1", "ya-b-as2", "ya-b-as2b", "ya-b-as3", "ya-b-as3b", "ya-b-as3c", "ya-b-sa",
    ];
    assert_eq!(
        all.iter().map(|n| mv_sp_damage(m(kb, n))).collect::<Vec<_>>(),
        [40, 40, 55, 91, 91, 117, 52, 80, 104, 52, 65, 200, 65, 52, 78, 52, 65, 143, 55]
    ); // 157-160
    assert!(m(kb, "ya-b-n3c").r > m(k, "ya-n3c").r && near(m(kb, "ya-b-sa").reach, 3.2) && m(kb, "ya-b-j3").clip == "ya-ikkotsu"); // 161
    assert_eq!(m(kb, "ya-b-n1c").params.track, Some(60.0)); // 162
    for r in ns.iter().chain(&as_) {
        for n in &r[..r.len() - 1] {
            let x = m(kb, n);
            assert!(!x.params.react.as_deref().is_some_and(big) && !x.hits.iter().any(|w| big(&w.react)), "{n}"); // 167
        }
    }
    assert!(!big(&m(kb, "ya-b-j3").hits[0].react)); // 169
    for n in segs_of(&k.core.ns).iter().flatten().chain(ns.iter().flatten()) {
        let kk = if n.contains("-b-") { kb } else { k };
        assert_eq!(on_frame(m(kk, n)).iter().find(|(f, _)| *f == 0).map(|(_, h)| h.as_str()), Some("YAMA-NS-START"), "{n}"); // 172
    }
    let (a, c) = (m(kb, "ya-b-n2a"), m(kb, "ya-b-n2c"));
    assert!(a.hits.len() == 1 && a.hits[0].dmg == 52 && near(a.reach, 2.4)); // 176
    assert_eq!(mv_ns_next(d, kb, a).map(|x| &x.id), Some(&m(kb, "ya-b-n2b").id));
    assert!(a.params.kikon_strike.is_none()); // 177
    assert!(c.hits.is_empty() && c.clip == "ya-b-n2c"); // 178
    assert_eq!(on_frame(c), [(0, "YAMA-NS-START".to_string()), (18, "YAMA-COLUMN-FIRE".to_string())]); // 179
    let p = &c.params;
    assert!(p.near == Some(0.0) && p.far == Some(0.0) && p.radius == Some(2.5) && p.delay == Some(0) && p.dmg == Some(104)); // 180
    assert!(p.react.as_deref() == Some("crumple") && p.kikon_strike.as_deref() == Some("ya-ns-strike")); // 181
    assert!(m(kb, "ya-b-n2b").params.far == Some(3.0) && core.ns_range.as_deref() == Some(&[Some([3.0, 7.0]), None, None][..])); // 182
    for n in ["ya-b-n1a", "ya-b-n1b", "ya-b-n1c", "ya-b-n2b", "ya-b-n2c", "ya-b-as2", "ya-b-as2b"] {
        let x = m(kb, n);
        let sm = kit_move(d, kb, x.params.kikon_strike.as_deref().unwrap()).unwrap();
        assert_eq!(kit_class(kb, Some(sm)), kit_class(kb, Some(x)), "{n}"); // 185
    }
    assert!(kit_sp_start_p(kb, m(kb, "ya-b-n1b"), 0.0, false) && !kit_sp_start_p(k, m(k, "ya-n1b"), 0.0, false)); // 187
}

/// yama.lisp 190-251: the sim side on stand-in fighters: the NS spend at its start and the frozen x, a hit's gain (once a move), a
/// cancel's refund, the latch into 爆炎 at neutral, the decay and the drain held at 1, the burn floor, the way out at heat 0.
#[test]
fn heat_on_fighters() {
    let (k, kb) = (base(), blaze());
    let (mut mm, a, b) = pair(Character::Kenpachi);
    at(&mut mm, a, 0.0, 0.0);
    at(&mut mm, b, 0.0, 1.8);
    mm.match_tick = 400;
    set_meter(&mut mm, a, 40.0);
    let x = put(&mut mm, a, k, "ya-n3a", 0, 400);
    heat::ns_start(&mut mm, a);
    assert!(near(meter(&mm, a), 15.0) && near(heat::seg_x(&mm, a, Some(x)), 1.3) && near(heat::seg_x(&mm, a, Some(m(k, "ya-n3b"))), 1.0)); // 199
    let id = |mm: &Match, x| Some(duel_sim::fighter::id_of(mm, x));
    let xi = id(&mm, x);
    heat::cancel(&mut mm, a, b, xi, None);
    assert!(near(meter(&mm, a), 40.0)); // 201
    let xi = id(&mm, x);
    heat::cancel(&mut mm, a, b, xi, None);
    assert!(near(meter(&mm, a), 40.0)); // 203
    let x = put(&mut mm, a, k, "ya-n3b", 0, 420);
    heat::ns_start(&mut mm, a);
    assert!(near(meter(&mm, a), 15.0) && near(heat::seg_x(&mm, a, Some(x)), 1.3)); // 205
    let cx = hit_cx(&mm, a, b, Res::Hit, x);
    heat::hit(&mut mm, &cx);
    assert!(near(meter(&mm, a), 15.0)); // 207
    let x = put(&mut mm, a, k, "ya-j1", 0, 430);
    let cx = hit_cx(&mm, a, b, Res::Hit, x);
    heat::hit(&mut mm, &cx);
    heat::hit(&mut mm, &cx);
    assert!(near(meter(&mm, a), 23.0)); // 210
    let cx = hit_cx(&mm, a, b, Res::Blocked, x);
    heat::hit(&mut mm, &cx);
    assert!(near(meter(&mm, a), 23.0)); // 212
    let x = put(&mut mm, a, k, "ya-as3", 0, 440);
    let xi = id(&mm, x);
    heat::cancel(&mut mm, a, b, xi, None);
    assert!(near(meter(&mm, a), 35.0)); // 215
    set_meter(&mut mm, a, 100.0);
    put(&mut mm, a, k, "ya-as3b", 0, 450);
    heat::tick(&mut mm, a);
    assert_eq!(mm.fighter.get(a).unwrap().form, Form::Base); // 220
    idle(&mut mm, a);
    heat::tick(&mut mm, a);
    let f = mm.fighter.get(a).unwrap();
    assert!(f.form == Form::Blaze && std::ptr::eq(duel_sim::fighter::kit_of(&mm, a), kb)); // 223
    assert!(f.mv == id(&mm, m(kb, "ya-blaze-in")) && f.invuln == 24 && near(meter(&mm, a), 100.0)); // 224
    heat::tick(&mut mm, a);
    assert!(near(meter(&mm, a), 100.0)); // 226
    idle(&mut mm, a);
    set_reishi(&mut mm, a, 15);
    let g0 = reishi(&mm, b);
    let x = put(&mut mm, a, kb, "ya-b-j1", 0, 470);
    let cx = hit_cx(&mm, a, b, Res::Hit, x);
    heat::hit(&mut mm, &cx);
    assert!(near(meter(&mm, a), 100.0) && reishi(&mm, b) == g0); // 229
    for _ in 0..60 {
        heat::tick(&mut mm, a);
    }
    assert!((meter(&mm, a) - 90.0).abs() < 0.01 && reishi(&mm, a) == 1 && mm.fighter.get(a).unwrap().form == Form::Blaze); // 232
    set_reishi(&mut mm, b, 500);
    let x = put(&mut mm, a, kb, "ya-b-n1a", 0, 500);
    heat::ns_start(&mut mm, a);
    assert!((meter(&mm, a) - (90.0 - 25.0 / 3.0)).abs() < 0.01); // 237
    let xi = id(&mm, x);
    heat::cancel(&mut mm, a, b, xi, None);
    let xi = id(&mm, x);
    heat::cancel(&mut mm, a, b, xi, None);
    assert!(reishi(&mm, b) == 477 && (meter(&mm, a) - 90.0).abs() < 0.01); // 239
    set_reishi(&mut mm, b, 5);
    mm.match_tick = 501;
    let xi = id(&mm, x);
    heat::cancel(&mut mm, a, b, xi, None);
    assert_eq!(reishi(&mm, b), 1); // 242
    mm.match_tick = 502;
    let xi = id(&mm, x);
    heat::cancel(&mut mm, a, b, xi, None);
    assert_eq!(reishi(&mm, b), 1); // 244
    mm.match_tick = 400;
    set_meter(&mut mm, a, 0.05);
    heat::tick(&mut mm, a);
    assert_eq!(mm.fighter.get(a).unwrap().form, Form::Blaze); // 248
    idle(&mut mm, a);
    heat::tick(&mut mm, a);
    let f = mm.fighter.get(a).unwrap();
    assert!(f.form == Form::Base && std::ptr::eq(duel_sim::fighter::kit_of(&mm, a), k) && near(meter(&mm, a), 0.0)); // 251
    assert_eq!(mm.unported, None);
}

/// yama.lisp 253-289: 爆炎's tornado turns after him, a wave cancelled after the next segment started pays its heat back from its own
/// copy, a window cancel closes its hazard's copy, no heat in his own burst; the cancel hook and :sp-free are his alone.
#[test]
fn heat_hazards_and_burst() {
    let k = base();
    let (mut mm, a, b) = pair(Character::Kenpachi);
    duel_sim::hazards::clear_hazards(&mut mm);
    at(&mut mm, a, 0.0, 0.0);
    at(&mut mm, b, 3.0, -5.0);
    mm.match_tick = 400;
    let wave = |track| HzData::Ya(YaData::Wave { hot: 9999, x: 1.0, heat: 0.0, track, mark: None });
    let hz = spawn_hazard(&mut mm, HazardKind::Wave, a, HzArgs { z: -1.0, data: wave(Some(60.0)), ..HzArgs::default() });
    let hz0 = spawn_hazard(&mut mm, HazardKind::Wave, a, HzArgs { z: -1.0, data: wave(None), ..HzArgs::default() });
    fire::hz_step(&mut mm, hz);
    fire::hz_step(&mut mm, hz0);
    let (y, y0) = (mm.hazard.get(hz).unwrap().yaw, mm.hazard.get(hz0).unwrap().yaw);
    assert!((duel_sim::rules::track_step(60.0) - y.abs()).abs() < 1e-5 && near(y0, 0.0)); // 257
    let to = duel_sim::math::dir_yaw(3.0, -4.0);
    assert!(duel_sim::math::angle_wrap(to - y).abs() < duel_sim::math::angle_wrap(to).abs()); // 258
    duel_sim::hazards::clear_hazards(&mut mm);
    set_meter(&mut mm, a, 60.0);
    put(&mut mm, a, k, "ya-n1a", 0, 600);
    heat::ns_start(&mut mm, a);
    let seg = heat::seg_heat(&mm, a);
    let hd = HzData::Ya(YaData::Wave { hot: 9999, x: 1.3, heat: seg, track: None, mark: None });
    let w = spawn_hazard(&mut mm, HazardKind::Wave, a, HzArgs { data: hd, cls: Some(Some(Cls::Ns)), sp_src: Some(600), ..HzArgs::default() });
    assert!(matches!(ya(&mm, w), YaData::Wave { heat, .. } if near(heat, 25.0))); // 263
    put(&mut mm, a, k, "ya-n1b", 0, 624);
    heat::ns_start(&mut mm, a);
    assert!(near(meter(&mm, a), 10.0)); // 265
    heat::cancel(&mut mm, a, b, None, Some(w));
    heat::cancel(&mut mm, a, b, None, Some(w));
    assert!(near(meter(&mm, a), 35.0) && matches!(ya(&mm, w), YaData::Wave { heat, .. } if near(heat, 0.0))); // 267
    duel_sim::hazards::clear_hazards(&mut mm);
    let x = put(&mut mm, a, k, "ya-n1a", 0, 700);
    heat::ns_start(&mut mm, a);
    let seg = heat::seg_heat(&mm, a);
    let hd = HzData::Ya(YaData::Wave { hot: 9999, x: 1.0, heat: seg, track: None, mark: None });
    let w = spawn_hazard(&mut mm, HazardKind::Wave, a, HzArgs { data: hd, cls: Some(Some(Cls::Ns)), sp_src: Some(700), ..HzArgs::default() });
    let xid = Some(duel_sim::fighter::id_of(&mm, x));
    heat::cancel(&mut mm, a, b, xid, None);
    assert!(near(meter(&mm, a), 35.0)); // 274
    heat::cancel(&mut mm, a, b, None, Some(w));
    assert!(near(meter(&mm, a), 35.0)); // 276
    duel_sim::hazards::clear_hazards(&mut mm);
    mm.gauges.get_mut(a).unwrap().burst = Some(Burst::Orange);
    let x = put(&mut mm, a, k, "ya-j1", 0, 800);
    let cx = hit_cx(&mm, a, b, Res::Hit, x);
    heat::hit(&mut mm, &cx);
    assert!(near(meter(&mm, a), 35.0)); // 281
    mm.gauges.get_mut(a).unwrap().burst = None;
    let x = put(&mut mm, a, k, "ya-j1", 0, 810);
    let cx = hit_cx(&mm, a, b, Res::Hit, x);
    heat::hit(&mut mm, &cx);
    assert!(near(meter(&mm, a), 43.0)); // 284
    for (c, forms) in &data().kits.kits {
        for (f, kk) in forms {
            assert!(c == "yamamoto" || !kk.hooks.contains_key("cancel"), "{c} {f}"); // 286
            assert!((c == "yamamoto" && f == "blaze") || !kit_sp_free_p(kk), "{c} {f}"); // 288
        }
    }
    assert_eq!(mm.unported, None);
}

/// Review Focus 2: a snapshot with his heat state, 爆炎's burn mark, a garb level and his ring alive; 40 steps of pressed buttons on the
/// live match; the restore brings back every YSS slot and the ring (the B line equal).
#[test]
fn yss_survives_a_rollout() {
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
    duel_sim::debug::debug_command(&mut mm, &mut s, 87020);
    assert_eq!(mm.unported, None);
    let p1 = mm.p1;
    assert!(mm.yss.has(p1), "the probe line attaches YSS");
    let t = mm.match_tick;
    let sf = m(base(), "ya-n2b").s as i64;
    put(&mut mm, p1, base(), "ya-n2b", sf, t);
    fire::ring_fire(&mut mm, p1);
    idle(&mut mm, p1);
    set_meter(&mut mm, p1, 64.0);
    let y = ys(&mut mm, p1);
    (y.seg_t, y.paid, y.x, y.back, y.gain_t, y.burn_t, y.marks, y.as4, y.garb) = (t, 25.0, 1.3, true, t, t, 5, true, 2);
    let b0 = duel_sim::hashline::bits_line(&mm);
    assert!(b0.contains(":YA-RING"), "{b0}");
    let snap = mm.clone();
    let mut inp = Mash(0);
    for _ in 0..40 {
        duel_sim::flow::sim_step_lean(&mut mm, &mut s, &mut inp);
    }
    assert_eq!(mm.unported, None);
    assert_ne!(duel_sim::hashline::bits_line(&mm), b0);
    mm.clone_from(&snap);
    assert_eq!(duel_sim::hashline::bits_line(&mm), b0);
    assert_eq!(yss(&mm, p1), yss(&snap, p1));
}

/// FIND-MOVE of the names that also have a `var/` copy (西's reach copies, NS1c's garb copies): the Bankai kit's own entry, as the
/// frozen image answers (`(eq (find-move n) (kit-move (find-kit :yamamoto :bankai) n))` is T for all 7, checked 2026-11-30); the entry
/// pose's is 爆炎's. YA-REACH-COPY's level 1 / 2 are the copies `#0` / `#1` (reach + 0.8 / + 1.6: line 412's 3.19 for E-J2 at level 2).
#[test]
fn find_move_his_names() {
    let d = data();
    let kb = kit("yamamoto", "bankai");
    for n in ["ya-e-j2", "ya-e-j3", "ya-e-j4", "ya-e-as1", "ya-e-as2", "ya-e-as2b", "ya-e-n1c"] {
        assert_eq!(find_move(d, n).map(|x| &x.id), Some(&m(kb, n).id), "{n}");
    }
    assert_eq!(find_move(d, "ya-blaze-in").map(|x| &x.id), Some(&m(blaze(), "ya-blaze-in").id));
    let k = knobs();
    assert!(near(reach_copy(d, k, "ya-e-j2", 2).unwrap().reach, 3.19) && near(reach_copy(d, k, "ya-e-j2", 1).unwrap().reach, 2.39));
    assert!(reach_copy(d, k, "ya-e-j1", 1).is_none() && reach_copy(d, k, "ya-e-j2", 0).is_none());
}
