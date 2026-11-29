//! port: duel/lisp/kit.lisp — the move / kit readers the sim calls, and the kits' hook tables. The kit data itself
//! (`parse-move`, `register-kit`, `build-core-classes`, `build-sp-costs`) is already built in `duel_data` (Kit.cls, Kit.sp).
use crate::sp::sp_start_p;
use duel_data::{Data, Kit, Move, MoveClass};

// port: kit.lisp FIND-MOVE (the global *moves* table; NIL = None): the registry's move. moves.json holds it as `var/moves/NAME#0`
// when no kit holds that very object (a kit's derived copy: Kenpachi's KE-Z-N2A hs 10 vs the registry's 8; a move in no kit), else as
// the kit's own entry (`character/form/NAME`); a `var/<table>/` copy of another table (`*hs-k1-scaled*`, Yamamoto's reach / garb
// copies) is never the registry's.
// ponytail: one linear scan over 549 moves (no allocation); index by name if a hot path calls it.
pub fn find_move<'d>(data: &'d Data, name: &str) -> Option<&'d Move> {
    let mut own = None;
    for m in data.moves.iter().filter(|m| mv_name(m) == name) {
        if m.id.starts_with("var/moves/") {
            return Some(m);
        }
        if own.is_none() && !m.id.starts_with("var/") {
            own = Some(m);
        }
    }
    own
}

/// MV-NAME: a move's symbol name (`Move.name`; the data id is `character/form/name`, or `var/moves/name#0` for a move in no
/// kit, Ichigo's clone X, so the id's last segment is not the name).
pub fn mv_name(mv: &Move) -> &str {
    &mv.name
}


// port: kit.lisp KIT-MOVE — NAME among the kit's moves (Kit.moves holds their data ids; `Kit.move_ix` indexes them by name: the
// first entry of a name, as FIND's).
pub fn kit_move<'d>(data: &'d Data, kit: &Kit, name: &str) -> Option<&'d Move> {
    let ix = &kit.move_ix;
    assert_eq!(ix.len(), kit.moves.len(), "kit {}/{}: a stale move_ix (moves edited after Data::parse)", kit.character, kit.form);
    let (n, i) = ix.get(ix.partition_point(|(n, _)| n.as_str() < name))?;
    (n == name).then(|| i.map(|i| &data.moves[i as usize]))?
}

// port: kit.lisp MV-TOTAL
pub fn mv_total(mv: &Move) -> i64 {
    (mv.s + mv.a + mv.r) as i64
}

// port: kit.lisp MV-FIRST-HIT
pub fn mv_first_hit(mv: &Move) -> i64 {
    mv.hits.first().map_or(mv.s, |w| w.from) as i64
}

// port: kit.lisp MOVE-ACTIVE-END
pub fn move_active_end(mv: &Move) -> i64 {
    mv.hits.iter().map(|w| w.to).max().unwrap_or(mv.s + mv.a) as i64
}

// port: kit.lisp RANGED-WINDOW-LEAD (NIL = None)
pub fn ranged_window_lead(mv: &Move, sf: i64) -> Option<i64> {
    mv.hits.iter().filter(|w| w.flags.iter().any(|f| f == "ranged") && sf < w.to as i64).map(|w| 0.max(w.from as i64 - sf)).min()
}

// port: kit.lisp NEXT-WINDOW-LEAD (USED: the bit set of windows already used)
pub fn next_window_lead(mv: &Move, sf: i64, used: i64) -> Option<i64> {
    mv.hits
        .iter()
        .enumerate()
        .filter(|&(i, w)| sf + 1 < w.to as i64 && (used >> i) & 1 == 0)
        .map(|(_, w)| 1.max(w.from as i64 - sf))
        .min()
}

// port: kit.lisp MV-SP-DAMAGE
pub fn mv_sp_damage(mv: &Move) -> i64 {
    let h: i64 = mv.hits.iter().map(|w| w.dmg as i64).sum();
    if h > 0 { h } else { mv.params.dmg.unwrap_or(0) as i64 }
}

// port: kit.lisp KIT-SP-COST (the cost table BUILD-SP-COSTS filled: Kit.sp; NIL = None)
pub fn kit_sp_cost(kit: &Kit, mv: Option<&Move>) -> Option<f32> {
    kit.sp.get(mv_name(mv?)).copied()
}

// port: kit.lisp KIT-CLASS (Kit.cls, BUILD-CORE-CLASSES's table)
pub fn kit_class(kit: &Kit, mv: Option<&Move>) -> Option<MoveClass> {
    kit.cls.get(&mv?.id).copied() // (Kit.cls is keyed by data id: the Lisp table by move object)
}

// port: kit.lisp KIT-SP-FREE-P
pub fn kit_sp_free_p(kit: &Kit) -> bool {
    kit.core.sp_free
}

// port: kit.lisp KIT-SP-START-P (BURSTING: any burst mode)
pub fn kit_sp_start_p(kit: &Kit, mv: &Move, fs: f32, bursting: bool) -> bool {
    kit_sp_cost(kit, Some(mv)).is_none()
        || sp_start_p(kit_class(kit, Some(mv)), kit.core.ns.iter().any(|n| n == mv_name(mv)), fs, bursting || kit_sp_free_p(kit))
}

/// A core role of KIT-CORE-MOVE.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Ns,
    As,
}

// port: kit.lisp KIT-CORE-MOVE (N from 1)
pub fn kit_core_move<'d>(data: &'d Data, kit: &Kit, role: Role, n: i64) -> Option<&'d Move> {
    let names = match role {
        Role::Ns => &kit.core.ns,
        Role::As => &kit.core.as_segs,
    };
    let name = names.get(usize::try_from(n - 1).ok()?)?;
    kit_move(data, kit, name)
}

// port: kit.lisp KIT-SA-MOVE
pub fn kit_sa_move<'d>(data: &'d Data, kit: &Kit) -> Option<&'d Move> {
    kit_move(data, kit, &kit.core.sa)
}

// port: kit.lisp MV-SA-MOVE
pub fn mv_sa_move<'d>(data: &'d Data, kit: &Kit, mv: &Move) -> Option<&'d Move> {
    kit_move(data, kit, mv.params.sa.as_deref()?)
}

// port: kit.lisp MV-NS-NEXT
pub fn mv_ns_next<'d>(data: &'d Data, kit: &Kit, mv: &Move) -> Option<&'d Move> {
    kit_move(data, kit, mv.params.ns_next.as_deref()?)
}

// port: kit.lisp FIND-KIT (an unknown kit is the Lisp's ERROR: a panic naming it)
pub fn find_kit<'d>(data: &'d Data, character: &str, form: &str) -> &'d Kit {
    data.kits.kits.get(character).and_then(|f| f.get(form)).unwrap_or_else(|| panic!("unknown kit {character} {form}"))
}

// port: kit.lisp KIT-COMMAND-MOVE without E: the form's :commands entry (with E, its :command hook first: `fighter::kit_command_move_e`)
pub fn kit_command_move<'d>(data: &'d Data, kit: &Kit, command: &str) -> Option<&'d Move> {
    kit_move(data, kit, kit.commands.get(command)?.as_deref()?)
}

// port: kit.lisp KIT-NEXT
pub fn kit_next<'d>(data: &'d Data, kit: &Kit, move_name: &str, command: &str) -> Option<&'d Move> {
    let [_, _, to] = kit.strings.iter().find(|[from, cmd, _]| from == move_name && cmd == command)?;
    kit_move(data, kit, to)
}

// port: kit.lisp STRING-LINK-P
pub fn string_link_p(data: &Data, kit: &Kit, move_name: &str) -> bool {
    kit_next(data, kit, move_name, "q").is_some() || kit_next(data, kit, move_name, "f").is_some()
}

fn link_p(kit: &Kit, move_name: &str, command: &str) -> bool {
    kit.commands.get(command).is_some_and(|n| n.as_deref() == Some(move_name))
        || kit.strings.iter().any(|[_, cmd, to]| cmd == command && to == move_name)
}

// port: kit.lisp KIT-K-LINK-P
pub fn kit_k_link_p(kit: &Kit, move_name: &str) -> bool {
    link_p(kit, move_name, "f")
}

// port: kit.lisp KIT-J-LINK-P
pub fn kit_j_link_p(kit: &Kit, move_name: &str) -> bool {
    link_p(kit, move_name, "q")
}

// port: kit.lisp KIT-L-LINK ("T" = the form's :sig; a per-link plist, Rukia's, is not in the live data)
pub fn kit_l_link<'d>(data: &'d Data, kit: &Kit, move_name: &str) -> Option<&'d Move> {
    let l = if kit_k_link_p(kit, move_name) {
        kit.l_after_k.as_deref()
    } else if kit_j_link_p(kit, move_name) {
        kit.l_after_j.as_deref()
    } else {
        None
    }?;
    if l.eq_ignore_ascii_case("t") { kit_command_move(data, kit, "sig") } else { kit_move(data, kit, l) }
}

// port: kit.lisp STRING-LATCH (QUEUED / the result: the latched command, NIL = None)
pub fn string_latch<'a>(data: &Data, kit: &Kit, move_name: &str, command: &'a str, queued: Option<&'a str>) -> Option<&'a str> {
    if kit_next(data, kit, move_name, command).is_some() { Some(command) } else { queued }
}

// port: kit.lisp STRING-OPENER-P without E, as KIT-COMMAND-MOVE
pub fn string_opener_p(data: &Data, kit: &Kit, mv: &Move) -> bool {
    matches!(mv.kind.as_str(), "quick" | "flash")
        && !mv.flags.iter().any(|f| f == "no-close")
        && kit_command_move(data, kit, if mv.kind == "quick" { "q" } else { "f" }).is_some_and(|c| c.id == mv.id)
}

// port: kit.lisp MOVE-EDGE (a capsule volume: shape tag 1.0, radius at index 4)
pub fn move_edge(mv: &Move) -> f32 {
    match mv.hits.first().and_then(|w| w.vols.first()) {
        Some(v) if v[0] == 1.0 => mv.reach + v[4],
        _ => mv.reach,
    }
}

// port: kit.lisp SP-MOVE-P
pub fn sp_move_p(data: &Data, kit: &Kit, mv: &Move) -> bool {
    let is = |c| kit_command_move(data, kit, c).is_some_and(|x| x.id == mv.id);
    mv.kind == "sp" || is("sp1") || is("sp2")
}

// port: kit.lisp ENDER-PUSH-REACH
pub fn ender_push_reach(kit: &Kit, mv: &Move, opener: &Move) -> f32 {
    match kit.push_reach {
        Some(r) if mv.kind != "quick" => r,
        _ => move_edge(opener),
    }
}

// port: kit.lisp KIT-KIKON-CINE (the form's :soul-break-cine hook, else its :kikon move's :cine, else SOUL-BREAK-CINE)
pub fn kit_kikon_cine<'d>(data: &'d Data, kit: &'d Kit) -> &'d str {
    kit.hooks
        .get("soul-break-cine")
        .map(String::as_str)
        .or_else(|| kit_command_move(data, kit, "kikon").and_then(|m| m.cine.as_deref()))
        .unwrap_or("SOUL-BREAK-CINE")
}

// port: kit.lisp STUN-TOLERANCE-OF
pub fn stun_tolerance_of(k: &crate::knobs::Knobs, kit: &Kit) -> f32 {
    kit.stun_tolerance.unwrap_or(k.stun_tolerance)
}

// port: kit.lisp KIT-ATK-MODS (FORM-MULT: a move's :params :form-mult, NIL = None; a kit has a :core when it has NS routes)
pub fn kit_atk_mods(k: &crate::knobs::Knobs, kit: &Kit, lost: i64, hit_x: f32, form_mult: Option<f32>) -> crate::rules::AtkMods {
    let core = if kit.core.ns.is_empty() { 1.0 } else { k.core_damage * kit.core.mult };
    crate::rules::AtkMods { mult: form_mult.unwrap_or(kit.mult) * hit_x * core, cornered: kit.cornered, cornered_max: kit.cornered_max, lost }
}

// port: kit.lisp KIT-DEF-MODS
pub fn kit_def_mods(kit: &Kit) -> crate::rules::DefMods {
    crate::rules::DefMods { mult: kit.taken }
}

// port: kit.lisp CORE-SEGMENTS (FIND-MOVE's ERROR on an unknown name: a panic naming it)
pub fn core_segments(data: &Data, name: &str) -> Vec<String> {
    core_segments_iter(data, name).map(String::from).collect()
}

/// CORE-SEGMENTS without the list (no allocation: the sim's step reads it through this).
pub fn core_segments_iter<'d>(data: &'d Data, name: &'d str) -> impl Iterator<Item = &'d str> {
    std::iter::successors(Some(name), move |x| find_move(data, x).unwrap_or_else(|| panic!("unknown move {x}")).params.ns_next.as_deref())
}

// port: kit.lisp CORE-ROUTES
pub fn core_routes(core: &duel_data::Core) -> Vec<String> {
    core.ns.iter().chain(&core.as_segs).cloned().collect()
}

// port: kit.lisp CORE-SEGMENT-SAS
pub fn core_segment_sas(data: &Data, core: &duel_data::Core) -> Vec<String> {
    core.ns.iter().flat_map(|n| core_segments(data, n)).filter_map(|m| find_move(data, &m).and_then(|x| x.params.sa.clone())).collect()
}

// ---------------------------------------------------------------- hooks (KIT-HOOK): one typed table per kit, registered here

use crate::cine::CineName;
use crate::components::{Character, Cls, MoveId};
use crate::ecs::Entity;
use crate::rules::Res;
use crate::state::Match;

/// APPLY-HIT's hook arguments (e other res hw mv hazard ranged): E is the fighter whose kit's hook runs (the attacker for :hit and
/// :dmg-mult, the defender for :struck), OTHER the other one. RES is None for :dmg-mult (not one of its arguments: APPLY-HIT calls it
/// before the result is final).
#[derive(Clone, Copy, Debug)]
pub struct HitCx {
    pub e: Entity,
    pub other: Entity,
    pub res: Option<Res>,
    pub hw: crate::combat::Hw,
    pub mv: Option<&'static Move>,
    pub hazard: Option<Entity>,
    pub ranged: bool,
}

/// What a kit's :command hook answers (KIT-COMMAND-MOVE with E): NIL, the form's :commands entry; a MOVE; :HOLD, nothing starts and
/// the press stays buffered.
#[derive(Clone, Copy, Debug)]
pub enum Command {
    Entry,
    Move(&'static Move),
    Hold,
}

/// The symbol KEY names in E's form's :hooks (what a stub reports), else KEY.
fn sym_of(m: &Match, e: Entity, key: &'static str) -> &'static str {
    crate::fighter::kit_of(m, e).hooks.get(key).map_or(key, String::as_str)
}

/// The stub of hook KEY of a kit not registered yet (Hisagi until Task 3, Yamamoto until M4b): `unported!` with the symbol the data
/// names (M1's replay mechanism: the replay stops there), answering V, the generic value, so the rest of the step runs harmlessly.
fn unp<T>(m: &mut Match, e: Entity, key: &'static str, v: T) -> T {
    let s = sym_of(m, e, key);
    crate::unported!(m, s, v)
}

macro_rules! hook_table {
    ($($(#[doc = $doc:literal])* $field:ident $key:literal: $ty:ty = stub $stub:expr, generic $gen:expr;)*) => {
        /// port: kit.lisp KIT-HOOK, resolved at load — a kit's hook table: one `Option<fn>` per sim hook point of a defkit's :hooks
        /// (kit.lisp 616-651). None runs the generic rule, exactly as KIT-HOOK's NIL. One per (character, form) in `fighter::KitRow`.
        #[derive(Clone, Copy)]
        pub struct Hooks {
            $($(#[doc = $doc])* pub $field: Option<$ty>,)*
        }
        impl Hooks {
            /// No hook: every point runs the generic rule.
            pub const NONE: Hooks = Hooks { $($field: None,)* };
            /// Every field's data key (the Lisp keyword's name), in field order.
            pub const KEYS: &'static [&'static str] = &[$($key),*];
            /// Is KEY's field set? None: KEY is no sim hook point.
            pub fn is_set(&self, key: &str) -> Option<bool> {
                match key {
                    $($key => Some(self.$field.is_some()),)*
                    _ => None,
                }
            }
            /// KEY's field set to its point's stub (`unp`); false when KEY is no sim hook point.
            fn set_stub(&mut self, key: &str) -> bool {
                match key {
                    $($key => {
                        self.$field = Some($stub);
                        true
                    })*
                    _ => false,
                }
            }
            /// A table holding only KEY's stub (the test of review focus 3 proves each site reaches its hook). Panics on a key no point has.
            pub fn stubbed(key: &str) -> Hooks {
                let mut h = Hooks::NONE;
                assert!(h.set_stub(key), "no hook point {key}");
                h
            }
            /// A table holding only KEY, as a hook that answers the generic rule (KIT-HOOK's NIL branch written as a function; the
            /// test of review focus 3 runs each site with it and without). Panics on a key no point has.
            pub fn generic(key: &str) -> Hooks {
                match key {
                    $($key => Hooks { $field: Some($gen), ..Hooks::NONE },)*
                    _ => panic!("no hook point {key}"),
                }
            }
        }
    };
}

hook_table! {
    /// (e) every sim step, after the hits (GAUGE-SYSTEM).
    tick "tick": fn(&mut Match, Entity) = stub |m, e| {
        // (the replay's stubbed mode skips a form's :tick by its symbol: flow::stub_tick, docs/bevy/M1_NOTES.md §3)
        if !crate::flow::stub_tick(m, e, sym_of(m, e, "tick")) {
            unp(m, e, "tick", ())
        }
    }, generic |_, _| {};
    /// (e) a Kikon / Soul Break reset put him back (RESET-ROUND).
    reset "reset": fn(&mut Match, Entity) = stub |m, e| unp(m, e, "reset", ()), generic |_, _| {};
    /// the end of APPLY-HIT, the attacker's kit.
    hit "hit": fn(&mut Match, &HitCx) = stub |m, cx| unp(m, cx.e, "hit", ()), generic |_, _| {};
    /// the end of APPLY-HIT, the defender's kit.
    struck "struck": fn(&mut Match, &HitCx) = stub |m, cx| unp(m, cx.e, "struck", ()), generic |_, _| {};
    /// (att def hw mv hazard d2) -> x: a hit's damage factor (APPLY-HIT; D2 the squared distance).
    dmg_mult "dmg-mult": fn(&mut Match, &HitCx, f32) -> f32 = stub |m, cx, _| unp(m, cx.e, "dmg-mult", 1.0), generic |_, _, _| 1.0;
    /// (def att) a catch by the form's parry (APPLY-HIT).
    parried "parried": fn(&mut Match, Entity, Entity) = stub |m, e, _| unp(m, e, "parried", ()), generic |_, _, _| {};
    /// (e other) a clash, once a step for the pair (CORE-CLASH!).
    clash "clash": fn(&mut Match, Entity, Entity) = stub |m, e, _| unp(m, e, "clash", ()), generic |_, _, _| {};
    /// (att) true: his hit skips the combo scaling (APPLY-HIT).
    unscaled "unscaled": fn(&mut Match, Entity) -> bool = stub |m, e| unp(m, e, "unscaled", false), generic |_, _| false;
    /// (e f mv) true: DEFENDER-STATE reports :armor while E is in MV (OWN-ARMOR-P).
    armor "armor": fn(&mut Match, Entity, &'static Move) -> bool = stub |m, e, _| unp(m, e, "armor", false), generic |_, _, _| false;
    /// (e cmd combo) may the kit command start (KIT-COMMAND-OK-P; REFUSED-CUE).
    ok "ok": fn(&mut Match, Entity, &str, Option<MoveId>) -> bool = stub |m, e, _, _| unp(m, e, "ok", true), generic |_, _, _, _| true;
    /// (e next) NIL: the kit refuses that latched link, the string ends (MOVE-COMMANDS).
    link_ok "link-ok": fn(&mut Match, Entity, &'static Move) -> bool = stub |m, e, _| unp(m, e, "link-ok", true), generic |_, _, _| true;
    /// (e free) P when the awakening does not take it: T, the press taken (TRY-COMMAND).
    p "p": fn(&mut Match, Entity, bool) -> bool = stub |m, e, _| unp(m, e, "p", false), generic |_, _, _| false;
    /// (e cmd) the move a neutral command starts (KIT-COMMAND-MOVE with E).
    command "command": fn(&mut Match, Entity, &str) -> Command = stub |m, e, _| unp(m, e, "command", Command::Entry),
        generic |_, _, _| Command::Entry;
    /// (e next) the move a latched J / K link starts instead of NEXT (MOVE-COMMANDS).
    link_move "link-move": fn(&mut Match, Entity, &'static Move) -> &'static Move = stub |m, e, n| unp(m, e, "link-move", n),
        generic |_, _, n| n;
    /// (e f to st len) a Step's distance (START-STEP).
    step_dist "step-dist": fn(&mut Match, Entity, f32, f32, f32) -> f32 = stub |m, e, _, _, len| unp(m, e, "step-dist", len),
        generic |_, _, _, _, len| len;
    /// (att) x his flash-step gain on a hit (SP-ATK-HIT!).
    sp_gain_mult "sp-gain-mult": fn(&mut Match, Entity) -> f32 = stub |m, e| unp(m, e, "sp-gain-mult", 1.0), generic |_, _| 1.0;
    /// (e m) the dead zone, M or NIL, of his window whose :min-reach is M, now (COLLECT-MELEE, the CPU's MV-MIN-REACH).
    min_reach "min-reach": fn(&mut Match, Entity, f32) -> Option<f32> = stub |m, e, mn| unp(m, e, "min-reach", Some(mn)),
        generic |_, _, mn| Some(mn);
    /// (e f n) the move the AS press N starts and the pointer it writes (CORE-AS-START!).
    as_pick "as-pick": fn(&mut Match, Entity, i64) -> Option<(MoveId, Option<i64>)> = stub |m, e, _| unp(m, e, "as-pick", None),
        generic |_, _, _| None;
    /// (e) his level cap (CORE-SNAP-LV!).
    lv "lv": fn(&mut Match, Entity) -> i64 = stub |m, e| unp(m, e, "lv", 99), generic |_, _| 99;
    /// (e) the Konpaku his Kikon would take now (KIKON-WORTH).
    kikon_worth "kikon-worth": fn(&mut Match, Entity) -> i64 = stub |m, e| {
        let v = crate::fighter::kit_of(m, e).kikon_konpaku as i64;
        unp(m, e, "kikon-worth", v)
    }, generic |m, e| crate::fighter::kit_of(m, e).kikon_konpaku as i64;
    /// (att n) -> n the Konpaku a core Kikon takes (CORE-SET-KIKON-N!).
    kikon_n "kikon-n": fn(&mut Match, Entity, i64) -> i64 = stub |m, e, n| unp(m, e, "kikon-n", n), generic |_, _, n| n;
    /// (e other mv hz) his move or hazard took part in a triangle cancel (CORE-CANCEL-HOOK!).
    cancel "cancel": fn(&mut Match, Entity, Entity, Option<MoveId>, Option<Entity>) = stub |m, e, _, _, _| unp(m, e, "cancel", ()),
        generic |_, _, _, _, _| {};
    /// (def lost left) a Kikon / Soul Break settled on him (SETTLE-KONPAKU).
    settled "settled": fn(&mut Match, Entity, i64, i64) = stub |m, e, _, _| unp(m, e, "settled", ()), generic |_, _, _, _| {};
    /// (e o slack) the frames and class of his soonest classed hit no window of his move shows (PRACTICE's dummy: M5, no site yet).
    threat "threat": fn(&mut Match, Entity, Entity, f32) -> Option<(i64, Cls)> = stub |m, e, _, _| unp(m, e, "threat", None),
        generic |_, _, _, _| None;
    /// (o e) read off the opponent's kit at every gain of E: true, O takes it (SIPHON-OF). A stub can't stop a read-only call: it panics
    /// (no unregistered kit's data names one).
    siphon "siphon": fn(&Match, Entity, Entity) -> bool = stub |m, o, _| {
        panic!("{}: a :siphon hook of a kit not registered", sym_of(m, o, "siphon"))
    }, generic |_, _, _| false;
    /// (e) his part of the state-hash line (STATE-HASH-LINE: Task 4 calls it). The stub writes nothing, as the H line does today.
    hash "hash": fn(&Match, Entity, &mut String) = stub |_, _, _| {}, generic |_, _, _| {};
    /// (x) true while X binds (BIND-OF). A stub panics, as :siphon's.
    bind "bind": fn(&Match, Entity) -> bool = stub |m, x| panic!("{}: a :bind hook of a kit not registered", sym_of(m, x, "bind")),
        generic |_, _| false;
    /// (b att def dmg) ATT dealt DMG inside the bind (DEAL-DAMAGE).
    bind_damage "bind-damage": fn(&mut Match, Entity, Entity, Entity, i64) = stub |m, b, _, _, _| unp(m, b, "bind-damage", ()),
        generic |_, _, _, _, _| {};
    /// (b e n) E was healed N for real (HEAL!).
    bind_heal "bind-heal": fn(&mut Match, Entity, Entity, i64) = stub |m, b, _, _| unp(m, b, "bind-heal", ()), generic |_, _, _, _| {};
    /// (b phase) the bind's fixed points of the step, PHASE "release" / "hits" (BIND-STEP!).
    bind_step "bind-step": fn(&mut Match, Entity, &'static str) = stub |m, b, _| unp(m, b, "bind-step", ()), generic |_, _, _| {};
    /// (b) time-up inside the bind (BIND-RESOLVE!).
    bind_resolve "bind-resolve": fn(&mut Match, Entity) = stub |m, b| unp(m, b, "bind-resolve", ()), generic |_, _| {};
    /// (b e) E's Reishi and Konpaku at the bind's start (BIND-SNAPSHOT-OF).
    bind_snapshot "bind-snapshot": fn(&mut Match, Entity, Entity) -> Option<(i64, i64)> = stub |m, b, _| unp(m, b, "bind-snapshot", None),
        generic |_, _, _| None;
}

/// A move's hook (MV-ON-FRAME's, :tick, :release, :on-land) or a form's :enter-hook / :exit-hook: FUNCALL on fighter E alone.
pub type MoveHook = fn(&mut Match, Entity);
/// A hit window's :seg-fn: ATT's capsule this frame, (sx sy sz bx by bz r).
pub type SegFn = fn(&mut Match, Entity) -> [f32; 7];

/// A hazard hook's :touches: does hazard H's volume touch the hurt cylinder at (TX TY TZ), radius TR, height TH?
pub type HzTouches = fn(&Match, Entity, f32, f32, f32, f32, f32) -> bool;

/// A hazard's :hook: its :step (T skips the generic step) and its :touches.
#[derive(Clone, Copy)]
pub struct HzHooks {
    pub step: Option<fn(&mut Match, Entity) -> bool>,
    pub touches: Option<HzTouches>,
}

/// A resolved hazard hook (`Hazard.hz`): the registry's entry; equal when it is the same entry.
#[derive(Clone, Copy)]
pub struct HzRef(pub &'static HzHooks);

impl PartialEq for HzRef {
    fn eq(&self, o: &HzRef) -> bool {
        std::ptr::eq(self.0, o.0)
    }
}

impl std::fmt::Debug for HzRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "HzRef({:p})", self.0)
    }
}

/// A kit's cinematics: its DEFCINE symbols (FROM-LISP), each one's (symbol, `:len`, `:hold`) (INFO), their step-mode sim events
/// (SCRIPT) and draw-mode sim forms (DRAW, CINE-DRAW). INFO answers None, SCRIPT / DRAW do nothing, for a cinematic not the kit's.
#[derive(Clone, Copy)]
pub struct Cines {
    pub from_lisp: fn(&str) -> Option<CineName>,
    pub info: fn(CineName) -> Option<(&'static str, i64, i64)>,
    pub script: fn(CineName, i64, Entity, Entity, &mut Match),
    pub draw: fn(CineName, i64, Entity, Entity, &mut Match),
}

/// One character's registration: his forms' hook tables, his moves' and forms' hooks by symbol, his windows' :seg-fns, his hazards'
/// hooks, his cinematics, the symbols of his looks the data names as hooks (`:draw`, `:pose`, `:deck`, …; the sim never calls them).
pub struct Reg {
    pub character: Character,
    pub hooks: fn(form: &str) -> Hooks,
    pub move_hooks: &'static [(&'static str, MoveHook)],
    pub segs: &'static [(&'static str, SegFn)],
    pub hz_hooks: &'static [(&'static str, HzHooks)],
    pub cines: Cines,
    pub looks: &'static [&'static str],
}

/// Every ported kit. Adding one is its module and an entry here; a character not here (none since M4b Task 2) gets the `unported!`
/// stubs of the hook keys his data names. (A static: its entries are compared by address.)
pub static REGISTRY: &[&Reg] = &[&crate::ken::REG, &crate::ichigo::REG, &crate::hisagi::REG, &crate::yama::REG];

/// CHARACTER's registration, if his kit is ported.
pub fn reg_of(c: Character) -> Option<&'static Reg> {
    REGISTRY.iter().copied().find(|r| r.character == c)
}

/// The :hooks keys that name a look (`Reg.looks` holds their symbols).
const LOOK_KEYS: [&str; 8] = ["draw", "pose", "hit-fx", "armored-fx", "planted", "victim-look", "hud-tag", "deck"];

/// A registered kit's table against its data (`Kit.hooks`, key → symbol): every sim key set and every set field named by the data,
/// every look's symbol in `Reg.looks`, the Soul Break cinematic (:soul-break-cine) one of the kit's; else an error naming the kit,
/// the key and the symbol.
pub fn check_hooks(kit: &Kit, h: &Hooks, reg: &Reg) -> Result<(), String> {
    let at = |what: String| format!("kit {} {}: {what}", kit.character, kit.form);
    for (key, sym) in &kit.hooks {
        let ok = match h.is_set(key) {
            Some(set) => set,
            None if LOOK_KEYS.contains(&key.as_str()) => reg.looks.contains(&sym.as_str()),
            None if key == "soul-break-cine" => (reg.cines.from_lisp)(sym).is_some(),
            None => return Err(at(format!("unknown hook key {key}"))),
        };
        if !ok {
            return Err(at(format!("hook {key} names {sym}, not in its table")));
        }
    }
    match Hooks::KEYS.iter().find(|k| h.is_set(k) == Some(true) && !kit.hooks.contains_key(**k)) {
        Some(k) => Err(at(format!("its table sets {k}, which its data does not name"))),
        None => Ok(()),
    }
}

/// KIT's hook table (CHARACTER's, None for a name `Character` lacks): his registered table for its form, checked against the data; for
/// a character not registered, every sim key the data names set to its point's stub. An error names a key no point has or a mismatch
/// (`check_hooks`).
pub fn hooks_for(c: Option<Character>, kit: &Kit) -> Result<Hooks, String> {
    if let Some(r) = c.and_then(reg_of) {
        let h = (r.hooks)(&kit.form);
        check_hooks(kit, &h, r)?;
        return Ok(h);
    }
    let mut h = Hooks::NONE;
    for key in kit.hooks.keys() {
        if !h.set_stub(key) && !LOOK_KEYS.contains(&key.as_str()) && key != "soul-break-cine" {
            return Err(format!("kit {} {}: unknown hook key {key}", kit.character, kit.form));
        }
    }
    Ok(h)
}

/// A move's (or form's) hook symbol resolved at load: its function, or None for a kit not registered yet.
#[derive(Clone, Copy)]
pub struct MoveCall {
    pub sym: &'static str,
    pub f: Option<MoveHook>,
}

impl MoveCall {
    /// FUNCALL on E: true when the run goes on; an unresolved one records `unported!(its symbol)` and gives false (the caller returns).
    pub fn call(self, m: &mut Match, e: Entity) -> bool {
        match self.f {
            Some(f) => {
                f(m, e);
                m.unported.is_none()
            }
            None => crate::unported!(m, self.sym, false),
        }
    }
}

/// A window's :seg-fn resolved at load, as `MoveCall`.
#[derive(Clone, Copy)]
pub struct SegCall {
    pub sym: &'static str,
    pub f: Option<SegFn>,
}

impl SegCall {
    /// ATT's capsule now; None (and `unported!(its symbol)`) for an unresolved one.
    pub fn call(self, m: &mut Match, att: Entity) -> Option<[f32; 7]> {
        match self.f {
            Some(f) => Some(f(m, att)),
            None => crate::unported!(m, self.sym, None),
        }
    }
}

/// The move / form hook named SYM through the registry.
pub fn resolve_call(sym: &'static str) -> MoveCall {
    MoveCall { sym, f: REGISTRY.iter().find_map(|r| r.move_hooks.iter().find(|(n, _)| *n == sym)).map(|&(_, f)| f) }
}

/// The :seg-fn named SYM through the registry.
pub fn resolve_seg(sym: &'static str) -> SegCall {
    SegCall { sym, f: REGISTRY.iter().find_map(|r| r.segs.iter().find(|(n, _)| *n == sym)).map(|&(_, f)| f) }
}

/// A move's hook symbols, resolved at load (`KitTable.moves`, by move index).
#[derive(Clone)]
pub struct MoveHooks {
    /// MV-ON-FRAME: (frame, hook).
    pub on_frame: Vec<(i64, MoveCall)>,
    pub tick: Option<MoveCall>,
    pub release: Option<MoveCall>,
    pub on_land: Option<MoveCall>,
    /// Each hit window's :seg-fn, by window index (empty when no window has one).
    pub seg: Vec<Option<SegCall>>,
}

/// MV's hooks resolved.
pub fn move_hooks_of(mv: &'static Move) -> MoveHooks {
    let call = |s: &'static Option<String>| s.as_deref().map(resolve_call);
    let frame = |x: &'static Vec<duel_data::Datum>| (x[0].as_f32().expect("a frame") as i64, resolve_call(x[1].as_str().expect("a hook symbol")));
    let segs = mv.hits.iter().any(|w| w.seg.is_some());
    MoveHooks {
        on_frame: mv.on_frame.iter().map(frame).collect(),
        tick: call(&mv.tick),
        release: call(&mv.release),
        on_land: call(&mv.on_land),
        seg: if segs { mv.hits.iter().map(|w| w.seg.as_deref().map(resolve_seg)).collect() } else { Vec::new() },
    }
}

/// MV's resolved hooks (O(1): its index in the data).
pub fn move_hooks<'m>(m: &'m Match, mv: &Move) -> &'m MoveHooks {
    &m.kits.moves[crate::fighter::id_of(m, mv).0 as usize]
}

// port: kit.lisp WINDOW-TOUCHES-P — does hit window I of MV (ATT's, at AX AY AZ facing FX 0 FZ) touch the hurt cylinder at (TX TY TZ),
// radius TR, height TH? Its :seg-fn's capsule this frame, else any of its volumes.
#[allow(clippy::too_many_arguments)]
pub fn window_touches_p(
    m: &mut Match, mv: &'static Move, i: usize, att: Entity, ax: f32, ay: f32, az: f32, fx: f32, fz: f32, tx: f32, ty: f32, tz: f32,
    tr: f32, th: f32,
) -> bool {
    match move_hooks(m, mv).seg.get(i).copied().flatten() {
        Some(seg) => seg
            .call(m, att)
            .is_some_and(|[sx, sy, sz, bx, by, bz, r]| crate::hitvol::capsule_cyl_hit_p(sx, sy, sz, bx, by, bz, r, tx, ty, tz, tr, th)),
        None => mv.hits[i].vols.iter().any(|v| crate::hitvol::vol_hit_p(v, ax, ay, az, fx, fz, tx, ty, tz, tr, th, 0.0)),
    }
}

// port: kit.lisp SEG-GAP — how far (TX TZ) is from MV's :seg-fn capsules (ATT's, this frame) on the ground, their radius taken off;
// None when no window of MV has a :seg-fn (every Kenpachi / Ichigo move), or (`unported!`) one is not resolved.
pub fn seg_gap(m: &mut Match, mv: &'static Move, att: Entity, tx: f32, tz: f32) -> Option<f32> {
    use crate::cl::{max_f32, min_f32};
    let mut best: Option<f32> = None;
    for i in 0..move_hooks(m, mv).seg.len() {
        let Some(seg) = move_hooks(m, mv).seg[i] else { continue };
        let [ax, _, az, bx, _, bz, r] = seg.call(m, att)?;
        let (dx, dz) = (bx - ax, bz - az);
        let u = max_f32(0.0, min_f32(1.0, ((tx - ax) * dx + (tz - az) * dz) / max_f32(1e-8, dx * dx + dz * dz)));
        let g = crate::math::hypot(tx - (ax + u * dx), tz - (az + u * dz)) - r;
        if best.is_none_or(|b| g < b) {
            best = Some(g);
        }
    }
    best
}

/// port: duel/lisp/kit.lisp KIT-MOVE-CLIP — the clip a fighter in KIT plays for a move's CLIP: the form's :clip-map entry, else CLIP.
pub fn kit_move_clip<'a>(kit: &'a Kit, clip: &'a str) -> &'a str {
    kit.clip_map.get(clip).map_or(clip, |c| c.as_str())
}

/// port: duel/lisp/fighter.lisp FIGHTER-STANCE-CLIP — the idle clip: with :core :stances the stance of SP pointer PTR (clamped to
/// 1 .. their count), else the kit's :stance.
pub fn fighter_stance_clip(kit: &Kit, ptr: i64) -> &str {
    let st = &kit.core.stances;
    if st.is_empty() { &kit.stance } else { &st[(ptr.clamp(1, st.len() as i64) - 1) as usize] }
}
