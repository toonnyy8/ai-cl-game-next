//! port: duel/lisp/ichigo.lisp (and ichigo-look.lisp's cinematics) — Kurosaki Ichigo's sim side: his kits' hooks and his moves'
//! frame / land hooks (`hooks`), KESSA's clones, their strikes, the afterimages and the waves (`clones`), his cinematics' step events
//! (`cine`), and his registration (`REG`, in `kit::REGISTRY`). His looks (ICHIGO-DRAW, -CLOAK-POSE, -DECK, -HUD-TAG / -LABEL, the
//! auras, the look functions of his hazards), the pacing counters (PACE, IC-KEY), his CPU (ICHIGO-AI-*, IC-P), the debug / test
//! functions and ICHIGO-AB-GATE are not here.
pub mod cine;
pub mod clones;
pub mod debug;
pub mod hooks;

use crate::cine::CineName;
use crate::components::Character;
use crate::ecs::Entity;
use crate::kit::{Cines, Hooks, HzHooks, MoveHook, Reg};
use crate::state::Match;

/// His forms' hook tables (ichigo.lisp's defkits' :hooks): both forms :hit, :struck and :tick; KESSA also :ok, :parried (his catch),
/// :kikon-worth and :threat.
fn form_hooks(form: &str) -> Hooks {
    use hooks::*;
    let base = Hooks {
        hit: Some(|m, cx| hit(m, cx.e, cx.other, cx.res.expect("a hit's result"), cx.hazard)),
        struck: Some(|m, cx| struck(m, cx.e, cx.other, cx.res.expect("a hit's result"))),
        tick: Some(tick),
        ..Hooks::NONE
    };
    match form {
        "kessa" => Hooks {
            ok: Some(|m, e, cmd, _| ok(m, e, cmd)),
            parried: Some(catch),
            kikon_worth: Some(kikon_worth),
            threat: Some(clones::threat),
            ..base
        },
        _ => base,
    }
}

fn charge(m: &mut Match, e: Entity) {
    m.emit(crate::look::Event::Sfx { key: "getsuga", e }); // look: emit :sfx :getsuga (ICHIGO-CHARGE-1 / -2)
}

/// ICHIGO-GETSUGA / -JUJI: the wave of the move's :look.
fn getsuga(m: &mut Match, e: Entity) {
    let look = crate::components::Sym(hooks::move_param(m, e).look.as_deref().expect("a wave's :look"));
    clones::wave(m, e, look);
    m.emit(crate::look::Event::Sfx { key: "getsuga", e }); // look: emit :sfx :getsuga
}

/// His moves' frame / land hooks by symbol (moves.json's :on-frame / :on-land).
const MOVE_HOOKS: [(&str, MoveHook); 20] = {
    use clones::*;
    use hooks::*;
    [
        ("ICHIGO-CHARGE-1", charge),
        ("ICHIGO-CHARGE-2", charge),
        ("ICHIGO-SOGA-VANISH", |m, e| {
            let p = crate::fighter::pos_of(m, e);
            m.emit(crate::look::Event::HohoOut { e, x: p[0], z: p[2] }); // look: emit :hoho-out
        }),
        ("ICHIGO-GAESHI-PULL", |m, e| {
            let d = move_param(m, e).pull.expect("ZANGETSU-GAESHI's :pull");
            pull_opp_to(m, e, d, 6);
        }),
        ("ICHIGO-PULL", |m, e| {
            let d = move_param(m, e).pull.expect("KUSARI-BIKI's :pull");
            pull_opp_to(m, e, d, 10);
        }),
        ("ICHIGO-GETSUGA", getsuga),
        ("ICHIGO-JUJI", getsuga),
        ("ICHIGO-JUJI-FIRST", juji_first),
        ("ICHIGO-HASTE-DASH", haste_dash),
        ("ICHIGO-NS-CLONE-A", |m, e| {
            ns_clone(m, e, 1, Src::NsA);
        }),
        ("ICHIGO-NS-CLONE-B", |m, e| {
            ns_clone(m, e, -1, Src::NsB);
        }),
        ("ICHIGO-NS-CLONE-X", ns_clone_x),
        ("ICHIGO-NS-X-MARK", ns_x_mark),
        ("ICHIGO-PARRY-OPEN", parry_open),
        ("ICHIGO-RENZAN-1", |m, e| renzan(m, e, "ic-k-rz-a", 1)),
        ("ICHIGO-RENZAN-2", |m, e| renzan(m, e, "ic-k-rz-a", 2)),
        ("ICHIGO-RENZAN-3", |m, e| renzan(m, e, "ic-k-rz-b", 3)),
        ("ICHIGO-TSUKI-DASH", tsuki_dash),
        ("ICHIGO-TSUKI-RETURN", tsuki_return),
        ("ICHIGO-ZANZO-ON", zanzo_on),
    ]
};

/// His hazards' hooks: KESSA's clones (their own step), their strikes (their volume), 残像's afterimages (their own step).
static HZ_HOOKS: [(&str, HzHooks); 3] = [
    (clones::CLONE_HZ, HzHooks { step: Some(|m, h| { clones::clone_hz_step(m, h); true }), touches: None }),
    (clones::STRIKE_HZ, HzHooks { step: None, touches: Some(clones::strike_touches) }),
    (clones::ECHO_HZ, HzHooks { step: Some(|m, h| { clones::echo_hz_step(m, h); true }), touches: None }),
];

/// His looks the data names as hooks (`:draw`, `:pose`, `:deck`, `:hud-tag`): the sim never calls them.
pub const LOOKS: [&str; 4] = ["ICHIGO-DRAW", "ICHIGO-CLOAK-POSE", "ICHIGO-DECK", "ICHIGO-HUD-TAG"];

fn cine_script(c: CineName, cf: i64, a: Entity, v: Entity, m: &mut Match) {
    if let CineName::Ichigo(k) = c {
        cine::script(k, cf, a, v, m);
    }
}

/// His registration (`kit::REGISTRY`). (His cinematics have no draw-mode sim forms.)
pub static REG: Reg = Reg {
    character: Character::Ichigo,
    hooks: form_hooks,
    move_hooks: &MOVE_HOOKS,
    segs: &[],
    hz_hooks: &HZ_HOOKS,
    cines: Cines {
        from_lisp: |s| cine::IcCine::from_lisp(s).map(CineName::Ichigo),
        info: |c| if let CineName::Ichigo(k) = c { Some((k.lisp(), k.frames(), k.hold_frame())) } else { None },
        script: cine_script,
        draw: |_, _, _, _, _| {},
    },
    looks: &LOOKS,
};
