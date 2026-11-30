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

/// The debug commands that arrived since the last call, in order, with their arrival page times (ms; each logged `debug N`, as M0's
/// drain did).
pub fn take_debug(mut f: impl FnMut(i32, f64)) {
    for (n, t) in PENDING.lock().unwrap().drain(..) {
        say(&format!("debug {n}"));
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
    /// Values no name matched (`p2=renji`), or a roster name with no kit in the data (`p1=rukia`: a retired kit; the frozen page has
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
        app.init_resource::<Perf>().add_systems(Startup, no_light_clustering).add_systems(Last, perf);
    }
}

/// No light clustering (docs/bevy/M0_NOTES.md §1): Bevy 0.20.1's GPU clustering makes new GPU buffers per view per frame and
/// wgpu's web backend never destroys a dropped buffer, so headless Chrome's GPU process dies after ~700-900 frames. Both halves
/// are needed: this, and `ClusterConfig::None` on every camera (`camera_bundle`); either alone fails. The port draws no Bevy
/// lights (the toon shader takes its own lanes), so nothing is lost.
fn no_light_clustering(mut s: ResMut<GlobalClusterSettings>) {
    s.gpu_clustering = None;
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
fn perf(mut p: ResMut<Perf>) {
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
        say(&format!(
            "perf: startup {st:.0} ms | frame {avg:.1} ms avg ({:.1} fps) max {:.1} | render-scale 1.00 pixel-lights 0 | draws 0 tris 0 \
             | wasm memory {:.1} MB | au-frames-mixed {}",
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

    /// Review Focus 5 (M4b Task 8): every fighter that plays starts from the URL on either side (Yamamoto too, by both names); a
    /// retired roster name (no kit in the data: `KitTable::row` would panic) stays a bad value, the default kept.
    #[test]
    fn retired_name_is_still_bad() {
        let d = duel_data::Data::embedded();
        let p = Params::parse("?p1=rukia&p2=senjumaru&p1=lille&p2=barro", &d);
        assert_eq!((p.start, p.bad), (Some(Start::default()), vec!["p1=rukia".to_string(), "p2=senjumaru".into(), "p1=lille".into(), "p2=barro".into()]));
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
