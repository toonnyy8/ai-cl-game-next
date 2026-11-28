//! The page bridge (BEVY_PORT §3 "Browser"), its audio half (M3B_NOTES §6): the mixer the game plays into, as audio.c's statics, and
//! `audio_fill`, the export index.html's ScriptProcessorNode pulls each buffer (and SDL3's silence timer while the AudioContext is
//! suspended: the output is mixed and thrown away, never queued). The exports cannot reach the World, so the mixer lives here and the
//! driver (main.rs) lends it to the Game: the bank's loads at startup, each frame's sounds after the frame.
use duel_look::audio::Mixer;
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
