//! Dev-only (feature `pass-probe`, M5 Task 8 Step 1; never in a shipped build: build-web.sh passes no feature): the page's passes
//! switched off one group at a time, and the game's own CPU time on the page, for the `perf:` windows.
//!
//! `page.rs perf` prints, before each `perf:` line, `probe: tick T off STATE game G ms copy C ms encode E ms (N frames)` for the same
//! 2 s window (STATE the passes switched off during it; G `Game::frame`'s mean, the sim and the draw list; C the copy pass, CPU side and
//! queue writes; E `duel_frame`'s encoding), then moves to the next state, so a run interleaves every state under the same load.
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};

use super::pass::*;

/// The cycle: everything on, then each group off alone, then every group off (the composite and Bevy alone).
pub const STATES: [(u32, &str); 9] =
    [(0, "none"), (SKY, "sky"), (OPAQUE, "opaque"), (TRANSPARENT, "transparent"), (FX, "fx"), (FLAME, "flame"), (BLOOM, "bloom"), (UI_HUD, "ui-hud"), (ALL, "all")];

static STATE: AtomicU32 = AtomicU32::new(0);
/// The live match's tick after the last game frame (the line's `tick`).
static TICK: AtomicU64 = AtomicU64::new(0);
pub fn set_tick(t: i64) {
    TICK.store(t.max(0) as u64, Relaxed);
}
/// (sum of microseconds, frames) for the game frame, the copy pass and the encoding.
static GAME: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
static COPY: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
static ENCODE: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];

/// Is group BIT switched off now?
pub fn off(bit: u32) -> bool {
    STATES[STATE.load(Relaxed) as usize].0 & bit != 0
}

fn add(a: &[AtomicU64; 2], ms: f64) {
    a[0].fetch_add((ms * 1000.0) as u64, Relaxed);
    a[1].fetch_add(1, Relaxed);
}
pub fn game(ms: f64) {
    add(&GAME, ms)
}
pub fn copy(ms: f64) {
    add(&COPY, ms)
}
pub fn encode(ms: f64) {
    add(&ENCODE, ms)
}

/// The window's probe line (and the next state set).
pub fn window_line() -> String {
    let tick = TICK.load(Relaxed);
    let take = |a: &[AtomicU64; 2]| {
        let (us, n) = (a[0].swap(0, Relaxed), a[1].swap(0, Relaxed));
        (if n > 0 { us as f64 / n as f64 / 1000.0 } else { 0.0 }, n)
    };
    let ((g, n), (c, _), (e, _)) = (take(&GAME), take(&COPY), take(&ENCODE));
    let s = STATE.load(Relaxed) as usize;
    STATE.store(((s + 1) % STATES.len()) as u32, Relaxed);
    format!("probe: tick {tick} off {} game {g:.3} ms copy {c:.3} ms encode {e:.3} ms ({n} frames)", STATES[s].1)
}
