//! The match: every piece of sim state the Lisp keeps in specials (`*p1*`, `*timer*`, `*flow*`, the ECS world, …), in one
//! value. `Clone` is the snapshot (MCTS rollouts, `snapshot_restores_hash`).
use crate::components::{Character, Fighter, Flow, Gauges, Hazard, Ics, Motion, Pilot, Transform};
use std::collections::VecDeque;
use crate::ecs::{Entities, Entity, Store};
use crate::knobs::Knobs;
use crate::rng::SimRng;
use crate::time::Time;
use duel_data::Data;

pub use crate::cine::Cine;

/// A Lisp global outside the snapshot (no sim-state.lisp root): one cell shared by every clone of the match, so a clone (a snapshot,
/// a restore, a CPU rollout's scratch) writes the live match's value, as a rollout writes the Lisp's global. Code that forks a `Match`
/// into a second, independent run (the Lisp: another process) starts it from `Match::new`, which makes fresh cells. Nothing allocates
/// after a cell is made. An `Rc<RefCell>`: no match crosses a thread (the page holds its `Game` as a `NonSend`), and a lock costs two
/// atomic instructions per access natively (M6_NOTES §6). The cells: `practice::Shared`, `gate::PacingCell`, `cpu::mcts_lite::McRecs`,
/// `debug::scenes::Probe`.
#[derive(Debug, Default)]
pub struct Outside<T>(std::rc::Rc<std::cell::RefCell<T>>);

impl<T> Clone for Outside<T> {
    fn clone(&self) -> Self {
        Outside(self.0.clone())
    }
}

impl<T> Outside<T> {
    pub fn new(v: T) -> Outside<T> {
        Outside(std::rc::Rc::new(std::cell::RefCell::new(v)))
    }
    pub fn with<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        f(&mut self.0.borrow_mut())
    }
    pub fn set(&self, v: T) {
        *self.0.borrow_mut() = v;
    }
}

impl<T: Copy> Outside<T> {
    pub fn get(&self) -> T {
        *self.0.borrow()
    }
}

/// `*mode*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    VsCpu,
    Practice,
    VsPlayer,
    CpuCpu,
}

/// `*winner*`: 0, 1 or :draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Winner {
    Side(i64),
    Draw,
}

pub struct Match {
    pub ents: Entities,
    pub transform: Store<Transform>,
    pub motion: Store<Motion>,
    pub fighter: Store<Fighter>,
    pub gauges: Store<Gauges>,
    pub pilot: Store<Pilot>,
    pub hazard: Store<Hazard>,
    pub ics: Store<Ics>,
    /// Hisagi's HSS (hisagi.lisp DEFCOMPONENT HSS; attached on first use: `hisagi::state::hs`).
    pub hss: Store<crate::hisagi::state::Hss>,
    /// Yamamoto's YSS (yama.lisp DEFCOMPONENT YSS; attached on first use: `yama::state::ys`).
    pub yss: Store<crate::yama::state::Yss>,
    /// Rukia's Shikai state (DUEL_RUKIA_CORE; attached on first use: `rukia::state::ru_mut`).
    pub rus: Store<crate::rukia::state::Rus>,
    /// Lille Barro's base-form state (DUEL_LILLE_CORE §12; attached on first use: `barro::state::br_mut`).
    pub brs: Store<crate::barro::state::Brs>,
    pub p1: Entity,
    pub p2: Entity,
    pub rng: SimRng,
    pub time: Time,
    /// `*match-tick*`: fixed steps since the battle began.
    pub match_tick: i64,
    pub flow: Flow,
    /// Match frames left.
    pub timer: i64,
    pub winner: Option<Winner>,
    /// Slow motion: sim frames owed (main.lisp `*slow-acc*`, a bare `0.0`: single).
    pub slow_acc: f32,
    pub cine: Option<Cine>,
    /// CINE-SAVE: A's and V's places before the cinematic moved them, [6] a flag.
    pub cine_placed: [f32; 7],
    /// `*combat-log*`.
    pub log_on: bool,
    /// The page without `?log`: CLOG writes nothing (the combat log's lines allocate on every hit; DIVERGENCES §2). Every LOG-MSG line
    /// in `log` still prints, as on the frozen page. Off everywhere else (the tools, the keys).
    pub clog_mute: bool,
    /// `*gate-log*` (debug 2114-2117): HASH-LOG's `pace t=…` line every 60 battle ticks (`gate::pace_line`).
    pub gate_log: bool,
    /// The LOG-MSG lines a sim writer makes (the debug commands' and the kits' probes) and the combat log (CLOG), in the order written,
    /// since the caller last drained it.
    pub log: Vec<String>,
    pub skip_cines: bool,
    /// `*cine-hold*`: a cinematic started now stops at its `:hold` frame (the still commands set it; DEBUG-COMMAND clears it for any
    /// other command).
    pub cine_hold: bool,
    pub turbo: bool,
    /// debug.lisp `*no-draw*` (debug 2120+k): skip drawing part k, 0 the HUD, 1 the fighters, 2 the stage, 3 the hazards and CINE-DRAW
    /// (whose DURING forms write sim state: `flow::frame_headless` skips it too).
    pub no_draw: [bool; 4],
    /// CINE-SAVE's actors (`*cine-placed-e*`).
    pub cine_placed_e: Option<(Entity, Entity)>,
    /// Bumped by each START-CINE: CINE-STEP's `(eq c *cine*)` (a script that ended or replaced its own cinematic).
    pub cine_serial: u64,
    /// The platform's frame counter (tools/simgate/stubs.c `sg_frame`): the virtual clock RDT is derived from.
    pub frame_n: i64,
    /// `*ft*`: real seconds on the current screen.
    pub ft: f32,
    pub paused: bool,
    pub mode: Mode,
    /// `*picks*`: P1's and P2's characters.
    pub picks: [Character; 2],
    pub match_seed: i64,
    /// The engine's debug queue (stubs.c `sg_cmds`): taken at the start of the next frame.
    pub cmds: VecDeque<i64>,
    /// `*gate*`: (seed, pair) matches still to run.
    pub gate: VecDeque<(i64, [Character; 2])>,
    /// `*gate-results*`: (pair, its length in seconds without the cinematics, K.O.) per finished gate match: GATE-UPDATE's summary.
    pub gate_results: Vec<([Character; 2], f32, bool)>,
    pub gate_busy: bool,
    pub gate_seed0: i64,
    pub gate_seeds: i64,
    /// Per-match mutable copy of the tuning (Task 3 ruling), shared: a snapshot and its restore copy the pointer (no allocation), and
    /// a writer goes through `Arc::make_mut`, which gives this match its own copy first, so a knob written after a snapshot is undone
    /// by the restore like any other field (M2 final review minor 3: the old `clone_from` skipped it on a stated invariant).
    pub knobs: std::sync::Arc<Knobs>,
    pub data: &'static Data,
    /// `data`'s kits by (character, form), their hook tables and every move's hooks, resolved and checked at load (not a Lisp
    /// special: an index of the data for `kit_of` / `hurt_r` / `hooks_of` / `kit::move_hooks`).
    pub kits: std::sync::Arc<crate::fighter::KitTable>,
    /// body.lisp `*mirror-rim*` (`Data::mirror_rim`), read and checked once at load: a mirror match P2's model rim (PARRY-WATCH).
    pub mirror_rim: [f32; 3],
    /// fighter.lisp `*PERFECT-HW*`, built once at load from the loaded knobs (`combat::perfect_hw`): the perfect Hoho's counter window.
    pub perfect_hw: crate::combat::Hw,
    /// `*pending*`: hits collected this step, applied together (combat.rs).
    pub pending: crate::combat::Queue<crate::combat::Pending, { crate::combat::PENDING_MAX }>,
    /// `*kikons*`: (attacker victim move) of every Kikon confirmed this step, in the order queued.
    pub kikons: crate::combat::Queue<crate::combat::KikonQ, { crate::combat::SOULS_MAX }>,
    /// `*soul-breaks*`: (attacker, victim) of every Reishi that reached 0 this step, in the order queued.
    pub soul_breaks: crate::combat::Queue<(Entity, Entity), { crate::combat::SOULS_MAX }>,
    /// While HIT-APPLY applies the step's hits: a hazard destroyed then is kept in `hz_dead` (the Lisp's PENDING holds the HAZARD
    /// struct itself, which outlives DESTROY-ENTITY: a clone ICHIGO-VANISH removes still deals its collected hit).
    pub hz_keep: bool,
    /// The hazards destroyed during this HIT-APPLY, by full handle (`hazard_of`); emptied at its end.
    pub hz_dead: Vec<(Entity, Hazard)>,
    /// Ichigo's clone structs (ICC), shared by a clone hazard and its strikes (`HzData::Icc(index)`); emptied with the entities.
    /// ponytail: never freed inside a match (a few hundred per match at most).
    pub iccs: Vec<crate::ichigo::clones::Icc>,
    /// `*pacing-log*`: T once START-CVC ran (never reset): Ichigo's pacing log writes its ICS slots (IC-ACC-WATCH).
    pub pacing_log: bool,
    /// combat.lisp `*blow-aways*` (a sim-state.lisp root, so in the snapshot): blow-aways this match (the gate row's count; START-CVC
    /// zeroes it).
    pub blow_aways: i64,
    /// gate.lisp / components.lisp's gate counters (`*pacing*`, `*cup-acc*`) and the rows a GATE-UPDATE formatted: outside the
    /// snapshot, shared by every clone (gate.rs `PacingCell`).
    pub pacing: crate::gate::PacingCell,
    /// Not Lisp's: the replay tool's brainless mode detached the brains (replay.lisp RP-DETACH; the trace's vpads hold what they would
    /// write), so P2 without a brain is a detached seat, not the title's or VS PLAYER's P2 (PRACTICE-DUMMY! / DUMMY-PRESS!, M5 Task 9).
    pub brains_detached: bool,
    /// A Lisp error (M5-R4 a): the condition's text as engine/lisp/app.lisp SHOW-FATAL prints it after `game-frame: ` (the page's fatal
    /// overlay; the game stops there, no frame runs after it). Set by a debug handler between steps, by GATE-UPDATE, or inside a step by
    /// DUMMY-CANCEL-PRESS on a NIL start (the step unwinds at once: `flow::sim_step`).
    pub fatal: Option<&'static str>,
    /// debug.lisp `*probe*` (not a snapshot root): the running mash probe's start tick (debug 2320; PROBE-UPDATE ends it), a cell shared
    /// by every clone of the match (`debug::scenes::Probe`).
    pub probe: crate::debug::scenes::Probe,
    /// debug.lisp `*god*` (debug 2400; not a snapshot root): GOD-UPDATE keeps both Reishi at 400 or more.
    pub god: bool,
    /// A move's `:window` param written by a debug command (74500+k: `(setf (getf (mv-params (find-move …)) :window) …)` writes the
    /// move's data, which no match resets): that move and its window (`fighter::move_window` reads it).
    pub window_override: Option<(crate::components::MoveId, (i64, i64))>,
    /// The user's rulings on DIVERGENCES §1's Lisp quirks the port plays (default: none, the frozen Lisp's behaviour, which the answer
    /// key and every tool or test checked against it need; the page turns them on: `Rulings::ALL`).
    pub rulings: Rulings,
    /// hisagi.lisp `*hs-trace*` (a defvar: no match resets it): his Bankai tick's per-tick `duel trace` line (the §30 debug scenes).
    pub hs_trace: bool,
    /// flow.lisp `*konpaku-start*` (a defvar: no match resets it): START-MATCH's Konpaku, `*konpaku-max*` (None) until debug 2101 sets 2.
    pub konpaku_start: Option<i64>,
    /// masher.lisp `*masher-seats*` (a defvar: no match resets it; debug 81030+s): the seats (by FIGHTER-SIDE) whose CPU is the masher
    /// from START-MATCH on. Read only between steps (MASHER-APPLY!), so a plain field: a rollout never writes it.
    pub masher_seats: [bool; 2],
    /// hisagi-stills.lisp's defvars (the strip slot and view, the model sheets' shots: no match resets them).
    pub hs_stills: crate::hisagi::stills::Stills,
    /// hisagi-stills.lisp `*hs-cine-k*` (a defvar): the cinematic the last 83965+c picked (83970+b holds it at a beat).
    pub hs_cine_k: i64,
    /// `*mc-plan*` (cpu-mcts.lisp; a snapshot root, sim-state.lisp): per side 5 slots (state, best / second action, their values x 1000).
    pub mc_plan: [i64; 10],
    /// `*mc-next*` (a root): per side, the tick before which a deferred search does not run again.
    pub mc_next: [i64; 2],
    /// The sides the one brain plays (cpu/one.rs, DUEL_AI_ONE), set at a match's start; and its answers.
    pub one: [bool; 2],
    pub one_plan: [crate::cpu::one::Plan; 2],
    /// `*difficulty*`: the CPUs' difficulty at SPAWN-PAIR.
    pub difficulty: crate::components::Difficulty,
    /// `*gate-difficulty*` (debug 81020+i: 0 EASY, 1 NORMAL, 2 HARD): START-CVC's difficulty.
    pub gate_difficulty: crate::components::Difficulty,
    /// rollout.lisp `*in-rollout*` (WITH-ROLLOUT's binding: only a rollout's scratch match holds T; the live one is never touched by
    /// a rollout, so the binding's undo is free).
    pub in_rollout: bool,
    /// MC-FULL-ROLLOUT's `(*cai-styles* nil)`: no matchup style by `*cai-styles*` in this rollout (SIM-ROLLOUT keeps them).
    pub styles_off: bool,
    /// fighter.lisp `*view-x*` / `*view-z*` (roots, sim-state.lisp): the pair view's unit direction from the fighters' midpoint (VIEW-STEP).
    pub view_x: f32,
    pub view_z: f32,
    /// `*view-side*` (a root): +1 P1 on the left of the view, -1 on the right.
    pub view_side: f32,
    /// `*behind-yaw*` (a root): the behind camera's yaw, P1 toward P2, rate-limited.
    pub behind_yaw: f32,
    /// `*view-behind*` (configuration, SET-CAM-BEHIND at START-MATCH): humans steer by the behind view, else the pair view.
    pub view_behind: bool,
    /// The page's SETTINGS (control.lisp `*setting-ix*`) and `*one-hand*`: SET-CAM-BEHIND reads them.
    pub settings: Settings,
    /// Not a Lisp special: FQ-MATCH-END's Match half, done by GO-RESULTS (each learning brain's record taken, BRAIN-FQL set NIL, its
    /// health balance and result then). GO-RESULTS runs deep in the sim (a K.O. cinematic's end), which has no `Search`; the Search
    /// half (`cpu::fq::fq_match_end_apply`: the TD update, the save) is applied at `sim_step`'s end, at `flow::frame_end` (a
    /// GO-RESULTS outside a step) and at `start_match`'s top (before FQ-ATTACH!). Nothing reads the tables or the page in between
    /// (docs/bevy/M2_NOTES.md §8).
    pub fq_end: Vec<crate::cpu::fq::FqEnd>,
    /// Not a Lisp special: the looks of this step (`*events*` and the immediate presentation calls, docs/bevy/M3A_NOTES.md §4),
    /// drained by `flow::sim_step`'s `LookSink`. Reserved once (`look::LOOK_RESERVE`); a rollout's match never pushes (`Match::look`).
    pub looks: crate::look::LookQueue,
    /// The screens' state (flow.lisp `*menu*`, `*select-phase*`, `*bind-col*`, `*capture*`, `*ui-press*`, `*pause-dirty*`): screens.rs.
    pub scr: crate::screens::Screens,
    /// control.lisp `*bind-pair*`: both players' live CONTROLS bindings (the keyboard's vpad reads them).
    pub binds: crate::control::Bindings,
    /// The thumb deck as the game sees it (onehand.lisp's `*touch*` / `*deck*`), the touch device's to write: thumb.rs.
    pub thumb: crate::thumb::Thumb,
    /// practice.lisp `*practice*`: PRACTICE's options (a defvar no match resets: they last until the page reloads). Outside the
    /// snapshot (ruling M5-R3): shared by every clone of the match, the rollouts' scratch included (`practice::Shared`).
    pub practice: crate::practice::Shared,
    /// mcts-lite.lisp `*mc-recs*`: the light model's move records, each built on its move's first call (a defvar never cleared, not a
    /// snapshot root): shared by every clone of the match (`cpu::mcts_lite::McRecs`).
    pub mc_recs: crate::cpu::mcts_lite::McRecs,
}

/// The page's SETTINGS line (control.lisp `*setting-ix*`: each row's chosen option index, in `*settings*`' order; onehand.lisp
/// ONEHAND-INIT reads it from the page, each row's default when nothing is saved: `(0 1 2 2 0 0 0 0 0 0 5)`) and `*one-hand*`
/// (ONE-HAND-EFFECTIVE-P: NIL in a desktop window). The page (M3b) sets them; the tools keep the defaults.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub ix: [u8; SETTINGS_N],
    /// The CAMERA and LEARNING CPU rows' places in `ix`.
    camera: usize,
    learn: usize,
    /// The HAND row's place in `ix`.
    pub hand: usize,
    /// `*hand*` = :left (components.lisp, :right at load): APPLY-SETTINGS sets it from the HAND row, debug 2507 flips it for the run.
    pub left: bool,
    pub one_hand: bool,
    /// `*coarse*` (page get 0: a touch-first device; ONE-HAND-OFFERED-P, ONE-HAND-EFFECTIVE-P).
    pub coarse: bool,
    /// PORTRAIT-P: the window is taller than wide (the driver's, before each frame; `ScreenInput::portrait` answers the same). The
    /// debug commands' ONE-HAND-EFFECTIVE-P reads it.
    pub portrait: bool,
}

/// `*settings*`' rows (the page saves them by place).
pub const SETTINGS_N: usize = 12; // + PAINT FLAKES (docs/style/STYLE_OIL.md §5, 2026-12-20)

impl Settings {
    /// port: control.lisp `*setting-ix*`'s initial value (each row's default index, `*settings*`' fourth column, from tuning.json).
    pub fn defaults(d: &Data) -> Settings {
        let rows = d.tuning.get("*SETTINGS*").and_then(|v| v.as_array()).expect("tuning: *SETTINGS*");
        assert_eq!(rows.len(), SETTINGS_N, "*SETTINGS*' rows");
        let mut ix = [0u8; SETTINGS_N];
        for (i, r) in rows.iter().enumerate() {
            ix[i] = r[3].as_u64().expect("a setting's default index") as u8;
        }
        let camera = rows.iter().position(|r| r[0] == "camera").expect("the CAMERA row");
        let learn = rows.iter().position(|r| r[0] == "learn").expect("the LEARNING CPU row");
        let hand = rows.iter().position(|r| r[0] == "hand").expect("the HAND row");
        Settings { ix, camera, learn, hand, left: false, one_hand: false, coarse: false, portrait: false }
    }
    /// fq-online.lisp FQ-ATTACH!'s `(zerop (setting :learn))`: LEARNING CPU ON.
    pub fn learn_on(&self) -> bool {
        self.ix[self.learn] == 0
    }
    /// port: onehand.lisp APPLY-SETTINGS' `(zerop (setting :camera))`: `*cam-behind*`.
    pub fn cam_behind(&self) -> bool {
        self.ix[self.camera] == 0
    }
    /// port: onehand.lisp ONE-HAND-EFFECTIVE-P — would VS CPU / PRACTICE be one-handed here and now (ONE-HAND MODE, a touch-first
    /// device, a portrait window)?
    pub fn one_hand_effective_p(&self) -> bool {
        crate::control::one_hand_on_p(self.ix[0], self.coarse, self.portrait)
    }
}

/// `Match.iccs`' reserve: Ichigo's clones in one match (never freed inside it; a few hundred at most), so neither the live match nor
/// a snapshot slot grows it in a battle step.
pub const ICC_RESERVE: usize = 1024;

/// Match's fields for its `Clone`: every field is restored by `clone_from` (a rollout's restore, field-wise: each keeps its heap,
/// so a restore into a used slot allocates nothing while the capacities hold; `knobs` is an `Arc`, a pointer copy). The
/// destructuring has no `..`: a new field must be listed here.
macro_rules! match_clone {
    ($($f:ident),* $(,)?) => {
        impl Clone for Match {
            fn clone(&self) -> Match {
                let Match { $($f),* } = self;
                let mut c = Match { $($f: $f.clone()),* };
                // (Vec::clone is tight: keep the reserves, so a restore into this copy does not grow them)
                c.iccs.reserve_exact(self.iccs.capacity() - c.iccs.len());
                c.hz_dead.reserve_exact(self.hz_dead.capacity() - c.hz_dead.len());
                // (the look queue's whole reserve: a snapshot taken mid-step holds what the step queued so far, and a slot restored into
                // the live match must not grow it)
                c.looks.v.reserve_exact(crate::look::LOOK_RESERVE.saturating_sub(c.looks.v.len()));
                c
            }
            fn clone_from(&mut self, src: &Match) {
                let Match { $($f),* } = src;
                $(self.$f.clone_from($f);)*
            }
        }
    };
}

match_clone!(
    ents, transform, motion, fighter, gauges, pilot, hazard, ics, hss, yss, rus, brs, p1, p2, rng, time, match_tick, flow, timer, winner, slow_acc, cine,
    cine_placed, log_on, clog_mute, gate_log, log, skip_cines, cine_hold, turbo, no_draw, cine_placed_e, cine_serial, frame_n, ft, paused, mode, picks, match_seed, cmds, gate,
    gate_results, gate_busy, gate_seed0, gate_seeds, knobs, data, kits, mirror_rim, perfect_hw, pending, kikons, soul_breaks, hz_keep, hz_dead, iccs,
    pacing_log, blow_aways, pacing, brains_detached, fatal, probe, god, window_override, rulings, hs_trace, konpaku_start, masher_seats, hs_stills, hs_cine_k, mc_plan, mc_next, one, one_plan, difficulty, gate_difficulty, in_rollout, styles_off, view_x, view_z, view_side, behind_yaw,
    view_behind, settings, fq_end, looks, scr, binds, thumb, practice, mc_recs,
);

/// The user's rulings on DIVERGENCES §1, one flag each (`false`: the frozen Lisp's behaviour). Each flag is one `if` at its site; M6
/// deletes the struct with the answer key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rulings {
    /// 2026-11-30 「卍解後就清除」: Hisagi's Shikai run state (餘電 included) cleared once he awakens (`hisagi::bankai::bk_tick`).
    pub hs_clear_shikai: bool,
    /// 2026-12-02 「照建議」 (M5_NOTES §11.6 q1): PRACTICE's P1 AWAKEN row (its DRIVE latch `aw_done`, outside the snapshot) follows the
    /// live P1 only: a rollout neither applies the row nor sets the latch (`practice::step`).
    pub practice_aw_live: bool,
    /// 2026-12-02 「照建議」 (q2): DUMMY-STARTS' NIL entry no longer stops the game: the GUARD ALL dummy just does not cancel there
    /// (`practice::dummy_press`).
    pub dummy_nil_no_cancel: bool,
    /// 2026-12-02 「照建議」 (q4): a played cinematic's DURING forms that move the actors (Kenpachi's KR / ZH / Z-1 / S-1 / S-2) run once
    /// per sim step, at its start, as well as per rendered frame: a draw's writes no longer reach the match (the step rewrites them with
    /// the same values before any reader), so the match is the same at any frame rate (`flow::sim_core`, `cine::cine_during`).
    pub cine_during_per_step: bool,
    /// 2026-12-22 「好」 (DUEL_AI_ONE stage 1): `cpu::one`'s kits play with the one brain.
    pub one_brain: bool,
    /// 2026-12-25 「節奏都太快了，還沒看清楚每個鏡頭的動作就結束了」 (DUEL_ICHIGO): Ichigo's two Getsuga Kikons run 326 f (off: the frozen 186 /
    /// 180, so the key's CPU matches hold; their looks are redrawn either way).
    pub slow_getsuga: bool,
}

impl Rulings {
    /// Every ruling on: the page's play.
    pub const ALL: Rulings = Rulings { hs_clear_shikai: true, practice_aw_live: true, dummy_nil_no_cancel: true, cine_during_per_step: true, one_brain: true, slow_getsuga: true };
}

impl Match {
    pub fn new(data: &'static Data) -> Match {
        let knobs = std::sync::Arc::new(Knobs::from(data).expect("knobs"));
        let practice = Outside::new(crate::practice::PracticeOpts::new(&knobs));
        Match {
            ents: Entities::default(),
            transform: Store::default(),
            motion: Store::default(),
            fighter: Store::default(),
            gauges: Store::default(),
            pilot: Store::default(),
            hazard: Store::default(),
            ics: Store::default(),
            hss: Store::default(),
            yss: Store::default(),
            rus: Store::default(),
            brs: Store::default(),
            p1: Entity::NIL,
            p2: Entity::NIL,
            rng: SimRng::default(),
            time: Time::default(),
            match_tick: 0,
            flow: Flow::Title,
            timer: 0,
            winner: None,
            slow_acc: 0.0,
            cine: None,
            cine_placed: [0.0; 7],
            log_on: false,
            clog_mute: false,
            gate_log: false,
            log: Vec::new(),
            skip_cines: false,
            cine_hold: false,
            turbo: false,
            no_draw: [false; 4],
            cine_placed_e: None,
            cine_serial: 0,
            frame_n: 0,
            ft: 0.0,
            paused: false,
            mode: Mode::VsCpu,
            picks: [Character::Ichigo, Character::Kenpachi],
            match_seed: 1,
            cmds: VecDeque::new(),
            gate: VecDeque::new(),
            gate_results: Vec::new(),
            gate_busy: false,
            gate_seed0: 0,
            gate_seeds: 20,
            perfect_hw: crate::combat::perfect_hw(&knobs),
            knobs,
            data,
            kits: std::sync::Arc::new(crate::fighter::KitTable::new(data)),
            mirror_rim: data.mirror_rim(),
            pending: Default::default(),
            kikons: Default::default(),
            soul_breaks: Default::default(),
            hz_keep: false,
            hz_dead: Vec::with_capacity(crate::consts::MAX_ENTITIES),
            iccs: Vec::with_capacity(ICC_RESERVE),
            pacing_log: false,
            blow_aways: 0,
            pacing: crate::gate::pacing_cell(),
            brains_detached: false,
            fatal: None,
            probe: Outside::new(None),
            god: false,
            window_override: None,
            rulings: Rulings::default(),
            hs_trace: false,
            konpaku_start: None,
            masher_seats: [false; 2],
            hs_stills: Default::default(),
            hs_cine_k: 0,
            mc_plan: [0; 10],
            mc_next: [0; 2],
            one: [false; 2],
            one_plan: Default::default(),
            difficulty: crate::components::Difficulty::Normal,
            gate_difficulty: crate::components::Difficulty::Normal,
            in_rollout: false,
            styles_off: false,
            view_x: 0.0,
            view_z: 1.0,
            view_side: 1.0,
            behind_yaw: 0.0,
            view_behind: false,
            settings: Settings::defaults(data),
            fq_end: Vec::new(),
            looks: crate::look::LookQueue::with_reserve(),
            scr: Default::default(),
            binds: crate::control::Bindings::defaults(data),
            thumb: crate::thumb::Thumb::default(),
            practice,
            mc_recs: Outside::new(vec![None; data.moves.len()]),
        }
    }

    /// port: do-entities — F on each live entity HAS accepts, in slot order: `top` read once at the start, `used` and the
    /// component re-checked at each slot (a spawn into a freed slot ahead is visited, one at or above the old `top` is not; an
    /// entity destroyed ahead is skipped). Never collect-then-mutate: every system iterates through this.
    pub fn do_entities(&mut self, has: impl Fn(&Match, Entity) -> bool, mut f: impl FnMut(&mut Match, Entity)) {
        let top = self.ents.top;
        for s in 0..top {
            if let Some(e) = self.ents.at(s)
                && has(self, e)
            {
                f(self, e);
            }
        }
    }

    /// port: spawn-entity (attach components through the stores).
    pub fn spawn(&mut self) -> Entity {
        self.ents.spawn()
    }

    /// port: destroy-entity: every store cleared, the handle stops matching.
    pub fn destroy(&mut self, e: Entity) {
        if self.ents.kill(e) {
            self.transform.remove(e);
            self.motion.remove(e);
            self.fighter.remove(e);
            self.gauges.remove(e);
            self.pilot.remove(e);
            if let Some(h) = self.hazard.take(e)
                && self.hz_keep
            {
                self.hz_dead.push((e, h));
            }
            self.ics.remove(e);
            self.hss.remove(e);
            self.yss.remove(e);
            self.rus.remove(e);
            self.brs.remove(e);
        }
    }

    /// The HAZARD struct of handle H as a pending hit holds it: the live one, else (during HIT-APPLY) the one destroyed since it was
    /// collected.
    pub fn hazard_of(&self, h: Entity) -> Option<&Hazard> {
        self.hazard.get(h).or_else(|| self.hz_dead.iter().find(|(e, _)| *e == h).map(|(_, z)| z))
    }
    pub fn hazard_of_mut(&mut self, h: Entity) -> Option<&mut Hazard> {
        if self.hazard.has(h) {
            return self.hazard.get_mut(h);
        }
        self.hz_dead.iter_mut().find(|(e, _)| *e == h).map(|(_, z)| z)
    }

    /// port: clear-entities.
    pub fn clear_entities(&mut self) {
        for s in 0..self.ents.top {
            if let Some(e) = self.ents.at(s) {
                self.destroy(e);
            }
        }
        self.iccs.clear();
    }

    /// FNV-1a 64 over the bytes of `bits_line` (the trace's exact B text, leading `B` included).
    pub fn hash64(&self) -> u64 {
        crate::hashline::bits_line(self)
            .bytes()
            .fold(0xCBF2_9CE4_8422_2325u64, |h, b| {
                (h ^ b as u64).wrapping_mul(0x0100_0000_01B3)
            })
    }
}

#[cfg(test)]
mod tests {
    /// DO-ENTITIES' visibility: a spawn into a freed slot ahead is visited, one at the old `top` is not, a destroyed one is skipped.
    #[test]
    fn do_entities_sees_late_spawns_in_freed_slots_only() {
        let mut m = crate::hashline::tests::new_match();
        let [a, b, c] = [m.spawn(), m.spawn(), m.spawn()];
        for e in [a, b, c] {
            m.motion.insert(e, Default::default());
        }
        m.destroy(b);
        let mut seen = Vec::new();
        m.do_entities(|m, e| m.motion.has(e), |m, e| {
            seen.push(e.slot());
            if e == a {
                for _ in 0..2 {
                    let n = m.spawn(); // slot 1 (ahead: visited), then slot 3 (the old top: not)
                    m.motion.insert(n, Default::default());
                }
                m.destroy(c);
            }
        });
        assert_eq!(seen, [0, 1]);
    }

    /// A knob written after a snapshot is undone by the restore (`clone_from`), as every other field is (M2 final review minor 3).
    #[test]
    fn clone_from_restores_a_written_knob() {
        let live = crate::hashline::tests::new_match();
        let mut slot = live.clone();
        let old = live.knobs.ken_lv_max;
        std::sync::Arc::make_mut(&mut slot.knobs).ken_lv_max = old + 7;
        assert_eq!(slot.knobs.ken_lv_max, old + 7);
        assert_eq!(live.knobs.ken_lv_max, old, "make_mut copies a shared table, the live one is untouched");
        slot.clone_from(&live);
        assert_eq!(slot.knobs.ken_lv_max, old);
    }

    /// A snapshot slot keeps the look queue's whole reserve, whatever the queue held when it was made (an empty queue at `warm`): a
    /// later snapshot taken mid-step, its events queued, is written into it with no allocation (the 0 B / step rule).
    #[test]
    fn clone_keeps_the_look_reserve() {
        let mut live = crate::hashline::tests::new_match();
        live.looks.clear();
        let slot = live.clone();
        assert!(slot.looks.v.capacity() >= crate::look::LOOK_RESERVE, "{}", slot.looks.v.capacity());
        live.looks.v.resize(crate::look::LOOK_RESERVE, crate::look::LookEvent::CamCut);
        let mut slot = slot;
        let cap = slot.looks.v.capacity();
        slot.clone_from(&live);
        assert_eq!(slot.looks.v.capacity(), cap);
    }
}
