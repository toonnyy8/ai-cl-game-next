//! Rukia Kuchiki's sim side (DUEL_RUKIA_CORE, a core kit built straight in Rust: no Lisp to port). Batch 1: the Shikai on the
//! generic core rules, no hooks yet (`Hooks::NONE`), no cinematics of her own (her three Kikons play the generic Soul Break
//! cinematic until the storyboards of DUEL_RUKIA_CORE §11.4 are built). Hazards, the six switch routes and the cold gauge are later batches.
use crate::components::Character;
use crate::kit::{Cines, Hooks, Reg};

/// Her registration (`kit::REGISTRY`).
pub static REG: Reg = Reg {
    character: Character::Rukia,
    hooks: |_| Hooks::NONE,
    move_hooks: &[],
    segs: &[],
    hz_hooks: &[],
    cines: Cines { from_lisp: |_| None, info: |_| None, script: |_, _, _, _, _| {}, draw: |_, _, _, _, _| {} },
    looks: &[],
};
