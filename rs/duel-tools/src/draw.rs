//! `duel-tools draw --check FILE.bin [--arrays LIST] [--frames A-B] [--skip A-B]... [--exact] [--log] [--unretire] [--data DIR]`: replays a draw-key scene
//! (docs/bevy/M3A_NOTES.md §1, §5) with the key's inputs and compares each keyed frame's `FrameOut` with the key.
//!
//! The scene's commands, viewport and fixed inputs come from FILE's INDEX.json (same directory, entry named by FILE's stem). Each
//! frame is the game loop's three calls: `flow::frame` (dt `raw_dt` of the next pump), `duel_look::draw_frame`, `flow::frame_end`.
//! Key frame F is pump F + 1. dt: `raw_dt` of the pump, or for a scene whose INDEX entry says `"dt": "page"` the frozen page's clock
//! (`flow::PageClock::after_startup` at vt = (F + 2) x 16.666667 ms, as stubs-draw.c DRAW_DT=page feeds the native image). `--arrays`: the arrays compared (default every one:
//! `fu,p,dq,fxa,fxb,ui,ft,hb,hk,rng,sound`; `rng` the cosmetic RNG's state, `sound` the `.au` below). Nothing is masked: every float of a compared array is compared (Task 7 removed the last
//! test-only mask). The commands are INDEX `all_cmds` (a script's too), the fixed inputs the scene's own `inputs_read` (each entry: the
//! fixed ones must agree, and the run's own start and end readings must be INDEX's); the devices (keys, fingers, focus losses, page
//! values, viewport changes, the pad: draw_dev.rs) as the stub's pump applies them. A scene that needs a driver no task has built (a
//! page code no scene's ONEHAND-INIT reads, a `from_*` source INDEX does not resolve, a script step it could not) is refused (exit 2). When the key has
//! `<scene>.vpad`, every read of a human vpad (rollouts included) is compared with it, byte for byte.
//! Tolerance: `|a - b| <= 1e-5 max(1, |b|)` per float (`--exact`: bit for bit); a record count, a stream length, a mesh id and the RNG
//! state exactly.
//! Prints `draw OK <scene> <frames>` (exit 0) or the first mismatch (scene, frame, array, index, both values; exit 1), a line with
//! the largest error per array, and the heap allocations: the whole frame's (sink and draw included) in the frames after frame 0
//! that run no command (the combat log off after the commands' frame, as the sim's 0-alloc gate), and `draw_frame`'s alone in every
//! frame from frame 1 (command frames too). A Lisp error (`Match.fatal`) stops the replay with `draw HALT <scene> frame <f>: game-frame: …`
//! (exit 1: no keyed scene halts); exit 2: bad arguments.
//! When the key has `<scene>.au`, the scene's sound is replayed too (M3B_NOTES §6: the bank, the Player draining each frame's
//! `Scene.sounds`, the mixer run by the audio rule) and every keyed `.au` frame is compared, calls and PCM bit for bit; without
//! `--frames`, a run that stops before the `.au`'s last keyed frame fails.
//! `--skip A-B` (repeatable): the keyed frames A..=B are replayed but not compared (arrays, sound): a window not ported yet. The run
//! still reaches the key's last keyed frame (of `--frames`' range), so a window over a scene's last frames replays that tail too.
//! `--log`: after the result, every LOG-MSG line the frames made (`Scene.msgs`: `duel -> …`, the probes' lines; a command frame's
//! `duel probe …` / `duel hisagi …` lines from the match log; a kit probe's `Scene.lines`), one `log F: LINE` each.
//! A scene in RETIRED (a change the user asked for after the port moved some of its arrays on purpose: docs/bevy/PARITY_RETIRED.md) is
//! replayed whole with every other array, its human vpad reads and fixed-input readings compared as before, only the arrays RETIRED
//! names for it (`rng` and `sound` among them) left out: it prints `draw RETIRED <scene> (DEVLOG §N: <given up> not compared) <frames>
//! [<compared>]` and fails (exit 1) on a mismatch in what is compared, a halt or an allocation (either count above 0). `--unretire`
//! ignores RETIRED (what `--arrays` names is compared): run a scene one array at a time with it to measure what a change moved.
//! With `DRAW_DUMP` set in the environment, the first mismatch also prints its whole record / vertex, ours and the key's (stderr); when
//! its value ends in `.bin`, our whole mismatching array is also written there (f32 LE).
use duel_data::Data;
use duel_look::{draw_frame, FrameOut, Scene, SceneInputs};
use duel_sim::cpu::Search;
use duel_sim::flow;
use duel_look::hud::menu::{MenuInput, INPUT_KEYS};
use duel_look::touch::TouchDeck;
use duel_sim::screens::ScreenInput;
use duel_sim::state::Match;
use std::collections::BTreeMap;
use std::process::ExitCode;

pub const USAGE: &str = "duel-tools draw --check FILE.bin [--arrays fu,p,dq,fxa,fxb,ui,ft,hb,hk,rng,sound] [--frames A-B] [--skip A-B]... [--exact] [--log] [--unretire] [--data DIR]";
/// The arrays (and `rng`, `sound`) a requested change moved on purpose, per scene, by the change's DEVLOG § (docs/bevy/PARITY_RETIRED.md
/// lists each one): (DEVLOG §, the arrays given up, the scenes). Every other array of such a scene is still compared as before.
const RETIRED: &[(&str, &[&str], &[&str])] = &[
    // DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only), 82 scenes: each array measured alone with `--unretire` over the
    // whole scene (--exact, then the tolerance); an array listed moved, every other one still matches as before (hb and hk in all 82,
    // ui in 66, fxb in 65, dq in 46, fu / fxa / ft / rng in 45, p in 15, sound in 11; cine-ic-kessa-getsuga's fxa within the tolerance, as before the batch)
    ("DEVLOG §886", &["fu", "p", "dq", "fxa", "fxb", "ui", "ft", "rng", "sound"], &["battle-2001", "battle-2003", "battle-2005", "battle-2006", "battle-2011", "battle-2012", "battle-2016", "battle-2018", "battle-2025", "battle-2028", "battle-2041", "battle-2047"]),
    ("DEVLOG §886", &["fu", "p", "dq", "fxa", "fxb", "ft", "rng", "sound"], &["portrait-2028"]),
    ("DEVLOG §886", &["fu", "p", "dq", "fxa", "ui", "ft", "rng", "sound"], &[
        "battle-2004", "page-turbo-ik",
    ]),
    // DUEL_HITFEEL batch 2 (B, the damage poses on the victim's drawn pose, presentation only): of the 139 scenes only t5-hitboxes
    // moved an array batch 1 had kept (dq, the victim's drawn body; measured alone with `--unretire`); hb and hk still match
    ("DEVLOG §886 + §888", &["fu", "p", "dq", "fxa", "fxb", "ui", "ft", "rng", "sound"], &[
        "t5-hitboxes",
    ]),
    ("DEVLOG §886", &["fu", "p", "dq", "fxa", "ft", "rng", "sound"], &["focus", "insets", "portrait-2005", "portrait-2041"]),
    ("DEVLOG §886", &["fu", "dq", "fxa", "ui", "ft", "rng", "sound"], &[
        "cine-ya-tenchi",
    ]),
    ("DEVLOG §886", &["fu", "dq", "fxa", "fxb", "ft", "rng", "sound"], &[
        "footprints-ya", "segs-ya-blaze", "segs-ya-shikai",
    ]),
    ("DEVLOG §886", &["fu", "dq", "fxa", "ft", "rng", "sound"], &["practice-hud", "segs-ya-bankai", "segs-ya-bk-as", "topdown-ya"]),
    // STYLE_INKWASH step 2 (DEVLOG §890 + §892: the ink-wash battle effects, presentation only, the six lanes merged on ink-batch):
    // every array not already given up measured alone with `--unretire` over the whole scene (--exact, then the tolerance; 1134
    // runs): 82 scenes move, 99 arrays: ft in all 82 (the toon batch: ink palettes, Kenpachi's aura in nearly every scene he is in,
    // the Bankai blade's smoke thread), fxa in 20 (the ink stamps' damp-paper backing, the trails); fu p dq fxb ui hb hk rng sound
    // move in none. 30 of the 82 were retired by §886 / §890 (they move ft, or fxa and ft, now too), 52 newly; 2 scenes stay OK.
    ("DEVLOG §886 + §892", &["p", "fxa", "ft", "sound"], &[
        "cine-hs-koshu", "cine-hs-kubikake", "cine-hs-kusari-ame", "cine-hs-raiden", "cine-ic-kessa-kikon", "cine-ic-rush-kikon",
        "cine-soul-break", "cine-ya-blaze-shiranui", "cine-ya-ennetsu", "cine-ya-higashi", "cine-ya-minami", "cine-ya-nadegiri",
        "cine-ya-nishi", "cine-ya-shiranui", "hold-ya-87930",
    ]),
    ("DEVLOG §886 + §892", &["p", "ft", "sound"], &["hold-ya-87650"]),
    ("DEVLOG §886 + §892", &["p", "ft"], &["cine-hs-awaken", "cine-ic-haste-kikon", "cine-ic-kessa", "cine-intro", "cine-ken-bankai", "cine-ken-nozarashi", "cine-ya-awaken", "page-nozarashi", "results-0"]),
    // The ink-wash prototype (§890, on ink-spike) measured these 18 scenes first, kept through §886 for fxa and ft (cine-ic-kessa-
    // getsuga's fxa within the tolerance); step 2 moves nothing more in them
    ("DEVLOG §886 + §890 + §892", &["p", "fxa", "ft", "sound"], &[
        "cine-84006", "cine-84007", "cine-84008", "cine-84094", "cine-84094-portrait", "cine-84095", "cine-84096", "cine-84097",
        "cine-hs-kagi-gari", "cine-hs-kare", "cine-hs-kare-portrait", "cine-hs-kari", "cine-hs-kosa", "cine-ic-chain-kikon",
        "cine-ic-heavy-kikon", "reduced",
    ]),
    // Ichigo's two Getsuga Kikons redrawn from the anime in paint flakes (DEVLOG §963, presentation only; the user, 2026-12-25): each array measured
    // alone with `--unretire` over the whole scene (--exact): fu dq fxb ui rng moved beside the earlier p fxa ft sound; hb and hk still match
    ("DEVLOG §886 + §890 + §892 + §963", &["fu", "p", "dq", "fxa", "fxb", "ui", "ft", "rng", "sound"], &["cine-ic-kessa-getsuga", "cine-ic-kikon"]),
    // The 3 Hisagi strips: ft since the prototype, fxa since step 2 (the trails)
    ("DEVLOG §890 + §892", &["fxa", "ft"], &["strips-hs-kb", "strips-hs-r2", "strips-hs-s"]),
    // Retired by step 2 only (nothing given up before it)
    ("DEVLOG §892", &["fxa", "ft"], &["probe-hs", "strips-hs-bk"]),
    ("DEVLOG §892", &["ft"], &["cine-ko", "deck-83000", "deck-83010", "deck-87030", "deck-87446", "forms-hisagi", "forms-ichigo", "forms-ken-p1", "forms-ken-p2", "forms-yamamoto", "hud-hs", "hud-ya", "page-ko", "portrait-2501", "practice-pause", "practice-pause-phone", "practice-phone", "probe-ya", "quiet-2394", "quiet-2395", "quiet-2396", "quiet-2397", "quiet-2500", "quiet-2501", "quiet-2503", "quiet-83000", "quiet-83001", "quiet-83002", "quiet-83010", "quiet-83012", "quiet-84000", "quiet-84001", "quiet-84004", "quiet-84005", "quiet-87000", "quiet-87446", "quiet-87600", "results-2", "rotate", "sheet-83980", "sheet-83986", "slowmo-2513", "t5-cards", "t5-nodraw", "t5-softflame", "touch-hold"]),
    // Rukia on SELECT (DUEL_RUKIA_CORE §14, DEVLOG §910; the user: 「退役舊測試（建議）」): the fifth card moves the SELECT / menu / touch scenes' arrays
    // and the seeded random CPU-vs-CPU pick (debug 2000-2099) now draws from 5 fighters. Each array measured alone with `--unretire` over the
    // whole scene (the first mismatch counts; given-up arrays of earlier changes are kept in the same row)
    ("DEVLOG §886 + §910", &["fu", "dq", "fxa", "ft", "hb", "hk", "rng", "sound"], &[
        "controls", "hint-on", "select-2404", "settings-saved",
    ]),
    ("DEVLOG §886 + §910", &["fu", "p", "dq", "fxa", "ft", "hb", "hk", "rng", "sound"], &[
        "pad", "sound",
    ]),
    ("DEVLOG §892 + §910", &["fu", "ft", "hb", "hk"], &[
        "pause", "results-1",
    ]),
    // SELECT as one paper scroll (DUEL_LISP_HUD §18, DEVLOG §958): its camera stands elsewhere, so the scene behind it moves fxa / fxb in
    // the scenes that show it. The touch scripts' taps on the old cards each confirm on the paper: their fights begin some 50-420 frames
    // earlier than the key's, so nothing of them is compared, their vpad reads neither ("vpad"): they run whole, for a halt and the
    // allocations (the thumb's vpad stays compared in touch-hold, rotate, insets, reduced)
    // Lille's sixth card (DEVLOG §962): the scroll passes his page from frame 480, so the cosmetic stream (rng) diverges there; p and ui still match
    ("DEVLOG §892 + §910 + §958 + §962", &["fu", "dq", "fxa", "fxb", "ft", "hb", "hk", "rng", "sound"], &["menus"]),
    ("DEVLOG §892 + §910 + §958", &["fu", "fxa", "fxb", "ft", "hb", "hk"], &["select-ya"]),
    ("DEVLOG §958", &["fu", "p", "dq", "fxa", "fxb", "ui", "ft", "hb", "hk", "rng", "sound", "vpad"], &[
        "touch-fight", "touch-fight-dpr", "touch-fight-h", "touch-menus", "touch-menus-h",
    ]),
];

/// The DEVLOG § that retired arrays of SCENE's comparison, and those arrays, if one did.
fn retired(scene: &str) -> Option<(&'static str, &'static [&'static str])> {
    RETIRED.iter().find(|r| r.2.contains(&scene)).map(|r| (r.0, r.1))
}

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
    /// `--log`: print the frames' LOG-MSG lines after the result.
    log: bool,
    /// `--skip A-B` (repeatable): keyed frames A..=B replayed but not compared (arrays and sound), a window another task owns.
    skip: Vec<(u32, u32)>,
    /// `--unretire`: compare a RETIRED scene's given-up arrays too (to measure what a change moved).
    unretire: bool,
}

fn parse_args(a: &[String]) -> Result<Opts, String> {
    let mut o = Opts { file: String::new(), arrays: "fu,p,dq,fxa,fxb,ui,ft,hb,hk,rng,sound".split(',').map(String::from).collect(), frames: None, data: None, exact: false, log: false, skip: Vec::new(), unretire: false };
    let mut it = a.iter();
    let list = |v: Option<&String>| -> Result<Vec<String>, String> { Ok(v.ok_or("a flag without its value")?.split(',').filter(|s| !s.is_empty()).map(String::from).collect()) };
    while let Some(x) = it.next() {
        match x.as_str() {
            "--check" => o.file = it.next().ok_or("--check without FILE")?.clone(),
            "--arrays" => o.arrays = list(it.next())?,
            "--data" => o.data = Some(it.next().ok_or("--data without DIR")?.clone()),
            "--exact" => o.exact = true,
            "--log" => o.log = true,
            "--unretire" => o.unretire = true,
            "--skip" => {
                let v = it.next().ok_or("--skip without A-B")?;
                let (a, b) = v.split_once('-').ok_or("--skip A-B")?;
                o.skip.push((a.parse().map_err(|_| "--skip A-B")?, b.parse().map_err(|_| "--skip A-B")?));
            }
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
        if !(ARRAYS.contains(&x.as_str()) || x == "rng" || x == "sound") {
            return Err(format!("--arrays: {x} (one of fu p dq fxa fxb ui ft hb hk rng sound)"));
        }
    }
    Ok(o)
}

/// A scene's INDEX entry: its name, commands (frame, command), fixed inputs (its starting viewport), its dt (the stub's `raw_dt`, or for
/// `"dt": "page"`, stubs-draw.c DRAW_DT=page, the frozen page's whole-ms clock: `flow::PageClock`), its scripted devices and its
/// `inputs_read` lines (the image's fixed-input readings at its start and end, a sorted set).
struct SceneEntry {
    name: String,
    cmds: Vec<(u32, i64)>,
    inputs: SceneInputs,
    page_dt: bool,
    dev: crate::draw_dev::Devices,
    reads: Vec<String>,
}

/// The fixed-input reading draw.lisp prints (`draw inputs start|end …`) for the run's state now.
fn reading(i: &SceneInputs, one_hand: bool) -> String {
    let b = |x: bool| if x { "T" } else { "NIL" };
    format!("render-scale {:?} pixel-lights {} scene-scale-cap {:?} msaa {} coarse {} one-hand {}", i.render_scale, i.pixel_lights, i.scene_scale_cap, i.msaa, b(i.coarse), b(one_hand))
}

/// The scene's INDEX.json entry. Err(Ok(msg)): a scene this tool cannot drive yet (exit 2); Err(Err(msg)): a bad key.
fn scene_entry(file: &str) -> Result<SceneEntry, Result<String, String>> {
    let p = std::path::Path::new(file);
    let name = p.file_stem().and_then(|s| s.to_str()).ok_or(Err("FILE has no name".to_string()))?.to_string();
    let ix = p.with_file_name("INDEX.json");
    let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&ix).map_err(|e| Err(format!("{}: {e}", ix.display())))?).map_err(|e| Err(e.to_string()))?;
    let sc = j["scenes"].as_array().and_then(|v| v.iter().find(|s| s["name"] == name.as_str())).ok_or(Err(format!("INDEX.json: no scene {name}")))?;
    let bad = |s: &str| Err(format!("INDEX.json {name}: {s}"));
    let dev = crate::draw_dev::parse(&name, sc, &j)?;
    let cmds = sc["all_cmds"]
        .as_array()
        .ok_or(bad("all_cmds"))?
        .iter()
        .map(|c| Some((c.get(0)?.as_u64()? as u32, c.get(1)?.as_i64()?)))
        .collect::<Option<Vec<_>>>()
        .ok_or(bad("all_cmds: [frame, command] pairs"))?;
    let vp = &sc["viewport"];
    let reads: Vec<String> = sc["inputs_read"].as_array().ok_or(bad("inputs_read"))?.iter().filter_map(|v| v.as_str().map(String::from)).collect();
    // every reading: "render-scale 1.0 pixel-lights 8 scene-scale-cap 1.0 msaa 1 coarse NIL one-hand NIL"; the fixed ones (all but the
    // scale cap and one-hand, which DECK-UPDATE and the screens move) must agree between the start and the end
    let fixed = |r: &str| r.split(' ').collect::<Vec<_>>().chunks(2).filter(|kv| kv[0] != "scene-scale-cap" && kv[0] != "one-hand").map(|kv| kv.join(" ")).collect::<Vec<_>>();
    let first = reads.first().ok_or(bad("inputs_read: none"))?;
    if reads.iter().any(|r| fixed(r) != fixed(first)) {
        return Err(bad(&format!("inputs_read: the fixed inputs differ between the readings {reads:?}")));
    }
    let w: Vec<&str> = first.split(' ').collect();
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
        scene_scale_cap: 1.0, // (`*scene-scale-cap*` before the first DECK-UPDATE; the deck's afterwards)
        safe_top: dev.page.insets[0],
        safe_bottom: dev.page.insets[1],
    };
    if inputs.coarse != dev.page.coarse {
        return Err(bad("inputs_read's coarse is not the page's code 0"));
    }
    let page_dt = match sc["dt"].as_str() {
        None | Some("raw") => false,
        Some("page") => true,
        Some(x) => return Err(bad(&format!("dt {x} (raw or page)"))),
    };
    Ok(SceneEntry { name, cmds, inputs, page_dt, dev, reads })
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
    fn frame(&mut self, name: &str, f: u32, sc: &Scene, rdt: f32, cmp: &mut Cmp, skip: bool) {
        use duel_look::audio::{key, Call};
        self.pl.drain(&mut self.mx, &sc.sounds);
        let n = key::rule_frames(rdt);
        self.mx.fill(&mut self.pcm, n);
        let calls = self.mx.calls.as_mut().unwrap();
        if let Some(k) = self.key.frames.get(self.ki).filter(|k| k.frame == f) {
            self.ki += 1;
            if !skip {
                self.plays += calls.iter().filter(|c| matches!(c, Call::Play { .. })).count();
            }
            if skip {
                // (a --skip window: replayed, not compared)
            } else if !key::same_calls(calls, &k.calls) {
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
}

impl Cmp {
    fn fail(&mut self, msg: String) {
        self.first.get_or_insert(msg);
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
    let data: &'static Data = Box::leak(Box::new(match crate::tool_data(o.data.as_deref()) {
        Ok(d) => d,
        Err(e) => {
            println!("draw: data: {e}");
            return ExitCode::FAILURE;
        }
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
    let SceneEntry { name, cmds, inputs, page_dt, dev, reads } = match scene_entry(&o.file) {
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
    let why = retired(&name).filter(|_| !o.unretire);
    let gone = |a: &str| why.is_some_and(|w| w.1.contains(&a));
    let skipped = |f: u32| o.skip.iter().any(|&(a, b)| a <= f && f <= b);
    let key: Vec<&KeyFrame> = key.iter().filter(|k| o.frames.is_none_or(|(a, b)| a <= k.frame && k.frame <= b)).collect();
    let last = key.last().map_or(0, |k| k.frame); // (skipped frames are replayed: the run reaches the key's last frame)
    let key: Vec<&KeyFrame> = key.into_iter().filter(|k| !skipped(k.frame)).collect();
    let want = |a: &str| o.arrays.iter().any(|x| x == a) && !gone(a);

    let mut m = Match::new(data);
    let mut s = Search::new();
    s.page.extend(dev.saved.iter().copied()); // (the stub's DRAW_PAGE: what pwa.js would answer; its page-sets are read back)
    let mut deck = TouchDeck::new(data);
    deck.page = dev.page;
    deck.init(&mut m); // (ONEHAND-INIT: `*coarse*` from the page, then the saved SETTINGS and bindings)
    duel_sim::settings::init(&mut m, &mut s); // (its `duel page: …` line: the key's .log, not compared)
    // PAINT FLAKES OFF: the frozen key has no flakes, so the key's scenes draw without them (STYLE_OIL §5.1)
    if let Some(i) = data.tuning["*SETTINGS*"].as_array().and_then(|r| r.iter().position(|r| r[0] == "flakes")) {
        m.settings.ix[i] = 1;
    }
    let mut view = crate::draw_dev::View::start(inputs.width, inputs.height, inputs.density, dev.css);
    let mut vkey = crate::draw_dev::VpadKey::read(&std::path::Path::new(&o.file).with_extension("vpad"))?.filter(|_| !gone("vpad"));
    let mut our_reads = vec![reading(&inputs, m.settings.one_hand)]; // (draw.lisp's `draw inputs start`, after SG-INIT)
    m.looks.clear(); // (START-GAME's: before the first frame)
    flow::go_title(&mut m);
    let mut sc = Scene::new(data, inputs);
    let mut out = FrameOut::default();
    let mut cmp = Cmp { first: None, worst: BTreeMap::new(), floats: 0, count: BTreeMap::new(), exact: o.exact };
    let (mut allocs, mut counted, mut compared, mut ki, mut draw_allocs) = (0u64, 0u64, 0u32, 0usize, 0u64);
    let mut got_dq: Vec<f32> = Vec::new();
    // (a page-dt scene's clock: the page's startup takes the clock's first browser frame, so key frame F is at vt (F + 2) x 16.666667)
    let (mut clock, mut vt) = (flow::PageClock::after_startup(flow::PAGE_FRAME_MS), flow::PAGE_FRAME_MS);
    let paths = data.mesh_ids();
    let mesh_path = |id: f32| paths.iter().find(|r| r.0 == id as u32).map_or("?", |r| r.1.as_str());
    let mut snd = Sound::new(&o.file, &m)?;
    // (without --frames, run to the later of the .bin's and the .au's last keyed frames)
    let last = if o.frames.is_none() { snd.as_ref().and_then(|sn| sn.key.frames.last()).map_or(last, |k| last.max(k.frame)) } else { last };
    let mut ns_prev = 0u64; // (the previous pump's clock, SDL's ns: a finger event's stamp)
    let mut logs: Vec<String> = Vec::new();
    let mut tw = crate::frame_time::Windows::from_env(); // (dev-only: DRAW_TIME, feature frame-timing)
    let last = tw.last().map_or(last, |t| t.min(last));
    for f in 0..=last {
        let has_cmd = cmds.iter().any(|c| c.0 == f);
        m.cmds.extend(cmds.iter().filter(|c| c.0 == f).map(|c| c.1));
        let a0 = crate::alloc_count::count();
        let (rdt, ns_now) = if page_dt {
            vt += flow::PAGE_FRAME_MS;
            (clock.rdt(vt, 1, 1), flow::page_ns(vt))
        } else {
            (flow::raw_dt(m.frame_n + 1), ((m.frame_n + 1) as f64 * (50.0 / 3.0) * 1e6) as u64)
        };
        // the pump's devices (stubs-draw.c): the view, a focus loss, the frame's key events, its fingers; the page clock NEW-SEED reads
        dev.pump(f, &mut view, &mut deck, ns_prev, ns_now);
        ns_prev = ns_now;
        let has_key = dev.any_at(f);
        deck.keys.now_ms = (f + 1) as f64 * (50.0 / 3.0);
        sc.elapsed = if page_dt { clock.elapsed() } else { flow::raw_elapsed(m.frame_n + 1) };
        deck.touch_now = 1000.0 * sc.elapsed; // (TOUCH-NOW: (* 1000f0 (aref *input* 10)))
        m.settings.portrait = view.h > view.w; // (PORTRAIT-P: the stub's window)
        let i = &mut sc.inputs;
        (i.width, i.height, i.density, i.coarse) = (view.w, view.h, view.dpr, deck.page.coarse);
        (i.safe_top, i.safe_bottom) = (deck.page.insets[0], deck.page.insets[1]);
        (sc.page, sc.pads) = (deck.page, deck.pads.mask());
        sc.hud.mn.input = MenuInput { key: INPUT_KEYS.iter().any(|&k| deck.keys.key_pressed(k)), pad: duel_look::hud::menu::pad_pressed(&deck), ..MenuInput::default() };
        let mut input = crate::draw_dev::Rec { dev: &mut deck, key: vkey.as_mut(), frame: f };
        let mut clk = crate::frame_time::Clock::start();
        if !flow::frame(&mut m, &mut s, &mut input, &mut sc, rdt) {
            // (a Lisp error: SHOW-FATAL, the frozen page draws nothing after it; no keyed scene halts)
            println!("draw HALT {name} frame {f}: game-frame: {}", m.fatal.unwrap_or("?"));
            return Ok(1);
        }
        clk.lap(0);
        sc.inputs.scene_scale_cap = deck.scene_scale_cap(); // (DECK-UPDATE's `*scene-scale-cap*`, read by the draw)
        deck.after_steps(&mut m);
        clk.lap(1);
        sc.load_art_in_play(&m); // (SELECT passes Lille's page: the art pack's one-time load, outside draw_frame on the page, not in its count)
        let d0 = crate::alloc_count::count();
        draw_frame(&mut sc, &mut m, rdt, &mut out);
        clk.lap(2);
        if f > 0 {
            draw_allocs += crate::alloc_count::count() - d0; // (draw_frame alone, every frame from 1, command frames too)
        }
        flow::frame_end(&mut m, &mut s);
        clk.lap(3);
        deck.end_frame();
        clk.lap(1);
        tw.record(f, &clk, &out);
        if let Some(sn) = snd.as_mut() {
            sn.frame(&name, f, &sc, rdt, &mut cmp, skipped(f) || !want("sound"));
        }
        if let Some(e) = vkey.as_mut().and_then(|k| k.first.take()) {
            cmp.fail(format!("{name} {e}"));
            break;
        }
        let has_cmd = has_cmd || has_key; // (a press changes the screen: its spawns and log lines are the press's, not a frame's)
        if f > 0 && !has_cmd {
            (allocs, counted) = (allocs + crate::alloc_count::count() - a0, counted + 1);
        }
        if has_cmd {
            m.log_on = false; // (the commands turn the combat log on; its lines are the log's allocations, not the frame's)
            if o.log {
                let probe = |l: &&String| l.starts_with("duel probe") || l.starts_with("duel hisagi");
                logs.extend(m.log.iter().filter(probe).map(|l| format!("log {f}: {l}"))); // (a command's probe lines)
            }
            m.log.clear(); // (and its lines are dropped: a CPU snapshot clones `Match.log`, new lines would allocate in the next steps)
        }
        if o.log {
            logs.extend(sc.msgs.iter().map(|l| format!("log {f}: {}", l.text(&m)))); // (after the frame's allocation count)
            logs.extend(sc.lines.iter().map(|l| format!("log {f}: {l}"))); // (a kit probe's look-side lines)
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
            let want_dq = &k.arrays[2];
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
        for (i, arr, v) in [(3, "fxa", &out.fxa), (4, "fxb", &out.fxb), (5, "ui", &out.ui), (6, "ft", &out.ft), (7, "hb", &out.hb), (8, "hk", &out.hk)] {
            if want(arr) {
                cmp.floats(&name, f, arr, v, &k.arrays[i]);
            }
        }
        if let Some(e) = cmp.first.take() {
            cmp.first = Some(format!("{e} (key tick {}, sim tick {})", k.tick, m.match_tick));
            break;
        }
    }
    tw.print();
    let worst: Vec<String> = cmp.worst.iter().map(|(a, e)| format!("{a} {e:.2e} ({} floats)", cmp.count[a])).collect();
    let per = if counted > 0 { allocs as f64 / counted as f64 } else { 0.0 };
    if let Some(sn) = snd.as_ref().filter(|sn| o.frames.is_none() && !gone("vpad") && sn.ki < sn.key.frames.len()) {
        cmp.fail(format!("{name} sound: {} of {} .au frames reached (the run ended at frame {last})", sn.ki, sn.key.frames.len()));
    }
    let au = match snd {
        None => String::new(),
        Some(sn) if !want("sound") => format!("; sound: {} .au frames replayed, not compared", sn.ki),
        Some(sn) => format!("; sound: {} .au frames, {} plays equal (calls and PCM bit for bit)", sn.ki, sn.plays),
    };
    if o.frames.is_none() && cmp.first.is_none() && !gone("vpad") {
        // the whole run: every vpad read of the key made, and the image's start / end readings of the fixed inputs (a sorted set) ours
        if let Some(k) = vkey.as_ref().filter(|k| k.i != k.recs.len()) {
            cmp.fail(format!("{name} vpad: {} reads, the key's {}", k.i, k.recs.len()));
        }
        our_reads.push(reading(&sc.inputs, m.settings.one_hand));
        our_reads.sort();
        our_reads.dedup();
        if our_reads != reads {
            cmp.fail(format!("{name} inputs_read: ours {our_reads:?}, the key's {reads:?}"));
        }
    }
    let vp = vkey.map_or(String::new(), |k| format!("; vpad: {} reads equal (byte for byte)", k.i));
    let au = format!("{au}{vp}");
    let tail = format!("largest error: {}; {} floats{au}; allocs {allocs} in {counted} frames after frame 0 ({per:.2} per frame; commandless frames), draw_frame allocs {draw_allocs} in {last} frames from frame 1", worst.join(", "), cmp.floats);
    let code = match (cmp.first, why) {
        (None, Some((w, _))) if allocs > 0 || draw_allocs > 0 => {
            println!("draw RETIRED {name} ({w}): allocations in steady state");
            println!("{tail}");
            1
        }
        (None, Some((w, g))) => {
            let kept: Vec<&str> = o.arrays.iter().map(String::as_str).filter(|a| want(a)).collect();
            println!("draw RETIRED {name} ({w}: {} not compared) {compared} [{}]", g.join(","), kept.join(","));
            println!("{tail}");
            0
        }
        (Some(e), _) => {
            println!("draw MISMATCH {e}");
            println!("{tail}");
            1
        }
        (None, None) => {
            println!("draw OK {name} {compared} [{}]", o.arrays.join(","));
            println!("{tail}");
            0
        }
    };
    for l in &logs {
        println!("{l}");
    }
    Ok(code)
}
