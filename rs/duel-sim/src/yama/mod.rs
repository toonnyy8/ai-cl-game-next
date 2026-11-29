//! port: duel/lisp/yama.lisp — Yamamoto Genryusai Shigekuni's sim side: his state YSS and pure rules (`state`), heat and 爆炎 (`heat`), his
//! fire (`fire`), his debug scenes (`debug`), and his registration (`REG`, in `kit::REGISTRY`). The Bankai's hooks (YAMA-BK-TICK,
//! YAMA-BK-HIT, YAMA-KIKON-N, YAMA-BANKAI-ENTER, its moves' hooks) and its cinematics' step events are Task 3's: until then they stop
//! `unported!`. His looks (YAMA-DRAW, YAMA-POSE, the HUD bits) and his CPU are not here.
pub mod cine;
pub mod debug;
pub mod fire;
pub mod heat;
pub mod state;

use crate::cine::CineName;
use crate::components::Character;
use crate::ecs::Entity;
use crate::state::Match;
use crate::kit::{Cines, Hooks, HzHooks, MoveHook, Reg};

/// His forms' hook tables (yama.lisp's defkits' :hooks; 爆炎 inherits the Shikai's). The Bankai's own hooks stop `unported!` (Task 3).
fn form_hooks(form: &str) -> Hooks {
    let shikai = Hooks {
        tick: Some(heat::tick),
        hit: Some(heat::hit),
        cancel: Some(heat::cancel),
        dmg_mult: Some(heat::dmg_mult),
        ..Hooks::NONE
    };
    match form {
        "base" | "blaze" => shikai,
        "bankai" => Hooks {
            tick: Some(|m, _| crate::unported!(m, "YAMA-BK-TICK")),
            hit: Some(|m, _| crate::unported!(m, "YAMA-BK-HIT")),
            kikon_n: Some(|m, _, n| crate::unported!(m, "YAMA-KIKON-N", n)),
            dmg_mult: Some(heat::dmg_mult),
            ..Hooks::NONE
        },
        _ => Hooks::NONE,
    }
}

/// His moves' frame / landing hooks by symbol (moves.json's :on-frame / :on-land): the Shikai's and 爆炎's.
const MOVE_HOOKS: [(&str, MoveHook); 7] = [
    ("YAMA-NS-START", heat::ns_start),
    ("YAMA-WAVE-FIRE", fire::wave_fire),
    ("YAMA-COLUMN-FIRE", fire::column_fire),
    ("YAMA-RING-FIRE", fire::ring_fire),
    ("YAMA-DOME-FIRE", fire::dome_fire),
    ("YAMA-NADE-SPLIT", fire::nade_split),
    ("YAMA-RING-SNAP", fire::ring_snap),
];

/// His hazards' hook (YAMA-HZ). (A static: `hazards::hz_hook` hands out its address.)
static HZ_HOOKS: [(&str, HzHooks); 1] = [("YAMA-HZ", HzHooks { step: Some(fire::hz_step), touches: Some(fire::hz_touches) })];

/// His looks the data names as hooks (`:draw`, `:pose`, `:planted`, `:armored-fx`, `:hud-tag`, `:victim-look`): the sim never calls them.
pub const LOOKS: [&str; 6] = ["YAMA-DRAW", "YAMA-POSE", "YAMA-PLANTED", "YAMA-ARMORED-FX", "YAMA-BK-TAG", "YAMA-VICTIM-LOOK"];

fn cine_script(c: CineName, cf: i64, a: Entity, v: Entity, m: &mut Match) {
    if let CineName::Yama(k) = c {
        cine::script(k, cf, a, v, m);
    }
}

/// His registration (`kit::REGISTRY`). (The Shikai's three Kikon cinematics; the Bankai's are Task 3's. No draw-mode sim forms.)
pub static REG: Reg = Reg {
    character: Character::Yamamoto,
    hooks: form_hooks,
    move_hooks: &MOVE_HOOKS,
    segs: &[],
    hz_hooks: &HZ_HOOKS,
    cines: Cines {
        from_lisp: |s| cine::YaCine::from_lisp(s).map(CineName::Yama),
        info: |c| if let CineName::Yama(k) = c { Some((k.lisp(), k.frames(), k.hold_frame())) } else { None },
        script: cine_script,
        draw: |_, _, _, _, _| {},
    },
    looks: &LOOKS,
};
