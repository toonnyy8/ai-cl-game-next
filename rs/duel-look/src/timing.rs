//! Dev-only (feature `frame-timing`, M5 Task 8): `draw_frame` timed natively by parts (`mark!`), read by `duel-tools draw` with
//! `DRAW_TIME`. Never in a shipped or gated build (the feature is off by default; `Instant` does not exist on wasm32-unknown-unknown).
use std::cell::Cell;
use std::time::Instant;

/// The parts, in `draw_frame`'s order: the camera, the stage (and the form grade), the fighters, the hazards, the cinematic's looks,
/// the fx (stamps, particles, rings, lights, hitboxes), the HUD (canvas, Lisp HUD, menus, debug HUD), the end (probe, END-FRAME).
pub const PARTS: [&str; 8] = ["camera", "stage", "fighters", "hazards", "cine", "fx", "hud", "end"];

thread_local! {
    static LAST: Cell<Option<Instant>> = const { Cell::new(None) };
    static NS: Cell<[u64; 8]> = const { Cell::new([0; 8]) };
}

/// A frame's first mark.
pub fn start() {
    LAST.set(Some(Instant::now()));
}

/// The time since the last mark into part I.
pub fn mark(i: usize) {
    let now = Instant::now();
    if let Some(t) = LAST.get() {
        let mut ns = NS.get();
        ns[i] += (now - t).as_nanos() as u64;
        NS.set(ns);
    }
    LAST.set(Some(now));
}

/// The nanoseconds per part since the last take.
pub fn take() -> [u64; 8] {
    NS.replace([0; 8])
}
