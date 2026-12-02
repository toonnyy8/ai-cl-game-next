//! port: duel/lisp/ken.lisp (and ken-look.lisp's cinematics) — Zaraki Kenpachi's sim side: his kits' hooks and his moves' frame /
//! tick / release / land hooks (`hooks`), his cinematics' step events (`cine`), and his registration (`REG`, in `kit::REGISTRY`). His
//! looks (KEN-DRAW, KEN-BK-HIT-FX, KEN-HUD-LABEL, the forest card, the sword wind), his CPU lines and KEN-DEBUG / KEN-CORE-DEBUG are
//! not here.
pub mod cine;
pub mod debug;
pub mod hooks;

use crate::cine::CineName;
use crate::components::Character;
use crate::ecs::Entity;
use crate::kit::{Cines, Hooks, MoveHook, Reg};
use crate::look::Event;
use crate::state::Match;

/// His forms' hook tables (ken.lisp's defkits' :hooks): every form has :armor and :dmg-mult, the Shikai his level (:as-pick, :hit,
/// :link-ok, :lv), the Bankai forms their :tick.
fn form_hooks(form: &str) -> Hooks {
    use hooks::*;
    let base = Hooks {
        armor: Some(|m, e, mv| armor(m, e, mv)),
        dmg_mult: Some(|m, cx, _| dmg_mult(m, cx.e, cx.hw.dmg, cx.mv, cx.hazard.is_some())),
        ..Hooks::NONE
    };
    match form {
        "nozarashi" => Hooks {
            as_pick: Some(as_pick),
            hit: Some(|m, cx| hit(m, cx.e, cx.other, cx.res.expect("a hit's result"), cx.mv, cx.hazard.is_some())),
            link_ok: Some(|m, e, n| link_ok(m, e, n)),
            lv: Some(|m, e| lv(m, e)),
            ..base
        },
        "bankai" | "bankai-2" => Hooks { tick: Some(bk_tick), ..base },
        _ => base,
    }
}

/// KEN-BANKAI-BURST / -CHIGIRI-STILL / -QUAKE: the burst's look, of KIND.
fn bk_burst(m: &mut Match, e: Entity, kind: &'static str) {
    m.emit(Event::KenBkBurst { e, kind }); // look: emit :ken-bk-burst
}

/// His moves' frame / tick / release / land hooks by symbol (moves.json's :on-frame / :tick / :release / :on-land).
const MOVE_HOOKS: [(&str, MoveHook); 15] = {
    use hooks::*;
    [
        ("KEN-BANKAI-BURST", |m, e| bk_burst(m, e, "bankai")),
        ("KEN-CHIGIRI-STILL", |m, e| bk_burst(m, e, "chigiri-still")),
        ("KEN-CHIGIRI-QUAKE", |m, e| bk_burst(m, e, "chigiri-quake")),
        ("KEN-BANKAI-ENTER", bankai_enter),
        ("KEN-BK-COST", bk_cost),
        ("KEN-BK-SLAM", bk_slam),
        ("KEN-BK-SPECIAL", bk_special),
        ("KEN-CHIGIRI-BURST", chigiri_burst),
        ("KEN-CHIGIRI-OPEN", chigiri_open),
        ("KEN-GROUND-CRACK", ground_crack),
        ("KEN-TATEGOTO-CUT", tategoto_cut),
        ("KEN-TATEGOTO-SPLIT", tategoto_split),
        ("KEN-FLURRY", flurry),
        ("KEN-STANCE-RELEASE", stance_release),
        ("KEN-CHARGE-TICK", charge_tick),
    ]
};

/// His looks the data names as hooks (`:draw`, `:hit-fx`): the sim never calls them.
pub const LOOKS: [&str; 2] = ["KEN-DRAW", "KEN-BK-HIT-FX"];

fn cine_script(c: CineName, cf: i64, a: Entity, v: Entity, m: &mut Match) {
    if let CineName::Ken(k) = c {
        cine::script(k, cf, a, v, m);
    }
}

fn cine_draw(c: CineName, cf: i64, a: Entity, v: Entity, m: &mut Match) {
    if let CineName::Ken(k) = c {
        cine::draw(k, cf, a, v, m);
    }
}

/// His registration (`kit::REGISTRY`).
pub static REG: Reg = Reg {
    character: Character::Kenpachi,
    hooks: form_hooks,
    move_hooks: &MOVE_HOOKS,
    segs: &[],
    hz_hooks: &[],
    cines: Cines {
        from_lisp: |s| cine::KenCine::from_lisp(s).map(CineName::Ken),
        info: |c| if let CineName::Ken(k) = c { Some((k.lisp(), k.frames(), k.hold_frame())) } else { None },
        script: cine_script,
        draw: cine_draw,
    },
    looks: &LOOKS,
};
