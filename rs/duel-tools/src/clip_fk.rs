//! `duel-tools clip-fk --body B --weapon W (--clip NAME | --clip-json FILE) [--speed S] [--ease N] [--data DIR]`: one clip sampled at
//! every 60 Hz step and run through the game's own FK, as JSON on stdout (skills/duel-anim-pipeline: its audit and strip renderer read
//! this, so every number and picture of a clip comes from the interpolation and the rig the page uses). `--clip-json` reads a clip that
//! is not in the data yet (an attempt's file), so nothing shared is touched until it is promoted. `--speed` is the move's `clip_speed`
//! (frame F samples F x S / 60 s); `--ease` overrides rig.json's `key_ease` (the game's).
//! Output: `{frames, speed, ease, dur, loop, marks: {name: frame}, joints: [name], pos: [frame][joint][x, y, z], tip, base: [frame][3],
//! pose: [frame][68]}`: the body at the origin facing -Z, x right, y up; marks in frames at SPEED.
use crate::tool_data;
use duel_data::Clip;
use duel_look::anim::{sample, Pose, POSE_N};
use duel_look::rig::{body_weapon_base, body_weapon_tip, joint_point, pose_fk, Mat4, Proportions, NJ};
use serde_json::{json, Value};
use std::process::ExitCode;

pub const USAGE: &str = "       duel-tools clip-fk --body B --weapon W (--clip NAME | --clip-json FILE) [--speed S] [--ease N] [--data DIR]";

/// The frames a one-shot of DUR seconds shows at SPEED: 0 ..= the first step at or past its end.
pub fn frame_count(dur: f32, speed: f32) -> usize {
    (dur * 60.0 / speed).ceil() as usize + 1
}

fn opt<'a>(a: &'a [String], k: &str) -> Option<&'a str> {
    a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).map(String::as_str)
}

fn run(a: &[String]) -> Result<Value, String> {
    let d = tool_data(opt(a, "--data"))?;
    let need = |k: &str| opt(a, k).ok_or(format!("clip-fk: {k} is required"));
    let (bn, wn) = (need("--body")?, need("--weapon")?);
    let body = d.bodies.get(bn).ok_or(format!("clip-fk: no body {bn}"))?;
    let weapon = d.weapons.get(wn).ok_or(format!("clip-fk: no weapon {wn}"))?;
    let clip: Clip = match (opt(a, "--clip"), opt(a, "--clip-json")) {
        (Some(n), None) => d.clips.get(n).ok_or(format!("clip-fk: no clip {n}"))?.clone(),
        (None, Some(p)) => {
            let b = std::fs::read(p).map_err(|e| format!("clip-fk: {p}: {e}"))?;
            serde_json::from_slice(&b).map_err(|e| format!("clip-fk: {p}: {e}"))?
        }
        _ => return Err("clip-fk: give one of --clip NAME, --clip-json FILE".into()),
    };
    let n = clip.times.len();
    if n == 0 || clip.poses.len() != n || clip.snaps.len() != n || clip.poses.iter().any(|p| p.len() < POSE_N) {
        return Err(format!("clip-fk: a clip needs times, snaps and {POSE_N}-float poses of one length (times {n})"));
    }
    let num = |k: &str, dflt: f32| opt(a, k).map_or(Ok(dflt), |s| s.parse::<f32>().map_err(|_| format!("clip-fk: bad {k} {s}")));
    let speed = num("--speed", 1.0)?;
    if speed.is_nan() || speed <= 0.0 {
        return Err("clip-fk: --speed must be above 0".into());
    }
    let ease = num("--ease", d.rig.key_ease as f32)? as u8;
    let props = Proportions::of(&d.rig, body);
    let (mut pose, mut jm): (Pose, [Mat4; NJ]) = ([0.0; POSE_N], [[0.0; 16]; NJ]);
    let (mut pos, mut tip, mut base, mut poses) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let frames = frame_count(clip.dur, speed);
    for f in 0..frames {
        sample(&clip, f as f32 * speed / 60.0, ease, &mut pose);
        pose_fk(&pose, &props, 0.0, 0.0, 0.0, 0.0, body.scale, body.hunch, &mut jm);
        pos.push(jm.iter().map(|m| joint_point(m, [0.0; 3])).collect::<Vec<_>>());
        tip.push(body_weapon_tip(&jm, weapon));
        base.push(body_weapon_base(&jm, weapon));
        poses.push(pose.to_vec());
    }
    let marks: serde_json::Map<String, Value> = clip.marks.iter().map(|(k, t)| (k.clone(), json!(t * 60.0 / speed))).collect();
    Ok(json!({
        "frames": frames, "speed": speed, "ease": ease, "dur": clip.dur, "loop": clip.looping, "marks": marks,
        "joints": d.rig.joints.iter().map(|j| j.name.as_str()).collect::<Vec<_>>(),
        "pos": pos, "tip": tip, "base": base, "pose": poses,
    }))
}

pub fn clip_fk_cmd(a: &[String]) -> ExitCode {
    match run(a) {
        Ok(v) => {
            println!("{v}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A shipped clip through the tool: the frame count, 21 joints a frame, the weapon's tip one blade length from its hand joint, and
    /// the `s` mark in frames at the given speed.
    #[test]
    fn clip_fk_dumps_a_shipped_clip() {
        let a: Vec<String> = ["--body", "kenpachi", "--weapon", "nozarashi", "--clip", "ke-buttagiru", "--speed", "2"].iter().map(|s| s.to_string()).collect();
        let v = run(&a).unwrap();
        let d = duel_data::Data::embedded();
        let c = &d.clips["ke-buttagiru"];
        let n = v["frames"].as_u64().unwrap() as usize;
        assert_eq!(n, frame_count(c.dur, 2.0));
        assert_eq!(v["pos"].as_array().unwrap().len(), n);
        assert_eq!(v["pos"][0].as_array().unwrap().len(), NJ);
        assert_eq!(v["pose"][0].as_array().unwrap().len(), POSE_N);
        let p = |x: &Value| [x[0].as_f64().unwrap(), x[1].as_f64().unwrap(), x[2].as_f64().unwrap()];
        let (t, w) = (p(&v["tip"][0]), p(&v["pos"][0][duel_look::rig::WEAPON_R]));
        let len = ((t[0] - w[0]).powi(2) + (t[1] - w[1]).powi(2) + (t[2] - w[2]).powi(2)).sqrt();
        let want = (d.weapons["nozarashi"].len * d.bodies["kenpachi"].scale) as f64;
        assert!((len - want).abs() < 1e-3, "tip {len} m from the weapon joint, the blade is {want} m");
        if let Some(s) = c.marks.get("s") {
            assert!((v["marks"]["s"].as_f64().unwrap() - (*s as f64) * 30.0).abs() < 1e-4);
        }
        assert!(run(&["--body".to_string(), "kenpachi".to_string()]).is_err());
    }
}
