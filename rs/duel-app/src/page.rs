//! The page contract (docs/bevy/BEVY_PORT.md §3 "Browser"): debug commands from `Module._debug_cmd(n)`, the console lines
//! tools/run.mjs reads (`startup: heap ..`, `perf: ..`, M0a's formats), the URL's start parameters (`Params`), and the camera setup
//! every view needs.
use bevy::light::cluster::GlobalClusterSettings;
use bevy::prelude::*;
use std::collections::VecDeque;
use std::sync::Mutex;

pub use crate::render::camera::camera_bundle;

/// Commands from JS between frames: the exported function cannot reach the World, so the driver (main.rs) takes them each update
/// (`take_debug`) into the Match's command queue.
static PENDING: Mutex<VecDeque<(i32, f64)>> = Mutex::new(VecDeque::new());

/// The debug commands that arrived since the last call, in order, with their arrival page times (ms; DEBUG-COMMAND logs each one's
/// `debug cmd N` when it runs: duel_sim::debug::debug_command).
pub fn take_debug(mut f: impl FnMut(i32, f64)) {
    for (n, t) in PENDING.lock().unwrap().drain(..) {
        f(n, t);
    }
}

/// `Module._debug_cmd(n)` (index.html: `window.Module._debug_cmd = n => wasm.debug_cmd(n)`), arriving now.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn debug_cmd(n: i32) {
    debug_cmd_at(n, now_ms());
}

/// A command index.html queued before the wasm was up, with the page time it arrived at (ms).
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn debug_cmd_at(n: i32, t_ms: f64) {
    // (prototype: 990 + N, the NPR + PBR mix N; claimed as a range when the user has chosen)
    if (990..994).contains(&n) {
        return crate::render::MIX.store(n as u32 - 990, std::sync::atomic::Ordering::Relaxed);
    }
    PENDING.lock().unwrap().push_back((n, t_ms));
}

/// Platform log: the browser console on wasm (plain text, no tracing prefix: run.mjs matches line starts), stdout natively.
pub fn say(s: &str) {
    #[cfg(target_arch = "wasm32")]
    web_sys::console::log_1(&s.into());
    #[cfg(not(target_arch = "wasm32"))]
    println!("{s}");
}

/// Browser frames so far: index.html's requestAnimationFrame loop calls `raf_tick` once per refresh (ruling R32; started when the wasm
/// is up). Natively there is no loop: every read is a new frame (the native window runs a frame per update).
static RAF: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// index.html's rAF loop: one more browser frame.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn raf_tick() {
    RAF.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// `Module._raf_frames()`: the browser frames counted (the driver runs a game frame when it moved: main.rs).
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn raf_frames() -> u32 {
    #[cfg(not(target_arch = "wasm32"))]
    raf_tick();
    RAF.load(std::sync::atomic::Ordering::Relaxed)
}

/// Milliseconds since the page started (performance.now: run.mjs's virtual clock under --fixed-dt) or the process started.
pub fn now_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window().and_then(|w| w.performance()).map_or(0.0, |p| p.now())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::sync::OnceLock;
        static T0: OnceLock<std::time::Instant> = OnceLock::new();
        T0.get_or_init(std::time::Instant::now).elapsed().as_secs_f64() * 1000.0
    }
}

/// The wasm linear memory in MB (0 natively).
pub fn heap_mb() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let m: js_sys::WebAssembly::Memory = wasm_bindgen::memory().unchecked_into();
        let b: js_sys::ArrayBuffer = m.buffer().unchecked_into();
        b.byte_length() as f64 / 1048576.0
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        0.0
    }
}

/// The page URL's query (`location.search`; natively the env `DUEL_QUERY`).
pub fn query() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window().and_then(|w| w.location().search().ok()).unwrap_or_default()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var("DUEL_QUERY").unwrap_or_default()
    }
}

/// The page's data, its one seam: the embedded copy, or (docs/bevy/BEVY_PORT.md §7.3) the files index.html fetched before the wasm
/// started from `data/` beside it (globalThis.devData, set when data/manifest.json is served: the Artifact's data/ folder, a web-dev
/// dist, `?data=dev`), so a data edit is a page reload; natively `?data=dev` reads the files of `DUEL_DATA_DIR` (else
/// rs/duel-data/data). A file-loaded Data prints its `data: dev` line (a checksum differing from the manifest's does not stop it); a
/// missing or malformed file panics (the fatal veil).
pub fn page_data(q: &str) -> duel_data::Data {
    if !(q.trim_start_matches('?').split('&').any(|kv| kv == "data=dev") || files_served()) {
        return duel_data::Data::embedded();
    }
    let d = duel_data::Data::load_with(dev_file).unwrap_or_else(|e| panic!("data=dev: {e}"));
    say(&d.dev_line(DEV_SRC));
    d
}

/// The page fetched a data/ folder (index.html's presence rule).
#[cfg(target_arch = "wasm32")]
fn files_served() -> bool {
    js_sys::Reflect::get(&js_sys::global(), &"devData".into()).is_ok_and(|v| v.is_object())
}
#[cfg(not(target_arch = "wasm32"))]
fn files_served() -> bool {
    false
}

#[cfg(target_arch = "wasm32")]
const DEV_SRC: &str = "data/";
#[cfg(not(target_arch = "wasm32"))]
const DEV_SRC: &str = "DUEL_DATA_DIR";

/// One data file of `?data=dev`: index.html's `globalThis.devData[name]` (a Uint8Array).
#[cfg(target_arch = "wasm32")]
fn dev_file(f: &str) -> Result<Vec<u8>, String> {
    let all = js_sys::Reflect::get(&js_sys::global(), &"devData".into()).map_err(|_| "no globalThis.devData".to_string())?;
    match js_sys::Reflect::get(&all, &f.into()) {
        Ok(v) if v.is_object() => Ok(js_sys::Uint8Array::new(&v).to_vec()),
        _ => Err(format!("{f}: not fetched (a web-dev dist's data/: tools/port/build-web.sh)")),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn dev_file(f: &str) -> Result<Vec<u8>, String> {
    let dir = std::env::var("DUEL_DATA_DIR").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../duel-data/data").into());
    std::fs::read(std::path::Path::new(&dir).join(f)).map_err(|e| format!("{f}: {e}"))
}

/// The page's start parameters (M3A_NOTES §10, ruling M3b-R5): the page boots to the title; `?p1=ken&p2=ichigo&cpu=normal` is a dev
/// shortcut, a VS CPU match from the title on frame 1 (any of the three; the others default to human Kenpachi vs a NORMAL Ichigo);
/// `?stills` is the harness's boot (run.mjs `--fixed-dt`: tools/port/stills.py, page-log-check.sh, page-smoke.sh): the title too, but its
/// first ready update runs the title frames the frozen page ran since the clock started (`Game::refresh`; the lead's ruling, Task 9b
/// fix round 1: never on the default page, whose first ready frame starts the clock); `?log` prints the combat log and the 600-tick hash lines as the frozen page does after a debug command (they
/// allocate: a diagnostic).
#[derive(Clone, Debug, PartialEq)]
pub struct Params {
    pub start: Option<crate::game::Start>,
    pub log: bool,
    /// `?stills`: the title catch-up (`Game::title_catch_up`).
    pub stills: bool,
    /// `?lisp`: the user's rulings off (DIVERGENCES §1, `duel_sim::state::Rulings`): the frozen page's play, for page-log-check.
    pub lisp: bool,
    /// Values no name matched (`p2=renji`), or a roster name with no kit in the data (`p1=senjumaru`: a retired kit; the frozen page has
    /// no URL start at all): logged, the default kept.
    pub bad: Vec<String>,
}

/// A fighter's URL name: the roster's (`kenpachi`, `ichigo`, `hisagi`, `yamamoto`, ...) or its short form (`ken`, `yama`), if DATA has
/// its base kit (a retired kit's name has none: its match would panic in `KitTable::row`).
fn character(v: &str, data: &duel_data::Data) -> Option<duel_sim::components::Character> {
    use duel_sim::components::Character;
    let c = match v {
        "ken" => Some(Character::Kenpachi),
        "yama" => Some(Character::Yamamoto),
        _ => Character::from_name(v),
    }?;
    data.kits.kits.get(&c.name().to_lowercase()).is_some_and(|f| f.contains_key("base")).then_some(c)
}

impl Params {
    pub fn parse(q: &str, data: &duel_data::Data) -> Params {
        use duel_sim::components::Difficulty;
        let mut st = crate::game::Start::default();
        let (mut shortcut, mut log, mut stills, mut lisp, mut bad) = (false, false, false, false, Vec::new());
        for kv in q.trim_start_matches('?').split('&').filter(|s| !s.is_empty()) {
            let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
            let v = v.to_ascii_lowercase();
            match k {
                "stills" => stills = true,
                "log" => log = true,
                "lisp" => lisp = true,
                "p1" | "p2" | "cpu" => shortcut = true,
                _ => {}
            }
            match k {
                "p1" | "p2" => match character(&v, data) {
                    Some(c) if k == "p1" => st.p1 = c,
                    Some(c) => st.p2 = c,
                    None => bad.push(kv.to_string()),
                },
                "cpu" => match Difficulty::from_name(&v) {
                    Some(d) => st.cpu = d,
                    None => bad.push(kv.to_string()),
                },
                _ => {}
            }
        }
        Params { start: shortcut.then_some(st), log, stills, lisp, bad }
    }
}

/// Startup is done: the renderer ready, the sound bank loaded, the first game frame run (`mark_started`, main.rs's driver). The
/// `startup:` line follows, as main.c's `m_heap_log` once its init steps are done (the last DEFSOUND, then START).
static STARTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Startup is done (main.rs, after the first game frame): the next `perf` prints `startup:`.
pub fn mark_started() {
    STARTED.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub struct PagePlugin;

impl Plugin for PagePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Perf>().init_resource::<RenderLadder>().add_systems(Startup, no_light_clustering).add_systems(Last, perf);
    }
}

/// No light clustering (docs/bevy/M0_NOTES.md §1): Bevy 0.20.1's GPU clustering makes new GPU buffers per view per frame and
/// wgpu's web backend never destroys a dropped buffer, so headless Chrome's GPU process dies after ~700-900 frames. Both halves
/// are needed: this, and `ClusterConfig::None` on every camera (`camera_bundle`); either alone fails. The port draws no Bevy
/// lights (the toon shader takes its own lanes), so nothing is lost.
fn no_light_clustering(mut s: ResMut<GlobalClusterSettings>) {
    s.gpu_clustering = None;
}

/// port: render.lisp `*frame-budget-ms*` (an engine defvar: not in the extracted tuning; never set by the game).
pub const FRAME_BUDGET_MS: f32 = 18.0;
/// port: render.lisp `*render-scale-min*` (the same).
pub const RENDER_SCALE_MIN: f32 = 0.7;

/// port: engine/c/render.c r_timing's quality half (ruling M5-R7; its log half is `perf` below, the page's own 2 s line): a level
/// 0..=MAXLEVEL (0 = best) walked by the wall-clock time between rendered frames. 1 s windows (a frame of 250 ms or more, a stall, is
/// left out of the average but its time counts toward the window); a window averaging over 1.25 x `FRAME_BUDGET_MS` steps down one
/// level, 3 windows in a row under the budget step back up; a step down within 4 s of a step up locks step-ups for a backoff that
/// doubles (10 s .. 120 s). The fields are r_timing's statics with their C types, so every float op is the C one in its order.
/// Natively testable: `frame` reads no clock (the page hands it `now_ms()` once per rendered frame, main.rs `drive`). One resource:
/// `drive` walks it, `perf` reads its level.
#[derive(Clone, Debug, Resource)]
pub struct RenderLadder {
    t_prev: f64,
    t_first: f64,
    t_win: f64,
    t_up: f64,
    t_lock: f64,
    backoff: f32,
    win_sum: f32,
    win_n: i32,
    ok_wins: i32,
    level: i32,
}

impl Default for RenderLadder {
    fn default() -> RenderLadder {
        RenderLadder { t_prev: 0.0, t_first: 0.0, t_win: 0.0, t_up: 0.0, t_lock: 0.0, backoff: 10.0, win_sum: 0.0, win_n: 0, ok_wins: 0, level: 0 }
    }
}

impl RenderLadder {
    /// port: r_timing(AUTO, *frame-budget-ms*, *render-scale-min*, ..) at the page time T_MS (ms, performance.now) of a rendered frame:
    /// the level for the next frame. dt is derived from T_MS as r_timing derives it (`(float)(t - r_t_prev)`), not passed beside it,
    /// so the two cannot disagree. As in C, a first call at T_MS 0 is no start (`r_t_first == 0` is its "not started"): the page's
    /// clock is past 0 by its first frame.
    pub fn frame(&mut self, auto: bool, t: f64) -> i32 {
        let (budget, smin) = (FRAME_BUDGET_MS, RENDER_SCALE_MIN);
        if self.t_first == 0.0 {
            (self.t_first, self.t_prev, self.t_win) = (t, t, t);
            return self.level;
        }
        let dt = (t - self.t_prev) as f32;
        self.t_prev = t;
        if dt < 250.0 {
            self.win_sum += dt;
            self.win_n += 1;
        }
        let maxlevel = ((1.0f32 - smin) * 10.0f32 + 0.5f32) as i32 + 2; // (resolution steps + 2 light steps: 5)
        if !auto {
            self.level = 0;
        }
        if t - self.t_win >= 1000.0 {
            if auto && self.win_n > 0 {
                let avg = self.win_sum / self.win_n as f32;
                if avg > budget * 1.25f32 && self.level < maxlevel {
                    if t - self.t_up < 4000.0 {
                        self.t_lock = t + self.backoff as f64 * 1000.0;
                        self.backoff = f32::min(self.backoff * 2.0f32, 120.0f32);
                    }
                    self.level += 1;
                    self.ok_wins = 0;
                } else if avg < budget {
                    self.ok_wins += 1;
                    if self.ok_wins >= 3 && self.level > 0 && t >= self.t_lock {
                        self.level -= 1;
                        self.t_up = t;
                        self.ok_wins = 0;
                    }
                } else {
                    self.ok_wins = 0;
                }
            }
            (self.win_sum, self.win_n, self.t_win) = (0.0, 0, t);
        }
        self.level
    }

    /// The level the last `frame` returned.
    pub fn level(&self) -> i32 {
        self.level
    }
}

/// port: render.lisp END-FRAME's ladder: level LV as (`*render-scale*`, `*pixel-lights*`): the resolution 1.0 down to
/// `*render-scale-min*` in 0.1 steps, then 3, then 1 per-pixel lights (levels 0..5: 1.0 / 0.9 / 0.8 / 0.7, then lights 3, 1). END-FRAME
/// sets them only when the level changed, from 1.0 and 8 at load: a function of the level.
pub fn quality(lv: i32) -> (f32, u32) {
    let steps = (((1.0f32 - RENDER_SCALE_MIN) / 0.1f32).round_ties_even() as i32).max(0); // (CL ROUND of two singles: 3)
    let scale = f32::max(RENDER_SCALE_MIN, 1.0f32 - 0.1f32 * lv.min(steps) as f32);
    (scale, match lv - steps {
        1 => 3,
        2 => 1,
        _ => 8,
    })
}

#[derive(Resource, Default)]
struct Perf {
    started: Option<f64>,
    win_t0: f64,
    win_n: u32,
    win_sum: f64,
    win_max: f64,
    last: f64,
}

/// The frozen build's console lines: `startup: heap ..` once startup is done (`mark_started`: the pipelines compiled, the bank
/// loaded, the first game frame run), `perf: ..` every 2 s (render.c r_timing's format).
fn perf(mut p: ResMut<Perf>, ladder: Res<RenderLadder>) {
    let now = now_ms();
    if p.started.is_none() {
        if !STARTED.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        let h = heap_mb();
        say(&format!("startup: heap {h:.1} MB, wasm memory {h:.1} MB"));
        p.started = Some(now);
        (p.win_t0, p.win_n, p.win_sum, p.win_max, p.last) = (now, 0, 0.0, 0.0, now);
        return;
    }
    let Some(st) = p.started else { return };
    let dt = now - p.last;
    p.last = now;
    if dt > 1000.0 {
        // hidden / unfocused: the window restarts, so the hidden time is not a frame
        (p.win_t0, p.win_n, p.win_sum, p.win_max) = (now, 0, 0.0, 0.0);
        return;
    }
    p.win_n += 1;
    p.win_sum += dt;
    p.win_max = p.win_max.max(dt);
    if now - p.win_t0 >= 2000.0 {
        let avg = p.win_sum / p.win_n as f64;
        let (scale, lights) = quality(ladder.level());
        let (draws, tris) = crate::render::draw_counts(); // (the last drawn frame's, as r_frame's count and r_tri_count)
        #[cfg(feature = "pass-probe")]
        say(&crate::render::probe::window_line()); // (dev-only: the window's pass state and the game's CPU time)
        say(&format!(
            "perf: startup {st:.0} ms | frame {avg:.1} ms avg ({:.1} fps) max {:.1} | render-scale {scale:.2} pixel-lights {lights} | draws \
             {draws} tris {tris} | wasm memory {:.1} MB | au-frames-mixed {}",
            1000.0 / avg,
            p.win_max,
            heap_mb(), // (wasm memory never shrinks: the last line's is the run's peak; M3A_NOTES §11)
            crate::bridge::frames_mixed() // (audio.c au_frames_mixed: the page's audio callbacks are pulling; M3B_NOTES §6)
        ));
        (p.win_t0, p.win_n, p.win_sum, p.win_max) = (now, 0, 0.0, 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Start;
    use duel_sim::components::{Character::*, Difficulty::*};

    #[test]
    fn params() {
        let d = duel_data::Data::embedded();
        assert_eq!(Params::parse("", &d), Params { start: None, log: false, stills: false, lisp: false, bad: vec![] }, "the title boot");
        assert_eq!(Params::parse("?cpu=normal", &d).start, Some(Start::default()));
        assert_eq!(Start::default(), Start { p1: Kenpachi, p2: Ichigo, cpu: Normal });
        let p = Params::parse("?p1=ichigo&p2=hisagi&cpu=HARD&log", &d);
        assert_eq!((p.start, p.log), (Some(Start { p1: Ichigo, p2: Hisagi, cpu: Hard }), true));
        let p = Params::parse("?stills&log", &d);
        assert_eq!((p.start, p.log, p.stills, p.lisp), (None, true, true, false));
        assert!(Params::parse("?stills&log&lisp", &d).lisp);
        assert_eq!(Params::parse("?p2=renji&cpu=max", &d).bad, ["p2=renji", "cpu=max"]);
    }

    /// RenderLadder fed SEGS ((frame dt ms, frames) each) from page time T0, auto on: every (t, level) where the level changed.
    fn ladder_run(t0: f64, segs: &[(f64, u32)]) -> Vec<(f64, i32)> {
        let mut l = RenderLadder::default();
        let (mut t, mut out) = (t0, vec![]);
        let mut lv = l.frame(true, t); // (the first frame only starts the clock: r_t_first)
        for &(dt, n) in segs {
            for _ in 0..n {
                t += dt;
                let v = l.frame(true, t);
                if v != lv {
                    out.push((t, v));
                    lv = v;
                }
            }
        }
        out
    }

    /// Ruling M5-R7 / Review Focus 5: the ladder walks as render.c r_timing walks (budget 18 ms: a window steps down over 22.5 ms
    /// averaged, counts as good under 18; windows close at the first frame 1000 ms or more after the last close; a step down within
    /// 4000 ms of the last step up, `r_t_up` starting at 0, locks step-ups until t + backoff s, the backoff 10 s doubling to 120 s).
    /// Every expected change is worked out by hand from those rules (all sums are exact in f32: whole ms).
    #[test]
    fn ladder_matches_r_timing() {
        // steady 30 ms from t 100 (under 4000: the first step-downs land in r_t_up's 4 s): 34 frames close each window (30 x 34 =
        // 1020 >= 1000, 30 x 33 = 990 not), avg 30 > 22.5: one level down per window at 1120, 2140, 3160, 4180, 5200; then level 5 =
        // MAXLEVEL ((int)((1 - 0.7) x 10 + 0.5) + 2) and no further (`r_level < maxlevel`)
        assert_eq!(ladder_run(100.0, &[(30.0, 300)]), [(1120.0, 1), (2140.0, 2), (3160.0, 3), (4180.0, 4), (5200.0, 5)]);
        // steady 15 ms from t 100000: every window (67 frames, 1005 ms) averages 15 < 18, good, but the level is already 0: no change
        assert_eq!(ladder_run(100_000.0, &[(15.0, 600)]), []);
        // an oscillation from t 100:
        // - 30 ms x 34: down to 1 at 1120; 1120 - r_t_up 0 < 4000, so the lock: 1120 + 10 x 1000 = 11120, backoff 20
        // - 15 ms x 670: windows close every 67 frames at 1120 + 1005 j, each good (r_ok_wins counts on while locked: 1, 2, 3 ...);
        //   the first with t >= 11120 is j 10, t 11170: up to 0 at once (ok_wins 10 >= 3), r_t_up 11170
        // - 30 ms x 34: down to 1 at 11170 + 1020 = 12190; 12190 - 11170 = 1020 < 4000: the lock 12190 + 20 x 1000 = 32190, backoff 40
        // - 15 ms x 1340: good windows at 12190 + 1005 j; the first with t >= 32190 is j 20, t 32290: up to 0
        assert_eq!(
            ladder_run(100.0, &[(30.0, 34), (15.0, 670), (30.0, 34), (15.0, 1340)]),
            [(1120.0, 1), (11170.0, 0), (12190.0, 1), (32290.0, 0)]
        );
        // the same oscillation from t 100000 (r_t_up 0 far behind: no lock on the first step down):
        // - 30 ms x 34: down to 1 at 101020, no lock; 15 ms x 201: good windows at 102025, 103030, 104035: up to 0 at the third, r_t_up
        //   104035
        // - 30 ms x 34: down to 1 at 105055; 105055 - 104035 = 1020 < 4000: the lock 105055 + 10 x 1000 = 115055, backoff 20
        // - 15 ms x 670: good windows at 105055 + 1005 j; the first with t >= 115055 is j 10, t 115105: up to 0
        assert_eq!(
            ladder_run(100_000.0, &[(30.0, 34), (15.0, 201), (30.0, 34), (15.0, 670)]),
            [(101_020.0, 1), (104_035.0, 0), (105_055.0, 1), (115_105.0, 0)]
        );
        // a 300 ms stall in steady 21 ms frames from t 100000: the stall (dt >= 250) is left out of the average but its time counts
        // toward the window: the window closes at 100021 + 300 + 21 x 33 = 101014 with 34 frames of 21 ms, avg 21 (between 18 and
        // 22.5: no step either way). Counted, it would average (34 x 21 + 300) / 35 = 28.97 > 22.5 and step down there
        assert_eq!(ladder_run(100_000.0, &[(21.0, 1), (300.0, 1), (21.0, 200)]), []);
        // the stall boundary (`dt < 250.0f`): frames of exactly 250 ms are all stalls, so no window has a counted frame (`r_win_n > 0`
        // fails) and nothing moves; at 249 ms each counts: 5 frames close the first window (249 x 5 = 1245 >= 1000) at 101245, avg 249
        // > 22.5: down to 1
        assert_eq!(ladder_run(100_000.0, &[(250.0, 20)]), []);
        assert_eq!(ladder_run(100_000.0, &[(249.0, 5)]), [(101_245.0, 1)]);
        // a first call at t 0 is no start (`r_t_first == 0` stays 0): the call at 30 starts the clock, so steady 30 ms from t 0 steps
        // down at 30 + 1020 = 1050, 2070, 3090, 4110, 5130 (from a clock started at 0 it would be 1020, 2040, ...)
        assert_eq!(ladder_run(0.0, &[(30.0, 300)]), [(1050.0, 1), (2070.0, 2), (3090.0, 3), (4110.0, 4), (5130.0, 5)]);
        // auto off (no coarse pointer): r_timing returns 0 whatever the frames
        let mut l = RenderLadder::default();
        let mut t = 100.0;
        for _ in 0..300 {
            t += 30.0;
            assert_eq!(l.frame(false, t), 0);
        }
    }

    /// render.lisp END-FRAME's ladder: levels 0..5 are 1.0 / 0.9 / 0.8 / 0.7 (each 1 - 0.1 x lv in singles, which round to those
    /// floats' nearest singles) with 8 lights, then 0.7 with 3 and with 1.
    #[test]
    fn ladder_quality() {
        let want = [(1.0f32, 8), (0.9, 8), (0.8, 8), (0.7, 8), (0.7, 3), (0.7, 1)];
        for (lv, (s, l)) in want.into_iter().enumerate() {
            let (qs, ql) = quality(lv as i32);
            assert_eq!((qs.to_bits(), ql), (s.to_bits(), l), "level {lv}");
        }
    }

    /// Review Focus 5 (M4b Task 8): every fighter that plays starts from the URL on either side (Yamamoto too, by both names); a
    /// retired roster name (no kit in the data: `KitTable::row` would panic) stays a bad value, the default kept.
    #[test]
    fn retired_name_is_still_bad() {
        let d = duel_data::Data::embedded();
        let p = Params::parse("?p2=senjumaru&p1=lille", &d);
        assert_eq!((p.start, p.bad), (Some(Start::default()), vec!["p2=senjumaru".to_string(), "p1=lille".into()]));
        // (Lille Barro has a kit since DUEL_LILLE_CORE batch 1: the URL starts him, either side; no SELECT card yet)
        let p = Params::parse("?p1=barro&p2=kenpachi", &d);
        assert_eq!((p.start, p.bad.len()), (Some(Start { p1: duel_sim::components::Character::Barro, p2: Kenpachi, ..Start::default() }), 0));
        // (Rukia has a kit since DUEL_RUKIA_CORE batch 1 and a SELECT card since DEVLOG §910: the URL starts her)
        let p = Params::parse("?p1=rukia&p2=ichigo", &d);
        assert_eq!((p.start, p.bad.len()), (Some(Start { p1: duel_sim::components::Character::Rukia, p2: Ichigo, ..Start::default() }), 0));
        for (q, want) in [
            ("?p1=yamamoto&p2=yama", Start { p1: Yamamoto, p2: Yamamoto, ..Start::default() }),
            ("?p1=yama&p2=hisagi", Start { p1: Yamamoto, p2: Hisagi, ..Start::default() }),
            ("?p1=ichigo&p2=yamamoto", Start { p1: Ichigo, p2: Yamamoto, ..Start::default() }),
        ] {
            let p = Params::parse(q, &d);
            assert_eq!((p.start, p.bad.len()), (Some(want), 0), "{q}");
        }
    }
}
