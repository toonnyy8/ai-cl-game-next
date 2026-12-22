//! port: duel/lisp/yama.lisp (and yama-cine.lisp's cinematics' step events) — Yamamoto Genryusai Shigekuni's sim side: his state YSS
//! and pure rules (`state`), heat and 爆炎 (`heat`), his fire and 南's tower (`fire`), the Bankai's marks, garb, AS4 and reach swap
//! (`bankai`), his eight cinematics' step events (`cine`), his debug scenes (`debug`), and his registration (`REG`, in
//! `kit::REGISTRY`). His looks (YAMA-DRAW, YAMA-POSE, the HUD bits) and his CPU are not here.
pub mod bankai;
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

/// His forms' hook tables (yama.lisp's defkits' :hooks; 爆炎 inherits the Shikai's).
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
            tick: Some(bankai::bk_tick),
            hit: Some(bankai::bk_hit),
            kikon_n: Some(bankai::kikon_n),
            dmg_mult: Some(heat::dmg_mult),
            ..Hooks::NONE
        },
        _ => Hooks::NONE,
    }
}

/// His moves' frame / landing hooks and his forms' :enter-hook by symbol (moves.json's :on-frame / :on-land, kits.json's :enter-hook):
/// the Shikai's and 爆炎's, then the Bankai's.
const MOVE_HOOKS: [(&str, MoveHook); 13] = [
    ("YAMA-NS-START", heat::ns_start),
    ("YAMA-WAVE-FIRE", fire::wave_fire),
    ("YAMA-COLUMN-FIRE", fire::column_fire),
    ("YAMA-RING-FIRE", fire::ring_fire),
    ("YAMA-DOME-FIRE", fire::dome_fire),
    ("YAMA-NADE-SPLIT", fire::nade_split),
    ("YAMA-RING-SNAP", fire::ring_snap),
    ("YAMA-BANKAI-ENTER", bankai::bankai_enter),
    ("YAMA-GARB-SET", bankai::garb_set),
    ("YAMA-AS4-START", bankai::as4_start),
    ("YAMA-TOWER-FIRE", fire::tower_fire),
    ("YAMA-TOPPLE-FIRE", fire::topple_fire),
    ("YAMA-SHATTER-FIRE", fire::shatter_fire),
];

/// His hazards' hook (YAMA-HZ). (A static: `hazards::hz_hook` hands out its address.)
static HZ_HOOKS: [(&str, HzHooks); 1] = [("YAMA-HZ", HzHooks { step: Some(fire::hz_step), touches: Some(fire::hz_touches) })];

/// His looks the data names as hooks (`:draw`, `:pose`, `:planted`, `:armored-fx`, `:hud-tag`, `:victim-look`): the sim never calls them.
pub const LOOKS: [&str; 7] = ["YAMA-DRAW", "YAMA-POSE", "YAMA-PLANTED", "YAMA-ARMORED-FX", "YAMA-BK-TAG", "YAMA-VICTIM-LOOK", "YAMA-GUSH"];

fn cine_script(c: CineName, cf: i64, a: Entity, v: Entity, m: &mut Match) {
    if let CineName::Yama(k) = c {
        cine::script(k, cf, a, v, m);
    }
}

/// His registration (`kit::REGISTRY`). (His cinematics have no draw-mode sim forms: every DURING is a look.)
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
