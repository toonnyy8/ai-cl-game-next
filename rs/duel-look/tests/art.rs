//! The looks' host checks M1 left for M3 (rs/duel-sim/tests/PORTED.md): tests/duel-rules/art.lisp's reach against the art for
//! the Kenpachi / Ichigo / Hisagi forms and its own block of Yamamoto checks (lines 107-345: his reach and planted windows, M4b Task
//! 5), and the clip / look reads of triangle.lisp, core.lisp and ken.lisp; hisagi.lisp's look checks (lines 786-930: his tables'
//! drawn reaches, lashes, let-outs, reels, grips; M4a Task 12b). Each check names its Lisp line; expected values are the Lisp test's.
use duel_data::{Data, Kit, Move};
use duel_look::anim::{fighter_stance_clip, kit_move_clip, sample, Pose, POSE_N};
use duel_look::rig::{joint_index, joint_point, pose_fk, Mat4, Proportions, NJ, WEAPON_R};
use duel_sim::kit::{core_routes, core_segment_sas, core_segments, find_kit, find_move, kit_command_move, kit_move, kit_next};
use duel_sim::knobs::Knobs;

/// tests/duel-rules/core.lisp *FORMS* (line 10).
const FORMS: [(&str, &str); 9] = [
    ("kenpachi", "base"),
    ("kenpachi", "nozarashi"),
    ("kenpachi", "bankai"),
    ("kenpachi", "bankai-2"),
    ("ichigo", "base"),
    ("ichigo", "kessa"),
    ("hisagi", "base"),
    ("hisagi", "bankai"),
    ("hisagi", "bankai-bind"),
];

/// art.lisp *STRIKERS* (line 25), the Kenpachi / Ichigo rows: clip -> the joint that strikes and a point down its -Y.
const STRIKERS: [(&str, &str, f32); 6] = [
    ("ke-kick", "foot-r", 0.0),
    ("ic-q1", "weapon-l", -0.90),
    ("ic-na1", "weapon-l", -0.90),
    ("ic-q2", "weapon-l", -0.90),
    ("ic-cross-j", "weapon-l", -0.90),
    ("ke-shoulder", "shoulder-l", 0.0),
];

/// art.lisp *REACH-ONE-SIDED* (line 33).
const REACH_ONE_SIDED: [(&str, &str); 4] = [("kenpachi", "base"), ("kenpachi", "nozarashi"), ("kenpachi", "bankai"), ("kenpachi", "bankai-2")];

fn kit<'d>(d: &'d Data, c: &str, f: &str) -> &'d Kit {
    find_kit(d, c, f)
}

/// port: tests/duel-rules/core.lisp LINK-MOVES — every string link reachable from J1 / K1: (move, link number), in the walk's order.
fn link_moves<'d>(d: &'d Data, k: &Kit) -> Vec<(&'d Move, usize)> {
    fn walk<'d>(d: &'d Data, k: &Kit, m: &'d Move, n: usize, out: &mut Vec<(&'d Move, usize)>) {
        out.push((m, n));
        for c in ["q", "f"] {
            if let Some(nx) = kit_next(d, k, &m.name, c) {
                walk(d, k, nx, n + 1, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(d, k, kit_command_move(d, k, "q").expect("J1"), 1, &mut out);
    if let Some(k1) = kit_command_move(d, k, "f") {
        walk(d, k, k1, 1, &mut out);
    }
    out
}

/// port: tests/duel-rules/core.lisp TRACE-FORM-P — J1 has no hit window.
fn trace_form_p(d: &Data, k: &Kit) -> bool {
    kit_command_move(d, k, "q").expect("J1").hits.is_empty()
}

/// art.lisp lines 59, 99, 100 for every form (key ease 0: the host load keeps the engine default): Hisagi's thrown sickle's drawn reach
/// is `*hs-strike-reach*`'s (both ways), his J strings' tip the rod slid back by `*hs-grip*` (hisagi-art.lisp, read at line 46).
#[test]
fn art_lisp_reach_matches_the_art() {
    let d = Data::embedded();
    let kn = Knobs::from(&d).unwrap();
    let hurt = d.bodies.iter().filter(|(n, _)| n.as_str() != "skeleton").map(|(_, b)| b.hurt_r);
    let min_hurt = hurt.fold(f32::INFINITY, f32::min);
    let max_hurt = d.bodies.values().map(|b| b.hurt_r).fold(f32::NEG_INFINITY, f32::max);
    // line 59: the lunge stops outside two hurt cylinders' push-apart
    assert!(kn.lunge_stop > 2.0 * max_hurt);
    let (mut pose, mut jm): (Pose, [Mat4; NJ]) = ([0.0; POSE_N], [[0.0; 16]; NJ]);
    let mut bad = Vec::new();
    // art.lisp line 46: *HS-STRIKE-REACH* (clip sickle|chain reach) and *HS-GRIP* (clip grip), from tuning.json; line 66's
    // *HS-R-CLIP-STAND-INS* is empty since the art pass drew them (a stand-in clip would be skipped)
    let table = |k: &str| d.tuning.get(k).and_then(|v| v.as_array()).unwrap_or_else(|| panic!("tuning {k}"));
    let strike: Vec<(&str, f32)> = table("*HS-STRIKE-REACH*").iter().map(|r| (r[0].as_str().unwrap(), r[2].as_f64().unwrap() as f32)).collect();
    let grips: Vec<(&str, f32)> = table("*HS-GRIP*").iter().map(|r| (r[0].as_str().unwrap(), r[1].as_f64().unwrap() as f32)).collect();
    assert!(d.tuning.get("*HS-R-CLIP-STAND-INS*").is_none_or(|v| v.as_array().is_none_or(|a| a.is_empty())), "a stand-in clip: skip its moves");
    let mut rows = 0;
    for (c, f) in FORMS.iter() {
        let k = kit(&d, c, f);
        assert!(!trace_form_p(&d, k));
        let body = &d.bodies[&k.body];
        let props = Proportions::of(&d.rig, body);
        let wlen = d.weapons[&k.weapon].len;
        let mut lms: Vec<(&Move, bool)> = link_moves(&d, k)
            .into_iter()
            .filter(|(m, _)| !(m.hits.is_empty() || m.hits[0].seg.is_some()))
            .map(|(m, _)| (m, false))
            .collect();
        if let Some(br) = kit_command_move(&d, k, "breaker") {
            lms.push((br, true));
        }
        for (mv, breaker) in lms {
            let hw = &mv.hits[0];
            let vol = hw.vols[0];
            let cap = vol[0] > 0.5;
            let edge = if cap { vol[2] + vol[4] } else { vol[1] };
            let mclip = if breaker { mv.clip2.as_deref().expect("the Breaker's clip 2") } else { mv.clip.as_str() };
            let clip_name = kit_move_clip(k, mclip);
            let clip = &d.clips[clip_name];
            let st = STRIKERS.iter().find(|s| s.0 == clip_name);
            let thrown = strike.iter().find(|s| s.0 == clip_name).map(|s| s.1);
            let grip = grips.iter().find(|g| g.0 == clip_name).map_or(0.0, |g| g.1);
            assert!(hw.from < hw.to, "{f} {}: an empty window", mv.name);
            let art = thrown.unwrap_or_else(|| (hw.from..hw.to)
                .map(|sf| {
                    sample(clip, (sf as f32 * mv.clip_speed) / 60.0, 0, &mut pose);
                    pose_fk(&pose, &props, 0.0, 0.0, 0.0, 0.0, body.scale, body.hunch, &mut jm);
                    let v = match st {
                        Some((_, j, y)) => joint_point(&jm[joint_index(&d.rig, j)], [0.0, *y, 0.0]),
                        None => joint_point(&jm[WEAPON_R], [0.0, 0.0, grip - wlen]),
                    };
                    if cap { -v[2] } else { (v[0] * v[0] + v[2] * v[2]).sqrt() }
                })
                .fold(f32::NEG_INFINITY, f32::max));
            let dd = art - edge;
            println!("{c} {f} {} {clip_name} art {art:.4} edge {edge:.4} d {dd:+.4}", mv.name);
            rows += 1;
            // line 99: a J follow-up's chase goal is inside its reach + the thinnest hurt radius
            if mv.kind == "quick" {
                assert!(kn.lunge_stop.max(mv.reach - kn.chase_margin) <= (mv.reach + min_hurt) - 0.02, "{f} {}", mv.name);
            }
            // line 100: within 0.15 m both ways, or short (never over) for the one-sided forms, the K (flash) and the Breaker; a thrown
            // sickle's drawn reach both ways
            let one_sided = thrown.is_none() && (REACH_ONE_SIDED.contains(&(c, f)) || mv.kind == "flash" || mv.kind == "breaker");
            let ok = dd <= 0.15 && (dd >= -0.15 || one_sided);
            if !ok {
                bad.push(format!("{f} {}: the volume ends {edge:.2} m, the art {art:.2} m", mv.name));
            }
        }
    }
    println!("art_lisp_reach_matches_the_art: {rows} links");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// art.lisp line 413: J short, K long — every K link reaches at least 0.5 m further than any J link at the same position (its
/// reach plus its slide); over *FORMS* but Kenpachi's base / Shikai and the trace forms, the Bankai forms (Kenpachi's two, Hisagi's
/// two: no K) computed, never checked: Ichigo's two forms and Hisagi's base.
#[test]
fn art_lisp_j_short_k_long() {
    let d = Data::embedded();
    let mut checked = 0;
    for (c, f) in FORMS.iter().filter(|(c, f)| !(*c == "kenpachi" && (*f == "base" || *f == "nozarashi"))) {
        let k = kit(&d, c, f);
        if trace_form_p(&d, k) {
            continue;
        }
        let lm = link_moves(&d, k);
        for n in 1..=3 {
            let at = |kind: &'static str| lm.iter().filter(move |(m, l)| *l == n && m.kind == kind).map(|(m, _)| m.reach + m.slide);
            if matches!((*c, *f), ("kenpachi", "bankai") | ("kenpachi", "bankai-2") | ("hisagi", "bankai") | ("hisagi", "bankai-bind")) {
                continue; // (no K: the Lisp computes, never checks)
            }
            let j = at("quick").reduce(f32::max).unwrap_or_else(|| panic!("{f} link {n}: no J (the Lisp's MAXIMIZE would be NIL)"));
            let kk = at("flash").reduce(f32::min).unwrap_or_else(|| panic!("{f} link {n}: no K"));
            assert!(kk - j >= 0.5, "({c} {f}) link {n}: J {j:.2} K {kk:.2}");
            checked += 1;
        }
    }
    assert_eq!(checked, 9);
}

// ---------------------------------------------------------------- art.lisp's Yamamoto checks (lines 107-345, M4b Task 5)
// *FORMS* has no Yamamoto, so lines 99 / 100 / 413 never walk him: art.lisp checks his reach in its own block (DUEL_YAMA_CORE §15.2.3,
// §16, §22). Ported here: the three forms' drawn reach against the volume (each row also against the frozen run's printed table, to its
// two decimals) and the planted windows (M4b Task 5); 西's flame edge (YA-FLAME-OUT!), the cast checks, NSc's cut and the head top (the
// tower's constants), the clip frames, link jumps and root turns, and the constants block (lines 376-413: the look constants against
// the sim's) (M4b Task 6). The source walk (lines 349-374: no look writes heat, YSS or a hazard's data) has no Rust twin: a look takes
// `&Match`, so the type system refuses the write.
// The printed tables are regenerated by a scratch host image: tests/duel-rules-test.lisp's engine and duel loads (absolute paths),
// then only tests/duel-rules/core.lisp and art.lisp; `$ECL_HOST --norc --load <it>` prints "yamamoto … FK (move, drawn tip, …)".

/// art.lisp's YA-POSE: CLIP of kit K's body at frame SF x SPEED (60 Hz), the FK at the origin facing -Z.
fn ya_pose(d: &Data, k: &Kit, clip: &str, sf: i64, speed: f32, pose: &mut Pose, jm: &mut [Mat4; NJ]) {
    let body = &d.bodies[&k.body];
    sample(&d.clips[clip], (sf as f32 * speed) / 60.0, 0, pose);
    pose_fk(pose, &Proportions::of(&d.rig, body), 0.0, 0.0, 0.0, 0.0, body.scale, body.hunch, jm);
}

/// What strikes in art.lisp's YA-TIP: the blade's tip (YA-WTIP), the right hand, or the pommel (MB-BLADE's kashira end).
#[derive(Clone, Copy)]
enum Striker {
    Tip,
    Hand,
    Pommel,
}

/// port: art.lisp YA-TIP — the farthest the striker reaches over MV's first window (radial for an arc, ahead for a capsule), and the
/// volume's end.
fn ya_tip(d: &Data, k: &Kit, mv: &Move, what: Striker) -> (f32, f32) {
    let (mut pose, mut jm): (Pose, [Mat4; NJ]) = ([0.0; POSE_N], [[0.0; 16]; NJ]);
    let hw = &mv.hits[0];
    let vol = hw.vols[0];
    let cap = vol[0] > 0.5;
    let clip = kit_move_clip(k, &mv.clip);
    let wlen = d.weapons[&k.weapon].len;
    let art = (hw.from..hw.to)
        .map(|sf| {
            ya_pose(d, k, clip, sf as i64, mv.clip_speed, &mut pose, &mut jm);
            let v = match what {
                Striker::Hand => joint_point(&jm[joint_index(&d.rig, "hand-r")], [0.0, 0.0, 0.0]),
                Striker::Pommel => joint_point(&jm[WEAPON_R], [0.0, 0.0, 0.285]),
                Striker::Tip => joint_point(&jm[WEAPON_R], [0.0, 0.0, -wlen]),
            };
            if cap { -v[2] } else { (v[0] * v[0] + v[2] * v[2]).sqrt() }
        })
        .fold(f32::NEG_INFINITY, f32::max);
    (art, if cap { vol[2] + vol[4] } else { vol[1] })
}

/// One form's reach rows: each within 0.15 m both ways, or short (never over) when ONE-SIDED; and at the frozen run's printed art / edge
/// (art.lisp's `~,2f`) to half a centimetre. WANT: (move, art, edge), the moves walked in this order.
fn ya_reach(d: &Data, form: &str, walked: &[&Move], want: &[(&str, f32, f32)], one_sided: &[&str], what: impl Fn(&str) -> Striker) {
    let k = kit(d, "yamamoto", form);
    let names: Vec<&str> = walked.iter().map(|m| duel_sim::kit::mv_name(m)).collect();
    assert_eq!(names, want.iter().map(|r| r.0).collect::<Vec<_>>(), "{form}: the moves walked");
    let mut bad = Vec::new();
    for (mv, &(n, wart, wedge)) in walked.iter().zip(want) {
        let (art, edge) = ya_tip(d, k, mv, what(n));
        let dd = art - edge;
        println!("yamamoto {form} {n} | {art:.2} | {edge:.2} | {dd:+.2}");
        if !(dd <= 0.15 && (dd >= -0.15 || one_sided.contains(&n))) {
            bad.push(format!("yamamoto {form} {n}: the volume ends {edge:.2} m, the art {art:.2} m"));
        }
        if (art - wart).abs() > 0.0051 || (edge - wedge).abs() > 0.0051 {
            bad.push(format!("yamamoto {form} {n}: art {art:.4} edge {edge:.4}, the frozen run printed {wart:.2} / {wedge:.2}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// DUEL_RUKIA_CORE §18: Rukia's absolute-zero J1-J5 (ru-z-j1..j5, J1-J3 installed 2026-12-19, J4 and J5 2026-12-20; the SA is reach-skipped, R29: the L2 tip frost carries the rest): the drawn sword tip within 0.15 m both ways of
/// the hit volume's end (the same rule as lines 99 / 100 for the other forms; `FORMS` has no Rukia, so this walks her by name).
#[test]
fn art_rukia_zero_j_reach() {
    let d = Data::embedded();
    let k = kit(&d, "rukia", "zero");
    let mut bad = Vec::new();
    for n in ["ru-z-j1", "ru-z-j2", "ru-z-j3", "ru-z-j4", "ru-z-j5"] {
        let mv = d.moves.iter().find(|m| m.clip == n).unwrap_or_else(|| panic!("no move plays {n}"));
        // the clip's root travels `slide` (0.3 m) and the sim slides the fighter the same, so the volume is measured from where he ends
        let (art, edge) = ya_tip(&d, k, mv, Striker::Tip);
        let art = art - mv.slide;
        println!("rukia zero {} {n} art {art:.4} edge {edge:.4} d {:+.4}", mv.name, art - edge);
        if (art - edge).abs() > 0.15 {
            bad.push(format!("rukia zero {}: the volume ends {edge:.2} m, the art {art:.2} m", mv.name));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// art.lisp lines 122-145: the Bankai's J links and swinging segments, within 0.15 m both ways; ONE-SIDED where a look carries the rest
/// (KYOKKO's lance, KYOKUJITSUJIN's void line, 西's burn, the garb's flame); HAND: AS2's grab and throw strike with the free hand.
/// KNOWN-OFF is empty (art K3).
#[test]
fn art_lisp_yamamoto_bankai_reach() {
    let d = Data::embedded();
    let k = kit(&d, "yamamoto", "bankai");
    let want: [(&str, f32, f32); 14] = [
        ("ya-e-j1", 1.52, 1.52),
        ("ya-e-j2", 1.59, 1.59),
        ("ya-e-j3", 1.71, 1.71),
        ("ya-e-j4", 1.52, 1.52),
        ("ya-e-n1a", 2.39, 4.90),
        ("ya-e-n1b", 1.91, 1.91),
        ("ya-e-n1c", 1.86, 5.20),
        ("ya-e-as1", 1.55, 1.60),
        ("ya-e-n2c", 1.94, 3.60),
        ("ya-e-as2", 1.60, 1.60),
        ("ya-e-as2b", 0.84, 2.00),
        ("ya-e-as4", 2.44, 2.40),
        ("ya-e-sa", 1.96, 2.00),
        ("ya-e-ns-strike", 1.52, 1.60),
    ];
    let walked: Vec<&Move> = want.iter().map(|r| kit_move(&d, k, r.0).unwrap_or_else(|| panic!("bankai {}", r.0))).collect();
    let one_sided = ["ya-e-n1a", "ya-e-n1c", "ya-e-n2c", "ya-e-as2b"];
    ya_reach(&d, "bankai", &walked, &want, &one_sided, |n| if n == "ya-e-as2" || n == "ya-e-as2b" { Striker::Hand } else { Striker::Tip });
}

/// art.lisp lines 270-292: the Shikai and 爆炎, every move with a hit window and a clip, by name: ±0.15 m both ways, ONE-SIDED where a
/// look carries the rest (NADEGIRI's seam, TAIMATSU's halo); TSUKABI (J3) strikes with the pommel, 爆炎's IKKOTSU with the fist.
#[test]
fn art_lisp_yamamoto_shikai_blaze_reach() {
    let d = Data::embedded();
    // the frozen run's tables (move, drawn tip, volume end), sorted by name as it walks them
    let base: [(&str, f32, f32); 15] = [
        ("ya-as-strike", 1.62, 1.60),
        ("ya-as1", 1.60, 1.60),
        ("ya-as2", 1.90, 2.00),
        ("ya-as3", 1.77, 1.80),
        ("ya-as3b", 1.91, 2.00),
        ("ya-as3c", 1.95, 2.40),
        ("ya-j1", 1.39, 1.40),
        ("ya-j2", 1.35, 1.40),
        ("ya-j3", 1.40, 1.40),
        ("ya-n2a", 2.41, 2.40),
        ("ya-n3a", 1.68, 1.60),
        ("ya-n3b", 1.65, 1.60),
        ("ya-n3c", 1.95, 2.40),
        ("ya-ns-strike", 1.62, 1.60),
        ("ya-sa", 1.45, 2.40),
    ];
    let blaze: [(&str, f32, f32); 19] = [
        ("ya-as-strike", 1.62, 1.60),
        ("ya-b-as1", 1.60, 1.60),
        ("ya-b-as2", 1.90, 2.00),
        ("ya-b-as3", 1.77, 1.80),
        ("ya-b-as3b", 1.91, 2.00),
        ("ya-b-as3c", 1.95, 2.40),
        ("ya-b-j1", 1.39, 1.40),
        ("ya-b-j2", 1.35, 1.40),
        ("ya-b-j3", 1.36, 1.40),
        ("ya-b-n2a", 2.41, 2.40),
        ("ya-b-n3a", 1.68, 1.60),
        ("ya-b-n3b", 1.65, 1.60),
        ("ya-b-n3c", 1.95, 2.40),
        ("ya-b-sa", 1.45, 3.20),
        ("ya-j1", 1.39, 1.40),
        ("ya-j2", 1.35, 1.40),
        ("ya-j3", 1.40, 1.40),
        ("ya-ns-strike", 1.62, 1.60),
        ("ya-sa", 1.45, 2.40),
    ];
    let one_sided = ["ya-n3c", "ya-as3c", "ya-sa", "ya-b-n3c", "ya-b-as3c", "ya-b-sa"];
    for (form, want) in [("base", &base[..]), ("blaze", &blaze[..])] {
        let k = kit(&d, "yamamoto", form);
        // the Lisp's walk: (kit-moves k)'s values with a window and a clip found, sorted by name (move_ix is)
        let walked: Vec<&Move> = k
            .move_ix
            .iter()
            .filter_map(|(_, i)| i.map(|i| &d.moves[i as usize]))
            .filter(|m| !m.hits.is_empty() && d.clips.contains_key(kit_move_clip(k, &m.clip)))
            .collect();
        ya_reach(&d, form, &walked, want, &one_sided, |n| match n {
            "ya-j3" => Striker::Pommel,
            "ya-b-j3" => Striker::Hand,
            _ => Striker::Tip,
        });
    }
}

/// art.lisp lines 255-266: every planted window of `*YA-PLANTS*` (tuning.json) opens and closes with the clip's grip on the planted spot,
/// within 0.1 m (the grip 0.76 m up; a :carried row only at its close; a move not in the Bankai is 爆炎's).
#[test]
fn art_lisp_yamamoto_plants() {
    let d = Data::embedded();
    let bk = kit(&d, "yamamoto", "bankai");
    let rows = d.tuning.get("*YA-PLANTS*").and_then(|v| v.as_array()).expect("tuning *YA-PLANTS*");
    let (mut pose, mut jm): (Pose, [Mat4; NJ]) = ([0.0; POSE_N], [[0.0; 16]; NJ]);
    let mut checked = 0;
    for r in rows {
        let r = r.as_array().unwrap();
        let n = r[0].as_str().unwrap();
        let (from, to) = (r[1].as_i64().unwrap(), r[2].as_i64().unwrap());
        let (ahead, right) = (r[3][0].as_f64().unwrap() as f32, r[3][1].as_f64().unwrap() as f32);
        let k = if kit_move(&d, bk, n).is_some() { bk } else { kit(&d, "yamamoto", "blaze") };
        let mv = kit_move(&d, k, n).unwrap_or_else(|| panic!("{n}"));
        for sf in if r.len() > 4 { vec![to] } else { vec![from, to] } {
            ya_pose(&d, k, kit_move_clip(k, &mv.clip), sf, mv.clip_speed, &mut pose, &mut jm);
            let v = joint_point(&jm[WEAPON_R], [0.0, 0.0, 0.0]);
            let off = ((v[0] - right).powi(2) + (v[1] - 0.76).powi(2) + (v[2] + ahead).powi(2)).sqrt();
            println!("{n} f{sf} the grip on the planted spot: {off:.2} m off");
            assert!(off <= 0.1, "{n} f{sf}: the grip {off:.2} m off the planted spot");
            checked += 1;
        }
    }
    assert_eq!(checked, 8, "the frozen run's eight rows");
}

/// triangle.lisp lines 120, 121, 122, 124: FIGHTER-STANCE-CLIP by SP pointer; with no :stances, the kit's :stance.
#[test]
fn triangle_lisp_stance_clips() {
    let d = Data::embedded();
    let k = kit(&d, "ichigo", "base");
    assert_eq!(fighter_stance_clip(k, 1), "ic-st-heavy");
    assert_eq!(fighter_stance_clip(k, 2), "ic-tsuki");
    assert_eq!(fighter_stance_clip(k, 3), "ic-st-rush");
    let mut bare = k.clone();
    bare.core.stances.clear();
    assert_eq!(fighter_stance_clip(&bare, 3), k.stance);
}

/// port: duel/lisp/kit.lisp CORE-MOVE-NAMES — :also, every route's segments (+ a wave's :kikon-strike), the segment SAs, the SA.
fn core_move_names(d: &Data, core: &duel_data::Core) -> Vec<String> {
    let mut v: Vec<String> = core.also.clone().unwrap_or_default();
    for n in core_routes(core) {
        for m in core_segments(d, &n) {
            let ks = find_move(d, &m).and_then(|x| x.params.kikon_strike.clone());
            v.push(m);
            v.extend(ks);
        }
    }
    v.extend(core_segment_sas(d, core));
    v.push(core.sa.clone());
    v
}

/// triangle.lisp lines 155, 156 (DEFCLIP-MIRROR: key 3's right / left channels swapped, the chest's twist and the root's yaw
/// negated) and 167 (KESSA's core moves play no Shikai clip).
#[test]
fn triangle_lisp_mirror_and_kessa_clips() {
    let d = Data::embedded();
    let (a, b) = (&d.clips["ic-k-xa"], &d.clips["ic-k-xb"]);
    // line 155
    assert!(a.times.len() == b.times.len() && a.dur == b.dur);
    // line 156 (key 3: (* 3 +pose-n+))
    let (pa, pb) = (&a.poses[3], &b.poses[3]);
    assert!(pb[3 * 6] == pa[3 * 11] && pb[3 * 11 + 2] == pa[3 * 6 + 2] && pb[3 * 2 + 1] == -pa[3 * 2 + 1] && pb[63 + 3] == -pa[63 + 3]);
    // line 167
    let k = kit(&d, "ichigo", "kessa");
    let names = core_move_names(&d, &k.core);
    assert!(!names.is_empty());
    for n in &names {
        let c = &kit_move(&d, k, n).unwrap_or_else(|| panic!("kessa: no move {n}")).clip;
        assert!(c.is_empty() || c.contains("ic-k-") || c == "ic-tsuki", "kessa {n} plays {c}");
    }
}

/// port: duel/lisp/kit.lisp KIT-CLIPS — every clip the form uses: stance, intro / win, entry, run, :look-clips', its moves' (both
/// clips) through :clip-map.
fn kit_clips(d: &Data, k: &Kit) -> Vec<String> {
    let mut v: Vec<String> = vec![k.stance.clone(), k.intro.clone(), k.win.clone()];
    v.extend(k.enter_clips.iter().cloned());
    v.extend(k.run_clips.iter().cloned());
    v.extend(k.look_clips.values().cloned());
    for id in &k.moves {
        let mv = d.moves.iter().find(|m| &m.id == id).unwrap_or_else(|| panic!("no move {id}"));
        v.push(kit_move_clip(k, &mv.clip).to_string());
        v.extend(mv.clip2.as_deref().map(|c| kit_move_clip(k, c).to_string()));
    }
    v.retain(|c| !c.is_empty());
    v
}

/// core.lisp *CLIPS-5* (line 670): its keywords, read off the frozen test file into tests/fixtures/clips-5.txt (M6-R4).
fn clips_5() -> std::collections::BTreeSet<String> {
    include_str!("fixtures/clips-5.txt").lines().filter(|l| !l.starts_with('#')).map(String::from).collect()
}

/// core.lisp lines 185, 186 (MV-CLIP-SPEED), 738 (the clip names are exactly *CLIPS-5*), 740 (KIT-WEAPON), 746 (KIT-BLADE),
/// 747 (MV-BLEND).
#[test]
fn core_lisp_clip_reads() {
    let d = Data::embedded();
    let near = |a: f32, b: f32| (a - b).abs() < 1e-3; // core.lisp ~=
    let mv = |c, f, n| kit_move(&d, kit(&d, c, f), n).unwrap_or_else(|| panic!("no move {n}"));
    // lines 185, 186
    assert!(near(mv("kenpachi", "nozarashi", "ke-s-j1").clip_speed, 1.0));
    assert!(near(mv("kenpachi", "base", "ke-j1").clip_speed, 1.0));
    // line 738
    let mut used: std::collections::BTreeSet<String> = FORMS.iter().flat_map(|(c, f)| kit_clips(&d, kit(&d, c, f))).collect();
    let hb = kit(&d, "hisagi", "base");
    for m in [
        "ic-c-xa", "ic-c-xb", "hs-modoshi", "hs-k2s", "hs-r-kubikake", "hs-b-unwind", "hs-r-sp2c", "hs-b-sp1", "hs-r-l", "hs-r-sp1",
        "hs-b-l", "hs-r-k1", "hs-b-k1", "hs-r-k2s", "hs-r-k3",
    ] {
        let x = find_move(&d, m).unwrap_or_else(|| panic!("no move {m}"));
        used.extend(x.clip2.clone());
        used.insert(kit_move_clip(hb, &x.clip).to_string());
    }
    let c5 = clips_5();
    assert!(c5.len() > 100, "{} clips read off *CLIPS-5*", c5.len());
    let extra: Vec<_> = used.difference(&c5).collect();
    let unused: Vec<_> = c5.difference(&used).collect();
    assert!(extra.is_empty() && unused.is_empty(), "clips not in §5: {extra:?}, §5 clips unused: {unused:?}");
    // line 740
    let weapons: Vec<&str> = FORMS.iter().map(|(c, f)| kit(&d, c, f).weapon.as_str()).collect();
    assert_eq!(weapons, ["ken-katana", "nozarashi", "ke-broken", "ke-broken", "zangetsu-long", "tensa", "kazeshini", "kazeshini", "kazeshini"]);
    // line 746
    assert!(kit(&d, "kenpachi", "base").blade.is_none());
    // line 747
    assert!(near(find_move(&d, "ke-stance").expect("ke-stance").blend, 6.0));
}

/// ken.lisp line 52: J1 played at 6/9 (authored strike 6, hit frame 9), AS1 at 0.75, J2 at its own 1.
#[test]
fn ken_lisp_clip_speeds() {
    let d = Data::embedded();
    let k = kit(&d, "kenpachi", "base");
    let m = |n| kit_move(&d, k, n).unwrap_or_else(|| panic!("no move {n}"));
    assert!((m("ke-z-j1").clip_speed - 6.0f32 / 9.0).abs() < 1e-6 && (m("ke-z-as1").clip_speed - 0.75).abs() < 1e-6 && m("ke-z-j2").clip_speed == 1.0);
}

// ---------------------------------------------------------------- hisagi.lisp's look checks (lines 746-937, M4a Task 12b)
// The Lisp reads hisagi-art.lisp's raw tables (*HS-LETOUT*, *HS-LASHES*, *HS-BK-CHAINS*, *HS-WAVES*, *HS-KB-GRIPS* / -REELS / -WRAPS,
// *HS-FOE-PATHS*, *HS-STRIKE-REACH*), here off tuning.json as extracted; its `m` there is FIND-MOVE (line 381) and MV-CLIP the move's
// own clip name. No FK: the drawn end is the tables' farthest (the FK reach is art.lisp's, `art_lisp_reach_matches_the_art`). The
// angles mix rationals, single-floats and the double `pi` in the Lisp: f64 here.

use duel_data::tuning::Value;
use std::f64::consts::PI;

/// A raw hisagi-art.lisp table (tuning.json), its rows.
fn hs_table<'d>(d: &'d Data, k: &str) -> &'d [Value] {
    d.tuning.get(k).and_then(Value::as_array).unwrap_or_else(|| panic!("tuning {k}"))
}
fn fnum(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("a number: {v}"))
}
fn rows_of<'d>(t: &'d [Value], c: &str) -> impl Iterator<Item = &'d [Value]> + 'd {
    let c = c.to_string();
    t.iter().map(|r| r.as_array().unwrap().as_slice()).filter(move |r| r[0].as_str() == Some(c.as_str()))
}
/// `(cdr (assoc c table))` as integers (None: no row, or a non-integer).
fn int_row(t: &[Value], c: &str) -> Option<Vec<i64>> {
    rows_of(t, c).next().map(|r| r[1..].iter().map(|v| v.as_i64().expect("an integer")).collect())
}
/// `(round (* 60 x))`: single-float, CL ROUND (half to even).
fn frames(x: f32) -> i32 {
    (60.0f32 * x).round_ties_even() as i32
}
fn mark_s(d: &Data, c: &str) -> f32 {
    *d.clips[c].marks.get("s").unwrap_or_else(|| panic!("{c}: no :s mark"))
}
/// core.lisp `~=`.
fn near3(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-3
}
/// CL `(mod x 360)`.
fn wrap180(x: f64) -> f64 {
    (x + 180.0).rem_euclid(360.0) - 180.0
}
/// An arc volume's half angle, degrees (`(/ (* (aref vol 2) 180) pi)`).
fn half_deg(v: &[f32; 6]) -> f64 {
    v[2] as f64 * 180.0 / PI
}
/// A let-out row's az swept from f1 to f2 (`(+ (second az) (* (/ (- f f1) (- f2 f1)) (- (third az) (second az))))`; a number: itself).
fn swept(az: &Value, f: f64, f1: f64, f2: f64) -> f64 {
    match az.as_array() {
        Some(a) => fnum(&a[1]) + (f - f1) / (f2 - f1) * (fnum(&a[2]) - fnum(&a[1])),
        None => fnum(az),
    }
}

/// port: hisagi.lisp line 746's LASH-END — the farthest lash end of CLIP's `*hs-lashes*` rows at clip frame F (None: none out; CAP:
/// along his facing), and the widest rank's |az| (deg).
fn lash_end(lashes: &[Value], clip: &str, f: f64, cap: bool) -> (Option<f64>, f64) {
    let (mut best, mut wide): (Option<f64>, f64) = (None, 0.0);
    for x in rows_of(lashes, clip) {
        let (mask, ds) = (x[1].as_i64().unwrap(), fnum(&x[2]));
        let keys: Vec<&[Value]> = x[6..].iter().map(|k| k.as_array().unwrap().as_slice()).collect();
        for k in 0..mask.count_ones() {
            let ff = f - k as f64 * ds;
            if !(fnum(&keys[0][0]) <= ff && ff <= fnum(&keys[keys.len() - 1][0])) {
                continue;
            }
            let i = keys.iter().position(|y| fnum(&y[0]) > ff);
            let ai = i.map_or(keys.len() - 1, |i| i.max(1) - 1);
            let (a, b) = (keys[ai], i.map_or(keys[ai], |i| keys[i]));
            let same = i.is_none() || ai == i.unwrap();
            let x = if same { 0.0 } else { (ff - fnum(&a[0])) / (fnum(&b[0]) - fnum(&a[0])) };
            let u = if fnum(&b[0]) - fnum(&a[0]) >= 4.0 { x * x * (3.0 - 2.0 * x) } else { x };
            let r = fnum(&a[1]) + u * (fnum(&b[1]) - fnum(&a[1]));
            let a0 = fnum(&a[3]) + k as f64 * fnum(&a[4]);
            let a1 = fnum(&b[3]) + k as f64 * fnum(&b[4]);
            let az = a0 + u * wrap180(a1 - a0);
            let dd = if cap { r * (az * PI / 180.0).cos() } else { r };
            best = Some(best.map_or(dd, |b: f64| b.max(dd)));
            wide = wide.max(wrap180(az).abs());
        }
    }
    (best, wide)
}

/// hisagi.lisp line 764's BK-MOVES.
const HS_BK_MOVES: [&str; 47] = [
    "hs-r-j1", "hs-r-l", "hs-r-sp1", "hs-r-sp2", "hs-r-kubikake", "hs-r-k1", "hs-r-k2s", "hs-r-k3", "hs-r-k2", "hs-r-k3g", "hs-r-j2", "hs-r-na3",
    "hs-r-na4", "hs-r-j3", "hs-r-j2s", "hs-r-j3g", "hs-r-sa", "hs-r-sa-g", "hs-r-n1a", "hs-r-n1b", "hs-r-n1c", "hs-r-as1", "hs-r-n2a", "hs-r-n2b",
    "hs-r-n2c", "hs-r-as2", "hs-r-as2b", "hs-r-as3", "hs-b-j2", "hs-b-k1", "hs-b-k2", "hs-b-k3", "hs-b-sp1", "hs-b-l", "hs-b-sp2", "hs-b-sj",
    "hs-k1", "hs-j2k", "hs-j3k", "hs-n2a", "hs-n2b", "hs-n2c", "hs-as2", "hs-as2b", "hs-b-n1c", "hs-b-n2a", "hs-b-n2b",
];
/// The rest of BK-MOVES (lines 775-776).
const HS_BK_MOVES_2: [&str; 3] = ["hs-b-as2", "hs-b-as2b", "hs-b-as3b"];

/// hisagi.lisp lines 786 (§28.19: a wave bends only chains its clip lashes, its kind 1-3, its frames inside the clip), 795 (J2's two
/// crescents out on every hit frame, inside the arc, crossing), 809 (§28.15 / §28.21: the J / SA copies at speed 1 on their S and
/// length, every lash rank inside the arc), 817 (BK-MOVES on their own clips, no stand-in) and 830 (the drawn end of every BK-MOVE's
/// windows within 0.15 m of the volume's far edge, the first window's on `*hs-strike-reach*`).
#[test]
fn hisagi_lisp_drawn_reach() {
    let d = Data::embedded();
    let fm = |n: &str| find_move(&d, n).unwrap_or_else(|| panic!("unknown move {n}"));
    let (letout, lashes, chains) = (hs_table(&d, "*HS-LETOUT*"), hs_table(&d, "*HS-LASHES*"), hs_table(&d, "*HS-BK-CHAINS*"));
    let strike = hs_table(&d, "*HS-STRIKE-REACH*");
    // line 786
    let waves = hs_table(&d, "*HS-WAVES*");
    assert!(!waves.is_empty());
    for w in waves {
        let w = w.as_array().unwrap();
        let c = w[0].as_str().unwrap();
        let (mask, kind) = (w[1].as_i64().unwrap(), w[2].as_i64().unwrap());
        let lashed = rows_of(lashes, c).fold(0, |o, r| o | r[1].as_i64().unwrap());
        let fs: Vec<f64> = w[3..7].iter().map(fnum).collect();
        let end = frames(d.clips[c].dur) as f64;
        assert!(
            mask == mask & lashed && (1..=3).contains(&kind) && 0.0 <= fs[0] && fs.windows(2).all(|p| p[0] <= p[1]) && fs[3] <= end,
            "§28.19 wave {c}: mask {mask} not lashed ({lashed}), kind {kind} or frames {fs:?} off ({end})"
        );
    }
    // line 795
    {
        let hw = &fm("hs-r-j2").hits[0];
        let half = half_deg(&hw.vols[0]);
        let rows: Vec<&[Value]> = rows_of(letout, "hs-k-kaeshi").collect();
        let az_at = |r: &[Value], f: f64| swept(&r[8], f, fnum(&r[3]), fnum(&r[4]));
        let (from, last) = (hw.from as f64, (hw.to - 1) as f64);
        assert_eq!(rows.len(), 2, "J2's crescents");
        for r in &rows {
            assert!(r[8].is_array() && r[7].is_array() && fnum(&r[3]) <= from && fnum(&r[4]) >= last);
            assert!((hw.from..hw.to).all(|f| az_at(r, f as f64).abs() <= half), "§28.19 J2's crescents outside +-{half:.1}");
        }
        assert!(az_at(rows[0], from) * az_at(rows[1], from) < 0.0, "J2's crescents not on opposite sides at its first");
        assert!(az_at(rows[0], from) * az_at(rows[0], last) < 0.0, "J2's crescent not crossing");
    }
    // line 809
    for n in ["hs-r-na3", "hs-r-na4", "hs-r-j2", "hs-r-j3", "hs-r-sa-g", "hs-r-j2s", "hs-r-j3g"] {
        let mv = fm(n);
        let (cl, hw) = (mv.clip.as_str(), &mv.hits[0]);
        let half = half_deg(&hw.vols[0]);
        println!("§28.15 {n} ({cl}): {} lash rows", rows_of(lashes, cl).count()); // (J2's crescents are let-outs: none, as the Lisp's)
        let wide = (hw.from..hw.to).map(|f| lash_end(lashes, cl, f as f64, false).1).fold(0.0, f64::max);
        assert!(
            near3(mv.clip_speed as f64, 1.0) && mv.s == frames(mark_s(&d, cl)) && mv.s + mv.a + mv.r == frames(d.clips[cl].dur) && wide <= half,
            "§28.15 {n} ({cl}): speed {:.2}, off its S / length, or a lash at {wide:.1} outside +-{half:.1}",
            mv.clip_speed
        );
    }
    // lines 817, 830
    let stand_ins = d.tuning.get("*HS-R-CLIP-STAND-INS*").and_then(Value::as_array).map_or(&[][..], |a| a.as_slice());
    let mut windows = 0;
    let mut bad = Vec::new();
    for n in HS_BK_MOVES.iter().chain(HS_BK_MOVES_2.iter()) {
        let mv = fm(n);
        let clip = mv.clip.as_str();
        // line 817: (getf *hs-r-clip-stand-ins* clip)
        assert!(!stand_ins.chunks(2).any(|p| p[0].as_str() == Some(clip) && p.get(1).is_some_and(|v| !v.is_null())), "{n}: a stand-in {clip}");
        let own = rows_of(lashes, n).next().is_some();
        let lc = if own { *n } else { clip };
        let sr = if own { None } else { rows_of(strike, clip).next().map(|r| fnum(&r[2])) };
        for (wi, hw) in mv.hits.iter().enumerate().filter(|(_, hw)| !hw.vols.is_empty()) {
            let vol = hw.vols[0];
            let cap = vol[0] > 0.5;
            let edge = if cap { vol[2] + vol[4] } else { vol[1] } as f64;
            let sp = mv.clip_speed;
            let (c0, c1) = ((sp * hw.from as f32) as f64, (sp * (hw.to - 1) as f32) as f64);
            let ends = rows_of(letout, clip)
                .filter(|r| fnum(&r[3]) <= c0 && fnum(&r[4]) >= c1)
                .map(|r| fnum(&r[6]))
                .chain(rows_of(chains, clip).filter(|r| fnum(&r[3]) <= c1 && fnum(&r[5]) > c0).map(|r| fnum(&r[7])))
                .chain((hw.from..hw.to).filter_map(|f| lash_end(lashes, lc, (sp * f as f32) as f64, cap).0));
            let art = ends.reduce(f64::max);
            windows += 1;
            let ok = art.is_some_and(|a| (a - edge).abs() <= 0.15 && (sr.is_none() || wi > 0 || near3(sr.unwrap(), a)));
            if !ok {
                bad.push(format!("{n} {clip} (window {wi}): the volume ends {edge:.2} m, the drawn end {art:?}, the table {sr:?}"));
            }
        }
    }
    println!("hisagi_lisp_drawn_reach: {windows} windows");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// hisagi.lisp lines 836 (A3: no stand-in clip left), 839 (L SAHARAI, L KOJO, SP2 KAIBAKU-GEKI at speed 1 on their S and length), 846
/// (KAIBAKU-GEKI's sweep inside its arc on every hit frame), 851 (KOJO's grip held from its S, let go before the pull), 866 (batch 2b:
/// the core bind's clips on their moves' frames), 875 (the hooks' let-outs out by S within their reel, held through the drag; MATOI's
/// wound from S), 888 (every let-out sweep inside its volume), 899 (every chain strike inside its arc), 903 / 909 (the 絞 stance's and
/// 絞首's haul grips), 907 (鉤刈's cinematic clips reeled at 6 m, each a let-out).
#[test]
fn hisagi_lisp_bind_clips() {
    let d = Data::embedded();
    let kn = Knobs::from(&d).unwrap();
    let fm = |n: &str| find_move(&d, n).unwrap_or_else(|| panic!("unknown move {n}"));
    let (letout, chains) = (hs_table(&d, "*HS-LETOUT*"), hs_table(&d, "*HS-BK-CHAINS*"));
    let (grips, reels, wraps) = (hs_table(&d, "*HS-KB-GRIPS*"), hs_table(&d, "*HS-KB-REELS*"), hs_table(&d, "*HS-KB-WRAPS*"));
    let on_s_len = |n: &str| {
        let mv = fm(n);
        let cl = mv.clip.as_str();
        near3(mv.clip_speed as f64, 1.0) && mv.s == frames(mark_s(&d, cl)) && mv.s + mv.a + mv.r == frames(d.clips[cl].dur)
    };
    // line 836
    assert!(d.tuning.get("*HS-R-CLIP-STAND-INS*").is_some_and(Value::is_null));
    // line 839
    for n in ["hs-r-l", "hs-b-l", "hs-b-sp2"] {
        assert!(on_s_len(n), "A3 {n} ({}): not on its S / length", fm(n).clip);
    }
    // line 846
    {
        let r = rows_of(letout, "hs-kb-kaibaku").find(|r| r[1].as_str() == Some("r")).expect("KAIBAKU's right let-out");
        let hw = &fm("hs-b-sp2").hits[0];
        let (f1, f2) = (fnum(&r[3]), fnum(&r[4]));
        assert!(
            (hw.from..hw.to).map(|f| f as f64).all(|f| f1 <= f && f < f2 && swept(&r[8], f, f1, f2).abs() <= half_deg(&hw.vols[0])),
            "A3 KAIBAKU-GEKI: its sweep leaves the arc"
        );
    }
    // line 851
    let kojo_pull_at = duel_data::tuning::knob::<i64>(&d.tuning, "*HS-KOJO-PULL-AT*").unwrap();
    let g = int_row(grips, "hs-kb-kojo").expect("KOJO's grip");
    assert!(g[0] == fm("hs-b-l").s as i64 && g[1] < kojo_pull_at);
    // line 866
    for n in ["hs-b-n1a", "hs-b-n1c", "hs-b-as1", "hs-b-n2a", "hs-b-n2b", "hs-b-as2", "hs-b-as2b", "hs-b-as3b"] {
        let mv = fm(n);
        assert!(on_s_len(n) && (n == "hs-b-as3b" || mv.s - mv.enter >= 14), "2b {n} ({}): not on its S / length", mv.clip);
    }
    // line 875
    for n in ["hs-b-n1a", "hs-b-as1", "hs-b-n2a"] {
        let mv = fm(n);
        let (cl, hw) = (mv.clip.as_str(), &mv.hits[0]);
        let row = rows_of(letout, cl).next().expect("a let-out");
        let reel = rows_of(reels, cl).next().map(|r| fnum(&r[1]));
        let (f0, f1, f2, r) = (fnum(&row[2]), fnum(&row[3]), fnum(&row[4]), fnum(&row[6]));
        let ok = reel.is_some_and(|reel| {
            near3(r, reel)
                && f0 < mv.s as f64
                && f1 <= hw.from as f64
                && f2 >= hw.to as f64
                && if hw.seg.is_some() {
                    near3(reel, kn.hs_b_hook_reach as f64) && mv.on_land.as_deref() == Some("HS-B-HOOK") && f2 >= (hw.from + 8) as f64
                } else {
                    let vol = hw.vols[0];
                    near3(reel, (vol[2] + vol[4]) as f64)
                        && mv.on_land.as_deref() == Some("HS-B-DRAG")
                        && int_row(wraps, cl) == Some(vec![mv.s as i64, row[4].as_i64().expect("an integer f2")])
                }
        });
        assert!(ok, "2b {n} ({cl}): its reel {reel:?}, let-out {row:?}");
    }
    // line 888
    for n in ["hs-b-n1c", "hs-b-n2a", "hs-b-as3b"] {
        let mv = fm(n);
        let (hw, vol) = (&mv.hits[0], mv.hits[0].vols[0]);
        let cap = vol[0] > 0.5;
        let rows: Vec<&[Value]> = rows_of(letout, &mv.clip).collect();
        assert!(!rows.is_empty(), "{n}: no let-out (vacuous)");
        for row in rows {
            let (f1, f2, r) = (fnum(&row[3]), fnum(&row[4]), fnum(&row[6]));
            assert!(
                (hw.from..hw.to).all(|f| {
                    let a = swept(&row[8], f as f64, f1, f2) * (PI / 180.0);
                    if cap { (r * a.sin()).abs() <= vol[4] as f64 } else { a.abs() <= vol[2] as f64 }
                }),
                "2b {n}: a let-out's sweep leaves its volume"
            );
        }
    }
    // line 899
    for n in ["hs-b-n2b", "hs-b-as2", "hs-b-as2b", "hs-b-as3b"] {
        let mv = fm(n);
        let (hw, vol) = (&mv.hits[0], mv.hits[0].vols[0]);
        let rows: Vec<&[Value]> = rows_of(chains, &mv.clip).collect();
        assert!(!rows.is_empty(), "{n}: no chain strike (vacuous)");
        for row in rows {
            let (f1, f2, az0, az1) = (fnum(&row[3]), fnum(&row[4]), fnum(&row[9]), fnum(&row[10]));
            assert!(
                (hw.from..hw.to).all(|f| ((az0 + f64::min(1.0, (f as f64 - f1) / f64::max(1.0, f2 - f1)) * (az1 - az0)) * (PI / 180.0)).abs()
                    <= vol[2] as f64),
                "2b {n}: a chain strike leaves its arc"
            );
        }
    }
    // line 903
    assert_eq!(int_row(grips, "hs-kb-st-shibori"), Some(vec![0, 0, 2]));
    // line 907
    for c in ["hs-cine-kg-haul", "hs-cine-kg-cuts", "hs-cine-kg-strain", "hs-cine-kg-rip"] {
        assert!(rows_of(reels, c).next().is_some_and(|r| near3(6.0, fnum(&r[1]))) && rows_of(letout, c).next().is_some(), "{c}");
    }
    // line 909
    assert_eq!(int_row(grips, "hs-cine-ks-haul"), Some(vec![9999, 0, 2]));
}

/// hisagi.lisp lines 923 (A1: K1 NAGI's let-out on the charged copy's arc edge within 0.15 m at x1.0 and x1.6, its sweep's bearing
/// inside +- *HS-K1-ARC* / 2 on every hit frame) and 930 (K2, K2J, K3 and AS1 placed on the victim: every hit frame on a path segment
/// held at the victim's code, 6 / AS1's 12, its points known codes).
#[test]
fn hisagi_lisp_k_string_clips() {
    let d = Data::embedded();
    let kn = Knobs::from(&d).unwrap();
    let fm = |n: &str| find_move(&d, n).unwrap_or_else(|| panic!("unknown move {n}"));
    let letout = hs_table(&d, "*HS-LETOUT*");
    // line 923
    let row = rows_of(letout, "hs-s-nagi").find(|r| r[1].as_str() == Some("l")).expect("NAGI's left let-out");
    let (f0, f1, f2, r) = (fnum(&row[2]), fnum(&row[3]), fnum(&row[4]), fnum(&row[6]));
    let az: Vec<f64> = row[8].as_array().expect("NAGI's az").iter().map(fnum).collect();
    let bearing = |f: f64| {
        if f < f1 {
            az[0] + (f - f0) / (f1 - f0) * (az[1] - az[0])
        } else if f < f2 {
            az[1] + (f - f1) / (f2 - f1) * (az[2] - az[1])
        } else {
            az[2]
        }
    };
    assert!(kn.hs_charge_max >= 60);
    for n in [0i64, 60] {
        // HS-SCALED: K1 itself at 0, its copy n (`var/hs-k1-scaled/hs-k1#n`, as duel_sim::hisagi::hooks::scaled finds it)
        let id = format!("var/hs-k1-scaled/hs-k1#{n}");
        let mv = if n == 0 { fm("hs-k1") } else { d.moves.iter().find(|x| x.id == id).unwrap_or_else(|| panic!("no {id}")) };
        let hw = &mv.hits[0];
        let edge = hw.vols[0][1] as f64;
        let art = r * duel_sim::hisagi::state::charge_scale(&kn, n) as f64;
        assert!(
            mv.clip == "hs-s-nagi"
                && (art - edge).abs() <= 0.15
                && (hw.from..hw.to).map(|f| f as f64).all(|f| f1 <= f && f <= f2 && bearing(f).abs() <= kn.hs_k1_arc as f64 / 2.0),
            "A1 K1 charge {n}: the arc ends {edge:.2}, the sweep at {art:.2}"
        );
    }
    // line 930
    let paths = hs_table(&d, "*HS-FOE-PATHS*");
    for n in ["hs-k2", "hs-k2j", "hs-k3", "hs-as1"] {
        let mv = fm(n);
        let path: Vec<Vec<i64>> = rows_of(paths, &mv.clip)
            .next()
            .map(|r| r[1..].iter().map(|g| g.as_array().unwrap().iter().map(|v| v.as_i64().unwrap()).collect()).collect())
            .unwrap_or_default();
        let on = if n == "hs-as1" { 12 } else { 6 };
        let ok = !path.is_empty()
            && mv.hits.iter().all(|hw| hw.seg.is_some())
            && mv.clip_speed == 1.0
            && path.iter().all(|g| [g[2], g[3]].iter().all(|c| [0, 6, 7, 8, 9, 10, 12].contains(c)) && [1, 3, 4, 5].contains(&g[4]))
            && mv.hits.iter().all(|hw| {
                (hw.from as i64..hw.to as i64).all(|f| path.iter().find(|g| g[0] <= f && f < g[1]).is_some_and(|g| g[2] == on && g[3] == on))
            });
        assert!(ok, "A1 {n} ({}): not on the victim on its hit frames", mv.clip);
    }
}

// ---------------------------------------------------------------- art.lisp's Yamamoto look checks (M4b Task 6)

/// Kit K's move N posed at move frame SF (its clip through :clip-map, at its clip speed): YA-POSE.
fn ya_move_pose(d: &Data, k: &Kit, n: &str, sf: i64, pose: &mut Pose, jm: &mut [Mat4; NJ]) -> &'static str {
    let mv = kit_move(d, k, n).unwrap_or_else(|| panic!("{} {n}", k.form));
    ya_pose(d, k, kit_move_clip(k, &mv.clip), sf, mv.clip_speed, pose, jm);
    ""
}

/// art.lisp's YA-WTIP: kit K's blade tip (its :weapon's length down :weapon-r).
fn ya_wtip(d: &Data, k: &Kit, jm: &[Mat4; NJ]) -> [f32; 3] {
    joint_point(&jm[WEAPON_R], [0.0, 0.0, -d.weapons[&k.weapon].len])
}

/// The tip of kit K's move N at SF as art.lisp prints it: (x right, y up, ahead = -z).
fn ya_tip_at(d: &Data, k: &Kit, n: &str, sf: i64) -> [f32; 3] {
    let (mut pose, mut jm): (Pose, [Mat4; NJ]) = ([0.0; POSE_N], [[0.0; 16]; NJ]);
    ya_move_pose(d, k, n, sf, &mut pose, &mut jm);
    let v = ya_wtip(d, k, &jm);
    [v[0], v[1], -v[2]]
}

fn dist3(p: [f32; 3], q: [f32; 3]) -> f32 {
    ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt()
}

/// CL ROUND of 60 x a clip time (single-float, half to even).
fn clip_frames(t: f32) -> i64 {
    (60.0 * t).round_ties_even() as i64
}

/// art.lisp's clip-frame check: the move plays its clip at x1 with S, S + A (when REQUIRE_A or R > 0) and the end on the clip's marks.
fn clip_on_move(d: &Data, k: &Kit, n: &str, require_a: bool) -> bool {
    let mv = kit_move(d, k, n).unwrap_or_else(|| panic!("{} {n}", k.form));
    let c = &d.clips[kit_move_clip(k, &mv.clip)];
    let (s, a, r) = (mv.s as i64, mv.a as i64, mv.r as i64);
    mv.clip_speed == 1.0
        && s == clip_frames(c.marks["s"])
        && s + a + r == clip_frames(c.dur)
        && (if require_a { s + a == clip_frames(c.marks["a"]) } else { r == 0 || s + a == clip_frames(c.marks["a"]) })
}

/// art.lisp lines 146-163: 西's flame edge (YA-FLAME-OUT!, the striking point ADD further out) over the hit frames of every charged swing
/// at its level against the charged copy's volume end, within 0.15 m; AS2a strikes with the hand.
#[test]
fn art_lisp_yamamoto_flame_edge() {
    let d = Data::embedded();
    let sk = Knobs::from(&d).unwrap();
    let yk = duel_look::draw::yama::Knobs::new(&d);
    let k = kit(&d, "yamamoto", "bankai");
    let (mut pose, mut jm): (Pose, [Mat4; NJ]) = ([0.0; POSE_N], [[0.0; 16]; NJ]);
    let mut specs: Vec<(&str, i64)> = yk.reach_moves.iter().filter(|n| **n != "ya-e-as2b").flat_map(|n| [(*n, 1), (*n, 2)]).collect();
    specs.extend([("ya-e-sa-c1", 1), ("ya-e-sa-c2", 2), ("ya-e-n2c", 2)]);
    assert_eq!(specs.len(), 13, "the Lisp's 13 swings");
    let mut bad = Vec::new();
    for (n, lv) in specs {
        let mv = duel_sim::yama::state::reach_copy(&d, &sk, n, lv).or_else(|| kit_move(&d, k, n)).unwrap_or_else(|| panic!("{n}"));
        let add = yk.charge_reach[(lv - 1) as usize];
        let hw = &mv.hits[0];
        let vol = hw.vols[0];
        let cap = vol[0] > 0.5;
        let edge = if cap { vol[2] + vol[4] } else { vol[1] };
        let clip = kit_move_clip(k, &mv.clip);
        let art = (hw.from..hw.to)
            .map(|sf| {
                ya_pose(&d, k, clip, sf as i64, mv.clip_speed, &mut pose, &mut jm);
                let v = if n == "ya-e-as2" { joint_point(&jm[joint_index(&d.rig, "hand-r")], [0.0; 3]) } else { ya_wtip(&d, k, &jm) };
                let o = duel_look::draw::yama::bankai::flame_out(v, add);
                if cap { -o[2] } else { (o[0] * o[0] + o[2] * o[2]).sqrt() }
            })
            .fold(f32::NEG_INFINITY, f32::max);
        println!("yamamoto bankai 西 flame edge {n} {lv} | {art:.2} | {edge:.2} | {:+.2}", art - edge);
        if (art - edge).abs() > 0.15 {
            bad.push(format!("{n} {lv}: the flame edge {art:.2}, the volume {edge:.2}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The cast predicates on (x right, y up, ahead).
type Cast = fn(f32, f32, f32) -> bool;

/// art.lisp lines 164-187: the Bankai's cast checks (the blade's tip or a hand on a named frame).
#[test]
fn art_lisp_yamamoto_bankai_casts() {
    let d = Data::embedded();
    let k = kit(&d, "yamamoto", "bankai");
    let plaza: Cast = |_, y, a| (-0.2..=0.05).contains(&y) && (0.4..=1.2).contains(&a);
    let rows: [(&str, i64, &str, Cast); 11] = [
        ("ya-e-n3a", 22, "tip", plaza),
        ("ya-e-n3b", 16, "tip", plaza),
        ("ya-e-n3c", 18, "tip", |x, y, _| y >= 2.2 && x < 0.0),
        ("ya-e-as3", 10, "tip", plaza),
        ("ya-e-as3b", 10, "hand", |_, y, a| y <= 0.9 && a >= 0.5),
        ("ya-e-as3c", 12, "tip", |_, y, _| y <= 0.6),
        ("ya-e-n2a", 16, "hand", |x, _, _| x >= 0.6),
        ("ya-e-n2a", 16, "hand-l", |x, _, _| x <= -0.6),
        ("ya-e-n2a", 26, "hand", |x, _, _| x >= 0.6),
        ("ya-e-n2b", 14, "hand", |x, y, _| x >= 0.5 && y <= 1.2),
        ("ya-e-as2b", 12, "hand", |_, y, _| y >= 1.7),
    ];
    let (mut pose, mut jm): (Pose, [Mat4; NJ]) = ([0.0; POSE_N], [[0.0; 16]; NJ]);
    let mut bad = Vec::new();
    for (n, sf, what, test) in rows {
        ya_move_pose(&d, k, n, sf, &mut pose, &mut jm);
        let v = match what {
            "tip" => ya_wtip(&d, k, &jm),
            "hand" => joint_point(&jm[joint_index(&d.rig, "hand-r")], [0.0; 3]),
            _ => joint_point(&jm[joint_index(&d.rig, "hand-l")], [0.0; 3]),
        };
        let ok = test(v[0], v[1], -v[2]);
        println!("{} {n} f{sf} {what} | {:.2} {:.2} {:.2}", if ok { "ok " } else { "OFF" }, v[0], v[1], -v[2]);
        if !ok {
            bad.push(format!("{n} f{sf} {what}"));
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

/// art.lisp lines 188-208: NSc's low sweep cuts the tower +YA-TOWER-AHEAD+ ahead at its break on +YA-TOWER-CUT+ (both levels' rings: the
/// tip past the near side, inside the ring, at the break's height +- 0.25 m; right of the ring the frame before, left of it the frame
/// after); the tower's heights (the look's +YA-TOWER-H+ / -L2+ and %YA-TOWER-HGT) equal YA-TOWER-HEIGHT's.
#[test]
fn art_lisp_yamamoto_nsc_cut() {
    use duel_look::draw::yama::bankai::{tower_hgt, CONE_R1, CONE_R2, CONE_SC1, CONE_SC2, TOWER_CUT};
    let d = Data::embedded();
    let sk = Knobs::from(&d).unwrap();
    let yk = duel_look::draw::yama::Knobs::new(&d);
    let k = kit(&d, "yamamoto", "bankai");
    let mv = kit_move(&d, k, "ya-e-n3c").unwrap();
    let tip = |sf: i64| ya_tip_at(&d, k, "ya-e-n3c", sf);
    assert!(TOWER_CUT < mv.s as i64, "the cut before S");
    for (r0, sc, h, n) in [(CONE_R1, CONE_SC1, yk.tower_h, 1), (CONE_R2, CONE_SC2, yk.tower_l2 * yk.tower_h, 2)] {
        let sim = duel_sim::yama::state::tower_height(&sk, n, 0);
        assert!((h - sim).abs() <= 1e-5 * sim && tower_hgt(&yk, n, 0) == sim, "level {n}: the look's height {h} against YA-TOWER-HEIGHT {sim}");
        let (hb, q) = (0.14 * h, 0.14f32);
        let r = r0 * (1.0 - q) * (1.0 + 0.3 * q) + 0.1 * sc;
        let (at, before, after) = (tip(TOWER_CUT), tip(TOWER_CUT - 1), tip(TOWER_CUT + 1));
        let ok = at[2] >= yk.tower_ahead - r && at[0].abs() < r && (at[1] - hb).abs() <= 0.25 && before[0] > r && after[0] < -r;
        println!("{} level {n}: the tip {:?} (r {r:.3}, the break {hb:.3} up), before {:?}, after {:?}", if ok { "ok " } else { "OFF" }, at, before, after);
        assert!(ok, "level {n}: NSc's tip misses the tower's break");
    }
}

/// art.lisp lines 209-215: 南's tower level 1 is his drawn height (the skull's top by FK at the Bankai stance's frame 0) within 0.03 m.
#[test]
fn art_lisp_yamamoto_head_top() {
    let d = Data::embedded();
    let yk = duel_look::draw::yama::Knobs::new(&d);
    let k = kit(&d, "yamamoto", "bankai");
    let (mut pose, mut jm): (Pose, [Mat4; NJ]) = ([0.0; POSE_N], [[0.0; 16]; NJ]);
    ya_pose(&d, k, &k.stance, 0, 1.0, &mut pose, &mut jm);
    let top = joint_point(&jm[joint_index(&d.rig, "head")], [0.0, 0.2343, -0.008])[1];
    println!("yamamoto bankai head top in {} f0: {top:.3} | tower level 1 {:.3}", k.stance, yk.tower_h);
    assert!((top - yk.tower_h).abs() < 0.03);
}

/// art.lisp lines 216-231: E-J4 and AS4 on their own clips at their moves' frames; the links J3 > J4 (J3's S+A) and J4 > AS4 (J4's S+1)
/// land with the tip jumping < 0.02 m.
#[test]
fn art_lisp_yamamoto_as4_frames_and_links() {
    let d = Data::embedded();
    let k = kit(&d, "yamamoto", "bankai");
    for n in ["ya-e-j4", "ya-e-as4"] {
        assert!(clip_on_move(&d, k, n, true), "yamamoto bankai {n}: its clip's frames are not its move's");
    }
    for (a, sf, b) in [("ya-e-j3", 11, "ya-e-j4"), ("ya-e-j4", 10, "ya-e-as4")] {
        let j = dist3(ya_tip_at(&d, k, a, sf), ya_tip_at(&d, k, b, 0));
        println!("link {a} f{sf} > {b} f0: the tip jumps {j:.3} m");
        assert!(j < 0.02, "{a} > {b}: {j}");
    }
}

/// art.lisp lines 293-342: the Shikai's cast checks (pointer 1's and 2's segments), stance 3's point on the plaza over its loop, the
/// Shikai's and 爆炎's clips on their moves' frames, 爆炎 NS2b / ENNETSU's casts and the link NS2b S+A > ENNETSU f0.
#[test]
fn art_lisp_yamamoto_shikai_casts_and_clips() {
    let d = Data::embedded();
    let k = kit(&d, "yamamoto", "base");
    let kb = kit(&d, "yamamoto", "blaze");
    let plaza: Cast = |_, y, a| (-0.2..=0.05).contains(&y) && (0.4..=1.6).contains(&a);
    let overhead: Cast = |_, y, _| y >= 2.2;
    let chopped: Cast = |_, y, a| a >= 1.0 && (0.9..=1.5).contains(&y);
    let mut rows: Vec<(&str, i64, Cast)> = vec![
        ("ya-n1a", 22, |_, y, a| a >= 1.0 && (0.9..=1.3).contains(&y)),
        ("ya-n1b", 9, plaza),
        ("ya-n1b", 12, plaza),
        ("ya-n1b", 16, overhead),
        ("ya-n1c", 18, |_, _, a| a >= 1.0),
        ("ya-n2a", 20, |x, y, a| x.abs() <= 0.2 && (0.8..=1.2).contains(&y) && a >= 2.25),
    ];
    for n in ["ya-n2c", "ya-as2b"] {
        rows.extend((9..=14).map(|sf| (n, sf, overhead)));
        rows.push((n, 18, chopped));
    }
    let mut bad = Vec::new();
    for (n, sf, test) in &rows {
        let v = ya_tip_at(&d, k, n, *sf);
        if !test(v[0], v[1], v[2]) {
            bad.push(format!("base {n} f{sf}: {v:?}"));
        }
    }
    // stance 3 (ya-st-cane): the tip on the plaza at his right front at every phase of its loop
    let (mut pose, mut jm): (Pose, [Mat4; NJ]) = ([0.0; POSE_N], [[0.0; 16]; NJ]);
    for ph in (0..144).step_by(12) {
        ya_pose(&d, k, "ya-st-cane", ph, 1.0, &mut pose, &mut jm);
        let v = ya_wtip(&d, k, &jm);
        if !((0.45..=0.55).contains(&v[0]) && (-0.05..=0.05).contains(&v[1]) && (0.2..=0.4).contains(&-v[2])) {
            bad.push(format!("stance 3 f{ph}: {v:?}"));
        }
    }
    for n in [
        "ya-j1", "ya-n1a", "ya-n1b", "ya-n1c", "ya-as1", "ya-n2a", "ya-n2b", "ya-n2c", "ya-as2", "ya-as2b", "ya-n3a", "ya-n3b", "ya-n3c", "ya-as3", "ya-as3b", "ya-as3c", "ya-sa",
        "ya-ns-strike", "ya-as-strike",
    ] {
        if !clip_on_move(&d, k, n, true) {
            bad.push(format!("base {n}: its clip's frames are not its move's"));
        }
    }
    for n in ["ya-b-j3", "ya-blaze-in", "ya-b-n2b", "ya-b-n2c", "ya-b-n3c"] {
        if !clip_on_move(&d, kb, n, false) {
            bad.push(format!("blaze {n}: its clip's frames are not its move's"));
        }
    }
    let v = ya_tip_at(&d, kb, "ya-b-n2c", 18);
    if !plaza(v[0], v[1], v[2]) {
        bad.push(format!("blaze ya-b-n2c f18: {v:?}"));
    }
    for (sf, test) in [(11, overhead), (13, overhead), (16, chopped)] {
        let v = ya_tip_at(&d, kb, "ya-b-n2b", sf);
        if !test(v[0], v[1], v[2]) {
            bad.push(format!("blaze ya-b-n2b f{sf}: {v:?}"));
        }
    }
    let m2b = kit_move(&d, kb, "ya-b-n2b").unwrap();
    let j2 = dist3(ya_tip_at(&d, kb, "ya-b-n2b", (m2b.s + m2b.a) as i64), ya_tip_at(&d, kb, "ya-b-n2c", 0));
    if j2 >= 0.02 {
        bad.push(format!("blaze NS2b S+A > ENNETSU f0: the tip jumps {j2:.3}"));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// art.lisp lines 343-348: no Shikai or 爆炎 move clip turns his root by more than 45 deg at any key.
#[test]
fn art_lisp_yamamoto_root_turns() {
    let d = Data::embedded();
    let lim = 45.0 * (std::f64::consts::PI / 180.0) as f32;
    let mut bad = Vec::new();
    for f in ["base", "blaze"] {
        let k = kit(&d, "yamamoto", f);
        for m in k.move_ix.iter().filter_map(|(_, i)| i.map(|i| &d.moves[i as usize])) {
            if let Some(c) = d.clips.get(kit_move_clip(k, &m.clip)) {
                let yaw = c.poses.iter().map(|p| p[66].abs()).fold(0.0f32, f32::max);
                if yaw > lim {
                    bad.push(format!("yamamoto {f} {}: its clip turns the root {yaw} rad", m.name));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

/// art.lisp lines 376-413, the constants block: every sim number the looks take as a constant equals the sim's (the port reads each
/// from the data: duel_look::draw::yama::Knobs), the look's own literals hold art.lisp's relations (the cone's x0.75, the garb's 1.1 x
/// his hurt height), the heat tiers, and the move looks' literal reaches are the moves'.
#[test]
fn art_lisp_yamamoto_look_constants() {
    let d = Data::embedded();
    let yk = duel_look::draw::yama::Knobs::new(&d);
    let mv = |f: &str, n: &str| kit_move(&d, kit(&d, "yamamoto", f), n).unwrap_or_else(|| panic!("{f} {n}"));
    let tf = |k: &str| d.tuning[k].as_f64().unwrap() as f32;
    assert_eq!(yk.wave_half, d.tuning["*WAVE-BOX*"][1].as_f64().unwrap() as f32);
    assert!(yk.spiral_speed == mv("base", "ya-n1a").params.speed.unwrap() && yk.spiral_speed == mv("blaze", "ya-b-n1a").params.speed.unwrap() && yk.spiral_speed == 14.0);
    assert!(yk.tornado_speed == mv("base", "ya-n1c").params.speed.unwrap() && yk.tornado_speed == mv("blaze", "ya-b-n1c").params.speed.unwrap() && yk.tornado_speed == 10.0);
    assert_eq!((yk.dome_near, yk.dome_far), (0.0, 3.0));
    assert_eq!(yk.arena_in, tf("*ARENA-RADIUS*") - 0.5);
    assert_eq!(yk.arena_in, 14.5);
    assert_eq!(yk.ring_band, tf("*YA-RING-BAND*"));
    assert!(yk.col_delay == mv("base", "ya-n1b").params.delay.unwrap() as f32 && yk.col_delay == mv("blaze", "ya-b-n1b").params.delay.unwrap() as f32 && yk.col_delay == 13.0);
    assert_eq!(yk.fire_h, tf("*YA-FIRE-H*"));
    assert_eq!((yk.tower_ahead, yk.tower_h, yk.tower_l2), (tf("*YA-TOWER-AHEAD*"), tf("*YA-TOWER-H*"), tf("*YA-TOWER-L2*")));
    assert_eq!(yk.garb_s, [1.2, 1.4]);
    use duel_look::draw::yama::bankai::{CONE_R1, CONE_R2, CONE_SC1, CONE_SC2};
    let near = |a: f32, b: f32| (a - b).abs() <= 1e-5;
    assert!(near(0.75, CONE_R1 / 0.4) && near(0.75, CONE_SC1) && near(0.75, CONE_R2 / 0.52) && near(0.75, CONE_SC2 / 1.2), "the cone's x0.75");
    assert_eq!(yk.tower_raise2, 114);
    assert_eq!(yk.heat_ns, 25.0);
    let ht = duel_look::draw::yama::heat_tier;
    assert_eq!([ht(0.0, false), ht(12.0, false), ht(25.0, false), ht(0.0, true), ht(12.0, true)], [0, 1, 2, 2, 2]);
    assert!(mv("base", "ya-n3c").reach == 2.4 && mv("base", "ya-as3c").reach == 2.4 && mv("base", "ya-sa").reach == 2.4);
    assert_eq!(mv("blaze", "ya-b-sa").reach, 3.2);
    assert_eq!(mv("base", "ya-as1").reach, 1.6);
    // +YA-GARB-H+ (a look literal): 1.1 x his hurt height, as DRAW-AURA passes a form's aura
    assert!((yk.garb_h - 1.1 * d.bodies["yamamoto"].hurt_h).abs() <= 1e-6, "garb height {} against 1.1 x {}", yk.garb_h, d.bodies["yamamoto"].hurt_h);
}
