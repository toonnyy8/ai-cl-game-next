//! DUEL_HITFEEL §7 (batch 2, B): the damage pose's height cut-offs against the drawn art. Every in-roster form's hitting moves, their
//! clips sampled as the game does (key ease 1) through `pose_fk`, the striker (`hurt::striker`: the one the game picks, nearest the
//! victim's axis) at the first active frame (what `show_hit` reads: the attacker's pose at the hit), as a share of each roster
//! victim's drawn height in his stance. `print_tip_spread` (ignored) prints the spread; `the_cut_offs_use_all_three_bands` holds the knobs to it.
use duel_data::{Data, Kit, Move};
use duel_look::anim::{fighter_stance_clip, kit_move_clip, sample, Pose, POSE_N};
use duel_look::draw::hurt::{striker, Height};
use duel_look::rig::{pose_fk, Mat4, Proportions, NJ};
use duel_sim::kit::{find_kit, kit_move};

const FORMS: [(&str, &str); 12] = [
    ("yamamoto", "base"),
    ("yamamoto", "blaze"),
    ("yamamoto", "bankai"),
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

fn fk(d: &Data, k: &Kit, clip: &duel_data::Clip, t: f32, z: f32, yaw: f32, jm: &mut [Mat4; NJ]) {
    let mut pose: Pose = [0.0; POSE_N];
    sample(clip, t, d.rig.key_ease as u8, &mut pose);
    let b = &d.bodies[&k.body];
    pose_fk(&pose, &Proportions::of(&d.rig, b), 0.0, 0.0, z, yaw, b.scale, b.hunch, jm);
}

/// Each roster victim's drawn height (his head joint) in his stance's first key.
fn victims(d: &Data) -> Vec<(&'static str, f32)> {
    let mut jm = [[0.0; 16]; NJ];
    [("yamamoto", "bankai"), ("kenpachi", "base"), ("ichigo", "base"), ("hisagi", "base")]
        .iter()
        .map(|(c, f)| {
            let k = find_kit(d, c, f);
            fk(d, k, &d.clips[fighter_stance_clip(k, 1)], 0.0, 0.0, 0.0, &mut jm);
            (*c, jm[4][13])
        })
        .collect()
}

/// Every (form, move, striker height at the first active frame and on the drawing before, its distance to the victim's axis) with a
/// hit window.
fn tips(d: &Data) -> Vec<(String, f32, f32, f32)> {
    let mut out = Vec::new();
    let mut jm = [[0.0; 16]; NJ];
    for (c, f) in FORMS {
        let k = find_kit(d, c, f);
        let wlen = d.weapons.get(&k.weapon).map(|w| w.len);
        for id in &k.moves {
            let name = id.rsplit('/').next().unwrap();
            let Some(mv): Option<&Move> = kit_move(d, k, name) else { continue };
            let Some(hw) = mv.hits.first() else { continue };
            let Some(clip) = d.clips.get(kit_move_clip(k, &mv.clip)) else { continue };
            let Some(&vol) = hw.vols.first() else { continue };
            let edge = if vol[0] > 0.5 { vol[2] + vol[4] } else { vol[1] };
            let axis = [0.0, -(edge - 0.35).max(0.5)]; // (the victim's axis ahead, his surface at the volume's end; the attacker faces -Z)
            let at = |sf: i32, jm: &mut [Mat4; NJ]| {
                fk(d, k, clip, (sf.max(0) as f32 * mv.clip_speed) / 60.0, 0.0, 0.0, jm);
                striker(jm, wlen, axis)
            };
            let (i, p, dist) = at(hw.from, &mut jm); // (what show_hit reads: the attacker's pose at the hit)
            at(hw.from - 1, &mut jm);
            let before = duel_look::draw::hurt::strikers(&jm, wlen)[i].unwrap();
            out.push((format!("{c}/{f}/{name}"), p[1], before[1], dist));
        }
    }
    out
}

fn knob(d: &Data, k: &str) -> f32 {
    d.tuning.get(k).and_then(|v| v.as_f64()).unwrap_or_else(|| panic!("tuning {k}")) as f32
}

fn band(share: f32, high: f32, low: f32) -> Height {
    if share >= high {
        Height::High
    } else if share < low {
        Height::Low
    } else {
        Height::Mid
    }
}

#[test]
#[ignore]
fn print_tip_spread() {
    let d = Data::embedded();
    let vs = victims(&d);
    println!("victims' drawn heights: {vs:?}");
    let mut shares: Vec<f32> = Vec::new();
    for (n, at, before, dist) in tips(&d) {
        let s: Vec<String> = vs.iter().map(|(_, h)| format!("{:.2}", at / h)).collect();
        println!("{n:40} at {at:.2} (the drawing before {before:.2}) dist {dist:.2} shares {}", s.join(" "));
        shares.extend(vs.iter().map(|(_, h)| at / h));
    }
    shares.sort_by(f32::total_cmp);
    let q = |p: f32| shares[((shares.len() - 1) as f32 * p) as usize];
    println!("{} shares: min {:.2} p10 {:.2} p25 {:.2} p33 {:.2} p50 {:.2} p67 {:.2} p75 {:.2} p90 {:.2} max {:.2}", shares.len(), q(0.0), q(0.1), q(0.25), q(0.333), q(0.5), q(0.667), q(0.75), q(0.9), q(1.0));
    let (high, low) = (knob(&d, "*HF-DMG-HIGH*"), knob(&d, "*HF-DMG-LOW*"));
    let n = |h: Height| shares.iter().filter(|&&s| band(s, high, low) == h).count();
    println!("at high {high} low {low}: high {} mid {} low {}", n(Height::High), n(Height::Mid), n(Height::Low));
}

#[test]
fn the_cut_offs_use_all_three_bands() {
    let d = Data::embedded();
    let vs = victims(&d);
    let (high, low) = (knob(&d, "*HF-DMG-HIGH*"), knob(&d, "*HF-DMG-LOW*"));
    assert!(0.0 < low && low < high, "low {low} high {high}");
    let mut n = [0usize; 3];
    for (_, at, _, _) in tips(&d) {
        for (_, h) in &vs {
            n[band(at / h, high, low) as usize] += 1;
        }
    }
    let total: usize = n.iter().sum();
    assert!(total > 300, "{total} rows");
    assert!(n.iter().all(|&c| c * 10 >= total), "every band at least a tenth of the rows: high {} mid {} low {}", n[0], n[1], n[2]);
}

/// In play: CPU against CPU over the four characters, every damage pose a hit started (read from the victim's model after the step,
/// before the drawing), counted by height, side and tier.
#[test]
#[ignore]
fn print_bands_in_play() {
    use duel_look::{Scene, SceneInputs};
    use duel_sim::components::Character as C;
    use duel_sim::flow::{self, NoInput};
    use duel_sim::state::{Match, Mode};
    let d: &'static Data = Box::leak(Box::new(Data::embedded()));
    let inputs = SceneInputs { width: 640, height: 360, density: 1.0, msaa: 1, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 };
    let mut n = std::collections::BTreeMap::new();
    for (pa, pb) in [(C::Ichigo, C::Kenpachi), (C::Kenpachi, C::Hisagi), (C::Yamamoto, C::Ichigo), (C::Hisagi, C::Yamamoto)] {
        let (mut sc, mut m, mut s, mut out) = (Scene::new(d, inputs), Match::new(d), duel_sim::cpu::Search::new(), duel_look::FrameOut::default());
        flow::go_title(&mut m);
        (m.picks, m.mode, m.match_seed, m.skip_cines) = ([pa, pb], Mode::CpuCpu, 3, true);
        flow::start_match(&mut m, &mut s);
        let mut was = [duel_look::draw::hurt::Dmg::default(); 2];
        for _ in 0..60 * 90 {
            if !flow::frame(&mut m, &mut s, &mut NoInput, &mut sc, 1.0 / 60.0) {
                break;
            }
            for (k, md) in sc.models.iter().take(2).enumerate() {
                if md.dmg != was[k] && md.dmg.hold > 0.0 {
                    *n.entry(format!("{:?} {:?} {:?}", md.dmg.height, md.dmg.side, md.dmg.tier)).or_insert(0) += 1;
                }
            }
            duel_look::draw_frame(&mut sc, &mut m, 1.0 / 60.0, &mut out);
            flow::frame_end(&mut m, &mut s);
            for (k, md) in sc.models.iter().take(2).enumerate() {
                was[k] = md.dmg;
            }
        }
    }
    for (k, v) in &n {
        println!("{k:24} {v}");
    }
}
