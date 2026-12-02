//! The page bridge (BEVY_PORT §3 "Browser").
//! - Its audio half (M3B_NOTES §6): the mixer the game plays into, as audio.c's statics, and `audio_fill`, the export index.html's
//!   ScriptProcessorNode pulls each buffer (and SDL3's silence timer while the AudioContext is suspended: the output is mixed and thrown
//!   away, never queued). The exports cannot reach the World, so the mixer lives here and the driver (main.rs) lends it to the Game:
//!   the bank's loads at startup, each frame's sounds after the frame.
//! - Its page half (M3B_NOTES §8): platform.c pf_page_get / pf_page_set over duel/web/pwa.js's `globalThis.gamePage` (the codes in
//!   duel-sim settings.rs; natively a per-thread map, the tests' page), the sim's PAGE-GET / PAGE-SET through `PAGE_IO`.
//! - Its pads half (ruling M3b-R3): index.html's requestAnimationFrame tick copies `navigator.getGamepads()` into `pads_buffer` (raw
//!   W3C state, no allocation on either side of the call) and the frame maps it as SDL3 does (duel-sim pads.rs).
//! - Its fingers half (the final review's I1): each touch pointer event's dispatch time (`touch_stamp`, `take_touch_stamp`).
//! - The page's visibility (ruling M4a-R11): `page_hidden`, and the hide latched by index.html's listener (`page_went_hidden`).
use duel_look::audio::Mixer;
use duel_look::touch::Phase;
use duel_sim::pads::{Pads, W3cPad, W3C_NA, W3C_NB, W3C_NPAD};
use std::sync::{LazyLock, Mutex};

/// The page's buffer: SDL3's emscripten device, `SDL_GetDefaultSampleFramesFromFreq(48000) * 2` frames (measured on the frozen
/// page: `scriptProcessorNode.bufferSize` 2048 at 48000 Hz).
pub const AUDIO_FRAMES: usize = 2048;

struct Device {
    mx: Mixer,
    /// `audio_fill`'s interleaved L R buffer, reserved once.
    out: Vec<f32>,
}

static DEVICE: LazyLock<Mutex<Device>> = LazyLock::new(|| Mutex::new(Device { mx: Mixer::default(), out: vec![0.0; 2 * AUDIO_FRAMES] }));

/// F on the page's mixer (the game's play calls and loads; never while `audio_fill` runs: one thread, between frames).
pub fn with_mixer<R>(f: impl FnOnce(&mut Mixer) -> R) -> R {
    f(&mut DEVICE.lock().unwrap().mx)
}

/// `au_frames_mixed`: frames mixed so far (the `perf:` line's `au-frames`).
pub fn frames_mixed() -> u32 {
    DEVICE.lock().unwrap().mx.frames
}

/// The page's audio callback: FRAMES (at most `AUDIO_FRAMES`) mixed by au_cb's rule, `AU_CHUNK` at a time; a pointer to the
/// interleaved L R floats in wasm memory (`audio_memory`), valid until the next call.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn audio_fill(frames: u32) -> *const f32 {
    let d = &mut *DEVICE.lock().unwrap();
    d.mx.fill(&mut d.out, (frames as usize).min(AUDIO_FRAMES));
    d.out.as_ptr()
}

/// The wasm memory for `audio_fill`'s pointer (index.html's `init()` rejects with winit's control-flow exception, so its exports
/// object is never seen; the view is made again each callback, as the memory may have grown).
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn audio_memory() -> wasm_bindgen::JsValue {
    wasm_bindgen::memory()
}

/// The sim's page store on the page: PAGE-GET / PAGE-SET go to gamePage, in the order the sim makes them.
pub const PAGE_IO: duel_sim::cpu::PageIo = duel_sim::cpu::PageIo { get: page_get, set: page_set };

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        // pf_page_get / pf_page_set's `globalThis.gamePage` (pwa.js, loaded before the game); `catch`: no page service answers 0 and
        // takes nothing, as platform.c's EM_JS does
        #[wasm_bindgen(catch, js_namespace = gamePage, js_name = get)]
        pub fn gp_get(k: i32) -> Result<i32, JsValue>;
        #[wasm_bindgen(catch, js_namespace = gamePage, js_name = set)]
        pub fn gp_set(k: i32, v: i32) -> Result<(), JsValue>;
        // index.html's `globalThis.engineFatal` (its `fatal`: the console's `engine fatal: …` line and the overlay); `catch`: a page
        // without it (a tool's) leaves only the throw
        #[wasm_bindgen(catch, js_namespace = globalThis, js_name = engineFatal)]
        pub fn engine_fatal(msg: &str) -> Result<(), JsValue>;
    }
}

/// port: engine/c/main.c m_fatal (engine_fatal) — a Lisp error's report MSG (SHOW-FATAL's `game-frame: …`) on the page: its overlay
/// ("THE GAME STOPPED / … — reload to try again.", index.html `fatal`, the frozen shell's veil) and the console's `engine fatal: …` line; natively that line on stdout.
pub fn engine_fatal(msg: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = web::engine_fatal(msg);
    }
    #[cfg(not(target_arch = "wasm32"))]
    println!("engine fatal: {msg}");
}

#[cfg(not(target_arch = "wasm32"))]
thread_local! {
    /// The native page (a desktop window, the tests): pwa.js's answers for a page whose storage holds what was set.
    static NATIVE_PAGE: std::cell::RefCell<std::collections::BTreeMap<i64, i64>> = const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };
}

/// port: platform.c pf_page_get — `gamePage.get(K)` (pwa.js's integers; 0 without the page service or with no storage).
pub fn page_get(k: i64) -> i64 {
    #[cfg(target_arch = "wasm32")]
    {
        web::gp_get(k as i32).map_or(0, i64::from)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        NATIVE_PAGE.with(|p| p.borrow().get(&k).copied().unwrap_or(0))
    }
}

/// port: platform.c pf_page_set — `gamePage.set(K, V)`.
pub fn page_set(k: i64, v: i64) {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = web::gp_set(k as i32, v as i32);
    }
    #[cfg(not(target_arch = "wasm32"))]
    if k >= duel_sim::settings::PG_SETTING {
        NATIVE_PAGE.with(|p| p.borrow_mut().insert(k, v)); // (pwa.js stores from 10 on; set 0 / 1 are the wake lock and the manual)
    }
}

/// Ruling M4a-R11: is the page hidden now (`document.visibilityState` "hidden", emscripten's WINDOW_HIDDEN)? Natively a window's
/// occlusion is a real hide (minimized, covered): true.
pub fn page_hidden() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window().and_then(|w| w.document()).is_some_and(|d| d.visibility_state() == web_sys::VisibilityState::Hidden)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        true
    }
}

/// "The page went hidden since the last update" (Task 10 fix round 1, the review's I1): a hidden tab runs no rAF, so Bevy hands the
/// `visibilitychange`'s `Occluded(true)` to the game only at the first update after the page is visible again, when `page_hidden` is
/// false. SDL queues WINDOW_HIDDEN and the frozen page reads it on return (platform.c:117); this latch is that queue's entry.
static WENT_HIDDEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// index.html's `visibilitychange` listener, when `visibilityState` becomes "hidden" (and the native tests' hide).
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn page_went_hidden() {
    WENT_HIDDEN.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// `drive`'s read, each update: did the page go hidden since the last read? (cleared by the read)
pub fn take_went_hidden() -> bool {
    WENT_HIDDEN.swap(false, std::sync::atomic::Ordering::Relaxed)
}

/// One pad's record in `pads_buffer`: present, mapping "standard", buttons, axes, then `pressed` x W3C_NB, `value` x W3C_NB, `axes`
/// x W3C_NA (index.html's tick writes them; f64: the axes are JS numbers, as emscripten's EmscriptenGamepadEvent keeps them).
pub const PAD_REC: usize = 4 + 2 * W3C_NB + W3C_NA;

static PADS_IN: Mutex<[f64; W3C_NPAD * PAD_REC]> = Mutex::new([0.0; W3C_NPAD * PAD_REC]);

/// index.html's tick: where it copies `navigator.getGamepads()` (`W3C_NPAD` records of `PAD_REC` f64; the view is made again each tick
/// over `audio_memory`, as the memory may have grown). Natively the tests write it through `with_pads_in`.
///
/// Soundness of the raw pointer (no `unsafe` on the Rust side, which only reads `PADS_IN` through its lock): it points into a `static`
/// array, so it stays valid for the whole run at a fixed address (memory growth moves no linear-memory address; only the JS view over
/// `audio_memory().buffer` is made again). The one writer through it is index.html's rAF tick, between Rust calls on the page's single
/// thread, never while Rust holds the lock (no Rust code runs during the tick); it writes `W3C_NPAD * PAD_REC` f64s, the array's length.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn pads_buffer() -> *mut f64 {
    PADS_IN.lock().unwrap().as_mut_ptr()
}

/// F on the raw pads buffer (the native tests' getGamepads).
pub fn with_pads_in<R>(f: impl FnOnce(&mut [f64; W3C_NPAD * PAD_REC]) -> R) -> R {
    f(&mut PADS_IN.lock().unwrap())
}

/// A frame's pads (platform.c pf_pump's pad half): the browser's pads as index.html last copied them, through SDL3's map into PADS
/// (`Pads::pump`: the slots, PAD-PRESSED against the last frame run).
pub fn read_pads(pads: &mut Pads) {
    let buf = PADS_IN.lock().unwrap();
    let w: [Option<W3cPad>; W3C_NPAD] = std::array::from_fn(|i| {
        let r = &buf[i * PAD_REC..(i + 1) * PAD_REC];
        (r[0] != 0.0).then(|| {
            let (nb, na) = ((r[2] as usize).min(W3C_NB), (r[3] as usize).min(W3C_NA));
            let mut p = W3cPad { standard: r[1] != 0.0, nb, pressed: [false; W3C_NB], value: [0.0; W3C_NB], na, axes: [0.0; W3C_NA] };
            for j in 0..nb {
                (p.pressed[j], p.value[j]) = (r[4 + j] != 0.0, r[4 + W3C_NB + j]);
            }
            p.axes[..na].copy_from_slice(&r[4 + 2 * W3C_NB..4 + 2 * W3C_NB + na]);
            p
        })
    });
    drop(buf);
    pads.pump(&w);
}

/// Its fingers' stamps (the final review's I1): index.html's capture-phase pointer listener records when the browser dispatched each
/// touch pointer event (`performance.now()`, before winit's own listener on the canvas queues it), as SDL stamps a finger event in its
/// callback (platform.c:46, `e->tfinger.timestamp`). `drive` takes each `TouchInput`'s stamp back by id and phase (`take_touch_stamp`):
/// two events in one Bevy update keep their own times. A per-update queue as platform.c's frame queue is: 64 entries, its room rule
/// (pf_touch_push: `push`), emptied after each update's `TouchInput` messages are read (`clear_touch_stamps`, pf_pump's `pf_ntev = 0`):
/// every stamped event's `TouchInput` is in that update's messages (index.html's capture listener and winit's run in one dispatch), so
/// a stamp winit never delivers (a phase it maps otherwise, a pointer it ignores) leaves with its update.
struct TouchStamps {
    e: [(u64, Phase, f64); TOUCH_STAMPS],
    n: usize,
}

/// platform.c PF_NTEV.
const TOUCH_STAMPS: usize = 64;

impl TouchStamps {
    const EMPTY: TouchStamps = TouchStamps { e: [(0, Phase::Start, 0.0); TOUCH_STAMPS], n: 0 };

    /// port: platform.c pf_touch_push's room rule: full, a move is dropped ("keep downs / ups / cancels (drop a motion) so no finger
    /// sticks") and anything else overwrites the last entry.
    fn push(&mut self, id: u64, ph: Phase, t: f64) {
        if self.n >= TOUCH_STAMPS {
            if ph == Phase::Move {
                return;
            }
            self.n = TOUCH_STAMPS - 1;
        }
        self.e[self.n] = (id, ph, t);
        self.n += 1;
    }

    /// The update's end: empty.
    fn clear(&mut self) {
        self.n = 0;
    }

    /// `take_touch_stamp` on this buffer.
    fn take(&mut self, id: u64, ph: Phase) -> Option<f64> {
        let n = self.n;
        let i = self.e[..n].iter().position(|e| e.0 == id && e.1 == ph)?;
        let t = self.e[i].2;
        let mut k = 0;
        for j in 0..n {
            if j > i || self.e[j].0 != id {
                self.e[k] = self.e[j];
                k += 1;
            }
        }
        self.n = k;
        Some(t)
    }
}

static STAMPS: Mutex<TouchStamps> = Mutex::new(TouchStamps::EMPTY);

/// index.html's pointer listener: touch pointer ID's event of PHASE (0 down, 1 move, 2 up, 3 cancel) dispatched at page time T (ms).
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn touch_stamp(id: f64, phase: u32, t: f64) {
    let ph = match phase {
        0 => Phase::Start,
        1 => Phase::Move,
        2 => Phase::End,
        _ => Phase::Cancel,
    };
    STAMPS.lock().unwrap().push(id as u64, ph, t);
}

/// The stamp of finger ID's next event of phase PH (the first such entry; the same finger's entries before it, events winit folded
/// or dropped, go with it); None when the page recorded none (natively, or a listener that missed it): the caller's update time.
pub fn take_touch_stamp(id: u64, ph: Phase) -> Option<f64> {
    STAMPS.lock().unwrap().take(id, ph)
}

/// `drive`, after the update's `TouchInput` messages: the stamps left (events winit never delivered) go (pf_pump's `pf_ntev = 0`).
pub fn clear_touch_stamps() {
    STAMPS.lock().unwrap().clear();
}

/// `?stall=N`, test-only (ruling M6-R12, M6_NOTES §4): the browser frame after which the page's updates stop; 0 = off (no query).
static STALL_AT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// main.rs, once before the app runs: `?stall=N` from the page URL's query Q (absent or not a number: off).
pub fn set_stall(q: &str) {
    let n = q.trim_start_matches('?').split('&').find_map(|kv| kv.strip_prefix("stall=")?.parse().ok()).unwrap_or(0);
    STALL_AT.store(n, std::sync::atomic::Ordering::Relaxed);
}

/// The forced stall that proves run.mjs's stall guard (M6-R12): past browser frame `?stall=N` Bevy's own updates stop, as in M5's
/// phone early end (M5_NOTES §10.10 item 3: the `perf:` lines stopped with the ticks while index.html's rAF loop moved run.mjs's clock).
/// The update mode becomes Reactive with no wake-up, so bevy_winit requests no more redraws and no event wakes it: no game frame, no
/// render, `frames_done` stops while `raf_frames` climbs. Without `?stall` it reads one atomic per update and changes nothing.
pub fn stall(mut s: bevy::prelude::ResMut<bevy::winit::WinitSettings>) {
    use bevy::winit::UpdateMode;
    let n = STALL_AT.load(std::sync::atomic::Ordering::Relaxed);
    if n == 0 || crate::page::raf_frames() <= n || matches!(s.focused_mode, UpdateMode::Reactive { .. }) {
        return;
    }
    let off = UpdateMode::Reactive { wait: std::time::Duration::MAX, react_to_device_events: false, react_to_user_events: false, react_to_window_events: false };
    (s.focused_mode, s.unfocused_mode) = (off, off);
    crate::page::say(&format!("page: stall at browser frame {} (?stall={n})", crate::page::raf_frames()));
}

/// The window events M5's phone early end left as leads (M5_NOTES §10.10 item 3, M6_NOTES §4): winit's `Occluded` (the page's
/// visibility and the canvas's IntersectionObserver) and Bevy's lifecycle (a Suspended app requests no redraw), each printed with the
/// page time it arrived at. Rare events (none in a plain run); nothing else reads them here.
pub fn page_events(mut occ: bevy::prelude::MessageReader<bevy::window::WindowOccluded>, mut life: bevy::prelude::MessageReader<bevy::window::AppLifecycle>) {
    for o in occ.read() {
        crate::page::say(&format!("page: occluded {} at {:.0} ms", o.occluded, crate::page::now_ms()));
    }
    for l in life.read() {
        crate::page::say(&format!("page: lifecycle {l:?} at {:.0} ms", crate::page::now_ms()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// M3B_NOTES §11's carry: 65 events in one update fill the 64 entries as platform.c's queue fills (pf_touch_push): a 65th move is
    /// dropped, a 65th end overwrites the 64th entry, and the stamps before it are kept.
    #[test]
    fn touch_stamps_past_64_follow_platform_c() {
        let mut s = TouchStamps::EMPTY;
        s.push(1, Phase::Start, 0.0);
        for i in 1..64 {
            s.push(1, Phase::Move, i as f64); // (entries 1..63: the 64th entry is the move at 63 ms)
        }
        assert_eq!(s.n, 64);
        s.push(1, Phase::Move, 64.0);
        assert_eq!((s.n, s.e[63]), (64, (1, Phase::Move, 63.0)), "the 65th event, a move: dropped");
        s.push(1, Phase::End, 65.0);
        assert_eq!((s.n, s.e[63]), (64, (1, Phase::End, 65.0)), "the 65th event, an end: over the last entry (the move at 63 ms)");
        assert_eq!(s.take(1, Phase::Start), Some(0.0), "the oldest kept (the old rule dropped it)");
        assert_eq!(s.take(1, Phase::Move), Some(1.0));
        assert_eq!(s.take(1, Phase::End), Some(65.0), "the end's own stamp, the moves before it gone with it");
        assert_eq!(s.n, 0);
    }

    /// The review's I1: a stamp winit never delivered (63 moves of a pointer whose events it dropped) is gone after its update, so the
    /// next update's events keep their stamps (without the clear the full buffer would drop the next moves).
    #[test]
    fn a_stale_stamp_leaves_with_its_update() {
        let mut s = TouchStamps::EMPTY;
        for i in 0..64 {
            s.push(9, Phase::Move, i as f64); // (update 1: never taken)
        }
        s.clear(); // (update 1's end)
        s.push(1, Phase::Start, 100.0);
        s.push(1, Phase::Move, 101.0);
        s.push(1, Phase::Move, 102.0);
        assert_eq!((s.take(1, Phase::Start), s.take(1, Phase::Move), s.take(1, Phase::Move)), (Some(100.0), Some(101.0), Some(102.0)));
        assert_eq!(s.take(9, Phase::Move), None, "update 1's stale stamps are gone");
    }
}
