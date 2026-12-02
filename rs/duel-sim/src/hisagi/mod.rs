//! port: duel/lisp/hisagi.lisp (and hisagi-cine.lisp's cinematics' step events) — Hisagi Shuhei's sim side: his state HSS and pure
//! rules (`state`), the chain's geometry and :seg-fns (`chain`), the Shikai's hooks and his moves' frame / tick hooks (`hooks`), the
//! Bankai's two modes (`bankai`), his cinematics' step events (`cine`), his debug scenes (`debug`), and his registration (`REG`, in
//! `kit::REGISTRY`). His looks (HISAGI-DRAW, HS-POSE, HS-DECK, the HUD tags), HISAGI-ACC-LINE (gate.rs's rows) and his CPU are not here.
pub mod bankai;
pub mod chain;
pub mod cine;
pub mod cine_stills;
pub mod debug;
pub mod hooks;
pub mod state;
pub mod stills;

use crate::cine::CineName;
use crate::components::Character;
use crate::ecs::Entity;
use crate::kit::{Cines, Hooks, MoveHook, Reg, SegFn};
use crate::state::Match;

/// His forms' hook tables (hisagi.lisp's defkits' :hooks: `*hs-hooks*`, `*hs-r-hooks*`, `*hs-bk-hooks*`). Every form has :reset, :hash,
/// :min-reach and a :clash.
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
        tick: Some(bankai::bk_tick),
        hit: Some(bankai::bk_hit),
        dmg_mult: Some(bankai::dmg_mult),
        sp_gain_mult: Some(bankai::sp_gain_mult),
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
            step_dist: Some(bankai::step_dist),
            unscaled: Some(bankai::tip_now_p),
            link_move: Some(bankai::r_link_move),
            ..bankai
        },
        "bankai-bind" => Hooks { clash: Some(bankai::bk_clash), ..bankai },
        _ => Hooks::NONE,
    }
}

/// His moves' frame / tick / landing hooks by symbol (moves.json's :on-frame / :tick / :on-land): the Shikai's, then the Bankai's.
const MOVE_HOOKS: [(&str, MoveHook); 16] = {
    use hooks::*;
    [
        ("HS-THROW-OUT", throw_out),
        ("HS-SICKLE-IN", sickle_in),
        ("HS-KAZA-START", kaza_start),
        ("HS-KAZA-UP", |m, e| crate::gate::pace(m, e, crate::gate::PaceKey::kw("WINDMILL"), 1)), // port: HS-KAZA-UP (PACE only)
        ("HS-KAZA-TICK", kaza_tick),
        ("HS-LEAP-TICK", leap_tick),
        ("HS-YOSE", yose),
        ("HS-AS1-HOP", as1_hop),
        ("HS-R-PUSH", bankai::r_push),
        ("HS-R-WA-PUSH", bankai::r_wa_push),
        ("HS-R-TATAKI-PUSH", bankai::r_tataki_push),
        ("HS-R-J3-PUSH", bankai::r_j3_push),
        ("HS-B-YOSE", bankai::b_yose),
        ("HS-B-HOOK", bankai::b_hook),
        ("HS-B-DRAG", bankai::b_drag),
        ("HS-R-AME-AIM", bankai::r_ame_aim),
    ]
};

/// His windows' :seg-fns (HS-CHAIN-SEG, HS-FOE-SEG, HS-CORE-SEG; the Bankai's HS-R-LINK-SEG, HS-B-HOOK-SEG).
const SEGS: [(&str, SegFn); 5] = [
    ("HS-CHAIN-SEG", chain::chain_seg),
    ("HS-FOE-SEG", chain::foe_seg),
    ("HS-CORE-SEG", chain::core_seg),
    ("HS-R-LINK-SEG", bankai::r_link_seg),
    ("HS-B-HOOK-SEG", bankai::b_hook_seg),
];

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
