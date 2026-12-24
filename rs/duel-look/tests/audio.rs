//! Sound against the shell key (docs/bevy/M3B_NOTES.md §6), bit for bit: the bank's first 51 sounds (KEY_SLOTS of 53; the
//! thuds are not in the key) against `$ORACLE/sound/<key>.f32`; the `sound` scene's call stream replayed into the Mixer by the audio
//! rule against its mixed PCM; the game's frames (`sound`, `menus`) making the `.au` call streams and PCM; and Review Focus 3, a
//! suspended AudioContext piling nothing up.
use duel_look::audio::bank::KEY_SLOTS;
use duel_look::audio::key::{read_au, rule_frames, same_calls, Au};
use duel_look::audio::{AuRng, Bank, Call, Mixer, Player, AU_NV, SOUNDS};
use duel_look::scene::SoundReq;
use duel_look::{draw_frame, FrameOut, Scene, SceneInputs};
use duel_sim::cpu::Search;
use duel_sim::flow;
use duel_sim::keys::Keys;
use duel_sim::state::Match;

fn oracle() -> String {
    // (duel_sim::oracle_dir: `ORACLE`, else build/oracle; no key there panics with how to get it, M6-R7)
    duel_sim::oracle_dir().expect("ORACLE=none: the test returned before this").to_str().unwrap().to_string()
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
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    let (mut bank, mut r) = (Bank::default(), AuRng::default());
    let mut bad = Vec::new();
    while let Some((i, got)) = bank.step(&mut r) {
        if i >= KEY_SLOTS {
            continue; // (DUEL_HITFEEL's thuds: not in the key)
        }
        let key = SOUNDS[i].0;
        let want = f32s(&format!("{}/sound/{key}.f32", oracle()));
        if let Some(j) = first_diff(&got, &want) {
            bad.push(format!("{key}: sample {j} of {} (key {}): {:?} key {:?}", got.len(), want.len(), got.get(j), want.get(j)));
        }
    }
    assert!(bank.done());
    assert!(bad.is_empty(), "{} of {KEY_SLOTS} keyed sounds differ:\n{}", bad.len(), bad.join("\n"));
}

/// `sound`'s `.au` (every frame of 0-2100 keyed: the whole call stream) replayed into the Mixer: each call as recorded (a play must
/// return the recorded voice id), then the audio rule's frames in 256-frame chunks, against the key's PCM bit for bit. The load
/// table is the bank's slots and lengths. (menus' `.au` keys every 3rd frame and drops the calls of the others, so its PCM is the
/// game-driven test's.)
#[test]
fn mixer_matches_key() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    let key = au("sound");
    let (mut mx, _) = loaded(false);
    let lens: Vec<(i32, i32)> = (0..KEY_SLOTS).map(|i| (i as i32, f32s(&format!("{}/sound/{}.f32", oracle(), SOUNDS[i].0)).len() as i32)).collect();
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

type Devices = (Vec<(u32, u16, bool)>, Vec<(u32, i64)>);

/// A scene's keys from INDEX (frame, SDL scancode, down) and its commands.
fn scene_devices(name: &str) -> Devices {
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
fn game_matches_key(name: &str, inputs: SceneInputs, until: u32) {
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
        sc.load_art_in_play(&m); // (SELECT passes Lille's page)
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
            if f >= until {
                continue; // (retired from here: the scene's match began with another pick, DEVLOG §910)
            }
            plays += calls.iter().filter(|c| matches!(c, Call::Play { .. })).count();
            assert!(same_calls(&calls, &k.calls), "{name} frame {f}: calls\n  ours {calls:?}\n  key  {:?}", k.calls);
            if let Some(j) = first_diff(&pcm[..2 * n], &k.pcm) {
                panic!("{name} frame {f}: pcm[{j}] {} key {}", pcm[j], k.pcm[j]);
            }
        }
    }
    assert_eq!(ki, key.frames.len(), "{name}: every keyed frame reached");
    assert!(plays > 20, "{name}: {plays} plays compared"); // (menus: 21 before RUKIA_FROM)
}

fn inputs(w: u32, h: u32) -> SceneInputs {
    SceneInputs { width: w, height: h, density: 1.0, msaa: 1, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 }
}

/// The `menus` scene's frame from which Rukia's card moved its calls: the fifth card puts another fighter under the scene's cursor, so
/// its match (frame 1296 on) plays other sounds than the key's; frames before it still equal (DEVLOG §910, docs/bevy/PARITY_RETIRED.md).
const RUKIA_FROM: u32 = 1296;

/// The game makes the key's calls (the menus' sounds, the music's switches) and the key's PCM, on every keyed frame. (The `sound`
/// scene, a CPU fight's first 30 s, is retired: DUEL_HITFEEL batch 1's layered hit sounds, combo pitch and ducking moved its calls and
/// PCM; DEVLOG §886, docs/bevy/PARITY_RETIRED.md. The `menus` scene is retired from `RUKIA_FROM`.)
#[test]
fn play_calls_match_key() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    game_matches_key("menus", inputs(1280, 720), RUKIA_FROM);
}

/// One 10 s suspension (Review Focus 3): a battle's sounds (a positional sfx every 4th frame, the music looping) asked for at 60 Hz
/// while SDL's silence timer pulls the device every buffer's time (PULL; false is the mutation: no pulls while suspended), then the
/// resume. Each one-shot is followed from its play by its clock age (samples of the page's time since it was asked for): one still
/// playing must stand where its age puts it (within the one buffer the pulls lag the clock), and one whose age is past its end must
/// be gone, not waiting to burst out on the resume. Ok(one-shots still playing that were checked), Err(the first violation).
fn suspended_run(pull: bool) -> Result<usize, String> {
    const BUF: usize = 2048; // (the device's buffer: M3B_NOTES §6)
    let (mut mx, rng) = loaded(false);
    let mut pl = Player::new(rng);
    pl.boot(&mut mx, 1.0);
    pl.drain(&mut mx, &[SoundReq::Music { key: "music", fade: 0.2 }]);
    let (mut out, mut owed) = (vec![0.0f32; 2 * BUF], 0usize);
    let sfx = ["cut", "clang", "whoosh-heavy", "explode", "guard-break", "awaken-boom", "konpaku-shatter", "step", "select"];
    let mut plays: Vec<(i32, usize, f64, i32)> = Vec::new(); // (voice id, clock at the play, step, length)
    let mut clock = 0usize; // (samples of page time)
    for f in 0..600 {
        if f % 4 == 0 {
            let p = [(f % 5) as f32 - 2.0, 1.0, 0.0];
            let id = pl.play_sfx_at(&mut mx, sfx[(f / 4) % sfx.len()], p, [0.0, 6.0, 0.0], 1.0, 1.0, true);
            let v = mx.voices().find(|v| v.id == id).ok_or(format!("frame {f}: no voice for a play"))?;
            plays.push((id, clock, v.step, v.n));
        }
        clock += 800; // (a 60 Hz frame of 48 kHz)
        owed += 800;
        while pull && owed >= BUF {
            mx.fill(&mut out, BUF); // (into SDL's silence buffer: dropped)
            owed -= BUF;
        }
    }
    // the resume: the voices as the first onaudioprocess finds them
    if mx.active() > AU_NV {
        return Err(format!("{} voices", mx.active()));
    }
    let lag = BUF as f64; // (the pulls run whole buffers: the mix stands at most one buffer behind the clock)
    let mut checked = 0;
    for &(id, at, step, n) in &plays {
        let age = (clock - at) as f64;
        let alive = mx.alive(id);
        if age * step >= n as f64 + lag * step && alive {
            return Err(format!("voice {id}: alive {age} samples after its play, past its end ({n} samples at step {step})"));
        }
        if let Some(v) = mx.voices().find(|v| v.id == id && !v.looped && !v.fading) {
            if (v.pos - age * step).abs() > lag * step + 1e-6 {
                return Err(format!("voice {id}: at {} on the resume, its age puts it at {} (step {step})", v.pos, age * step));
            }
            checked += 1;
        }
    }
    Ok(checked)
}

/// Review Focus 3: the AudioContext starts suspended. SDL3's emscripten backend (vendor libSDL3.a, M3B_NOTES §6) then pulls the
/// device from a `setInterval` every buffer's time into a silence buffer: the mixer keeps mixing, the output is thrown away. After
/// 10 s of a battle's sounds so suspended and a resume, the mixer holds at most AU_NV voices, every one-shot still playing has
/// advanced by its age, and every one that ended meanwhile is gone. The mutation (no pulls while suspended: a page that queued the
/// voices) fails it.
#[test]
fn suspended_context_does_not_queue() {
    let checked = suspended_run(true).unwrap_or_else(|e| panic!("{e}"));
    assert!(checked >= 5, "{checked} one-shots still playing at the resume were checked");
    let e = suspended_run(false).expect_err("with no pulls while suspended the voices pile up: the check must fail");
    println!("the mutation fails as it must: {e}");
}
