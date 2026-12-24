//! Lille Barro's sim side (DUEL_LILLE_CORE §12, batch 1: the base form on the core system).
//! His rifle shots are `ranged` windows (instant lines, R3: the hit lands on the window's first frame along the muzzle's aim);
//! the pips live on `Gauges.meter` (`hooks::pips`); the snipe is a Hold phase ended by a let-go of SP (R2, `hooks::snipe_tick`).
//! Not built yet (batch 1b, shared hooks): white Reishi on a cancel (R5), the left eye and the awakening gate (R4); the awakened
//! forms and the owl.
pub mod debug;
pub mod hooks;
pub mod state;

use crate::cine::CineName;
use crate::components::Character;
use crate::kit::{Cines, Hooks, MoveHook, Reg};

fn form_hooks(form: &str) -> Hooks {
    match form {
        "base" => Hooks { hit: Some(hooks::hit), dmg_mult: Some(hooks::dmg_mult), hash: Some(hooks::hash), ..Hooks::NONE },
        _ => Hooks::NONE,
    }
}

const MOVE_HOOKS: [(&str, MoveHook); 6] = [
    ("BR-SPEND", hooks::spend),
    ("BR-BACK-3", hooks::back_3),
    ("BR-BACK-6", hooks::back_6),
    ("BR-AIM", hooks::aim),
    ("BR-SNIPE-TICK", hooks::snipe_tick),
    ("BR-SNIPE-RELEASE", hooks::snipe_release),
];

/// His registration (`kit::REGISTRY`).
pub static REG: Reg = Reg {
    character: Character::Barro,
    hooks: form_hooks,
    move_hooks: &MOVE_HOOKS,
    segs: &[],
    hz_hooks: &[],
    cines: Cines {
        from_lisp: |_| None::<CineName>, // (the generic SOUL-BREAK-CINE until his own storyboards)
        info: |_| None,
        script: |_, _, _, _, _| {},
        draw: |_, _, _, _, _| {},
    },
    looks: &["BR-DRAW", "BR-CHARGE", "BR-KICK-POSE", "BR-HUD-TAG"],
};
