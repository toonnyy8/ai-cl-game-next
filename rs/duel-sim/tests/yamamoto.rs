//! tests/duel-rules/yamamoto.lisp, the same expected values (line numbers in the comments): M4b Task 2's part, the Shikai's (stage A,
//! lines 7-104) and the heat / 爆炎's (stage B, lines 107-289) but line 144 (YAMA-HUD-LABEL, a look: Task 5's duel-look); Review Focus 2's
//! `yss_survives_a_rollout`. Task 3's: the Bankai's (stage C, lines 293-652) but its looks' 536-540 tag values and 604-610 (Task 5's
//! duel-look), and Review Focus 1's `form_change_keeps_the_lisp_state`.
use duel_data::{Data, Kit, Move, MoveClass};
use duel_sim::combat::{hw_of, HwRef};
use duel_sim::components::{Burst, Button, Character, Cls, Form, HazardKind, HzData, Phase, State, YaData};
use duel_sim::ecs::Entity;
use duel_sim::hazards::{spawn_hazard, HzArgs};
use duel_sim::kit::*;
use duel_sim::knobs::Knobs;
use duel_sim::rules::Res;
use duel_sim::state::Match;
use duel_sim::yama::{bankai, fire, heat, state::*};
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
    assert_eq!(mm.fatal, None);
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
    assert_eq!(mm.fatal, None);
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
            assert!(c == "yamamoto" || c == "rukia" || c == "barro" || !kk.hooks.contains_key("cancel"), "{c} {f}"); // 286 (Lille's white Reishi, DUEL_LILLE_CORE 7.2)
            assert!((c == "yamamoto" && f == "blaze") || !kit_sp_free_p(kk), "{c} {f}"); // 288
        }
    }
    assert_eq!(mm.fatal, None);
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
    assert_eq!(mm.fatal, None);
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
    assert_eq!(mm.fatal, None);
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

// ================================================================ stage C: the Bankai ZANKA NO TACHI (yamamoto.lisp 291-652; M4b Task 3)

fn bk() -> &'static Kit {
    kit("yamamoto", "bankai")
}
fn mid(mm: &Match, x: &Move) -> Option<duel_sim::components::MoveId> {
    Some(duel_sim::fighter::id_of(mm, x))
}
/// T-PAIR KB: P1 Yamamoto in the Bankai (his kit and form set as the stand-in's), P2 Kenpachi.
fn bk_pair() -> (Match, Entity, Entity) {
    let (mut mm, a, b) = pair(Character::Kenpachi);
    let f = mm.fighter.get_mut(a).unwrap();
    (f.kit, f.form) = (Some(duel_sim::components::KitId { character: Character::Yamamoto, form: Form::Bankai }), Form::Bankai);
    (mm, a, b)
}
/// The hazards of kind K alive, in entity order (the Lisp stand-in's `*t-hz*` keeps them in spawn order: no id is reused here).
fn kind(mm: &Match, k: HazardKind) -> Vec<Entity> {
    mm.hazard.iter().filter(|(_, h)| h.kind == Some(k)).map(|(e, _)| e).collect()
}
fn hz(mm: &Match, h: Entity) -> duel_sim::components::Hazard {
    *mm.hazard.get(h).unwrap()
}
/// A HitCx of ATT's own move X (its first window, or another move's when X has none: the hooks never read it).
fn cx_of(mm: &Match, att: Entity, def: Entity, res: Res, x: Option<&'static Move>, hazard: Option<Entity>) -> HitCx {
    let w = x.filter(|x| !x.hits.is_empty()).unwrap_or(m(bk(), "ya-e-as1"));
    HitCx { e: att, other: def, res: Some(res), hw: hw_of(mm, HwRef::Move(duel_sim::fighter::id_of(mm, w), 0)), mv: x, hazard, ranged: false }
}
fn hooks_of(k: &'static Kit, key: &str) -> Option<&'static str> {
    k.hooks.get(key).map(String::as_str)
}

/// yama.lisp 293-403: the kit, its classes and routes, the openers, §7.3's damage, the reactions, the hazard segments' strikes, 南's
/// tower moves, the topple's way, the armour, the marks, 西's garb charge and its reach copies.
#[test]
fn bankai_data() {
    let d = data();
    let kb = bk();
    let core = &kb.core;
    let h = |key| hooks_of(kb, key);
    assert!(kb.awakening && kb.inherit.is_none() && kb.body == "yamamoto-tybw" && kb.weapon == "zanka" && kb.stance == "ya-e-stance"); // 299
    assert!(kb.cine.as_deref() == Some("YAMA-BANKAI-CINE") && kb.form_name == "ZANKA NO TACHI" && h("tick") == Some("YAMA-BK-TICK"));
    assert!(h("cancel").is_none() && !kit_sp_free_p(kb) && kb.burn == 0.0 && h("as-pick").is_none());
    assert!(kb.meter.name.as_deref() == Some("ZANKA") && near(core.mult, 1.0)); // 302
    assert!(["ya-e-j1", "ya-e-j2", "ya-e-j3"].iter().all(|n| cls(kb, n) == Some(MoveClass::Na))); // 304
    let ns = segs_of(&core.ns);
    assert_eq!(ns, vec![s(&["ya-e-n1a", "ya-e-n1b", "ya-e-n1c"]), s(&["ya-e-n2a", "ya-e-n2b", "ya-e-n2c"]), s(&["ya-e-n3a", "ya-e-n3b", "ya-e-n3c"])]); // 305
    let as_ = segs_of(&core.as_segs);
    assert_eq!(as_, vec![s(&["ya-e-as1"]), s(&["ya-e-as2", "ya-e-as2b"]), s(&["ya-e-as3", "ya-e-as3b", "ya-e-as3c"]), s(&["ya-e-as4"])]); // 307
    assert_eq!(as_.iter().map(Vec::len).collect::<Vec<_>>(), [1, 2, 3, 1]); // 309
    assert!(ns.iter().flatten().all(|n| cls(kb, n) == Some(MoveClass::Ns))); // 310
    assert!(as_.iter().flatten().all(|n| cls(kb, n) == Some(MoveClass::As))); // 311
    assert!(cls(kb, "ya-e-sa") == Some(MoveClass::Sa) && kit_next(d, kb, "ya-e-sa", "q").map(|x| &x.id) == Some(&m(kb, "ya-e-j2").id)); // 312
    assert!(core.as_by_press.as_deref() == Some(&[1, 2, 3, 4][..]) && core.as_writes.as_deref() == Some(&[Some(1), Some(2), Some(3), None][..]));
    assert!(cls(kb, "ya-e-ns-strike") == Some(MoveClass::Ns) && cls(kb, "ya-e-as-strike") == Some(MoveClass::As)); // 314
    assert!(!d.kits.kits["yamamoto"].contains_key("north")); // 315
    assert!(["ya-e-n4", "ya-e-n4-strike", "ya-n-n1a", "ya-n-as"].iter().all(|n| kit_move(d, kb, n).is_none())); // 316
    assert!(core.ns.len() == 3 && core.as_segs.len() == 4 && core.stances.len() == 3 && core.kikon_cines.len() == 3); // 317
    let openers = ["ya-e-j1", "ya-e-n1a", "ya-e-n2a", "ya-e-n3a"];
    assert_eq!(openers.map(|n| m(kb, n).s), [14, 20, 16, 22]); // 320
    assert!(openers.iter().all(|n| m(kb, n).s - m(kb, n).enter >= 14)); // 321
    let all = [
        "ya-e-j1", "ya-e-j2", "ya-e-j3", "ya-e-n1a", "ya-e-n1b", "ya-e-n1c", "ya-e-n2a", "ya-e-n2b", "ya-e-n2c", "ya-e-n3a", "ya-e-n3b",
        "ya-e-n3c", "ya-e-as1", "ya-e-as2", "ya-e-as2b", "ya-e-as3", "ya-e-as3b", "ya-e-as3c", "ya-e-sa", "ya-e-sa-c1", "ya-e-sa-c2",
    ];
    assert_eq!(
        all.iter().map(|n| mv_sp_damage(m(kb, n))).collect::<Vec<_>>(),
        [34, 38, 42, 80, 70, 120, 0, 0, 153, 40, 50, 70, 50, 40, 70, 40, 50, 100, 60, 84, 102]
    ); // 323
    for r in ns.iter().chain(&as_) {
        for n in &r[..r.len() - 1] {
            let x = m(kb, n);
            assert!(!x.params.react.as_deref().is_some_and(big) && !x.hits.iter().any(|w| big(&w.react)), "{n}"); // 332
        }
    }
    assert_eq!(
        ["ya-e-j3", "ya-e-n1c", "ya-e-n2c", "ya-e-n3c", "ya-e-as1", "ya-e-as2b", "ya-e-as3c"].map(|n| react(kb, n)),
        ["stagger", "knockback", "knockback", "crumple", "knockdown", "launch", "knockdown"]
    ); // 334
    assert!(react(kb, "ya-e-n3a") == "bind" && react(kb, "ya-e-as3") == "stagger"); // 336
    for n in ["ya-e-n3a", "ya-e-n3b", "ya-e-n3c", "ya-e-as3", "ya-e-as3b", "ya-e-as3c"] {
        let x = m(kb, n);
        let sm = kit_move(d, kb, x.params.kikon_strike.as_deref().unwrap()).unwrap();
        assert!(kit_class(kb, Some(sm)) == kit_class(kb, Some(x)) && sm.params.follow_cap.unwrap() >= 40.0 && x.hits.is_empty(), "{n}"); // 340
    }
    assert!(m(kb, "ya-e-ns-strike").cine.is_none()); // 342
    let n3a = m(kb, "ya-e-n3a");
    let p = &n3a.params;
    assert!(p.delay == Some(17) && 22 + 16 == n3a.s + 17 - 1 && 22 + 16 < n3a.s + n3a.a && p.stun == Some(60)); // 345
    let tower = |n: &str| {
        let p = &m(kb, n).params;
        (p.sa.clone(), p.level, p.radius, p.dmg, p.react.clone(), p.keep_bind)
    };
    assert_eq!(tower("ya-e-n3a"), (Some("ya-e-sa3".into()), None, Some(0.9), Some(40), Some("bind".into()), true)); // 351
    assert_eq!(tower("ya-e-n3b"), (Some("ya-e-sa3".into()), Some(2), Some(0.9), Some(50), Some("bind".into()), true));
    assert_eq!(on_frame(n3a), [(22, "YAMA-TOWER-FIRE".to_string())]); // 353
    assert_eq!(on_frame(m(kb, "ya-e-n3b")), [(16, "YAMA-TOWER-FIRE".to_string())]);
    let n3c = m(kb, "ya-e-n3c");
    assert!(on_frame(n3c) == [(18, "YAMA-TOPPLE-FIRE".to_string())] && n3c.params.sa.is_none() && n3c.params.dmg_2 == Some(100));
    let sa3 = m(kb, "ya-e-sa3");
    let w = &sa3.hits[0];
    assert!(sa3.hits.len() == 1 && w.dmg == 55 && w.stun == Some(60) && w.from == 6 && w.flags == s(&["keep-bind", "ranged"]) && near(sa3.reach, 6.0)); // 357
    assert!(cls(kb, "ya-e-sa3") == Some(MoveClass::Sa) && kit_next(d, kb, "ya-e-sa3", "q").map(|x| &x.id) == Some(&m(kb, "ya-e-j2").id)); // 359
    assert!(react(kb, "ya-e-sa3") == "bind" && mv_sa_move(d, kb, n3a).map(|x| &x.id) == Some(&sa3.id));
    assert!(mv_sa_move(d, kb, m(kb, "ya-e-n3b")).map(|x| &x.id) == Some(&sa3.id) && mv_sa_move(d, kb, n3c).is_none());
    assert_eq!(["ya-e-as3", "ya-e-as3b", "ya-e-as3c"].map(|n| react(kb, n)), ["stagger", "stagger", "knockdown"]); // 361
    assert_eq!(core.ns_range.as_ref().unwrap()[2], Some([0.6, 2.4])); // 362
    let k = knobs();
    assert!(near(2.4, k.ya_tower_ahead + p.radius.unwrap()) && near(2.4, n3a.reach) && near(2.4, m(kb, "ya-e-n3b").reach)); // 363
    let th = |lv, g| tower_height(k, lv, g);
    assert!(near(1.68, th(1, 0)) && near(2.94, th(2, 0)) && near(1.75, th(2, 0) / th(1, 0)) && near(2.016, th(1, 1))); // 366
    assert!(near(4.116, th(2, 2)) && near(4.94, n3c.reach) && near(n3c.reach, k.ya_tower_ahead + th(2, 0) + 0.5));
    let td = |bx, bz, qx, qz| topple_dir(bx, bz, qx, qz, 0.0);
    assert!(near(td(0.0, 2.5, 3.0, 6.5).0, 0.6) && near(td(0.0, 2.5, 3.0, 6.5).1, 0.8)); // 370
    let f0 = (duel_sim::math::fwd_x(0.0), duel_sim::math::fwd_z(0.0));
    assert!(near(td(0.0, 2.5, 0.1, 2.6).0, f0.0) && near(td(0.0, 2.5, 0.1, 2.6).1, f0.1)); // 371
    let mut armored: Vec<String> = data().moves.iter().filter(|x| x.id.starts_with("yamamoto/bankai/") && x.params.turn_armor).map(|x| x.name.clone()).collect();
    armored.sort();
    assert_eq!(armored, s(&["ya-e-n2b", "ya-e-n2c"])); // 373
    assert_eq!(m(kb, "ya-e-as1").params.steal_fs, Some(30)); // 376
    assert_eq!(
        ["ya-e-as1", "ya-e-as2", "ya-e-as2b", "ya-e-as3", "ya-e-as3b", "ya-e-as3c", "ya-e-n1a"].map(|n| m(kb, n).params.mark),
        [Some(1), Some(2), Some(2), Some(3), Some(3), Some(3), None]
    ); // 377
    assert!(["ya-e-n1a", "ya-e-n2a", "ya-e-n3a", "ya-e-n3b"].iter().all(|n| on_frame(m(kb, n)).iter().all(|(f, _)| *f != 0))); // 380
    let (n2a, n2b, n2c) = (m(kb, "ya-e-n2a"), m(kb, "ya-e-n2b"), m(kb, "ya-e-n2c"));
    assert!(n2a.hits.is_empty() && n2b.hits.is_empty() && cls(kb, "ya-e-n2a") == Some(MoveClass::Ns) && cls(kb, "ya-e-n2b") == Some(MoveClass::Ns)); // 383
    assert!(kit_sp_cost(kb, Some(n2a)) == Some(10.0) && kit_sp_cost(kb, Some(n2b)) == Some(10.0) && n2b.slide == 0.0 && n2b.params.turn_armor);
    assert!(near(3.6, n2c.reach) && kit_sp_cost(kb, Some(n2c)) == Some(60.0));
    assert!(mv_sa_move(d, kb, n2a).map(|x| &x.id) == Some(&m(kb, "ya-e-sa-c1").id) && mv_sa_move(d, kb, n2b).map(|x| &x.id) == Some(&m(kb, "ya-e-sa-c2").id)); // 387
    assert!(mv_sa_move(d, kb, m(kb, "ya-e-n1a")).is_none());
    let (c1, c2) = (m(kb, "ya-e-sa-c1"), m(kb, "ya-e-sa-c2"));
    assert!(cls(kb, "ya-e-sa-c1") == Some(MoveClass::Sa) && cls(kb, "ya-e-sa-c2") == Some(MoveClass::Sa) && kit_sp_cost(kb, Some(c1)).is_none()); // 389
    assert!(c1.params.charge_mult == Some(1.4) && c2.params.charge_mult == Some(1.7) && near(2.8, c1.reach) && near(3.6, c2.reach));
    let j2 = &m(kb, "ya-e-j2").id;
    assert!(kit_next(d, kb, "ya-e-sa-c1", "q").map(|x| &x.id) == Some(j2) && kit_next(d, kb, "ya-e-sa-c2", "q").map(|x| &x.id) == Some(j2));
    let rm = ["ya-e-j2", "ya-e-j3", "ya-e-j4", "ya-e-as1", "ya-e-as2", "ya-e-as2b"];
    assert!(rm.iter().all(|n| k.ya_reach_moves.has(n)) && (1..=2).all(|lv| rm.iter().all(|n| reach_copy(d, k, n, lv).is_some()))); // 393
    for (lv, add) in [(1, 0.8), (2, 1.6)] {
        for n in rm {
            let (c, x) = (reach_copy(d, k, n, lv).unwrap(), m(kb, n));
            assert!(!std::ptr::eq(c, x) && c.name == n && kit_class(kb, Some(c)) == kit_class(kb, Some(x)), "{n}"); // 398
            assert!(kit_sp_cost(kb, Some(c)) == kit_sp_cost(kb, Some(x)) && mv_sp_damage(c) == mv_sp_damage(x) && (c.s, c.a, c.r) == (x.s, x.a, x.r));
            assert!(format!("{:?}", c.params) == format!("{:?}", x.params) && c.hits[0].react == x.hits[0].react && near(x.reach + add, c.reach) && near(x.reach + add, c.hits[0].vols[0][1]), "{n}");
        }
    }
    assert!(reach_copy(d, k, "ya-e-j1", 1).is_none() && reach_copy(d, k, "ya-e-as3", 2).is_none() && reach_copy(d, k, "ya-e-j2", 0).is_none()); // 403
    assert_eq!([1.0, 1.4, 1.7].map(charge_level), [0, 1, 2]); // 404
}

/// yama.lisp 405-466: YAMA-REACH-SWAP on a stand-in fighter (charged, a reach move swaps to the level's copy, a cancel's dead mark with
/// it), 西's garb level set by NSa / NSb, NS1c's garb copy, the level cleared at neutral only, the damage chain; NS1c's capsule and its
/// garb copies.
#[test]
fn bankai_reach_and_garb() {
    let d = data();
    let kb = bk();
    let k = knobs();
    let (mut mm, a, _) = bk_pair();
    let id = |mm: &Match, x| mid(mm, x);
    let set = |mm: &mut Match, x: &'static Move, cm: f32| {
        let i = mid(mm, x);
        let f = mm.fighter.get_mut(a).unwrap();
        (f.mv, f.charge_mult) = (i, cm);
    };
    let mv_now = |mm: &Match| mm.fighter.get(a).unwrap().mv;
    ys(&mut mm, a).garb = 0;
    set(&mut mm, m(kb, "ya-e-j2"), 1.7);
    mm.fighter.get_mut(a).unwrap().dead_mv = id(&mm, m(kb, "ya-e-j2"));
    bankai::reach_swap(&mut mm, a);
    let c = reach_copy(d, k, "ya-e-j2", 2).unwrap();
    assert!(mv_now(&mm) == id(&mm, c) && mm.fighter.get(a).unwrap().dead_mv == mv_now(&mm) && near(3.19, c.reach)); // 412
    bankai::reach_swap(&mut mm, a);
    assert_eq!(mv_now(&mm), id(&mm, c)); // 414
    set(&mut mm, m(kb, "ya-e-as2"), 1.4);
    bankai::reach_swap(&mut mm, a);
    let c = reach_copy(d, k, "ya-e-as2", 1).unwrap();
    assert!(mv_now(&mm) == id(&mm, c) && near(2.4, c.reach)); // 417
    set(&mut mm, m(kb, "ya-e-as3"), 1.7);
    bankai::reach_swap(&mut mm, a);
    assert_eq!(mv_now(&mm), id(&mm, m(kb, "ya-e-as3"))); // 420
    set(&mut mm, m(kb, "ya-e-j2"), 1.0);
    bankai::reach_swap(&mut mm, a);
    assert_eq!(mv_now(&mm), id(&mm, m(kb, "ya-e-j2"))); // 423
    assert!(on_frame(m(kb, "ya-e-n2a")) == [(16, "YAMA-GARB-SET".to_string())] && on_frame(m(kb, "ya-e-n2b")) == [(14, "YAMA-GARB-SET".to_string())]); // 426
    let mv_in = |mm: &mut Match, n| {
        let i = mid(mm, m(kb, n));
        let f = mm.fighter.get_mut(a).unwrap();
        (f.state, f.mv) = (State::Move, i);
    };
    mv_in(&mut mm, "ya-e-n2a");
    bankai::garb_set(&mut mm, a);
    assert_eq!(ys(&mut mm, a).garb, 1); // 428
    mv_in(&mut mm, "ya-e-n2b");
    bankai::garb_set(&mut mm, a);
    assert_eq!(ys(&mut mm, a).garb, 2); // 430
    mv_in(&mut mm, "ya-e-n2a");
    bankai::garb_set(&mut mm, a);
    assert_eq!(ys(&mut mm, a).garb, 2); // 432
    mv_in(&mut mm, "ya-e-n1c");
    bankai::reach_swap(&mut mm, a);
    let g2 = garb_copy(d, 2).unwrap();
    assert!(mv_now(&mm) == id(&mm, g2) && near(6.3, g2.reach)); // 434
    bankai::garb_spent(&mut mm, a);
    assert_eq!(ys(&mut mm, a).garb, 2); // 436
    idle(&mut mm, a);
    bankai::garb_spent(&mut mm, a);
    assert_eq!(ys(&mut mm, a).garb, 0); // 439
    mv_in(&mut mm, "ya-e-n1c");
    bankai::reach_swap(&mut mm, a);
    assert_eq!(mv_now(&mm), id(&mm, m(kb, "ya-e-n1c"))); // 441
    let dmg = |mm: &mut Match, x: &'static Move| {
        let cx = cx_of(mm, a, mm.p2, Res::Hit, Some(x), None);
        let dm = heat::dmg_mult(mm, &cx, 0.0);
        let cm = duel_sim::core_sim::core_charge_mult(mm.fighter.get(a).unwrap(), Some(x), true, false);
        duel_sim::cl::round_f32(mv_sp_damage(x) as f32 * dm * cm)
    };
    mm.fighter.get_mut(a).unwrap().charge_mult = 1.0;
    assert_eq!(dmg(&mut mm, m(kb, "ya-e-n1c")), 120); // 447
    ys(&mut mm, a).garb = 2;
    assert_eq!(dmg(&mut mm, g2), 204); // 449
    assert_eq!(dmg(&mut mm, m(kb, "ya-e-n2c")), 153); // 450
    mm.fighter.get_mut(a).unwrap().charge_mult = 1.7;
    assert_eq!(dmg(&mut mm, reach_copy(d, k, "ya-e-j2", 2).unwrap()), 65); // 452
    mm.fighter.get_mut(a).unwrap().charge_mult = 1.0;
    ys(&mut mm, a).garb = 1;
    assert_eq!(dmg(&mut mm, m(kb, "ya-e-n1a")), 112); // 454
    let base = m(kb, "ya-e-n1c");
    assert_eq!(base.hits[0].vols[0][1..5], [0.2, 4.5, 0.3, 0.7]); // 459
    assert!(garb_copy(d, 0).is_none() && garb_copy(d, 3).is_none()); // 460
    for (lv, kx) in [(1, 1.2), (2, 1.4)] {
        let c = garb_copy(d, lv).unwrap();
        let v = c.hits[0].vols[0];
        assert!(c.name == "ya-e-n1c" && !std::ptr::eq(c, base) && kit_class(kb, Some(c)) == Some(MoveClass::Ns) && mv_sp_damage(c) == 120); // 463
        assert!(kit_sp_cost(kb, Some(c)) == kit_sp_cost(kb, Some(base)) && (c.s, c.a, c.r) == (base.s, base.a, base.r));
        assert!(near(0.2, v[1]) && near(kx * 4.5, v[2]) && near(0.3, v[3]) && near(kx * 0.7, v[4]));
    }
    assert!([0, 1, 2].map(|g| garb_x(k, g)) == [1.0, 1.4, 1.7] && [0, 1, 2].map(|g| garb_size(k, g)) == [1.0, 1.2, 1.4]); // 466
    assert_eq!(mm.fatal, None);
}

/// yama.lisp 468-541: the stances by pointer, the turn moves' armour (pure), AS4 (E-J4 before it; one cut, its x and Konpaku by the
/// marks), the marks (pure, then on stand-in fighters: a block, an NA, the Kikon's follow-up give none; a hazard's; a charged copy's),
/// the heat leaving on the awakening, AS4's marks spent at the next neutral. (The HUD tag's values, 536-540: Task 5's duel-look.)
#[test]
fn bankai_marks_and_as4() {
    use duel_sim::core::{core_turn_armor_verdict, core_verdict, Verdict};
    let d = data();
    let kb = bk();
    let k = knobs();
    assert_eq!(kb.core.stances, s(&["ya-st-higashi", "ya-st-nishi", "ya-st-minami"])); // 468
    assert_eq!((1..=3).map(|p| fighter_stance_clip(kb, p).to_string()).collect::<Vec<_>>(), s(&["ya-st-higashi", "ya-st-nishi", "ya-st-minami"])); // 470
    let v = |a, b| core_verdict(Some(a), Some(b), false, None, None);
    assert_eq!(core_turn_armor_verdict(v(MoveClass::Na, MoveClass::Ns), Some(MoveClass::Na), true), Verdict::Absorb); // 473
    assert_eq!(core_turn_armor_verdict(v(MoveClass::As, MoveClass::Ns), Some(MoveClass::As), true), Verdict::Hit); // 474
    assert_eq!(core_turn_armor_verdict(v(MoveClass::Sa, MoveClass::Ns), Some(MoveClass::Sa), true), Verdict::Cancel); // 475
    assert_eq!(core_turn_armor_verdict(v(MoveClass::Na, MoveClass::Ns), Some(MoveClass::Na), false), Verdict::Cancel); // 476
    assert!(kit_next(d, kb, "ya-e-j3", "q").map(|x| &x.id) == Some(&m(kb, "ya-e-j4").id) && cls(kb, "ya-e-j4") == Some(MoveClass::Na)); // 480
    assert!(mv_sp_damage(m(kb, "ya-e-j4")) == 46 && k.ya_reach_moves.has("ya-e-j4"));
    let as4 = m(kb, "ya-e-as4");
    assert!(core_segments(d, "ya-e-as4") == s(&["ya-e-as4"]) && mv_ns_next(d, kb, as4).is_none() && cls(kb, "ya-e-as4") == Some(MoveClass::As)); // 483
    assert!(mv_sp_damage(as4) == 200 && react(kb, "ya-e-as4") == "knockdown" && (as4.s, as4.a, as4.r) == (10, 2, 30) && near(2.4, as4.reach));
    assert!(as4.params.as4 && as4.cine.as_deref() == Some("YAMA-TENCHI-CINE") && as4.callout.as_deref() == Some("TENCHI KAIJIN"));
    assert!(on_frame(as4).iter().find(|(f, _)| *f == 0).map(|(_, h)| h.as_str()) == Some("YAMA-AS4-START") && kit_sp_cost(kb, Some(as4)) == Some(60.0));
    assert_eq!([0, 1, 3, 7].map(|mk| duel_sim::cl::round_f32(200.0 * as4_x(k, mk))), [200, 250, 300, 350]); // 489
    assert!(["ya-e-as4a", "ya-e-as4b", "ya-e-as4c"].iter().all(|n| kit_move(d, kb, n).is_none())); // 490
    assert!(near(1.0, as4_x(k, 0)) && near(1.25, as4_x(k, 1)) && near(1.5, as4_x(k, 5)) && near(1.75, as4_x(k, 7))); // 491
    assert_eq!([0, 2, 6, 7].map(|mk| as4_konpaku(k, mk, 3)), [2, 3, 4, 5]); // 492
    assert_eq!(hooks_of(kb, "kikon-n"), Some("YAMA-KIKON-N")); // 493
    assert_eq!([(0, 1), (1, 1), (1, 3), (5, 2), (7, 2)].map(|(a, n)| mark_add(a, n)), [1, 1, 5, 7, 7]); // 495
    let (mut mm, a, b) = bk_pair();
    at(&mut mm, a, 0.0, 0.0);
    at(&mut mm, b, 0.0, 1.6);
    mm.match_tick = 900;
    let marks = |mm: &mut Match| ys(mm, a).marks;
    mm.fighter.get_mut(a).unwrap().ptr = 2;
    set_meter(&mut mm, a, 55.0);
    bankai::bankai_enter(&mut mm, a);
    assert!(near(0.0, meter(&mm, a))); // 508
    let hit = |mm: &mut Match, res, x: Option<&'static Move>, h: Option<Entity>| {
        let cx = cx_of(mm, a, b, res, x, h);
        bankai::bk_hit(mm, &cx);
    };
    let x = put(&mut mm, a, kb, "ya-e-as1", 0, 900);
    hit(&mut mm, Res::Blocked, Some(x), None);
    assert_eq!(marks(&mut mm), 0); // 510
    let x = put(&mut mm, a, kb, "ya-e-j1", 0, 905);
    hit(&mut mm, Res::Hit, Some(x), None);
    assert_eq!(marks(&mut mm), 0); // 512
    let x = put(&mut mm, a, kb, "ya-e-as1", 0, 910);
    hit(&mut mm, Res::Hit, Some(x), None);
    assert_eq!(marks(&mut mm), 1); // 514
    let x = put(&mut mm, a, kb, "ya-e-as1", 0, 920);
    hit(&mut mm, Res::Hit, Some(x), None);
    assert_eq!(marks(&mut mm), 1); // 516
    let data3 = HzData::Ya(YaData::Fire { hot: 0, x: 1.0, heat: 0.0, mark: Some(3), garb: 0, fall: None });
    let h = spawn_hazard(&mut mm, HazardKind::YaCol, a, HzArgs { data: data3, cls: Some(Some(Cls::As)), sp_src: Some(930), ..HzArgs::default() });
    hit(&mut mm, Res::Hit, None, Some(h));
    assert_eq!(marks(&mut mm), 5); // 519
    mm.fighter.get_mut(a).unwrap().follow = true;
    hit(&mut mm, Res::Hit, Some(m(kb, "ya-e-as2")), None);
    mm.fighter.get_mut(a).unwrap().follow = false;
    assert_eq!(marks(&mut mm), 5); // 523
    put(&mut mm, a, kb, "ya-e-as2b", 0, 940);
    let c = reach_copy(d, k, "ya-e-as2b", 2).unwrap();
    mm.fighter.get_mut(a).unwrap().mv = mid(&mm, c);
    hit(&mut mm, Res::Hit, Some(c), None);
    assert!(marks(&mut mm) == 7 && mm.fighter.get(a).unwrap().ptr == 2); // 526
    put(&mut mm, a, kb, "ya-e-as4", 0, 950);
    bankai::as4_start(&mut mm, a);
    bankai::as4_spent(&mut mm, a);
    assert_eq!(marks(&mut mm), 7); // 530
    idle(&mut mm, a);
    bankai::as4_spent(&mut mm, a);
    assert!(marks(&mut mm) == 0 && !ys(&mut mm, a).as4); // 533
    bankai::mark_bang(&mut mm, a, 1);
    bankai::mark_bang(&mut mm, a, 3);
    assert_eq!(marks(&mut mm), 5); // (537: the tag MARK 13's bits)
    bankai::mark_bang(&mut mm, a, 2);
    assert_eq!(marks(&mut mm), 7); // (539: MARK 123's)
    put(&mut mm, a, kb, "ya-e-as4", 0, 960);
    assert_eq!(bankai::kikon_n(&mut mm, a, 3), 5); // (YAMA-KIKON-N: AS4 off 3 marks takes 5)
    put(&mut mm, a, kb, "ya-e-as1", 0, 970);
    assert_eq!(bankai::kikon_n(&mut mm, a, 3), 3);
    assert_eq!(mm.fatal, None);
}

/// yama.lisp 542-600: 南's tower on stand-in fighters (NSa raises it, NSb climbs it, NSc topples it, the line's touches), the same under
/// 西's garb 2 (heights, discs, hits frozen x1.7; AS3's dead too), the shatter spends a standing tower.
#[test]
fn bankai_tower() {
    let kb = bk();
    let (mut mm, a, b) = bk_pair();
    duel_sim::hazards::clear_hazards(&mut mm);
    at(&mut mm, a, 0.0, 0.0);
    mm.transform.get_mut(a).unwrap().yaw = duel_sim::math::dir_yaw(0.0, 5.0);
    at(&mut mm, b, 3.0, 4.0);
    let in_ = |mm: &mut Match, n: &str| {
        let x = m(kb, n);
        put(mm, a, kb, n, x.s as i64, 0);
    };
    let col = |mm: &Match, h| hz(mm, h);
    in_(&mut mm, "ya-e-n3a");
    fire::tower_fire(&mut mm, a);
    let (tw, d) = (kind(&mm, HazardKind::YaTower)[0], kind(&mm, HazardKind::YaCol)[0]);
    let t = hz(&mm, tw);
    assert!(t.hw.is_none() && near(0.9, t.x) && near(1.2, t.z) && t.life == 37 + 90); // 554
    assert!(matches!(ya(&mm, tw), YaData::Tower { level: 1, garb: 0, h } if near(h, 1.68)));
    let dz = col(&mm, d);
    let w = dz.hw.unwrap();
    assert!(near(0.9, dz.x) && near(0.9, dz.size) && dz.delay == 17 && w.dmg == 40 && near(1.0, ya(&mm, d).x())); // 556
    assert!(w.react == Phase::Bind && w.stun == Some(60) && w.flags.iter().map(|f| f.0).collect::<Vec<_>>() == [":KEEP-BIND"] && dz.cls == Some(Cls::Ns));
    mm.hazard.get_mut(tw).unwrap().age = 50;
    in_(&mut mm, "ya-e-n3b");
    fire::tower_fire(&mut mm, a);
    let tws = kind(&mm, HazardKind::YaTower);
    let d = kind(&mm, HazardKind::YaCol)[1];
    assert!(tws.len() == 1 && hz(&mm, tws[0]).life == 50 + 24 + 90); // 563
    assert!(matches!(ya(&mm, tws[0]), YaData::Tower { level: 2, h, .. } if near(h, 2.94)));
    let dz = col(&mm, d);
    assert!(near(0.9, dz.x) && dz.delay == 0 && dz.hw.unwrap().dmg == 50 && dz.hw.unwrap().react == Phase::Bind); // 565
    in_(&mut mm, "ya-e-n3c");
    fire::topple_fire(&mut mm, a);
    assert!(kind(&mm, HazardKind::YaTower).is_empty()); // 568
    let fl = kind(&mm, HazardKind::YaFall)[0];
    let f = hz(&mm, fl);
    assert!(f.hw.unwrap().dmg == 100 && f.hw.unwrap().react == Phase::Crumple && near(1.47, f.size));
    assert!(near(0.9 + 1.47 * 0.6, f.x) && near(1.2 + 1.47 * 0.8, f.z) && matches!(ya(&mm, fl), YaData::Fire { fall: Some((2, _)), .. }));
    let touch = |mm: &Match, x: f32, z: f32| fire::hz_touches(mm, fl, x, 0.0, z, 0.36, 1.65);
    assert!(touch(&mm, 0.9, 1.2) && touch(&mm, 2.4, 3.2) && touch(&mm, 2.82, 3.76)); // 571
    assert!(!(touch(&mm, 3.084, 4.112) || touch(&mm, 3.9, 2.7) || touch(&mm, -0.3, -0.4))); // 572
    let x_of = |mm: &mut Match, h: Entity| {
        let w = hz(mm, h).hw.unwrap().dmg;
        let cx = HitCx { e: a, other: b, res: Some(Res::Hit), hw: hw_of(mm, HwRef::Hazard(h)), mv: None, hazard: Some(h), ranged: false };
        (w, heat::dmg_mult(mm, &cx, 0.0))
    };
    duel_sim::hazards::clear_hazards(&mut mm);
    ys(&mut mm, a).garb = 2;
    in_(&mut mm, "ya-e-n3a");
    fire::tower_fire(&mut mm, a);
    let (tw, d) = (kind(&mm, HazardKind::YaTower)[0], kind(&mm, HazardKind::YaCol)[0]);
    assert!(matches!(ya(&mm, tw), YaData::Tower { garb: 2, h, .. } if near(h, 2.352)) && near(1.26, hz(&mm, d).size)); // 579
    assert!(matches!(ya(&mm, d), YaData::Fire { x, garb: 2, .. } if near(x, 1.7)));
    let (w, xm) = x_of(&mut mm, d);
    assert_eq!(duel_sim::cl::round_f32(w as f32 * xm), 68); // 581
    mm.hazard.get_mut(tw).unwrap().age = 50;
    in_(&mut mm, "ya-e-n3b");
    fire::tower_fire(&mut mm, a);
    assert!(matches!(ya(&mm, kind(&mm, HazardKind::YaTower)[0]), YaData::Tower { h, .. } if near(h, 4.116))); // 584
    in_(&mut mm, "ya-e-n3c");
    fire::topple_fire(&mut mm, a);
    let fl = kind(&mm, HazardKind::YaFall)[0];
    assert!(near(2.058, hz(&mm, fl).size) && matches!(ya(&mm, fl), YaData::Fire { fall: Some((_, 2)), .. })); // 587
    let (w, xm) = x_of(&mut mm, fl);
    assert_eq!(duel_sim::cl::round_f32(w as f32 * xm), 170); // 588
    duel_sim::hazards::clear_hazards(&mut mm);
    in_(&mut mm, "ya-e-as3");
    fire::column_fire(&mut mm, a);
    let d = kind(&mm, HazardKind::YaCol)[0];
    assert!(hz(&mm, d).cls == Some(Cls::As) && near(1.68, hz(&mm, d).size) && near(1.7, ya(&mm, d).x())); // 592
    let (w, xm) = x_of(&mut mm, d);
    let cm = duel_sim::core_sim::core_charge_mult(mm.fighter.get(a).unwrap(), None, true, true);
    assert_eq!(duel_sim::cl::round_f32(w as f32 * xm * cm), 68); // 593
    ys(&mut mm, a).garb = 0;
    duel_sim::hazards::clear_hazards(&mut mm);
    in_(&mut mm, "ya-e-n3a");
    fire::tower_fire(&mut mm, a);
    in_(&mut mm, "ya-e-sa3");
    fire::shatter_fire(&mut mm, a);
    assert!(kind(&mm, HazardKind::YaTower).is_empty() && !kind(&mm, HazardKind::Fx).is_empty()); // 598
    assert_eq!(mm.fatal, None);
}

/// yama.lisp 611-643 and 648-652: the armour hook and param his alone, the smears, the look hooks' owners, no :planted move, the blends;
/// the Shikai cinematics' captions baked (glyphs), the Kikon cinematics by pointer. (603-610, the Lisp HUD's seals and marks: Task 5's
/// duel-look.)
#[test]
fn bankai_looks_data() {
    let d = data();
    let kb = bk();
    for (c, forms) in &d.kits.kits {
        for (f, kk) in forms {
            let mine = c == "yamamoto" && f == "bankai";
            let rukia_zero = c == "rukia" && f == "zero"; // ru-z-n3a's turn armour (DUEL_RUKIA_CORE §15.2)
            let turn = d.moves.iter().any(|x| x.id.starts_with(&format!("{c}/{f}/")) && x.params.turn_armor);
            assert!(mine || (!kk.hooks.contains_key("armored-fx") && (c == "yamamoto" || !kk.hooks.contains_key("planted")) && (rukia_zero || !turn)), "{c} {f}"); // 612
            assert!(c == "yamamoto" || kk.smear.is_none(), "{c} {f}"); // 625
            assert!(mine || !kk.hooks.contains_key("victim-look"), "{c} {f}"); // 633
        }
    }
    assert!(kb.smear == Some(3) && kit("yamamoto", "base").smear == Some(4) && kit("yamamoto", "blaze").smear == Some(5)); // 622-624
    assert!(kb.hooks.contains_key("armored-fx") && kb.hooks.contains_key("planted") && kit("yamamoto", "blaze").hooks.contains_key("planted")); // 630
    assert_eq!(hooks_of(kb, "victim-look"), Some("YAMA-VICTIM-LOOK")); // 632
    assert!(d.moves.iter().all(|x| !x.planted)); // 635
    let blends = |f: &str| {
        let mut v: Vec<String> = d.moves.iter().filter(|x| x.id.starts_with(&format!("yamamoto/{f}/")) && x.blend != 0.0).map(|x| x.name.clone()).collect();
        v.sort();
        v.dedup();
        v
    };
    assert_eq!(blends("bankai"), s(&["ya-e-as-strike", "ya-e-j1", "ya-e-ns-strike"])); // 637
    let mut bz = blends("blaze");
    bz.extend(blends("base"));
    bz.sort();
    bz.dedup();
    assert_eq!(bz, s(&["ya-as-strike", "ya-b-j1", "ya-blaze-in", "ya-j1", "ya-ns-strike"])); // 641
    let glyph = |ch: char| d.glyphs.iter().find(|g| g.0 == ch as u32);
    assert!("不知火焱熱地獄撫斬".chars().all(|ch| glyph(ch).is_some())); // 648
    assert_eq!(glyph('焱').unwrap().2.len(), 3 * glyph('火').unwrap().2.len()); // 649
    for f in ["base", "blaze"] {
        assert_eq!(kit("yamamoto", f).core.kikon_cines, s(&["YAMA-SHIRANUI-CINE", "YAMA-ENNETSU-CINE", "YAMA-NADEGIRI-CINE"])); // 651
    }
}

/// A scene's commands: (frame, debug command).
type Cmds = Vec<(u32, i64)>;
/// A scene: its name, commands, frames, the frames J is held.
type Scene = (&'static str, Cmds, u32, std::ops::Range<u32>);

/// One of Task 1's draw scenes (tools/port/oracle/draw-scenes.json) stepped headless (`flow::frame_headless`, the raw clock the
/// scene's key ran on): CMDS (frame, command) queued at their frames, J held for P1 over frames HOLD_J; the log lines it wrote that
/// the key's `$ORACLE/draw/<NAME>.log` also holds (the probe lines and the combat log), against the key's. None (the test skips) only for `ORACLE=none`; a missing key or scene panics.
fn scene_lines(name: &str, cmds: &[(u32, i64)], frames: u32, hold_j: std::ops::Range<u32>) -> Option<(Vec<String>, Vec<String>)> {
    struct J(bool);
    impl duel_sim::screens::ScreenInput for J {}
    impl duel_sim::flow::PilotInput for J {
        fn read(&mut self, mm: &mut Match, side: usize) {
            if side == 0 {
                let p = mm.p1;
                if let Some(pl) = mm.pilot.get_mut(p) {
                    pl.vpad.set(Button::Quick as usize, self.0);
                }
            }
        }
        fn step_end(&mut self, _: &mut Match, _: &mut duel_sim::cpu::Search) {}
        fn rollout_read(&mut self, _: &mut Match, _: usize) {}
    }
    let path = duel_sim::oracle_dir()?.join(format!("draw/{name}.log"));
    let key = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let keep = |l: &str| l.starts_with("duel probe yamamoto") || l.starts_with('[');
    let want: Vec<String> = key.lines().filter(|l| keep(l)).map(String::from).collect();
    let mut mm = Match::new(data());
    let mut s = duel_sim::cpu::Search::new();
    duel_sim::flow::go_title(&mut mm);
    let mut inp = J(false);
    for f in 0..frames {
        mm.cmds.extend(cmds.iter().filter(|c| c.0 == f).map(|c| c.1));
        inp.0 = hold_j.contains(&f);
        duel_sim::flow::frame_headless(&mut mm, &mut s, &mut inp, &mut duel_sim::look::NoLook);
        assert_eq!(mm.fatal, None, "{name} frame {f}");
    }
    let got = mm.log.iter().filter(|l| keep(l)).cloned().collect();
    Some((got, want))
}

/// Review Focus 1, the scenes' half: form changes stepped next to the frozen image's run of the same scene (its log's probe lines and
/// combat log): heat 100 entering 爆炎 at his next neutral and the Bankai's :enter-hook from 爆炎 (forms-yamamoto), 爆炎's decay and drain
/// (quiet-87600), the heat into 爆炎 and the marks in the Bankai (hud-ya), 南's tower raised, climbed, toppled and shattered from a fresh
/// scene (segs-ya-bankai), AS4 off three marks into its Kikon (cine-ya-tenchi). No scene changes form with a hazard of his alive: those
/// cases are the replay rows' (counted in docs/bevy/M4B_NOTES.md §3.4).
#[test]
fn form_change_keeps_the_lisp_state() {
    let scenes: [Scene; 5] = [
        ("forms-yamamoto", vec![(0, 87030), (80, 87600), (200, 87446)], 271, 0..0),
        ("quiet-87600", vec![(0, 87030), (0, 87600)], 601, 0..0),
        (
            "hud-ya",
            vec![(0, 87030), (60, 87500), (120, 87530), (180, 87560), (240, 87599), (300, 87600), (360, 87446), (420, 87441), (480, 87442), (540, 87443)],
            601,
            0..0,
        ),
        ("segs-ya-bankai", {
            let mut v = vec![];
            for (f, c) in [(10, 87420), (97, 87421), (177, 87422), (264, 87423), (346, 87424), (413, 87425), (490, 87426), (579, 87427), (649, 87428), (737, 87429), (815, 87438)] {
                v.extend([(f, 87030), (f, 87446), (f, c)]);
            }
            v
        }, 873, 0..0),
        ("cine-ya-tenchi", [87020, 87446, 87441, 87442, 87443, 87436].map(|c| (0, c)).to_vec(), 271, 0..151),
    ];
    let mut n = 0;
    for (name, cmds, frames, j) in scenes {
        let Some((got, want)) = scene_lines(name, &cmds, frames, j) else {
            eprintln!("form_change_keeps_the_lisp_state: ORACLE=none, skipped");
            return;
        };
        assert!(want.iter().any(|l| l.starts_with("duel probe yamamoto")), "{name}: the key has no probe line");
        for (i, (g, w)) in got.iter().zip(&want).enumerate() {
            assert_eq!(g, w, "{name} line {i}");
        }
        assert_eq!(got.len(), want.len(), "{name}: {} lines, the key {}", got.len(), want.len());
        eprintln!("{name}: {} lines equal", got.len());
        n += 1;
    }
    eprintln!("form_change_keeps_the_lisp_state: {n} scenes equal");
}

/// Step 4: his sim debug commands against Task 1's scenes (`scene_lines`), each command's probe line and the combat log it starts: the
/// scenes 87000+k / 87201, the Shikai's / 爆炎's / the Bankai's AS segments on their own (87410-87419, 87460-87465, 87470-87479,
/// 87430-87436), the awakening (87440, its cinematic), YAMA-CINE-AT's eight (87450-87452, 87482-87485) played through, and the holds
/// (87650, 87930). (forms / hud / the Bankai's NS segments / AS4's Kikon: `form_change_keeps_the_lisp_state`; the looks' 87448 / 87449 /
/// 87480 / 87481 and the phone's 87901: Tasks 6-8.)
#[test]
fn debug_scenes_match_the_key() {
    let at0 = |cs: &[i64]| cs.iter().map(|&c| (0, c)).collect::<Vec<_>>();
    let blocks = |pre: &[i64], fs: &[(u32, i64)]| fs.iter().flat_map(|&(f, c)| pre.iter().map(move |&p| (f, p)).chain([(f, c)])).collect::<Vec<_>>();
    let scenes: Vec<(&str, Cmds, u32)> = vec![
        ("quiet-87000", at0(&[87030]), 601),
        ("quiet-87201", at0(&[87201]), 601),
        ("quiet-87446", at0(&[87030, 87446]), 601),
        ("segs-ya-shikai", blocks(&[87030], &[(10, 87410), (96, 87411), (183, 87412), (271, 87413), (365, 87414), (433, 87415), (521, 87416), (610, 87417), (681, 87418), (783, 87419), (877, 87460), (950, 87461), (1017, 87462), (1105, 87463), (1166, 87464), (1231, 87465)]), 1310),
        ("segs-ya-blaze", [vec![(0, 87030), (0, 87600)], blocks(&[87030, 87600], &[(40, 87470), (126, 87471), (213, 87472), (301, 87473), (395, 87474), (471, 87475), (551, 87476), (640, 87477), (711, 87478), (839, 87479)])].concat(), 912),
        ("segs-ya-bk-as", blocks(&[87030, 87446], &[(10, 87430), (83, 87431), (150, 87432), (225, 87433), (292, 87434), (360, 87435), (443, 87436)]), 512),
        ("cine-ya-awaken", at0(&[87030, 87440]), 169),
        ("cine-ya-higashi", at0(&[87450]), 199),
        ("cine-ya-nishi", at0(&[87451]), 303),
        ("cine-ya-minami", at0(&[87452]), 331),
        ("cine-ya-shiranui", at0(&[87482]), 205),
        ("cine-ya-ennetsu", at0(&[87483]), 217),
        ("cine-ya-nadegiri", at0(&[87484]), 187),
        ("cine-ya-blaze-shiranui", at0(&[87485]), 205),
        ("hold-ya-87650", vec![(0, 87450), (1, 87650)], 181),
        ("hold-ya-87930", vec![(0, 87451), (1, 87930)], 321),
    ];
    let mut n = 0;
    for (name, cmds, frames) in scenes {
        let Some((got, want)) = scene_lines(name, &cmds, frames, 0..0) else {
            eprintln!("debug_scenes_match_the_key: ORACLE=none, skipped");
            return;
        };
        assert!(want.iter().any(|l| l.starts_with("duel probe yamamoto")), "{name}: the key has no probe line");
        for (i, (g, w)) in got.iter().zip(&want).enumerate() {
            assert_eq!(g, w, "{name} line {i}");
        }
        assert_eq!(got.len(), want.len(), "{name}: {} lines, the key {}", got.len(), want.len());
        eprintln!("{name}: {} lines equal", got.len());
        n += 1;
    }
    eprintln!("debug_scenes_match_the_key: {n} scenes equal");
}
