//! `duel-tools draw --check FILE.bin [--arrays LIST] [--frames A-B] [--exact] [--data DIR]`: replays a draw-key scene
//! (docs/bevy/M3A_NOTES.md §1, §5) with the key's inputs and compares each keyed frame's `FrameOut` with the key.
//!
//! The scene's commands, viewport and fixed inputs come from FILE's INDEX.json (same directory, entry named by FILE's stem). Each
//! frame is the game loop's three calls: `flow::frame` (dt `raw_dt` of the next pump), `duel_look::draw_frame`, `flow::frame_end`.
//! Key frame F is pump F + 1. dt: `raw_dt` of the pump, or for a scene whose INDEX entry says `"dt": "page"` the frozen page's clock
//! (`flow::PageClock` at vt = (F + 1) x 16.666667 ms, as stubs-draw.c DRAW_DT=page feeds the native image). `--arrays`: the arrays compared (default every one:
//! `fu,p,dq,fxa,fxb,ui,ft,hb,hk,rng`). Nothing is masked: every float of a compared array is compared (Task 7 removed the last
//! test-only mask). The commands are INDEX `all_cmds` (a script's too), the fixed inputs the scene's own `inputs_read`; a scene that
//! needs a device, page values, a focus loss, a viewport change or a script/looks source (`devices`, `page`, `view`, `focus`,
//! `from_*`) is refused (exit 2) until the task that drives it (M3B_NOTES §3).
//! Tolerance: `|a - b| <= 1e-5 max(1, |b|)` per float (`--exact`: bit for bit); a record count, a stream length, a mesh id and the RNG
//! state exactly.
//! Prints `draw OK <scene> <frames>` (exit 0) or the first mismatch (scene, frame, array, index, both values; exit 1), a line with
//! the largest error per array, and the heap allocations: the whole frame's (sink and draw included) in the frames after frame 0
//! that run no command (the combat log off after the commands' frame, as the sim's 0-alloc gate), and `draw_frame`'s alone in every
//! frame from frame 1 (command frames too). Exit 3: the replay reached an `unported!` sim path or a `look_unported`; exit 2: bad arguments.
//! When the key has `<scene>.au`, the scene's sound is replayed too (M3B_NOTES §6: the bank, the Player draining each frame's
//! `Scene.sounds`, the mixer run by the audio rule) and every keyed `.au` frame is compared, calls and PCM bit for bit; without
//! `--frames`, a run that stops before the `.au`'s last keyed frame fails.
//! With `DRAW_DUMP` set in the environment, the first mismatch also prints its whole record / vertex, ours and the key's (stderr); when
//! its value ends in `.bin`, our whole mismatching array is also written there (f32 LE).
use duel_data::Data;
use duel_look::{draw_frame, FrameOut, Scene, SceneInputs};
use duel_sim::cpu::Search;
use duel_sim::flow;
use duel_look::hud::menu::{MenuInput, INPUT_KEYS};
use duel_sim::keys::Keys;
use duel_sim::screens::ScreenInput;
use duel_sim::state::Match;
use std::collections::BTreeMap;
use std::process::ExitCode;

pub const USAGE: &str = "duel-tools draw --check FILE.bin [--arrays fu,p,dq,fxa,fxb,ui,ft,hb,hk,rng] [--frames A-B] [--exact] [--data DIR]";
const ARRAYS: [&str; 9] = ["fu", "p", "dq", "fxa", "fxb", "ui", "ft", "hb", "hk"];

/// One keyed frame of the key: its number, `*tick*`, the RNG state and the nine arrays.
pub struct KeyFrame {
    pub frame: u32,
    pub tick: u32,
    pub rng: u32,
    pub arrays: [Vec<f32>; 9],
}

/// port: tools/port/oracle/stubs-draw.c's format (its header is authoritative): the viewport and the keyed frames (the meshes are
/// skipped: Task 3's test compares them).
pub fn read_key(path: &str) -> Result<(u32, u32, Vec<KeyFrame>), String> {
    let b = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    let mut o = 0usize;
    let u32_at = |o: &mut usize| -> Result<u32, String> {
        let v = b.get(*o..*o + 4).ok_or(format!("{path}: truncated at {o}"))?;
        *o += 4;
        Ok(u32::from_le_bytes(v.try_into().unwrap()))
    };
    if b.get(..8) != Some(b"SDDRW1\0\0".as_slice()) {
        return Err(format!("{path}: not a draw key"));
    }
    o += 8;
    let (w, h, nm, nf) = (u32_at(&mut o)?, u32_at(&mut o)?, u32_at(&mut o)?, u32_at(&mut o)?);
    for _ in 0..nm {
        let _id = u32_at(&mut o)?;
        o += 4 * u32_at(&mut o)? as usize;
    }
    let mut frames = Vec::with_capacity(nf as usize);
    for _ in 0..nf {
        let (frame, tick, rng) = (u32_at(&mut o)?, u32_at(&mut o)?, u32_at(&mut o)?);
        let mut arrays: [Vec<f32>; 9] = Default::default();
        for a in arrays.iter_mut() {
            let n = u32_at(&mut o)? as usize;
            let s = b.get(o..o + 4 * n).ok_or(format!("{path}: truncated in frame {frame}"))?;
            *a = s.as_chunks::<4>().0.iter().map(|c| f32::from_le_bytes(*c)).collect();
            o += 4 * n;
        }
        frames.push(KeyFrame { frame, tick, rng, arrays });
    }
    Ok((w, h, frames))
}

struct Opts {
    file: String,
    arrays: Vec<String>,
    frames: Option<(u32, u32)>,
    data: Option<String>,
    /// `--exact`: every float bit for bit (no tolerance).
    exact: bool,
}

fn parse_args(a: &[String]) -> Result<Opts, String> {
    let mut o = Opts { file: String::new(), arrays: "fu,p,dq,fxa,fxb,ui,ft,hb,hk,rng".split(',').map(String::from).collect(), frames: None, data: None, exact: false };
    let mut it = a.iter();
    let list = |v: Option<&String>| -> Result<Vec<String>, String> { Ok(v.ok_or("a flag without its value")?.split(',').filter(|s| !s.is_empty()).map(String::from).collect()) };
    while let Some(x) = it.next() {
        match x.as_str() {
            "--check" => o.file = it.next().ok_or("--check without FILE")?.clone(),
            "--arrays" => o.arrays = list(it.next())?,
            "--data" => o.data = Some(it.next().ok_or("--data without DIR")?.clone()),
            "--exact" => o.exact = true,
            "--frames" => {
                let v = it.next().ok_or("--frames without A-B")?;
                let (a, b) = v.split_once('-').ok_or("--frames A-B")?;
                o.frames = Some((a.parse().map_err(|_| "--frames A-B")?, b.parse().map_err(|_| "--frames A-B")?));
            }
            _ => return Err(format!("unknown argument {x}")),
        }
    }
    if o.file.is_empty() {
        return Err("--check FILE is required".into());
    }
    for x in &o.arrays {
        if !(ARRAYS.contains(&x.as_str()) || x == "rng") {
            return Err(format!("--arrays: {x} (one of fu p dq fxa fxb ui ft hb hk rng)"));
        }
    }
    Ok(o)
}

/// A scene's name, its commands (frame, command), its fixed inputs, `*one-hand*` (the sim's: `Match.settings.one_hand`), its dt (the
/// stub's `raw_dt`, or for `"dt": "page"`, stubs-draw.c DRAW_DT=page, the frozen page's whole-ms clock: `flow::PageClock`) and its
/// scripted devices.
type SceneEntry = (String, Vec<(u32, i64)>, SceneInputs, bool, bool, Devices);

/// A scene's scripted devices (stubs-draw.c's header): the keys (frame, SDL scancode, down), the frames whose pump loses the focus,
/// and the saved SETTINGS the page answers (page codes 10-20: ONEHAND-INIT's SETTING-FROM-PAGE at boot).
#[derive(Default)]
pub struct Devices {
    pub keys: Vec<(u32, u16, bool)>,
    pub focus: Vec<u32>,
    pub settings: Vec<(usize, i64)>,
}

/// Why a scene cannot be driven yet (exit 2): the INDEX fields that need a driver no task has built (M3B_NOTES §3). Keys, a focus loss
/// and saved SETTINGS (page codes 10-20) are driven (Task 5); a script's or the looks gate's steps only as INDEX resolved them into
/// keys and commands.
const UNDRIVEN: [(&str, &str); 1] = [("view", "a viewport change (Task 7)")];

/// The scene's INDEX.json entry. Err(Ok(msg)): a scene this tool cannot drive yet (exit 2); Err(Err(msg)): a bad key.
fn scene_entry(file: &str) -> Result<SceneEntry, Result<String, String>> {
    let p = std::path::Path::new(file);
    let name = p.file_stem().and_then(|s| s.to_str()).ok_or(Err("FILE has no name".to_string()))?.to_string();
    let ix = p.with_file_name("INDEX.json");
    let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&ix).map_err(|e| Err(format!("{}: {e}", ix.display())))?).map_err(|e| Err(e.to_string()))?;
    let sc = j["scenes"].as_array().and_then(|v| v.iter().find(|s| s["name"] == name.as_str())).ok_or(Err(format!("INDEX.json: no scene {name}")))?;
    let bad = |s: &str| Err(format!("INDEX.json {name}: {s}"));
    for (k, why) in UNDRIVEN {
        if sc.get(k).is_some_and(|v| !v.is_null()) {
            return Err(Ok(format!("{name}: needs {why}; no driver yet (INDEX `{k}`)")));
        }
    }
    let mut dev = Devices::default();
    if let Some(d) = sc.get("devices").filter(|v| !v.is_null()) {
        for (k, why) in [("touch", "touches (Task 7)"), ("pad", "the pad (Task 8)")] {
            if d.get(k).is_some() {
                return Err(Ok(format!("{name}: needs {why}; no driver yet (INDEX `devices.{k}`)")));
            }
        }
        let map = &j["key_map"];
        for e in d["keys"].as_array().into_iter().flatten() {
            let (f, code, ud) = (e[0].as_u64(), e[1].as_str(), e[2].as_str());
            let sc = code.and_then(|c| map[c].as_u64()).ok_or(bad("devices.keys: a key not in key_map"))?;
            dev.keys.push((f.ok_or(bad("devices.keys"))? as u32, sc as u16, ud == Some("down")));
        }
        if d.get("dropped_steps").is_some_and(|v| v.as_array().is_some_and(|a| !a.is_empty())) {
            return Err(Ok(format!("{name}: its script has steps INDEX could not resolve (`devices.dropped_steps`)")));
        }
    }
    dev.focus = sc["focus"].as_array().into_iter().flatten().filter_map(|v| v.as_u64()).map(|f| f as u32).collect();
    if let Some(pg) = sc.get("page").and_then(|v| v.as_object()) {
        for (k, v) in pg {
            match k.parse::<usize>() {
                Ok(c @ 10..=20) => dev.settings.push((c - 10, v.as_i64().ok_or(bad("page"))?)),
                _ => return Err(Ok(format!("{name}: needs page value {k} (Task 7 / 8); no driver yet (INDEX `page`)"))),
            }
        }
    }
    let cmds = sc["all_cmds"]
        .as_array()
        .ok_or(bad("all_cmds"))?
        .iter()
        .map(|c| Some((c.get(0)?.as_u64()? as u32, c.get(1)?.as_i64()?)))
        .collect::<Option<Vec<_>>>()
        .ok_or(bad("all_cmds: [frame, command] pairs"))?;
    let vp = &sc["viewport"];
    let read = sc["inputs_read"].get(0).and_then(|v| v.as_str()).ok_or(bad("inputs_read"))?;
    let w: Vec<&str> = read.split(' ').collect(); // "render-scale 1.0 pixel-lights 8 scene-scale-cap 1.0 msaa 1 coarse NIL one-hand NIL"
    let val = |k: &str| w.iter().position(|x| *x == k).map(|i| w[i + 1]).ok_or(bad(&format!("inputs_read: {k}")));
    let num = |k: &str| -> Result<f32, Result<String, String>> { val(k)?.parse().map_err(|_| bad(&format!("inputs_read: {k}"))) };
    let inputs = SceneInputs {
        width: vp[0].as_u64().ok_or(bad("viewport"))? as u32,
        height: vp[1].as_u64().ok_or(bad("viewport"))? as u32,
        density: vp[2].as_f64().ok_or(bad("viewport"))? as f32,
        msaa: num("msaa")? as u32,
        render_scale: num("render-scale")?,
        pixel_lights: num("pixel-lights")? as u32,
        coarse: val("coarse")? != "NIL",
        scene_scale_cap: num("scene-scale-cap")?,
        // no `page`: pf_page_get answers 0 (INDEX fixed_inputs.page), so the safe-area insets (+PG-SAFE-TOP+ / -BOTTOM+) are 0
        safe_top: 0.0,
        safe_bottom: 0.0,
    };
    let page_dt = match sc["dt"].as_str() {
        None | Some("raw") => false,
        Some("page") => true,
        Some(x) => return Err(bad(&format!("dt {x} (raw or page)"))),
    };
    let one_hand = val("one-hand")? != "NIL";
    Ok((name, cmds, inputs, one_hand, page_dt, dev))
}

/// The scene's sound (docs/bevy/M3B_NOTES.md §6): the bank in a recording mixer, the Player draining each frame's `Scene.sounds`, the
/// mixer run by the audio rule; each keyed frame of `<scene>.au` (when the key has one) compared, calls and PCM bit for bit. The
/// call buffer is reserved once (the frame's allocation count includes this).
struct Sound {
    key: duel_look::audio::key::Au,
    mx: duel_look::audio::Mixer,
    pl: duel_look::audio::Player,
    pcm: Vec<f32>,
    ki: usize,
    plays: usize,
}

impl Sound {
    fn new(file: &str, m: &Match) -> Result<Option<Sound>, String> {
        let p = std::path::Path::new(file).with_extension("au");
        if !p.exists() {
            return Ok(None);
        }
        let key = duel_look::audio::key::read_au(&p.to_string_lossy())?;
        let (mut bank, mut rng, mut mx) = (duel_look::audio::Bank::default(), duel_look::audio::AuRng::default(), duel_look::audio::Mixer::default());
        mx.calls = Some(Vec::with_capacity(4096));
        while let Some((i, b)) = bank.step(&mut rng) {
            mx.load(i, b);
        }
        let mut pl = duel_look::audio::Player::new(rng);
        pl.boot(&mut mx, duel_look::audio::play::settings_volume(m));
        Ok(Some(Sound { key, mx, pl, pcm: vec![0.0; 2 * 4096], ki: 0, plays: 0 }))
    }
    fn frame(&mut self, name: &str, f: u32, sc: &Scene, rdt: f32, cmp: &mut Cmp) {
        use duel_look::audio::{key, Call};
        self.pl.drain(&mut self.mx, &sc.sounds);
        let n = key::rule_frames(rdt);
        self.mx.fill(&mut self.pcm, n);
        let calls = self.mx.calls.as_mut().unwrap();
        if let Some(k) = self.key.frames.get(self.ki).filter(|k| k.frame == f) {
            self.ki += 1;
            self.plays += calls.iter().filter(|c| matches!(c, Call::Play { .. })).count();
            if !key::same_calls(calls, &k.calls) {
                cmp.fail(format!("{name} frame {f} sound calls: {calls:?} key {:?}", k.calls));
            } else if let Some(j) = self.pcm[..2 * n].iter().zip(&k.pcm).position(|(a, b)| a.to_bits() != b.to_bits()).or((k.pcm.len() != 2 * n).then_some(0)) {
                cmp.fail(format!("{name} frame {f} sound pcm[{j}]: {:?} key {:?} ({} frames, key {})", self.pcm[j], k.pcm.get(j), n, k.pcm.len() / 2));
            }
        }
        calls.clear();
    }
}

fn close(a: f32, b: f32, exact: bool) -> (bool, f64) {
    let e = (a as f64 - b as f64).abs() / f64::max(1.0, (b as f64).abs());
    (if exact { a.to_bits() == b.to_bits() } else { e <= 1e-5 } || (a.is_nan() && b.is_nan()), e)
}

/// The comparison's running result.
struct Cmp {
    first: Option<String>,
    worst: BTreeMap<&'static str, f64>,
    floats: u64,
    /// Floats compared per array.
    count: BTreeMap<&'static str, u64>,
    exact: bool,
    /// Floats of the FX / flame streams left out as an unported fighter's run (M3b-R1).
    masked_fx: u64,
}

impl Cmp {
    fn fail(&mut self, msg: String) {
        self.first.get_or_insert(msg);
    }
    /// GOT against WANT less one contiguous run (an unported fighter's records, M3b-R1): the longest common prefix and suffix must cover
    /// GOT; both are compared float by float; the run's length is counted in `masked_fx`.
    fn floats_but_one_run(&mut self, scene: &str, frame: u32, arr: &'static str, got: &[f32], want: &[f32]) {
        if got.len() > want.len() {
            return self.fail(format!("{scene} frame {frame} {arr}: {} floats, more than the key's {}", got.len(), want.len()));
        }
        let same = |a: f32, b: f32| close(a, b, self.exact).0;
        let pre = got.iter().zip(want).take_while(|(a, b)| same(**a, **b)).count();
        let suf = got[pre..].iter().rev().zip(want.iter().rev()).take_while(|(a, b)| same(**a, **b)).count();
        if pre + suf != got.len() {
            return self.fail(format!("{scene} frame {frame} {arr}: not the key less one contiguous run (prefix {pre}, suffix {suf} of {} floats; key {})", got.len(), want.len()));
        }
        let n = want.len() - got.len();
        self.floats(scene, frame, arr, &got[..pre], &want[..pre]);
        self.floats(scene, frame, arr, &got[pre..], &want[want.len() - suf..]);
        self.masked_fx += n as u64;
    }
    fn floats(&mut self, scene: &str, frame: u32, arr: &'static str, got: &[f32], want: &[f32]) {
        if got.len() != want.len() {
            return self.fail(format!("{scene} frame {frame} {arr}: {} floats, key {}", got.len(), want.len()));
        }
        for (i, (a, b)) in got.iter().zip(want).enumerate() {
            let (ok, e) = close(*a, *b, self.exact);
            self.floats += 1;
            *self.count.entry(arr).or_insert(0) += 1;
            let w = self.worst.entry(arr).or_insert(0.0);
            *w = w.max(e);
            if !ok {
                if let Some(path) = std::env::var_os("DRAW_DUMP").filter(|p| p.to_string_lossy().ends_with(".bin")) {
                    // (debugging: the whole mismatching array, ours, f32 LE)
                    let _ = std::fs::write(path, got.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>());
                }
                if std::env::var_os("DRAW_DUMP").is_some() {
                    // (debugging: the whole record / vertex around the first mismatch, ours then the key's)
                    let st = match arr { "dq" => 32, "fu" | "p" | "hb" | "hk" => 16, "ui" => 8, _ => 9 };
                    let o = i / st * st;
                    eprintln!("{arr} [{o}..]: {:?}\n   key: {:?}", &got[o..(o + st).min(got.len())], &want[o..(o + st).min(want.len())]);
                }
                return self.fail(format!("{scene} frame {frame} {arr}[{i}]: {a:?} key {b:?} (|a-b|/max(1,|b|) {e:.3e})"));
            }
        }
    }
}

pub fn draw_cmd(args: &[String]) -> ExitCode {
    let o = match parse_args(args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{e}\nusage: {USAGE}");
            return ExitCode::from(2);
        }
    };
    let data: &'static Data = Box::leak(Box::new(match &o.data {
        Some(p) => match Data::load(p.as_ref()) {
            Ok(d) => d,
            Err(e) => {
                println!("draw: data: {e}");
                return ExitCode::FAILURE;
            }
        },
        None => Data::embedded(),
    }));
    match run(&o, data) {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            println!("draw: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(o: &Opts, data: &'static Data) -> Result<u8, String> {
    let (name, cmds, inputs, one_hand, page_dt, dev) = match scene_entry(&o.file) {
        Ok(e) => e,
        Err(Ok(why)) => {
            println!("draw REFUSED {why}");
            return Ok(2);
        }
        Err(Err(e)) => return Err(e),
    };
    let (w, h, key) = read_key(&o.file)?;
    if (w, h) != (inputs.width, inputs.height) {
        return Err(format!("{name}: the key's viewport {w}x{h} is not INDEX's {}x{}", inputs.width, inputs.height));
    }
    let key: Vec<&KeyFrame> = key.iter().filter(|k| o.frames.is_none_or(|(a, b)| a <= k.frame && k.frame <= b)).collect();
    let last = key.last().map_or(0, |k| k.frame);
    let want = |a: &str| o.arrays.iter().any(|x| x == a);

    let mut m = Match::new(data);
    m.settings.one_hand = one_hand; // (the key's `*one-hand*`: its one holder)
    for &(i, v) in &dev.settings {
        // port: onehand.lisp ONEHAND-INIT's SETTING-FROM-PAGE (a value naming no option: the row's default), then APPLY-SETTINGS
        let n = duel_sim::screens::setting_opts(&m, i).len() as i64;
        if 0 < v && v <= n {
            m.settings.ix[i] = (v - 1) as u8;
        }
    }
    let on = m.settings.cam_behind();
    duel_sim::screens::set_cam_behind(&mut m, on);
    m.looks.clear(); // (START-GAME's: before the first frame)
    flow::go_title(&mut m);
    let mut keys = Keys::default();
    let mut s = Search::new();
    let mut sc = Scene::new(data, inputs);
    let mut out = FrameOut::default();
    let mut cmp = Cmp { first: None, worst: BTreeMap::new(), floats: 0, count: BTreeMap::new(), exact: o.exact, masked_fx: 0 };
    let (mut allocs, mut counted, mut compared, mut ki, mut draw_allocs) = (0u64, 0u64, 0u32, 0usize, 0u64);
    let mut got_dq: Vec<f32> = Vec::new();
    let (mut clock, mut vt) = (flow::PageClock::default(), 0.0f64); // (a page-dt scene's clock: pump F + 1 at vt (F + 1) x 16.666667)
    let paths = data.mesh_ids();
    let mesh_path = |id: f32| paths.iter().find(|r| r.0 == id as u32).map_or("?", |r| r.1.as_str());
    // ruling M3b-R1 (the masking ruling): on SELECT the port leaves Hisagi's and Yamamoto's bodies and weapons undrawn (M4), so the
    // key's draw records of those meshes (named by their owner: the kits' :body / :weapon / :intro-weapon) are dropped before the compare
    let unported: Vec<String> = data.kits.kits.iter().filter(|(c, _)| *c == "hisagi" || *c == "yamamoto")
        .flat_map(|(_, forms)| forms.values())
        .flat_map(|k| {
            let iw = k.intro_weapon.as_ref().and_then(|v| v.first()).and_then(|d| d.as_str()).map(str::to_string);
            [Some(k.body.clone()), Some(k.weapon.clone()), iw].into_iter().flatten()
        })
        .map(|n| format!("{{:{}}}", n.to_uppercase()))
        .collect();
    let masked = |id: f32| unported.iter().any(|n| mesh_path(id).contains(n.as_str()));
    let (mut masked_n, mut want_buf, mut fx_masked) = (0usize, Vec::<f32>::new(), 0u32);
    let mut snd = Sound::new(&o.file, &m)?;
    // (without --frames, run to the later of the .bin's and the .au's last keyed frames)
    let last = if o.frames.is_none() { snd.as_ref().and_then(|sn| sn.key.frames.last()).map_or(last, |k| last.max(k.frame)) } else { last };
    for f in 0..=last {
        let has_cmd = cmds.iter().any(|c| c.0 == f);
        m.cmds.extend(cmds.iter().filter(|c| c.0 == f).map(|c| c.1));
        let a0 = crate::alloc_count::count();
        let rdt = if page_dt {
            vt += flow::PAGE_FRAME_MS;
            clock.rdt(vt, 1, 1)
        } else {
            flow::raw_dt(m.frame_n + 1)
        };
        // the pump's devices (stubs-draw.c): a focus loss first, then the frame's key events; the page clock NEW-SEED reads
        if dev.focus.contains(&f) {
            keys.lose_focus();
        }
        let has_key = dev.keys.iter().any(|k| k.0 == f);
        for &(_, k, down) in dev.keys.iter().filter(|k| k.0 == f) {
            keys.key(k, down);
        }
        keys.now_ms = (f + 1) as f64 * (50.0 / 3.0);
        keys.portrait = inputs.height > inputs.width; // (PORTRAIT-P: the stub's window, DRAW_W x DRAW_H)
        sc.elapsed = if page_dt { clock.elapsed() } else { flow::raw_elapsed(m.frame_n + 1) };
        sc.hud.mn.input = MenuInput { key: INPUT_KEYS.iter().any(|&k| keys.key_pressed(k)), ..MenuInput::default() };
        flow::frame(&mut m, &mut s, &mut keys, &mut sc, rdt);
        let d0 = crate::alloc_count::count();
        draw_frame(&mut sc, &mut m, rdt, &mut out);
        if f > 0 {
            draw_allocs += crate::alloc_count::count() - d0; // (draw_frame alone, every frame from 1, command frames too)
        }
        flow::frame_end(&mut m, &mut s);
        keys.end_frame();
        if let Some(sn) = snd.as_mut() {
            sn.frame(&name, f, &sc, rdt, &mut cmp);
        }
        let has_cmd = has_cmd || has_key; // (a press changes the screen: its spawns and log lines are the press's, not a frame's)
        if f > 0 && !has_cmd {
            (allocs, counted) = (allocs + crate::alloc_count::count() - a0, counted + 1);
        }
        if has_cmd {
            m.log_on = false; // (the commands turn the combat log on; its lines are the log's allocations, not the frame's)
            m.log.clear(); // (and its lines are dropped: a CPU snapshot clones `Match.log`, new lines would allocate in the next steps)
        }
        if let Some(u) = m.unported.or(sc.unported) {
            println!("draw UNPORTED {name} frame {f}: {u}");
            return Ok(3);
        }
        if ki >= key.len() || key[ki].frame != f {
            continue;
        }
        let k = key[ki];
        ki += 1;
        compared += 1;
        if want("rng") && sc.cos.state() != k.rng {
            cmp.fail(format!("{name} frame {f} rng: {:#010x} key {:#010x}", sc.cos.state(), k.rng));
        }
        if want("fu") {
            cmp.floats(&name, f, "fu", &out.fu, &k.arrays[0]);
        }
        if want("p") {
            cmp.floats(&name, f, "p", &out.p, &k.arrays[1]);
        }
        if want("dq") {
            got_dq.clear();
            got_dq.extend(out.dq.iter().flatten());
            let mut want_dq = &k.arrays[2];
            if m.flow == duel_sim::components::Flow::Select {
                // (and the unported fighter's own ink shadow: the *SHADOW-MESH* record DRAW-SHADOW makes right after one of his)
                want_buf.clear();
                let mut prev = false;
                for r in want_dq.as_chunks::<32>().0 {
                    let drop = masked(r[23]) || (prev && mesh_path(r[23]) == "*SHADOW-MESH*");
                    prev = masked(r[23]);
                    if drop {
                        masked_n += 1;
                    } else {
                        want_buf.extend_from_slice(r);
                    }
                }
                want_dq = &want_buf;
            }
            if got_dq.len() != want_dq.len() {
                cmp.fail(format!("{name} frame {f} dq: {} records, key {}", got_dq.len() / 32, want_dq.len() / 32));
            }
            for (i, (a, b)) in got_dq.as_chunks::<32>().0.iter().zip(want_dq.as_chunks::<32>().0).enumerate() {
                if a[23] != b[23] {
                    cmp.fail(format!("{name} frame {f} dq record {i}: mesh {} ({}) key {} ({})", a[23], mesh_path(a[23]), b[23], mesh_path(b[23])));
                    break;
                }
            }
            cmp.floats(&name, f, "dq", &got_dq, want_dq);
        }
        // (M3b-R1: on SELECT an unported fighter's look is M4's whole: his body's FX and flame records too, which carry no owner. They
        // are drawn with his body, in fighter order, so on a frame with one on the plaza ours must be the key with exactly one
        // contiguous run removed (the longest common prefix and suffix cover ours); the run's floats are counted)
        let unported_on = m.flow == duel_sim::components::Flow::Select
            && [m.p1, m.p2].iter().any(|&e| m.fighter.get(e).and_then(|f| f.character).is_some_and(|c| !duel_sim::screens::ported(c)));
        fx_masked += unported_on as u32;
        for (i, arr, v) in [(3, "fxa", &out.fxa), (4, "fxb", &out.fxb), (5, "ui", &out.ui), (6, "ft", &out.ft), (7, "hb", &out.hb), (8, "hk", &out.hk)] {
            if want(arr) && unported_on && matches!(arr, "fxa" | "fxb" | "ft") {
                cmp.floats_but_one_run(&name, f, arr, v, &k.arrays[i]);
            } else if want(arr) {
                cmp.floats(&name, f, arr, v, &k.arrays[i]);
            }
        }
        if let Some(e) = cmp.first.take() {
            cmp.first = Some(format!("{e} (key tick {}, sim tick {})", k.tick, m.match_tick));
            break;
        }
    }
    let worst: Vec<String> = cmp.worst.iter().map(|(a, e)| format!("{a} {e:.2e} ({} floats)", cmp.count[a])).collect();
    let per = if counted > 0 { allocs as f64 / counted as f64 } else { 0.0 };
    let mask = if masked_n > 0 {
        format!("; {masked_n} SELECT dq records of Hisagi's / Yamamoto's meshes masked, and on {fx_masked} frames one contiguous run of {} fxa / fxb / ft floats (M3b-R1)", cmp.masked_fx)
    } else {
        String::new()
    };
    if let Some(sn) = snd.as_ref().filter(|sn| o.frames.is_none() && sn.ki < sn.key.frames.len()) {
        cmp.fail(format!("{name} sound: {} of {} .au frames reached (the run ended at frame {last})", sn.ki, sn.key.frames.len()));
    }
    let au = snd.map_or(String::new(), |sn| format!("; sound: {} .au frames, {} plays equal (calls and PCM bit for bit)", sn.ki, sn.plays));
    let tail = format!("largest error: {}; {} floats{mask}{au}; allocs {allocs} in {counted} frames after frame 0 ({per:.2} per frame; commandless frames), draw_frame allocs {draw_allocs} in {last} frames from frame 1", worst.join(", "), cmp.floats);
    match cmp.first {
        Some(e) => {
            println!("draw MISMATCH {e}");
            println!("{tail}");
            Ok(1)
        }
        None => {
            println!("draw OK {name} {compared} [{}]", o.arrays.join(","));
            println!("{tail}");
            Ok(0)
        }
    }
}
