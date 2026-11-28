//! The page bridge (BEVY_PORT §3 "Browser").
//! - Its audio half (M3B_NOTES §6): the mixer the game plays into, as audio.c's statics, and `audio_fill`, the export index.html's
//!   ScriptProcessorNode pulls each buffer (and SDL3's silence timer while the AudioContext is suspended: the output is mixed and thrown
//!   away, never queued). The exports cannot reach the World, so the mixer lives here and the driver (main.rs) lends it to the Game:
//!   the bank's loads at startup, each frame's sounds after the frame.
//! - Its page half (M3B_NOTES §8): platform.c pf_page_get / pf_page_set over duel/web/pwa.js's `globalThis.gamePage` (the codes in
//!   duel-sim settings.rs; natively a per-thread map, the tests' page), the sim's PAGE-GET / PAGE-SET through `PAGE_IO`.
//! - Its pads half (ruling M3b-R3): index.html's requestAnimationFrame tick copies `navigator.getGamepads()` into `pads_buffer` (raw
//!   W3C state, no allocation on either side of the call) and the frame maps it as SDL3 does (duel-sim pads.rs).
use duel_look::audio::Mixer;
use duel_sim::pads::{Pads, W3cPad, PF_NPAD, W3C_NA, W3C_NB};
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
    }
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

/// One pad's record in `pads_buffer`: present, mapping "standard", buttons, axes, then `pressed` x W3C_NB, `value` x W3C_NB, `axes`
/// x W3C_NA (index.html's tick writes them; f64: the axes are JS numbers, as emscripten's EmscriptenGamepadEvent keeps them).
pub const PAD_REC: usize = 4 + 2 * W3C_NB + W3C_NA;

static PADS_IN: Mutex<[f64; PF_NPAD * PAD_REC]> = Mutex::new([0.0; PF_NPAD * PAD_REC]);

/// index.html's tick: where it copies `navigator.getGamepads()` (`PF_NPAD` records of `PAD_REC` f64; the view is made again each tick
/// over `audio_memory`, as the memory may have grown). Natively the tests write it through `with_pads_in`.
///
/// Soundness of the raw pointer (no `unsafe` on the Rust side, which only reads `PADS_IN` through its lock): it points into a `static`
/// array, so it stays valid for the whole run at a fixed address (memory growth moves no linear-memory address; only the JS view over
/// `audio_memory().buffer` is made again). The one writer through it is index.html's rAF tick, between Rust calls on the page's single
/// thread, never while Rust holds the lock (no Rust code runs during the tick); it writes `PF_NPAD * PAD_REC` f64s, the array's length.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn pads_buffer() -> *mut f64 {
    PADS_IN.lock().unwrap().as_mut_ptr()
}

/// F on the raw pads buffer (the native tests' getGamepads).
pub fn with_pads_in<R>(f: impl FnOnce(&mut [f64; PF_NPAD * PAD_REC]) -> R) -> R {
    f(&mut PADS_IN.lock().unwrap())
}

/// A frame's pads (platform.c pf_pump's pad half): the browser's pads as index.html last copied them, through SDL3's map into PADS
/// (`Pads::pump`: the slots, PAD-PRESSED against the last frame run).
pub fn read_pads(pads: &mut Pads) {
    let buf = PADS_IN.lock().unwrap();
    let w: [Option<W3cPad>; PF_NPAD] = std::array::from_fn(|i| {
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
