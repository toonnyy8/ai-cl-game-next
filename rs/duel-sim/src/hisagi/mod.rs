//! port: duel/lisp/hisagi.lisp (and hisagi-cine.lisp's Shikai Kikon cinematics) — Hisagi Shuhei's sim side: his state HSS and pure
//! rules (`state`), the chain's geometry and :seg-fns (`chain`), the Shikai's hooks and his moves' frame / tick hooks (`hooks`), his
//! cinematics' step events (`cine`), his debug scenes (`debug`), and his registration (`REG`, in `kit::REGISTRY`). The Bankai's own
//! hooks (HS-BK-TICK, HS-BK-HIT, HS-DMG-MULT, …), its moves' hooks and its cinematics are Task 4's: their table entries stop
//! `unported!` with the symbol. His looks (HISAGI-DRAW, HS-POSE, HS-DECK, the HUD tags), his pacing counters (PACE, HISAGI-ACC-LINE)
//! and his CPU are not here.
pub mod chain;
pub mod cine;
pub mod debug;
pub mod hooks;
pub mod state;

use crate::cine::CineName;
use crate::components::Character;
use crate::ecs::Entity;
use crate::kit::{Cines, Hooks, MoveHook, Reg, SegFn};
use crate::state::Match;

/// The Bankai forms' hook points still to port (Task 4): each stops `unported!` with its symbol, answering the generic value.
mod bankai_stubs {
    use crate::ecs::Entity;
    use crate::kit::HitCx;
    use crate::state::Match;
    pub fn tick(m: &mut Match, _: Entity) {
        crate::unported!(m, "HS-BK-TICK")
    }
    pub fn hit(m: &mut Match, _: &HitCx) {
        crate::unported!(m, "HS-BK-HIT")
    }
    pub fn dmg_mult(m: &mut Match, _: &HitCx, _: f32) -> f32 {
        crate::unported!(m, "HS-DMG-MULT", 1.0)
    }
    pub fn step_dist(m: &mut Match, _: Entity, _: f32, _: f32, len: f32) -> f32 {
        crate::unported!(m, "HS-STEP-DIST", len)
    }
    pub fn unscaled(m: &mut Match, _: Entity) -> bool {
        crate::unported!(m, "HS-TIP-NOW-P", false)
    }
    pub fn sp_gain_mult(m: &mut Match, _: Entity) -> f32 {
        crate::unported!(m, "HS-SP-GAIN-MULT", 1.0)
    }
    pub fn link_move(m: &mut Match, _: Entity, n: &'static duel_data::Move) -> &'static duel_data::Move {
        crate::unported!(m, "HS-R-LINK-MOVE", n)
    }
    pub fn bk_clash(m: &mut Match, _: Entity, _: Entity) {
        crate::unported!(m, "HS-BK-CLASH")
    }
}

/// His forms' hook tables (hisagi.lisp's defkits' :hooks: `*hs-hooks*`, `*hs-r-hooks*`, `*hs-bk-hooks*`). Every form has :reset, :hash,
/// :min-reach and a :clash; the Bankai's own points are `bankai_stubs` until Task 4.
fn form_hooks(form: &str) -> Hooks {
    use hooks::*;
    let common = Hooks {
        reset: Some(reset),
        hash: Some(hash),
        min_reach: Some(min_reach),
        clash: Some(clash),
        ..Hooks::NONE
    };
    let bankai = Hooks {
        tick: Some(bankai_stubs::tick),
        hit: Some(bankai_stubs::hit),
        dmg_mult: Some(bankai_stubs::dmg_mult),
        sp_gain_mult: Some(bankai_stubs::sp_gain_mult),
        ..common
    };
    match form {
        "base" => Hooks {
            tick: Some(tick),
            ok: Some(|m, e, cmd, _| ok(m, e, cmd)),
            command: Some(command),
            hit: Some(hit),
            struck: Some(struck),
            link_ok: Some(link_ok),
            dmg_mult: Some(core_dmg_mult),
            ..common
        },
        "bankai" => Hooks {
            step_dist: Some(bankai_stubs::step_dist),
            unscaled: Some(bankai_stubs::unscaled),
            link_move: Some(bankai_stubs::link_move),
            ..bankai
        },
        "bankai-bind" => Hooks { clash: Some(bankai_stubs::bk_clash), ..bankai },
        _ => Hooks::NONE,
    }
}

/// His Shikai moves' frame / tick hooks by symbol (moves.json's :on-frame / :tick). (The Bankai's: Task 4.)
const MOVE_HOOKS: [(&str, MoveHook); 8] = {
    use hooks::*;
    [
        ("HS-THROW-OUT", throw_out),
        ("HS-SICKLE-IN", sickle_in),
        ("HS-KAZA-START", kaza_start),
        ("HS-KAZA-UP", |_, _| {}), // (PACE only)
        ("HS-KAZA-TICK", kaza_tick),
        ("HS-LEAP-TICK", leap_tick),
        ("HS-YOSE", yose),
        ("HS-AS1-HOP", as1_hop),
    ]
};

/// His Shikai windows' :seg-fns (HS-CHAIN-SEG, HS-FOE-SEG, HS-CORE-SEG).
const SEGS: [(&str, SegFn); 3] = [("HS-CHAIN-SEG", chain::chain_seg), ("HS-FOE-SEG", chain::foe_seg), ("HS-CORE-SEG", chain::core_seg)];

/// His looks the data names as hooks (`:draw`, `:pose`, `:deck`, `:hud-tag`, `:hit-fx`): the sim never calls them.
pub const LOOKS: [&str; 6] = ["HISAGI-DRAW", "HS-POSE", "HS-DECK", "HS-HUD-TAG", "HS-BK-HUD-TAG", "HS-TIP-FX"];

fn cine_script(c: CineName, cf: i64, a: Entity, v: Entity, m: &mut Match) {
    if let CineName::Hisagi(k) = c {
        cine::script(k, cf, a, v, m);
    }
}

/// His registration (`kit::REGISTRY`). (His cinematics have no draw-mode sim forms.)
pub static REG: Reg = Reg {
    character: Character::Hisagi,
    hooks: form_hooks,
    move_hooks: &MOVE_HOOKS,
    segs: &SEGS,
    hz_hooks: &[],
    cines: Cines {
        from_lisp: |s| cine::HsCine::from_lisp(s).map(CineName::Hisagi),
        info: |c| if let CineName::Hisagi(k) = c { Some((k.lisp(), k.frames(), k.hold_frame())) } else { None },
        script: cine_script,
        draw: |_, _, _, _, _| {},
    },
    looks: &LOOKS,
};
