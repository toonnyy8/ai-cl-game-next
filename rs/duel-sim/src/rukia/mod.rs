//! Rukia Kuchiki's sim side (DUEL_RUKIA_CORE, a core kit built straight in Rust: no Lisp to port).
//! Batch 2: the Shikai with awakening ×1.15 (`aw_mult`), the six bespoke temporary-switch routes (`switch_route`),
//! Shikai hazards (白雷, 六杖光牢, 月白 circle + pillar, 白漣 fan), AS1 pull, and frost slow (`opp_speed_mult`).
pub mod cine;
pub mod debug;
pub mod hazards;
pub mod hooks;
pub mod state;

use crate::components::Character;
use crate::cine::CineName;
use crate::kit::{Cines, Hooks, HzHooks, MoveHook, Reg};

fn form_hooks(form: &str) -> Hooks {
    match form {
        "base" => Hooks {
            tick: Some(hooks::tick),
            reset: Some(hooks::reset),
            hit: Some(hooks::hit),
            dmg_mult: Some(hooks::frost_dmg_mult),
            switch_open: Some(hooks::switch_open),
            aw_mult: Some(hooks::aw_mult),
            switch_route: Some(hooks::switch_route),
            opp_speed_mult: Some(hooks::opp_speed_mult),
            hash: Some(hooks::hash),
            ..Hooks::NONE
        },
        // absolute zero and the Bankai: no aw_mult, no switch_route (R14: only the Shikai combines)
        "zero" | "bankai" => Hooks {
            tick: Some(hooks::tick),
            reset: Some(hooks::reset),
            hit: Some(hooks::hit),
            dmg_mult: Some(hooks::dmg_mult),
            kikon_n: Some(hooks::kikon_n),
            cancel: Some(hooks::cancel),
            self_speed_mult: Some(hooks::self_speed),
            opp_speed_mult: Some(hooks::opp_speed_mult),
            hash: Some(hooks::hash),
            ..Hooks::NONE
        },
        _ => Hooks::NONE,
    }
}

const MOVE_HOOKS: [(&str, MoveHook); 21] = [
    ("RU-HAINAWA-PULL", hazards::hainawa_pull),
    ("RU-BYAKURAI-FIRE", hazards::byakurai_fire),
    ("RU-BYAKURAI-THRU", hazards::byakurai_thru),
    ("RU-BYAKURAI-BACK", hazards::byakurai_back),
    ("RU-ICE-BYAKURAI-FIRE", hazards::ice_byakurai_fire),
    ("RU-SOKATSUI-FX", hazards::sokatsui_fx),
    ("RU-RIKUJO-MARK", hazards::rikujo_mark),
    ("RU-ICE-RODS-MARK", hazards::ice_rods_mark),
    ("RU-ICE-RODS-SHATTER", hazards::ice_rods_shatter),
    ("RU-TSUKISHIRO-CIRCLE", hazards::tsukishiro_circle),
    ("RU-TSUKISHIRO-CIRCLE-MARK", hazards::tsukishiro_circle_mark),
    ("RU-TSUKISHIRO-PILLAR", hazards::tsukishiro_pillar),
    ("RU-HAKUREN-FIRE", hazards::hakuren_fire),
    ("RU-SHIRAMAI-PILLAR-WAVE", hazards::shiramai_pillar_wave),
    ("RU-LINE", hazards::line_fire),
    ("RU-MARK", hazards::mark_fire),
    ("RU-RING", hazards::ring_fire),
    ("RU-PILLAR-SELF", hazards::pillar_self_fire),
    ("RU-FAN", hazards::fan_fire),
    ("RU-BANKAI-EXIT", hooks::bankai_exit),
    ("RU-TELL", hooks::tell),
];

static HZ_HOOKS: [(&str, HzHooks); 1] = [("RUKIA-HZ", HzHooks { step: Some(hazards::hz_step), touches: Some(hazards::hz_touches) })];

/// Her registration (`kit::REGISTRY`).
pub static REG: Reg = Reg {
    character: Character::Rukia,
    hooks: form_hooks,
    move_hooks: &MOVE_HOOKS,
    segs: &[],
    hz_hooks: &HZ_HOOKS,
    cines: Cines {
        from_lisp: |s| cine::RuCine::from_lisp(s).map(CineName::Rukia),
        info: |c| if let CineName::Rukia(k) = c { Some((k.lisp(), k.frames(), k.hold_frame())) } else { None },
        script: |c, cf, a, v, m| {
            if let CineName::Rukia(k) = c {
                cine::script(k, cf, a, v, m)
            }
        },
        draw: |_, _, _, _, _| {},
    },
    looks: &["RU-FROST-TAG", "RU-RIME", "RU-DRAW"], // the look-key symbols kits.json names (validation only; draw/rukia.rs, DEVLOG §909)
};
