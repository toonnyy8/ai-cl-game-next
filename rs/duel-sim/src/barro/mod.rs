//! Lille Barro's sim side (DUEL_LILLE_CORE §12, batch 1: the base form on the core system).
//! His rifle shots are `ranged` windows (instant lines, R3: the hit lands on the window's first frame along the muzzle's aim);
//! the pips live on `Gauges.meter` (`hooks::pips`); the snipe is a Hold phase ended by a let-go of SP (R2, `hooks::snipe_tick`).
//! Batch 1b: white Reishi on a cancelled line (R5, `hooks::cancel` / `tick`) and the left eye with its awakening gate (R4,
//! `hooks::burst` / `awaken_gate`). Not built yet: the awakened forms and the owl.
pub mod cine;
pub mod debug;
pub mod hooks;
pub mod state;

use crate::cine::CineName;
use crate::components::Character;
use crate::kit::{Cines, Hooks, MoveHook, Reg};

fn awakened_hooks() -> Hooks {
    Hooks {
        hit: Some(hooks::hit),
        dmg_mult: Some(hooks::dmg_mult),
        hash: Some(hooks::hash),
        tick: Some(hooks::tick),
        reset: Some(hooks::reset),
        cancel: Some(hooks::cancel),
        burst: Some(hooks::awakened_burst),
        burst_end: Some(hooks::burst_end),
        armor: Some(hooks::armor),
        struck: Some(hooks::struck),
        unscaled: Some(hooks::unscaled),
        as_pick: Some(hooks::as_pick),
        ..Hooks::NONE
    }
}

fn form_hooks(form: &str) -> Hooks {
    match form {
        "jilliel" | "shin" => awakened_hooks(),
        "base" => Hooks {
            hit: Some(hooks::hit),
            dmg_mult: Some(hooks::dmg_mult),
            hash: Some(hooks::hash),
            tick: Some(hooks::tick),
            reset: Some(hooks::reset),
            cancel: Some(hooks::cancel),
            burst: Some(hooks::burst),
            awaken_gate: Some(hooks::awaken_gate),
            ..Hooks::NONE
        },
        _ => Hooks::NONE,
    }
}

const MOVE_HOOKS: [(&str, MoveHook); 10] = [
    ("BR-RECALL", hooks::recall),
    ("BRW-CUT", hooks::charge_cut),
    ("BRO-SEAL", hooks::seal),
    ("BR-CRACK", hooks::crack),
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
        from_lisp: |s| cine::LbCine::from_lisp(s).map(CineName::Barro), // (his Kikons: the generic SOUL-BREAK-CINE until his own storyboards)
        info: |c| if let CineName::Barro(k) = c { Some(k.info()) } else { None },
        script: |c, cf, a, v, m| {
            if let CineName::Barro(_) = c {
                cine::script(cf, a, v, m)
            }
        },
        draw: |_, _, _, _, _| {},
    },
    looks: &["BR-DRAW", "BR-CHARGE", "BR-KICK-POSE", "BR-HUD-TAG"],
};
