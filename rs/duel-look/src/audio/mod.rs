//! Sound (docs/bevy/M3B_NOTES.md §6): every sound synthesized by code, as the frozen build's engine/lisp/audio.lisp (toolkit and play
//! API), duel/lisp/sounds.lisp (the bank) and engine/c/audio.c (the mixer). Each part has one job: `synth` the toolkit and the noise
//! stream, `bank` the 51 sounds (+ DUEL_HITFEEL's thuds, appended), `hit` a hit's sound choices (HF5 / HF6), `duck` the music's ducking (HF7), `mix` the 32-voice mixer, `play` the play API over the looks' `Scene.sounds`.
pub mod bank;
pub mod duck;
pub mod hit;
pub mod key;
pub mod mix;
mod music;
pub mod play;
pub mod synth;

pub use bank::{Bank, SOUNDS};
pub use mix::{Call, Mixer, AU_CHUNK, AU_NV};
pub use play::Player;
pub use synth::AuRng;
