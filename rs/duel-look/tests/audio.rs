//! Sound against the shell key (docs/bevy/M3B_NOTES.md §6), bit for bit: the bank's 51 sounds against `$ORACLE/sound/<key>.f32`; the
//! `sound` scene's call stream replayed into the Mixer by the audio rule against its mixed PCM; the game's frames (`sound`, `menus`)
//! making the `.au` call streams and PCM; and Review Focus 3, a suspended AudioContext piling nothing up.
use duel_look::audio::key::{read_au, rule_frames, same_calls, Au};
use duel_look::audio::{AuRng, Bank, Call, Mixer, Player, AU_NV, SOUNDS};
use duel_look::scene::SoundReq;
use duel_look::{draw_frame, FrameOut, Scene, SceneInputs};
use duel_sim::cpu::Search;
use duel_sim::flow;
use duel_sim::keys::Keys;
use duel_sim::state::Match;

fn oracle() -> String {
    std::env::var("ORACLE").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../build/oracle").into())
}

fn f32s(path: &str) -> Vec<f32> {
    let b = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e} (set ORACLE)"));
    b.as_chunks::<4>().0.iter().map(|c| f32::from_le_bytes(*c)).collect()
}

fn au(scene: &str) -> Au {
    read_au(&format!("{}/draw/{scene}.au", oracle())).unwrap_or_else(|e| panic!("{e} (set ORACLE)"))
}

fn data() -> &'static duel_data::Data {
    static D: std::sync::OnceLock<&'static duel_data::Data> = std::sync::OnceLock::new();
    D.get_or_init(|| Box::leak(Box::new(duel_data::Data::embedded())))
}

/// The bank built into a mixer, as the page's startup steps do (the loads recorded when RECORD), and the stream it leaves.
fn loaded(record: bool) -> (Mixer, AuRng) {
    let (mut bank, mut r, mut mx) = (Bank::default(), AuRng::default(), Mixer::default());
    if record {
        mx.calls = Some(Vec::new());
    }
    while let Some((i, b)) = bank.step(&mut r) {
        mx.load(i, b);
    }
    (mx, r)
}

fn first_diff(a: &[f32], b: &[f32]) -> Option<usize> {
    if a.len() != b.len() {
        return Some(a.len().min(b.len()));
    }
    a.iter().zip(b).position(|(x, y)| x.to_bits() != y.to_bits())
}

/// The bank in slot order from one noise stream, each sound against its key file, bit for bit (the first wrong slot is the culprit:
/// a later one fails only because the stream drifted).
#[test]
fn bank_matches_key() {
    let (mut bank, mut r) = (Bank::default(), AuRng::default());
    let mut bad = Vec::new();
    while let Some((i, got)) = bank.step(&mut r) {
        let key = SOUNDS[i].0;
        let want = f32s(&format!("{}/sound/{key}.f32", oracle()));
        if let Some(j) = first_diff(&got, &want) {
            bad.push(format!("{key}: sample {j} of {} (key {}): {:?} key {:?}", got.len(), want.len(), got.get(j), want.get(j)));
        }
    }
    assert!(bank.done());
    assert!(bad.is_empty(), "{} of 51 sounds differ:\n{}", bad.len(), bad.join("\n"));
}

/// `sound`'s `.au` (every frame of 0-2100 keyed: the whole call stream) replayed into the Mixer: each call as recorded (a play must
/// return the recorded voice id), then the audio rule's frames in 256-frame chunks, against the key's PCM bit for bit. The load
/// table is the bank's slots and lengths. (menus' `.au` keys every 3rd frame and drops the calls of the others, so its PCM is the
/// game-driven test's.)
#[test]
fn mixer_matches_key() {
    let key = au("sound");
    let (mut mx, _) = loaded(false);
    let lens: Vec<(i32, i32)> = (0..SOUNDS.len()).map(|i| (i as i32, f32s(&format!("{}/sound/{}.f32", oracle(), SOUNDS[i].0)).len() as i32)).collect();
    assert_eq!(key.loads, lens, "the load table is the bank's slots in order");
    let mut out = vec![0.0f32; 2 * 800];
    for (k, fr) in key.frames.iter().enumerate() {
        assert_eq!(fr.frame as usize, k, "sound keys every frame");
        for c in &fr.calls {
            match *c {
                Call::Play { slot, gain, pan, pitch, looped, bus, id } => {
                    let got = mx.play(slot, gain, pan, pitch, looped != 0, bus as usize);
                    assert_eq!(got, id, "frame {k}: a play's voice id");
                }
                Call::Stop { id, fade } => mx.stop(id, fade),
                Call::Gain { id, g } => mx.gain(id, g),
                Call::Volume { bus, v } => mx.set_volume(bus as usize, v),
                Call::Load { .. } => {}
            }
        }
        let n = fr.pcm.len() / 2;
        mx.fill(&mut out, n);
        if let Some(j) = first_diff(&out[..2 * n], &fr.pcm) {
            panic!("frame {k}: pcm[{j}] {} key {}", out[j], fr.pcm[j]);
        }
    }
    assert_eq!(key.frames.len(), 2101);
}

/// A scene's keys from INDEX (frame, SDL scancode, down) and its commands.
fn scene_devices(name: &str) -> (Vec<(u32, u16, bool)>, Vec<(u32, i64)>) {
    let p = format!("{}/draw/INDEX.json", oracle());
    let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))).unwrap();
    let sc = j["scenes"].as_array().unwrap().iter().find(|s| s["name"] == name).expect("the scene");
    let plain = sc.get("page").is_none_or(|v| v.is_null()) && sc.get("dt").is_none_or(|v| v == "raw");
    assert!(plain, "{name}: a stub-clock scene without page values");
    let keys = sc["devices"]["keys"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|e| (e[0].as_u64().unwrap() as u32, j["key_map"][e[1].as_str().unwrap()].as_u64().unwrap() as u16, e[2] == "down"))
        .collect();
    let cmds = sc["all_cmds"].as_array().unwrap().iter().map(|c| (c[0].as_u64().unwrap() as u32, c[1].as_i64().unwrap())).collect();
    (keys, cmds)
}

/// The game's frames for scene NAME as `duel-tools draw` drives them (its keys and commands, the stub's clock), the Player draining
/// each frame's sounds and the mixer run by the audio rule; every keyed frame's calls and PCM against the `.au`.
fn game_matches_key(name: &str, inputs: SceneInputs) {
    let key = au(name);
    let (keys_ev, cmds) = scene_devices(name);
    let (mut mx, rng) = loaded(true);
    let mut pl = Player::new(rng);
    let mut m = Match::new(data());
    let on = m.settings.cam_behind();
    duel_sim::screens::set_cam_behind(&mut m, on);
    m.looks.clear();
    pl.boot(&mut mx, duel_look::audio::play::settings_volume(&m));
    flow::go_title(&mut m);
    let (mut keys, mut s, mut sc, mut out) = (Keys::default(), Search::new(), Scene::new(data(), inputs), FrameOut::default());
    let mut pcm = vec![0.0f32; 2 * 1024];
    let (mut ki, last) = (0usize, key.frames.last().unwrap().frame);
    let mut plays = 0;
    for f in 0..=last {
        m.cmds.extend(cmds.iter().filter(|c| c.0 == f).map(|c| c.1));
        let rdt = flow::raw_dt(m.frame_n + 1);
        for &(_, k, down) in keys_ev.iter().filter(|k| k.0 == f) {
            keys.key(k, down);
        }
        keys.now_ms = (f + 1) as f64 * (50.0 / 3.0);
        sc.elapsed = flow::raw_elapsed(m.frame_n + 1);
        flow::frame(&mut m, &mut s, &mut keys, &mut sc, rdt);
        draw_frame(&mut sc, &mut m, rdt, &mut out);
        flow::frame_end(&mut m, &mut s);
        keys.end_frame();
        m.log_on = false;
        m.log.clear();
        pl.drain(&mut mx, &sc.sounds);
        let n = rule_frames(rdt);
        mx.fill(&mut pcm, n);
        let calls = mx.calls.replace(Vec::new()).unwrap();
        if ki < key.frames.len() && key.frames[ki].frame == f {
            let k = &key.frames[ki];
            ki += 1;
            plays += calls.iter().filter(|c| matches!(c, Call::Play { .. })).count();
            assert!(same_calls(&calls, &k.calls), "{name} frame {f}: calls\n  ours {calls:?}\n  key  {:?}", k.calls);
            if let Some(j) = first_diff(&pcm[..2 * n], &k.pcm) {
                panic!("{name} frame {f}: pcm[{j}] {} key {}", pcm[j], k.pcm[j]);
            }
        }
    }
    assert_eq!(ki, key.frames.len(), "{name}: every keyed frame reached");
    assert!(plays > 30, "{name}: {plays} plays compared");
}

fn inputs(w: u32, h: u32) -> SceneInputs {
    SceneInputs { width: w, height: h, density: 1.0, msaa: 1, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 }
}

/// The game makes the key's calls (the menus' sounds, the music's switches, every positional sound of a CPU fight's first 30 s with
/// its gain, pan and jitter, the voices it steals) and the key's PCM, on every keyed frame.
#[test]
fn play_calls_match_key() {
    game_matches_key("sound", inputs(640, 360));
    game_matches_key("menus", inputs(1280, 720));
}

/// Review Focus 3: the AudioContext starts suspended. SDL3's emscripten backend (vendor libSDL3.a, M3B_NOTES §6) then pulls the
/// device from a `setInterval` every buffer's time and plays the result into a silence buffer: the mixer keeps mixing, the output
/// is thrown away, nothing is queued. 10 s of battle sounds (a positional sfx and a step every frame, so voices are stolen) while
/// suspended, then the resume: the mixer holds at most AU_NV voices, none past its sound's end, and its state is the one a running
/// context would have left (the same calls and pulls, the output kept), so the first buffer after the resume is equal: no burst.
#[test]
fn suspended_context_does_not_queue() {
    const BUF: usize = 2048; // (the device's buffer: M3B_NOTES §6)
    let run = |discard: bool| -> (Mixer, Vec<f32>) {
        let (mut mx, rng) = loaded(false);
        let mut pl = Player::new(rng);
        pl.boot(&mut mx, 1.0);
        pl.drain(&mut mx, &[SoundReq::Music { key: "music", fade: 0.2 }]);
        let (mut out, mut owed) = (vec![0.0f32; 2 * BUF], 0usize);
        let sfx = ["cut", "clang", "whoosh-heavy", "explode", "guard-break", "awaken-boom", "konpaku-shatter"];
        for f in 0..600 {
            let p = [(f % 5) as f32 - 2.0, 1.0, 0.0];
            let reqs = [
                SoundReq::At { key: sfx[f % sfx.len()], p, ear: [0.0, 6.0, 0.0], gain: 1.0, pitch: 1.0 },
                SoundReq::Play { key: "step", gain: 0.7, pitch: 1.0 },
            ];
            pl.drain(&mut mx, &reqs);
            owed += 800; // (a 60 Hz frame of 48 kHz: the interval's pulls keep up with the clock)
            while owed >= BUF {
                mx.fill(&mut out, BUF); // (suspended: into the silence buffer, dropped; running: played)
                if discard {
                    out.fill(0.0);
                }
                owed -= BUF;
            }
        }
        assert!(mx.active() <= AU_NV, "{} voices", mx.active());
        for (id, pos, n) in mx.voices() {
            // (a one-shot is freed at the first sample past its end: at most one step, <= 8 samples, over)
            assert!(pos < n as f64 + 8.0, "voice {id} past its end ({pos} of {n})");
        }
        mx.fill(&mut out, BUF); // (the resume: the first onaudioprocess)
        (mx, out)
    };
    let ((sus, first), (live, want)) = (run(true), run(false));
    assert_eq!(sus.active(), live.active());
    assert_eq!(sus.frames, live.frames, "the suspended context pulled as many frames as a running one");
    assert!(first_diff(&first, &want).is_none(), "the first buffer after the resume is a running context's");
    assert!(first.iter().all(|x| x.abs() <= 0.9 + 1e-6), "the limiter holds the first buffer");
}
