//! kit.lisp's run-time readers: triangle.lisp's / core.lisp's checks over them (same expected values) and the hook rule.
use duel_data::{Data, Kit};
use duel_sim::kit::*;
use duel_sim::knobs::Knobs;
use duel_sim::rules::{hit_damage, DefMods};

fn kit<'d>(d: &'d Data, c: &str, f: &str) -> &'d Kit {
    &d.kits.kits[c][f]
}
fn names(v: Vec<String>) -> Vec<String> {
    v
}
fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| x.to_string()).collect()
}

#[test]
fn core_segments_routes() {
    let d = Data::embedded();
    let k = kit(&d, "ichigo", "base");
    // triangle.lisp line 109 (its first clause)
    assert_eq!(names(core_segments(&d, "ic-n2a")), s(&["ic-n2a", "ic-n2b", "ic-n2c"]));
    // line 127
    assert_eq!(k.core.as_segs.iter().map(|n| core_segments(&d, n).len()).collect::<Vec<_>>(), vec![1, 2, 3]);
    // line 128
    assert!(k.core.as_segs.iter().all(|n| core_segments(&d, n).iter().all(|m| kit_class(k, kit_move(&d, k, m)) == Some(duel_data::MoveClass::As))));
    // line 147
    assert_eq!(core_segments(&d, "ic-k-n3a"), s(&["ic-k-n3a", "ic-k-n3b", "ic-k-n3c"]));
    // CORE-ROUTES: the NS, then the AS
    let r = core_routes(&k.core);
    assert_eq!(r.len(), 6);
    assert_eq!(r[0], "ic-n1a");
    assert_eq!(r[3], k.core.as_segs[0]);
}

#[test]
fn strings_and_links() {
    let d = Data::embedded();
    // triangle.lisp lines 162-163: every form's SAs go on into its own J2
    for f in ["base", "kessa"] {
        let k = kit(&d, "ichigo", f);
        let j2 = kit_next(&d, k, k.commands["q"].as_deref().unwrap(), "q").unwrap();
        let mut sas = vec![k.core.sa.clone()];
        sas.extend(core_segment_sas(&d, &k.core));
        assert!(sas.iter().all(|n| kit_next(&d, k, n, "q").map(|m| &m.id) == Some(&j2.id)));
    }
    // line 164
    let kk = kit(&d, "ichigo", "kessa");
    assert_eq!(kit_next(&d, kk, "ic-k-sa-g1", "q").map(|m| &m.id), kit_move(&d, kk, "ic-k-j2").map(|m| &m.id));
    // lines 173-175: five J in both forms, the last the ender
    for f in ["base", "kessa"] {
        let k = kit(&d, "ichigo", f);
        let mut m = kit_command_move(&d, k, "q").unwrap();
        let mut n = 1;
        while let Some(nx) = kit_next(&d, k, mv_name(m), "q") {
            if n >= 9 {
                break;
            }
            m = nx;
            n += 1;
        }
        assert_eq!(n, 5);
        assert!(m.flags.iter().any(|f| f == "ender"));
    }
    // ken.lisp line 79's KIT-NEXT on :land
    let kb = kit(&d, "kenpachi", "base");
    assert_eq!(kit_next(&d, kb, "ke-z-n3a", "land").map(mv_name), Some("ke-z-n3b"));
    // the latch: J1 goes on with :q, link 3 does not; a press that can't go on is eaten
    let j1 = kb.commands["q"].as_deref().unwrap();
    assert!(string_link_p(&d, kb, j1) && kit_j_link_p(kb, j1) && !kit_k_link_p(kb, j1));
    assert_eq!(string_latch(&d, kb, j1, "q", None), Some("q"));
    assert_eq!(string_latch(&d, kb, j1, "zz", Some("q")), Some("q"));
    assert!(string_opener_p(&d, kb, kit_move(&d, kb, j1).unwrap()));
    assert!(kit_l_link(&d, kb, j1).is_none()); // (no live form has an L link)
    // SP-MOVE-P: kind :sp, or the :sp1 / :sp2 command's move
    let sp1 = kit_command_move(&d, kb, "sp1").unwrap();
    assert!(sp_move_p(&d, kb, sp1) && !sp_move_p(&d, kb, kit_move(&d, kb, j1).unwrap()));
    assert!(kit_command_move(&d, kb, "kikon").is_none());
}

#[test]
fn atk_def_mods() {
    let d = Data::embedded();
    let k = &Knobs::from(&d).unwrap();
    // core.lisp line 215: the Shikai x1.0 x the core damage x its :mult, Cornered with 4 lost
    let kn = kit(&d, "kenpachi", "nozarashi");
    assert_eq!(hit_damage(k, 100, kit_atk_mods(k, kn, 4, 1.0, None), DefMods::default(), 1, false, false), 60);
    assert_eq!(kit_def_mods(kn).mult, kn.taken);
}

fn reg_of(c: &str) -> &'static Reg {
    REGISTRY.iter().copied().find(|r| r.character.name().eq_ignore_ascii_case(c)).expect("a registered kit")
}

/// A registered kit's data that names a hook its table lacks (or a key no hook point has) fails the load check, naming it.
#[test]
fn hooks_resolve_or_fail_by_name() {
    let d = Data::embedded();
    let ken = reg_of("kenpachi");
    let mut k = kit(&d, "kenpachi", "base").clone();
    check_hooks(&k, &(ken.hooks)("base"), ken).unwrap();
    k.hooks.insert("hit".into(), "KEN-NO-SUCH-HOOK".into());
    assert!(check_hooks(&k, &(ken.hooks)("base"), ken).unwrap_err().contains("KEN-NO-SUCH-HOOK"));
    let mut k = kit(&d, "kenpachi", "base").clone();
    k.hooks.insert("no-such-point".into(), "KEN-ARMOR".into());
    assert!(check_hooks(&k, &(ken.hooks)("base"), ken).unwrap_err().contains("no-such-point"));
    let mut k = kit(&d, "kenpachi", "base").clone();
    k.hooks.insert("draw".into(), "KEN-NO-SUCH-LOOK".into());
    assert!(check_hooks(&k, &(ken.hooks)("base"), ken).unwrap_err().contains("KEN-NO-SUCH-LOOK"));
    // (a table field the data does not name: a hook the Lisp never calls)
    let mut k = kit(&d, "kenpachi", "base").clone();
    k.hooks.remove("armor");
    assert!(check_hooks(&k, &(ken.hooks)("base"), ken).unwrap_err().contains("armor"));
}

/// The move hook symbols of the data's every move (MV-ON-FRAME, :tick, :release, :on-land, a window's :seg-fn).
fn move_syms(mv: &duel_data::Move) -> Vec<&str> {
    let mut v: Vec<&str> = mv.on_frame.iter().map(|x| x[1].as_str().expect("a hook symbol")).collect();
    v.extend([&mv.tick, &mv.release, &mv.on_land].into_iter().flatten().map(String::as_str));
    v.extend(mv.hits.iter().filter_map(|w| w.seg.as_deref()));
    v
}

/// Review Focus 3's other half: for every kit of a registered character, each sim key of `Kit.hooks` is `Some` in its table and each
/// `Some` is in the data, a look key names one of `Reg.looks`, the Soul Break cinematic resolves (`check_hooks`); every move hook symbol
/// of the data resolves through the registry (`resolve_call` / `resolve_seg` panic otherwise: the load is the check since M4b), and so
/// do the kits' :enter / :exit hooks and the hazards' hook symbols the code spawns.
#[test]
fn hook_tables_cover_the_data() {
    let d = Data::embedded();
    assert_eq!(REGISTRY.len(), 6);
    for reg in REGISTRY {
        let c = reg.character.name().to_lowercase();
        for (form, k) in &d.kits.kits[&c] {
            check_hooks(k, &(reg.hooks)(form), reg).unwrap_or_else(|e| panic!("{e}"));
        }
    }
    let d: &'static Data = Box::leak(Box::new(d));
    for mv in &d.moves {
        for s in move_syms(mv) {
            let seg = mv.hits.iter().any(|w| w.seg.as_deref() == Some(s));
            if seg {
                assert_eq!(resolve_seg(s).sym, s, "{}", mv.id);
            } else {
                assert_eq!(resolve_call(s).sym, s, "{}", mv.id);
            }
        }
    }
    for k in d.kits.kits.values().flat_map(|f| f.values()) {
        for s in [&k.enter_hook, &k.exit_hook].into_iter().flatten() {
            assert_eq!(resolve_call(s).sym, s, "{} {}", k.character, k.form);
        }
    }
    for s in ["DELAY-HIT-HOOK", "ICHIGO-CLONE-HZ", "ICHIGO-STRIKE-HZ", "ICHIGO-ECHO-HZ", "YAMA-HZ", "RUKIA-HZ"] {
        assert!(duel_sim::hazards::hz_hook(s).is_some(), "{s}");
    }
    assert!(duel_sim::hazards::hz_hook("HS-NOT-A-HAZARD").is_none());
}

/// Review Focus 3: a hook point a kit does not have runs the generic rule, exactly as KIT-HOOK's NIL does, and never reads as "not
/// ported". For each of `Hooks::KEYS` its site runs twice on a Kenpachi / Ichigo pair: every table empty (`Hooks::NONE`), and every
/// table holding only that key, as a hook that answers the generic rule (`Hooks::generic`: KIT-HOOK's NIL branch written as a
/// function). The two runs give the same value and the same H and B lines, with `m.fatal` None in both. A third run with only that
/// key's probe (`probe`: a hook that counts its calls, then answers the generic rule) proves the scenario reaches the hook (else the
/// first two would match vacuously). A key with
/// two sites runs both: :min-reach COLLECT-MELEE's and the CPU's MV-MIN-REACH (KE-Z-J1's window given a 1.5 m dead zone, the opponent
/// 1 m away), :ok KIT-COMMAND-OK-P's and REFUSED-CUE's, :command TRY-COMMAND's, ENDER-PUSH's and STRING-OPENER-P's (APPLY-HIT's
/// opener pull). The bind's five fixed points run with P1 binding (a `bind` hook in every table of the three runs). Not reached, by
/// name: :threat (its site, PRACTICE's DUMMY-WAVE-THREAT, is tests/practice.rs's), :hash's site is the H line (both runs print it), and
/// :siphon / :bind, read-only hooks the first two runs compare.
#[test]
fn absent_hook_is_the_generic_rule() {
    use duel_sim::combat::{apply_hit, deal_damage, HitKeys, HwRef};
    use duel_sim::components::{Character, Cls, Contact, Form, KitId, MoveId, Phase, Queued, State};
    use duel_sim::ecs::Entity;
    use duel_sim::fighter::*;
    use duel_sim::gauges::*;
    use duel_sim::rules::DefState;
    use duel_sim::state::Match;
    fn d() -> &'static Data {
        static D: std::sync::OnceLock<Data> = std::sync::OnceLock::new();
        D.get_or_init(|| {
            let mut d = Data::embedded();
            let j1 = d.moves.iter_mut().find(|x| x.id == "kenpachi/base/ke-z-j1").expect("KE-Z-J1");
            j1.hits[0].min = Some(1.5); // (a :min-reach dead zone for COLLECT-MELEE's site)
            d
        })
    }
    fn id(m: &Match, c: &str, f: &str, n: &str) -> MoveId {
        let k = &m.data.kits.kits[c][f];
        id_of(m, kit_move(m.data, k, n).unwrap())
    }
    fn put(m: &mut Match, e: Entity, c: Character, form: Form, mv: Option<MoveId>, sf: i64) {
        let f = m.fighter.get_mut(e).unwrap();
        (f.kit, f.form) = (Some(KitId { character: c, form }), form);
        if let Some(mv) = mv {
            (f.state, f.phase, f.mv, f.sf, f.cls) = (State::Move, Some(Phase::Main), Some(mv), sf, Some(Cls::Na));
        }
    }
    fn hit(m: &mut Match, a: Entity, b: Entity, st: DefState) -> String {
        let j1 = id(m, "kenpachi", "base", "ke-z-j1");
        put(m, a, Character::Kenpachi, Form::Base, Some(j1), 5);
        let p = m.transform.get(a).unwrap().pos;
        let k = HitKeys { mv: Some(j1), hazard: None, def_state: st, bonus: 0, crush: false, red: false };
        let r = apply_hit(m, a, b, HwRef::Move(j1, 0), p[0], p[2], k);
        format!("{r:?} {:?} {}", m.gauges.get(b).unwrap().reishi, m.gauges.get(a).unwrap().fs)
    }
    const BIND_POINTS: [&str; 5] = ["bind-damage", "bind-heal", "bind-step", "bind-resolve", "bind-snapshot"];
    fn site(key: &str, h: Hooks) -> (String, Option<&'static str>) {
        // (P1 binds while a bind point is checked: its hook is asked only inside a bind)
        let h = if BIND_POINTS.contains(&key) { Hooks { bind: Some(|m, x| m.fighter.get(x).is_some_and(|f| f.side == 0)), ..h } } else { h };
        let mut m = Match::new(d());
        m.picks = [Character::Kenpachi, Character::Ichigo];
        duel_sim::flow::spawn_pair(&mut m, true, true);
        let (a, b) = (m.p1, m.p2);
        for &c in Character::ALL {
            for &f in Form::ALL {
                if let Some(r) = std::sync::Arc::make_mut(&mut m.kits).row_mut(c, f) {
                    r.hooks = h;
                }
            }
        }
        let v = match key {
            "tick" => {
                put(&mut m, a, Character::Kenpachi, Form::Bankai, None, 0);
                m.fighter.get_mut(a).unwrap().bk_out = true; // (KEN-BK-TICK would end the Bankai now)
                gauge_system(&mut m);
                format!("{:?}", m.fighter.get(a).unwrap().kit)
            }
            "reset" => {
                duel_sim::round::reset_round(&mut m, a, b);
                format!("{:?}", (state_of(&m, a), state_of(&m, b)))
            }
            "hit" | "struck" | "dmg-mult" | "unscaled" => hit(&mut m, a, b, DefState::Neutral),
            "parried" => {
                put(&mut m, b, Character::Ichigo, Form::Kessa, None, 0);
                hit(&mut m, a, b, DefState::Parry)
            }
            "armor" => {
                let j1 = id(&m, "kenpachi", "base", "ke-z-j1");
                put(&mut m, a, Character::Kenpachi, Form::Base, Some(j1), 0);
                format!("{}", own_armor_p(&mut m, a, j1))
            }
            "ok" => {
                let ok = kit_command_ok_p(&mut m, a, "q", None);
                format!("{ok} {}", refused_cue(&mut m, a, Cmd::Q, duel_sim::components::Button::Quick))
            }
            "p" => format!("{}", try_command(&mut m, a, Cmd::Awaken, None)),
            "command" => {
                let started = try_kit_command(&mut m, a, "q", None);
                let mv0 = m.fighter.get(a).unwrap().mv;
                let j1 = id(&m, "kenpachi", "base", "ke-z-j1");
                ender_push(&mut m, a, b, j1);
                format!("{started} {mv0:?} {}", hit(&mut m, a, b, DefState::Neutral))
            }
            "link-ok" | "link-move" => {
                let j1 = id(&m, "kenpachi", "base", "ke-z-j1");
                let mvd = mv(&m, j1);
                let sf = (mvd.s + mvd.a) as i64;
                put(&mut m, a, Character::Kenpachi, Form::Base, Some(j1), sf);
                let f = m.fighter.get_mut(a).unwrap();
                (f.contact, f.queued, f.land_sf) = (Some(Contact::Hit), Some(Queued::Q), mvd.s as i64);
                format!("{} {:?}", move_commands(&mut m, a, j1, sf), m.fighter.get(a).unwrap().mv)
            }
            "step-dist" => {
                start_step(&mut m, a);
                format!("{:?}", m.motion.get(a).unwrap())
            }
            "sp-gain-mult" => {
                m.fighter.get_mut(a).unwrap().cls = Some(Cls::Na);
                m.gauges.get_mut(a).unwrap().fs = 0.0;
                sp_atk_hit(&mut m, a);
                format!("{}", m.gauges.get(a).unwrap().fs)
            }
            "aw-mult" => {
                gain_gauges(&mut m, a, 50, 0, 1);
                format!("{}", m.gauges.get(a).unwrap().awaken)
            }
            "switch-route" => {
                let n1 = id(&m, "kenpachi", "base", "ke-z-n1a");
                let mvd = mv(&m, n1);
                let sf = (mvd.s + mvd.a) as i64;
                put(&mut m, a, Character::Kenpachi, Form::Base, Some(n1), sf);
                let f = m.fighter.get_mut(a).unwrap();
                (f.cls, f.ptr, f.sw, f.queued) = (Some(Cls::Ns), 1, 2, Some(Queued::Sw));
                format!("{} {:?}", duel_sim::core_sim::core_latch_step(&mut m, a, n1, sf), m.fighter.get(a).unwrap().mv)
            }
            "opp-speed-mult" | "self-speed-mult" => format!("{}", move_speed_mult(&m, a)),
            "switch-open" => format!("{}", duel_sim::core_sim::core_switch_open_p(&m, a)),
            "min-reach" => {
                let j1 = id(&m, "kenpachi", "base", "ke-z-j1");
                m.transform.get_mut(a).unwrap().pos = [0.0, 0.0, 0.0];
                m.transform.get_mut(b).unwrap().pos = [1.0, 0.0, 0.0];
                duel_sim::cine::face_each_other(&mut m, a, b, None);
                put(&mut m, a, Character::Kenpachi, Form::Base, Some(j1), 9); // (its window [9, 12))
                duel_sim::combat::collect_melee(&mut m, a);
                let pending = m.pending.is_empty();
                let w = mv(&m, j1);
                format!("{pending} {}", duel_sim::cpu::core_ai::mv_min_reach(&mut m, w, Some(a)))
            }
            "as-pick" | "lv" => {
                let j1 = id(&m, "kenpachi", "nozarashi", "ke-z-j1");
                put(&mut m, a, Character::Kenpachi, Form::Nozarashi, Some(j1), 5);
                m.fighter.get_mut(a).unwrap().presses = 1;
                let r = duel_sim::core_sim::core_as_start(&mut m, a);
                format!("{r} {:?} {}", m.fighter.get(a).unwrap().mv, m.fighter.get(a).unwrap().lv_cap)
            }
            "kikon-worth" => format!("{:?}", duel_sim::round::kikon_worth(&mut m, b)),
            "kikon-n" => {
                duel_sim::core_sim::core_set_kikon_n(&mut m, a, false);
                format!("{}", m.fighter.get(a).unwrap().kikon_n)
            }
            "cancel" => {
                duel_sim::core_sim::core_cancel_hook(&mut m, a, b, None, None);
                String::new()
            }
            "burst" => {
                duel_sim::gauges::burst(&mut m, a, duel_sim::components::Burst::Orange);
                format!("{:?}", m.gauges.get(a).unwrap().burst)
            }
            "burst-end" => {
                duel_sim::gauges::burst(&mut m, a, duel_sim::components::Burst::Orange);
                duel_sim::gauges::burst_end(&mut m, a);
                format!("{:?}", m.gauges.get(a).unwrap().burst)
            }
            "awaken-gate" => {
                let g = m.gauges.get_mut(a).unwrap();
                g.awaken = m.knobs.awaken_max;
                g.aw_full = true;
                format!("{}", duel_sim::fighter::awaken_ready_p(&m, a))
            }
            "clash" => {
                duel_sim::core_sim::core_clash(&mut m, a, b);
                format!("{}", m.fighter.get(a).unwrap().clash_t)
            }
            "settled" => format!("{}", duel_sim::round::settle_konpaku(&mut m, a, b, false)),
            "siphon" => format!("{:?}", siphon_of(&m, a)),
            "bind" => format!("{:?} {:?}", bind_of(&m, a), bind_of(&m, b)),
            "bind-damage" => format!("{}", deal_damage(&mut m, a, b, 10, 1)),
            "bind-heal" => {
                m.gauges.get_mut(a).unwrap().reishi = 100.into();
                heal(&mut m, a, 10);
                format!("{:?}", m.gauges.get(a).unwrap().reishi)
            }
            "bind-step" => {
                bind_step(&mut m, a, "hits");
                String::new()
            }
            "bind-resolve" => {
                bind_resolve(&mut m, a);
                String::new()
            }
            "bind-snapshot" => format!("{:?} {}", bind_snapshot_of(&mut m, a), bind_grey_frac(&mut m, a)),
            "threat" | "hash" => String::new(),
            k => panic!("no generic-rule check for the hook key {k}"),
        };
        (format!("{v} | {} | {}", duel_sim::hashline::state_hash_line(&m), duel_sim::hashline::bits_line(&m)), m.fatal)
    }
    for &key in Hooks::KEYS {
        let (none, generic) = (site(key, Hooks::NONE), site(key, Hooks::generic(key)));
        assert_eq!((none.1, generic.1), (None, None), "{key}");
        assert_eq!(none.0, generic.0, "{key}");
        if !["threat", "hash", "siphon", "bind"].contains(&key) {
            PROBED.with(|n| n.set(0));
            let probed = site(key, probe(key));
            assert_eq!(probed, generic, "{key}: the probe answers the generic rule");
            assert!(PROBED.with(|n| n.get()) > 0, "{key}: its scenario never reaches the hook");
        }
    }
}

thread_local! {
    /// The probe hooks' calls since the test last cleared it (`probe`).
    static PROBED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}
fn probed() {
    PROBED.with(|n| n.set(n.get() + 1));
}

/// A table holding only KEY, as a hook that counts its call (`PROBED`) and answers the generic rule (`Hooks::generic`'s value): the
/// proof a scenario reaches its hook (the `unported!` stub column left in M5 Task 9).
fn probe(key: &str) -> Hooks {
    let n = Hooks::NONE;
    match key {
        "tick" => Hooks { tick: Some(|_, _| probed()), ..n },
        "reset" => Hooks { reset: Some(|_, _| probed()), ..n },
        "hit" => Hooks { hit: Some(|_, _| probed()), ..n },
        "struck" => Hooks { struck: Some(|_, _| probed()), ..n },
        "dmg-mult" => Hooks { dmg_mult: Some(|_, _, _| { probed(); 1.0 }), ..n },
        "parried" => Hooks { parried: Some(|_, _, _| probed()), ..n },
        "clash" => Hooks { clash: Some(|_, _, _| probed()), ..n },
        "unscaled" => Hooks { unscaled: Some(|_, _| { probed(); false }), ..n },
        "armor" => Hooks { armor: Some(|_, _, _| { probed(); false }), ..n },
        "ok" => Hooks { ok: Some(|_, _, _, _| { probed(); true }), ..n },
        "link-ok" => Hooks { link_ok: Some(|_, _, _| { probed(); true }), ..n },
        "p" => Hooks { p: Some(|_, _, _| { probed(); false }), ..n },
        "command" => Hooks { command: Some(|_, _, _| { probed(); Command::Entry }), ..n },
        "link-move" => Hooks { link_move: Some(|_, _, x| { probed(); x }), ..n },
        "step-dist" => Hooks { step_dist: Some(|_, _, _, _, len| { probed(); len }), ..n },
        "sp-gain-mult" => Hooks { sp_gain_mult: Some(|_, _| { probed(); 1.0 }), ..n },
        "aw-mult" => Hooks { aw_mult: Some(|_, _| { probed(); 1.0 }), ..n },
        "switch-route" => Hooks { switch_route: Some(|_, _, _, _| { probed(); None }), ..n },
        "opp-speed-mult" => Hooks { opp_speed_mult: Some(|_, _, _| { probed(); 1.0 }), ..n },
        "self-speed-mult" => Hooks { self_speed_mult: Some(|_, _| { probed(); 1.0 }), ..n },
        "switch-open" => Hooks { switch_open: Some(|_, _| { probed(); false }), ..n },
        "min-reach" => Hooks { min_reach: Some(|_, _, mn| { probed(); Some(mn) }), ..n },
        "as-pick" => Hooks { as_pick: Some(|_, _, _| { probed(); None }), ..n },
        "lv" => Hooks { lv: Some(|_, _| { probed(); 99 }), ..n },
        "kikon-worth" => Hooks { kikon_worth: Some(|m, e| { probed(); duel_sim::fighter::kit_of(m, e).kikon_konpaku as i64 }), ..n },
        "kikon-n" => Hooks { kikon_n: Some(|_, _, x| { probed(); x }), ..n },
        "burst" => Hooks { burst: Some(|_, _, _| probed()), ..n },
        "burst-end" => Hooks { burst_end: Some(|_, _| probed()), ..n },
        "awaken-gate" => Hooks { awaken_gate: Some(|_, _| { probed(); true }), ..n },
        "cancel" => Hooks { cancel: Some(|_, _, _, _, _| probed()), ..n },
        "settled" => Hooks { settled: Some(|_, _, _, _| probed()), ..n },
        "bind-damage" => Hooks { bind_damage: Some(|_, _, _, _, _| probed()), ..n },
        "bind-heal" => Hooks { bind_heal: Some(|_, _, _, _| probed()), ..n },
        "bind-step" => Hooks { bind_step: Some(|_, _, _| probed()), ..n },
        "bind-resolve" => Hooks { bind_resolve: Some(|_, _| probed()), ..n },
        "bind-snapshot" => Hooks { bind_snapshot: Some(|_, _, _| { probed(); None }), ..n },
        k => panic!("no probe for the hook key {k}"),
    }
}

/// No generic module names a kit: in kit.rs, fighter/*, combat.rs, core_sim.rs, round.rs, hazards.rs, cine.rs, gauges.rs and flow.rs
/// (comments and `#[cfg(test)]` modules aside) no kit path (`ken::`, `ichigo::`, `hisagi::`, `yama…::`), no arm on a kit's cinematic
/// variant (`CineName::Ken(` …), no `Character::<a fighter>` and no kit hook symbol in a string (`"HS-`, `"YAMA-`, `"KEN-`, `"ICHIGO-`,
/// `"IC-`). The lines left are in ALLOWED, each with its reason; the list shrinks as the tasks land. state.rs and hashline.rs are
/// scanned too (their kit stores and B fields, by name). (Outside these files: debug.rs.)
#[test]
fn no_kit_arm_in_generic_modules() {
    let files = [
        ("kit.rs", include_str!("../src/kit.rs")),
        ("fighter/mod.rs", include_str!("../src/fighter/mod.rs")),
        ("fighter/moves.rs", include_str!("../src/fighter/moves.rs")),
        ("fighter/physics.rs", include_str!("../src/fighter/physics.rs")),
        ("fighter/react.rs", include_str!("../src/fighter/react.rs")),
        ("fighter/states.rs", include_str!("../src/fighter/states.rs")),
        ("combat.rs", include_str!("../src/combat.rs")),
        ("core_sim.rs", include_str!("../src/core_sim.rs")),
        ("round.rs", include_str!("../src/round.rs")),
        ("hazards.rs", include_str!("../src/hazards.rs")),
        ("cine.rs", include_str!("../src/cine.rs")),
        ("gauges.rs", include_str!("../src/gauges.rs")),
        ("flow.rs", include_str!("../src/flow.rs")),
        ("state.rs", include_str!("../src/state.rs")),
        ("hashline.rs", include_str!("../src/hashline.rs")),
    ];
    const ALLOWED: [(&str, &str); 17] = [
        // the registry: the one place that names the kits
        ("kit.rs", "pub static REGISTRY: &[&Reg] = &[&crate::ken::REG, &crate::ichigo::REG, &crate::hisagi::REG, &crate::yama::REG, &crate::rukia::REG, &crate::barro::REG];"),
        // CineName's declaration: a kit's cinematic id held in Match.cine (as state.rs holds Icc); duel-look and debug.rs match these
        // variants until Task 6; every reader in cine.rs goes through Reg.cines
        ("cine.rs", "Ken(crate::ken::cine::KenCine),"),
        ("cine.rs", "Ichigo(crate::ichigo::cine::IcCine),"),
        ("cine.rs", "Hisagi(crate::hisagi::cine::HsCine),"),
        ("cine.rs", "Yama(crate::yama::cine::YaCine),"),
        ("cine.rs", "Rukia(crate::rukia::cine::RuCine),"),
        ("cine.rs", "Barro(crate::barro::cine::LbCine),"),
        // the kits' state stores in the match (the Lisp's components on his entity / ICC structs shared by hazards): the snapshot
        // (`match_clone!`) and `destroy` need them by type
        ("state.rs", "pub hss: Store<crate::hisagi::state::Hss>,"),
        ("state.rs", "pub yss: Store<crate::yama::state::Yss>,"),
        ("state.rs", "pub rus: Store<crate::rukia::state::Rus>,"),
        ("state.rs", "pub hs_stills: crate::hisagi::stills::Stills,"),
        ("state.rs", "pub iccs: Vec<crate::ichigo::clones::Icc>,"),
        // `*picks*`' initial value (flow.lisp's defvar: (:ichigo :kenpachi))
        ("state.rs", "picks: [Character::Ichigo, Character::Kenpachi],"),
        // the B line prints every kit component slot by slot, in the recorder's order (TR-B-LINE): ICC's queued presses, HSS's
        // sickle keyword, and HSS for his fighter in every line (the recorder's H line ran HS-HASH, whose (hs e) attaches it; the
        // port's :hash hook takes &Match: checked on every gate trace, present iff the fighter is Hisagi)
        ("hashline.rs", "let q: Vec<Sym> = c.queued.iter().map(|w| Sym(if *w == crate::ichigo::clones::Weight::Q { \":Q\" } else { \":F\" })).collect();"),
        ("hashline.rs", "impl Enc for crate::hisagi::state::Sickle {"),
        ("hashline.rs", "if m.fighter.get(e).is_some_and(|f| f.character == Some(Character::Hisagi)) || m.hss.has(e) {"),
        ("hashline.rs", "let h = crate::hisagi::state::hs_ref(m, e);"),
    ];
    const KIT: [&str; 20] = [
        "ken::", "ichigo::", "hisagi::", "yama::", "yamamoto::", "rukia::", "CineName::Ken", "CineName::Ichigo", "CineName::Hisagi",
        "CineName::Yama", "Character::Hisagi", "Character::Kenpachi", "Character::Ichigo", "Character::Yamamoto", "Character::Rukia", "\"HS-", "\"YAMA-",
        "\"KEN-", "\"ICHIGO-", "\"IC-",
    ];
    let mut seen = Vec::new();
    for (name, src) in files {
        for (i, line) in src.lines().enumerate() {
            if line.trim_start().starts_with("#[cfg(test)]") {
                break; // (the file's test module)
            }
            let code = line.split("//").next().unwrap();
            if KIT.iter().any(|k| code.contains(k)) {
                assert!(ALLOWED.contains(&(name, line.trim())), "{name}:{}: a kit named in a generic module: {}", i + 1, line.trim());
                seen.push((name, line.trim()));
            }
        }
    }
    for a in ALLOWED {
        assert!(seen.contains(&a), "a stale ALLOWED line: {a:?}");
    }
}

#[test]
fn kit_run() {
    // core.lisp lines 569, 571
    let d = Data::embedded();
    let (b, n) = (kit(&d, "kenpachi", "base"), kit(&d, "kenpachi", "nozarashi"));
    assert!((b.run - 10.0).abs() < 1e-3 && (n.run - 10.0).abs() < 1e-3);
    assert!(n.run_clips == b.run_clips && b.run_clips[0].eq_ignore_ascii_case("ke-run"));
}

#[test]
fn kit_sanity() {
    let d = Data::embedded();
    // core.lisp lines 631, 634 (every form of the data): each command names a move or is empty; each string resolves
    for forms in d.kits.kits.values() {
        for k in forms.values() {
            assert!(k.commands.iter().all(|(c, m)| m.is_none() || kit_command_move(&d, k, c).is_some()), "{} {}", k.character, k.form);
            assert!(k.strings.iter().all(|[from, cmd, _]| kit_move(&d, k, from).is_some() && kit_next(&d, k, from, cmd).is_some()));
        }
    }
    // lines 651, 665, 666, 668
    let (kb, kn) = (kit(&d, "kenpachi", "base"), kit(&d, "kenpachi", "nozarashi"));
    assert!((kn.mult - 1.0).abs() < 1e-3 && (kb.mult - 1.0).abs() < 1e-3);
    assert!(kn.duration.is_none());
    assert!((kn.walk - 4.4).abs() < 1e-3);
    assert_eq!(kit_next(&d, kn, "ke-s-j1", "q").map(|m| &m.id), kit_move(&d, kn, "ke-s-j2").map(|m| &m.id));
    // line 743
    assert_eq!(d.kits.roster, s(&["yamamoto", "kenpachi", "rukia", "ichigo", "senjumaru", "lille", "barro", "hisagi"]));
    // line 749: the flurry, 4 more cuts + the launcher
    let fl = find_move(&d, "ke-flurry").unwrap();
    assert!(fl.hits.len() == 5 && fl.hits[4].dmg == 60 && fl.hits[4].react.eq_ignore_ascii_case("launch"));
    assert_eq!(25 + 4 * 25 + 60, find_move(&d, "ke-charge").unwrap().dmg + fl.hits.iter().map(|w| w.dmg).sum::<i32>());
}

fn adv(m: &duel_data::Move) -> Option<i64> {
    match m.adv_block {
        Some(duel_data::moves::AdvBlock::Frames(n)) => Some(n as i64),
        _ => None,
    }
}

/// core.lisp FREE-STEPS (systems.lisp LOCKED-FREE-STEPS when MORE is Some): MV blocked on its first hit; the attacker's and the
/// defender's first actionable step.
fn free_steps(k: &Knobs, mv: &duel_data::Move, more: Option<bool>) -> (i64, i64) {
    use duel_sim::components::{Contact, Phase, State};
    use duel_sim::rules::{blockstun, guard_locked_p, move_end_frame};
    let enter = mv.enter as i64;
    let h = mv_first_hit(mv) - enter;
    let end = move_end_frame(k, mv.s as i64, mv.a as i64, mv.r as i64, Some(mv.whiff as i64), Some(Contact::Block), false, None);
    let stun = blockstun(mv_total(mv), mv_first_hit(mv), adv(mv).unwrap());
    let att = (1..).find(|st| enter + st >= end).unwrap() + 1;
    let mut lock = false;
    let mut def = 0;
    for (step, sf) in (h + 1..).zip(1..) {
        if sf >= stun && !lock {
            def = step + 1;
            break;
        }
        if let Some(more) = more {
            let fr = enter + step;
            let st = if fr >= end { State::Idle } else { State::Move };
            lock = guard_locked_p(State::GuardHit, lock, 0, st, Some(Phase::Main), fr, mv.s as i64, mv.a as i64, mv.r as i64, true, more);
        }
    }
    (att, def)
}

#[test]
fn kenpachi_ichigo_data_rules() {
    use duel_sim::rules::{kikon_follow_stun, kikon_follow_wait};
    let d = Data::embedded();
    let k = &Knobs::from(&d).unwrap();
    let kb = kit(&d, "kenpachi", "base");
    let mb = |n: &str| kit_move(&d, kb, n).unwrap();
    // core.lisp's *FORMS*: every live kit's forms (Kenpachi, Ichigo, Hisagi), and Yamamoto's Shikai and 爆炎 (M4b Task 2; the frozen *FORMS*
    // never listed him, his Bankai is Task 3's)
    let live = || {
        ["kenpachi", "ichigo", "hisagi"].into_iter().flat_map(|c| d.kits.kits[c].values()).chain(["base", "blaze"].map(|f| &d.kits.kits["yamamoto"][f]))
    };
    // core.lisp line 53
    assert!((find_move(&d, "ke-buttagiru").unwrap().params.melee_range.unwrap() - 2.6).abs() < 1e-3);
    // line 71
    assert!((mb("ke-j1").s as i64) < k.breaker_aura + k.breaker_startup);
    // line 86 (every live form with a Breaker: J beats the grab)
    for kt in live() {
        if let (Some(br), Some(j1)) = (kit_command_move(&d, kt, "breaker"), kit_command_move(&d, kt, "q")) {
            let v = k.breaker_speed_max / 60.0;
            let (s, a) = (j1.s as i64, j1.a as i64);
            let d_hi = j1.reach + 0.34 + v * (s + a - 1) as f32;
            let d_lo = k.breaker_trigger + v * 0.max(s - br.s as i64) as f32;
            assert!(br.reach < j1.reach && j1.reach + 0.34 > k.breaker_trigger && d_lo < d_hi, "{} {}", kt.character, kt.form);
        }
    }
    // line 137 / systems.lisp line 33: block advantage end to end, plain and with the guard lock
    for kt in live() {
        for id in &kt.moves {
            let m = d.moves.iter().find(|m| &m.id == id).unwrap();
            if let (Some(a), false) = (adv(m), m.hits.is_empty()) {
                let (att, def) = free_steps(k, m, None);
                assert_eq!(def - att, a, "{id}");
                let link = string_link_p(&d, kt, mv_name(m));
                let (att, def) = free_steps(k, m, Some(link));
                assert_eq!(def - att, if link { 0.max(a) } else { a }, "lock {id}");
            }
        }
    }
    // line 179
    let kn = kit(&d, "kenpachi", "nozarashi");
    let mn = |n: &str| kit_move(&d, kn, n).unwrap();
    assert!(mn("ke-j1").s == 7 && mn("ke-k1").s == 16 && mn("ke-k2").enter == 6);
    // line 183
    let dm = |ns: &[&str]| ns.iter().zip(1..).map(|(n, i)| hit_damage(k, mb(n).dmg as i64, Default::default(), DefMods::default(), i, false, false)).sum::<i64>();
    assert!(dm(&["ke-j1", "ke-j2", "ke-j3"]) == 112 && dm(&["ke-k1", "ke-k2", "ke-k3"]) == 210 && dm(&["ke-k1", "ke-j2s", "ke-j3"]) == 147);
    assert_eq!(hit_damage(k, 70, Default::default(), DefMods::default(), 4, false, false), 60);
    // lines 187, 435, 440-442
    let gv = |n: &str| mb(n).hits[0].guard.unwrap() as i64;
    assert_eq!(gv("ke-j1") + gv("ke-j2") + gv("ke-j3"), 24);
    assert!(gv("ke-j3") == 8 && gv("ke-k3") == 18);
    assert_eq!(gv("ke-k1") + gv("ke-k2") + gv("ke-k3"), 46);
    let gm = k.gg_max;
    assert!(4.0 * 24.0 < gm && 5.0 * 24.0 >= gm && 2.0 * 46.0 < gm && 3.0 * 46.0 >= gm);
    // line 463
    assert_eq!(k.guard_crush_stun - (mv_total(mb("ke-j1")) - mv_first_hit(mb("ke-j1"))), 25);
    // line 623: the §5 table (None = no value in §5)
    type Row = (&'static str, i32, Option<i32>, Option<i32>, i32, Option<i64>); // name S A R dmg block
    let table: [Row; 10] = [
        ("ke-j1", 7, Some(3), Some(12), 35, Some(-2)), ("ke-j2", 7, Some(3), Some(13), 35, Some(-2)), ("ke-j3", 8, Some(3), Some(18), 42, Some(-4)),
        ("ke-k1", 16, Some(4), Some(20), 70, Some(-3)), ("ke-k2", 20, Some(4), Some(24), 60, Some(-3)), ("ke-k3", 20, Some(5), Some(34), 80, Some(-20)),
        ("ke-stance", 8, Some(4), Some(24), 100, Some(-14)), ("ke-buttagiru", 22, Some(4), Some(26), 180, Some(-14)),
        ("ke-charge", 14, None, None, 25, Some(-16)), ("ke-breaker", 8, Some(4), Some(18), 150, None),
    ];
    for (n, s, a, r, dmg, ab) in table {
        let m = find_move(&d, n).unwrap();
        assert!(m.s == s && a.is_none_or(|a| m.a == a) && r.is_none_or(|r| m.r == r) && m.dmg == dmg, "{n}");
        match ab {
            Some(x) => assert_eq!(adv(m), Some(x), "{n}"),
            None => assert!(matches!(m.adv_block, Some(duel_data::moves::AdvBlock::Key(_))), "{n} :guard-break"),
        }
    }
    // line 625
    assert_eq!(find_move(&d, "ke-stance").unwrap().hold, Some(vec![6, 60]));
    // lines 259-260, 658: each live form's :kikon move (none: Kenpachi; nor Yamamoto, whom the frozen *FORMS* never listed: no O rush)
    let kk1 = mb("ke-k1").reach;
    for kt in live() {
        let m = kit_command_move(&d, kt, "kikon");
        assert!(m.is_some() || kt.character == "kenpachi" || kt.character == "yamamoto");
        if let Some(m) = m {
            let s = m.s as i64;
            assert_eq!(kikon_follow_stun(k, false, s), kikon_follow_stun(k, true, s));
            assert!(kikon_follow_stun(k, true, s) > kikon_follow_wait(k, s) + s);
            assert!(m.kind == "kikon" && m.cine.is_some() && m.hits.len() == 1 && adv(m).unwrap() <= -12 && m.reach > k.kikon_trigger && m.dmg > 0);
            assert!(k.kikon_trigger + k.block_pushback <= kk1);
        }
    }
}

#[test]
fn move_active_end_fake_moves() {
    // systems.lisp lines 47-48 (the fake moves PARSE-MOVE builds, copied onto a data move's frame fields)
    let d = Data::embedded();
    let mut shot = find_move(&d, "ke-j1").unwrap().clone();
    shot.s = 4;
    shot.a = 2;
    shot.hits.truncate(1);
    (shot.hits[0].from, shot.hits[0].to) = (4, 6);
    assert_eq!(move_active_end(&shot), 6);
    let mut sanren = shot.clone();
    (sanren.s, sanren.a) = (12, 2);
    sanren.hits = [(12, 14), (22, 24), (32, 34)].iter().map(|&(f, t)| duel_data::moves::HitWin { from: f, to: t, ..shot.hits[0].clone() }).collect();
    assert_eq!(move_active_end(&sanren), 34);
}

#[test]
fn ichigo_segment_rules() {
    let d = Data::embedded();
    let react_in = |r: &str, set: &[&str]| set.iter().any(|x| r.eq_ignore_ascii_case(x));
    // triangle.lisp line 129: AS n's segments, only the last knocks down / launches
    let k = kit(&d, "ichigo", "base");
    for n in &k.core.as_segs {
        let segs = core_segments(&d, n);
        let (last, rest) = segs.split_last().unwrap();
        assert!(rest.iter().all(|m| !react_in(&kit_move(&d, k, m).unwrap().hits[0].react, &["knockdown", "launch", "crumple"])), "{n}");
        let h = &kit_move(&d, k, last).unwrap().hits;
        assert!(h.is_empty() || react_in(&h[h.len() - 1].react, &["knockdown", "launch"]), "{n}");
    }
    // line 183: a Getsuga wave's Kikon strike, classed as its segment, a flash step that can close 12 m
    for (f, segs) in [("base", ["ic-n2c", "ic-as2b"]), ("kessa", ["ic-k-n2c", "ic-k-as2b"])] {
        let k = kit(&d, "ichigo", f);
        for n in segs {
            let mv = kit_move(&d, k, n).unwrap();
            let s = kit_move(&d, k, mv.params.kikon_strike.as_deref().unwrap()).unwrap();
            assert!(kit_class(k, Some(s)).is_some() && kit_class(k, Some(s)) == kit_class(k, Some(mv)), "{n}");
            assert!(s.params.look.as_deref().is_some_and(|l| l.eq_ignore_ascii_case("flash-step")) && s.params.follow_cap.unwrap() >= 40.0, "{n}");
        }
    }
    // line 194 (its list: Ichigo's two forms, Kenpachi's base, Hisagi's three): a segment something follows never knocks down / launches
    for (c, f) in [("ichigo", "base"), ("ichigo", "kessa"), ("kenpachi", "base"), ("hisagi", "base"), ("hisagi", "bankai"), ("hisagi", "bankai-bind")] {
        let k = kit(&d, c, f);
        for n in core_routes(&k.core) {
            for m in core_segments(&d, &n) {
                if let Some(mv) = kit_move(&d, k, &m) {
                    let p = &mv.params;
                    if p.ns_next.is_some() || p.sa.is_some() {
                        let kd = ["knockdown", "launch"];
                        assert!(!(p.react.as_deref().is_some_and(|r| react_in(r, &kd)) || mv.hits.iter().any(|w| react_in(&w.react, &kd))), "{c} {f} {m}");
                    }
                }
            }
        }
    }
    // line 196: KESSA's clone X staggers
    assert!(["ic-c-xa", "ic-c-xb"].iter().all(|n| find_move(&d, n).unwrap().hits[0].react.eq_ignore_ascii_case("stagger")));
    // core.lisp line 199: KESSA's ZANZO is an SP; the Bankai's ranged K1 (no SP command) is not
    assert!(sp_move_p(&d, kit(&d, "ichigo", "kessa"), find_move(&d, "ic-k-zanzo").unwrap()));
    assert!(!sp_move_p(&d, kit(&d, "hisagi", "bankai"), find_move(&d, "hs-r-k1").unwrap()));
}

/// core.lisp line 203: Hisagi's Bankai ranged mode's :unscaled hook is HS-TIP-NOW-P; no other kit has the hook (in the data, and in
/// the match's resolved table). (Lille's owl, batch 3, has one too: BRW-UNSCALED.)
#[test]
fn unscaled_only_hisagi_bankai() {
    use duel_sim::components::{Character, Form};
    let d: &'static Data = Box::leak(Box::new(Data::embedded()));
    assert_eq!(d.kits.kits["hisagi"]["bankai"].hooks.get("unscaled").map(String::as_str), Some("HS-TIP-NOW-P"));
    for (c, forms) in &d.kits.kits {
        for (f, k) in forms {
            assert!(c == "hisagi" || c == "barro" || !k.hooks.contains_key("unscaled"), "{c} {f}");
        }
    }
    let mut t = duel_sim::fighter::KitTable::new(d);
    let tip = t.row(Character::Hisagi, Form::Bankai).hooks.unscaled.unwrap();
    assert!(std::ptr::fn_addr_eq(tip, duel_sim::hisagi::bankai::tip_now_p as fn(&mut duel_sim::state::Match, duel_sim::ecs::Entity) -> bool));
    for &c in Character::ALL.iter().filter(|&&c| c != Character::Hisagi && c != Character::Barro) {
        for &f in Form::ALL.iter() {
            if let Some(r) = t.row_mut(c, f) {
                assert!(r.hooks.unscaled.is_none(), "{c} {f}");
            }
        }
    }
}

#[test]
fn find_kit_lookup() {
    let d = Data::embedded();
    assert_eq!(find_kit(&d, "ichigo", "kessa").form, "kessa");
    assert!(std::panic::catch_unwind(|| find_kit(&Data::embedded(), "ichigo", "nope").form.len()).is_err());
}

/// triangle.lisp 255 (Task 12): an AS writes its pointer unless the kit's :as-writes says none, and no :no-kikon segment, but in the
/// listed forms (Hisagi's two Bankai forms, Kenpachi's Bankai, Nozarashi's burst AS, Yamamoto's Bankai); over the Kenpachi, Ichigo,
/// Hisagi and Yamamoto kits (his Shikai and 爆炎 checked since M4b Task 2). CORE-MOVE-NAMES: :also, every route's
/// segments with their :kikon-strike moves, the segments' SAs, the SA.
#[test]
fn as_writes_and_no_kikon() {
    let d = Data::embedded();
    let names = |k: &Kit| {
        let core = &k.core;
        let mut v: Vec<String> = core.also.clone().unwrap_or_default();
        for n in core_routes(core) {
            for m in core_segments(&d, &n) {
                let ks = find_move(&d, &m).unwrap().params.kikon_strike.clone();
                v.push(m);
                v.extend(ks);
            }
        }
        v.extend(core_segment_sas(&d, core));
        v.push(core.sa.clone());
        v
    };
    let no_kikon = |k: &Kit| -> Vec<String> { names(k).into_iter().filter(|n| find_move(&d, n).unwrap().params.no_kikon).collect() };
    for c in ["kenpachi", "ichigo", "hisagi", "yamamoto"] {
        for (f, k) in &d.kits.kits[c] {
            let ok = (c == "hisagi" && (f == "bankai" || f == "bankai-bind"))
                || (c == "yamamoto" && f == "bankai")
                || (c == "kenpachi" && (f == "bankai" || f == "bankai-2"))
                || (c == "kenpachi" && f == "nozarashi" && k.core.as_writes.is_none() && no_kikon(k) == ["ke-s-bankai"])
                || (k.core.as_writes.is_none() && no_kikon(k).is_empty());
            assert!(ok, "{c} {f}");
        }
    }
}

/// A float damage needs a float Reishi (a trial's `:p2-reishi`) and a `:spare` window or a `:chip` rate (APPLY-HIT's MIN, CHIP-DAMAGE,
/// against Reishi - 1). None of the data's windows has either, so `KitTable::new` refuses one at load and the two float arms are
/// `unreachable!` naming that check (M5 Task 9, `combat::FLOAT_DMG`; M5_NOTES §9).
#[test]
fn float_damage_windows_refused_at_load() {
    let d = Data::embedded();
    assert!(d.moves.iter().flat_map(|m| &m.hits).all(|w| w.chip.is_none() && !w.flags.iter().any(|f| f.contains("spare"))));
    duel_sim::fighter::KitTable::new(Box::leak(Box::new(d)));
    for spare in [false, true] {
        let mut d = Data::embedded();
        let w = &mut d.moves.iter_mut().find(|x| x.id == "kenpachi/base/ke-z-j1").expect("KE-Z-J1").hits[0];
        if spare {
            w.flags.push("spare".into());
        } else {
            w.chip = Some(0.5);
        }
        let d: &'static Data = Box::leak(Box::new(d));
        let e = std::panic::catch_unwind(|| duel_sim::fighter::KitTable::new(d)).map(|_| ()).expect_err("refused at load");
        let msg = e.downcast_ref::<String>().expect("a formatted panic");
        assert!(msg.contains(duel_sim::combat::FLOAT_DMG) && msg.contains("ke-z-j1"), "{msg}");
    }
}

/// The awakening gate hook (a kit's own veto, Lille's eye): a full gauge awakens a fighter unless his kit's gate says no, whatever the
/// rest; no gate (the generic rule) never vetoes.
#[test]
fn awaken_gate_vetoes_a_full_gauge() {
    use duel_sim::components::{Character, Form};
    use duel_sim::ecs::Entity;
    use duel_sim::state::Match;
    let data: &'static Data = Box::leak(Box::new(Data::embedded()));
    let ready = |gate: Option<fn(&Match, Entity) -> bool>| {
        let mut m = Match::new(data);
        m.picks = [Character::Kenpachi, Character::Ichigo];
        duel_sim::flow::spawn_pair(&mut m, true, true);
        let a = m.p1;
        for &c in Character::ALL {
            for &f in Form::ALL {
                if let Some(r) = std::sync::Arc::make_mut(&mut m.kits).row_mut(c, f) {
                    r.hooks = Hooks { awaken_gate: gate, ..Hooks::NONE };
                }
            }
        }
        let g = m.gauges.get_mut(a).unwrap();
        g.awaken = m.knobs.awaken_max;
        g.aw_full = true;
        duel_sim::fighter::awaken_ready_p(&m, a)
    };
    assert!(ready(None) && ready(Some(|_, _| true)), "a full gauge awakens him");
    assert!(!ready(Some(|_, _| false)), "his kit's gate says no");
}
