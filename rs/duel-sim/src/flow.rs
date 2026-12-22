//! port: duel/lisp/main.lisp (the frame, the fixed step, the systems' order), duel/lisp/flow.lisp (the match flow) and
//! ENGINE::RUN-FRAME's sim part. Menus, pause and the camera read devices or are looks: not here (M2 / M3).
use crate::cine::{self, After, CineName};
use crate::components::{Character, Flow, State};
use crate::cpu::Search;
use crate::look::{KitRef, LookEvent, LookSink, NoLook};
use crate::ecs::Entity;
use crate::fighter::{fighter_system, spawn_fighter, to_idle};
use crate::math::deg;
use crate::state::{Match, Mode, Winner};
use crate::time::STEP;

/// Where the pilots' vpads get their input: `read` is the vpad reader (PILOT-SYSTEM after VPAD-BEGIN-STEP!, and PILOT-READ
/// without it), `step_end` is `*step-hook*`, `after_brain` the recorder's `*oracle-brain-hook*` (right after BRAIN-SYSTEM, on a
/// sim frame only).
pub trait PilotInput {
    /// The device's frame work in GAME-FRAME before FLOW-UPDATE (after the frame's commands and SCREEN-FX-UPDATE): onehand.lisp
    /// ONEHAND-FRAME (the page's back gesture, the deck, this frame's fingers). Once a frame, never in a rollout; none by default.
    fn poll(&mut self, _m: &mut Match) {}
    fn read(&mut self, m: &mut Match, side: usize);
    fn step_end(&mut self, m: &mut Match, s: &mut Search);
    fn after_brain(&mut self, _m: &mut Match, _s: &mut Search) {}
    /// The vpad reader's call inside a CPU rollout (the stand-in brain's VPAD-BEGIN-STEP!, the rollout's PILOT-READ): a device writes
    /// its held state again and never advances (a human's keys are still down while the CPU searches). Required, so a device can't
    /// forget it (M3's touch deck and keys); an input with no device writes nothing (a CPU's vpad has no reader, the recorder's
    /// REC-READER skips rollouts).
    fn rollout_read(&mut self, m: &mut Match, side: usize);
}

/// A frame's whole input: the pilots' vpads (`PilotInput`) and the screens' presses (`crate::screens::ScreenInput`) from one device
/// state (the Lisp reads both from the frame's one pumped SDL state).
pub trait FrameInput: PilotInput + crate::screens::ScreenInput {}
impl<T: PilotInput + crate::screens::ScreenInput> FrameInput for T {}

/// The vpad readers as a rollout's lean steps see them: each read is the device's in-rollout call (`PilotInput::rollout_read`); no
/// step-end or brain hook runs inside a rollout.
pub struct InRollout<'a>(pub &'a mut dyn PilotInput);
impl PilotInput for InRollout<'_> {
    fn read(&mut self, m: &mut Match, side: usize) {
        self.0.rollout_read(m, side);
    }
    fn step_end(&mut self, _m: &mut Match, _s: &mut Search) {}
    fn rollout_read(&mut self, m: &mut Match, side: usize) {
        self.0.rollout_read(m, side);
    }
}

/// The headless platform's real seconds for frame K (tools/simgate/stubs.c pf_pump: virtual time, whole nanoseconds, so
/// ~0.016666666, a hair under +STEP+), clamped as RUN-FRAME clamps it.
pub fn raw_dt(k: i64) -> f32 {
    let ns = |f: i64| ((f as f64 * (50.0 / 3.0)) * 1e6) as u64;
    let raw = (ns(k) - ns(k - 1)) as f32 * 1e-9f32;
    #[allow(clippy::manual_clamp)] // (CL MIN / MAX, in their order)
    f32::min(0.1, f32::max(0.0, raw))
}

/// The frozen page's clock as its RUN-FRAME reads it, in SDL_GetTicksNS's nanoseconds, the page reading T_MS (performance.now /
/// run.mjs's virtual clock): on emscripten SDL's CLOCK_MONOTONIC_RAW (4) is refused by `clock_gettime` (EINVAL above WASI's clock 3), so
/// SDL falls back to `gettimeofday`, which reads `Date.now()`: whole milliseconds (run.mjs --fixed-dt: `d0 + Math.round(vt)`; Math.round
/// = floor(x + 0.5), a truncation here as t >= 0). (M3A_NOTES §9 "Concern 1"; tools/port/oracle/stubs-draw.c DRAW_DT=page.)
pub fn page_ns(t_ms: f64) -> u64 {
    (t_ms + 0.5) as u64 * 1_000_000
}

/// port: engine/c/platform.c pf_pump's raw dt on the frozen page (`(now - prev) * 1e-9f` over `page_ns`), clamped as RUN-FRAME clamps
/// it. The page's driver and `duel-tools draw` on a page-dt scene use it; the headless tools keep `raw_dt`.
#[derive(Clone, Copy, Debug, Default)]
pub struct PageClock {
    /// the last update's page time (ms) and the last frame's `page_ns`; this update's page time per frame
    last: Option<(f64, u64)>,
    step: f64,
    /// platform.c's `pf_t0` (0: the key's page scenes, whose first pump is the origin's frame).
    origin: u64,
}

impl PageClock {
    /// The frozen page's clock as its first RUN-FRAME finds it under run.mjs: the whole startup, pf_init with it (platform.c: `pf_t0
    /// = pf_tprev = SDL_GetTicksNS()`), runs inside the clock's first browser frame, at STEP_MS; the title's first frame is the next
    /// browser frame's, its dt that frame's 16 ms (not 0) and ELAPSED-TIME counted from the startup's frame. The stills boot's clock
    /// (`duel_app::game::Game::refresh`) and the key's page scenes' (stubs-draw.c DRAW_DT=page, `duel-tools draw`: STEP_MS
    /// `PAGE_FRAME_MS`). Until 2026-11-29 both ran a frame more, the first at dt 0: M3B_NOTES §10's cosmetic RNG finding.
    pub fn after_startup(step_ms: f64) -> PageClock {
        let ns = page_ns(step_ms);
        PageClock { last: Some((step_ms, ns)), step: 0.0, origin: ns }
    }

    /// ELAPSED-TIME on the page (platform.c's `f[10]`: the last frame's `page_ns` since `pf_t0` in seconds, as an f32).
    pub fn elapsed(&self) -> f32 {
        (self.last.map_or(0, |c| c.1) - self.origin) as f32 * 1e-9f32
    }

    /// A page event at NOW_MS stamped on this clock: platform.c's `ts - pf_t0` (a finger event's stamp shares ELAPSED-TIME's origin,
    /// which TOUCH-NOW reads). 0 before the clock starts: an event during the load counts from the first frame.
    pub fn stamp_ns(&self, now_ms: f64) -> u64 {
        if self.last.is_none() { 0 } else { page_ns(now_ms).saturating_sub(self.origin) }
    }

    /// Frame I (1..=N) of an update of N frames, the page reading NOW_MS: pf_pump's dt over the frame's whole-ms share of the clock
    /// since the last update (the last frame at NOW exactly, so one frame an update is pf_pump's bit for bit). The first frame ever has
    /// dt 0 (`default`: the default page's first frame, no backlog of the load, R32; never `after_startup`'s).
    pub fn rdt(&mut self, now_ms: f64, i: i64, n: i64) -> f32 {
        if i == 1 {
            let t0 = self.last.map_or(0.0, |c| c.0);
            self.step = (now_ms - t0) / n as f64;
            if self.last.is_none() {
                self.last = Some((0.0, page_ns(self.step))); // (frame 1's own time: dt 0)
            }
        }
        let (t0, prev) = self.last.unwrap();
        let t = if i == n { now_ms } else { t0 + self.step * i as f64 };
        let raw = page_ns(t).saturating_sub(prev) as f32 * 1e-9f32;
        self.last = Some((if i == n { now_ms } else { t0 }, page_ns(t)));
        #[allow(clippy::manual_clamp)] // (CL MIN / MAX, in their order)
        f32::min(0.1, f32::max(0.0, raw))
    }
}

/// The headless platform's ELAPSED-TIME after pump K (stubs.c `f[10]`: the virtual nanoseconds as an f32, times 1e-9).
pub fn raw_elapsed(k: i64) -> f32 {
    (((k as f64 * (50.0 / 3.0)) * 1e6) as u64) as f32 * 1e-9f32
}

/// run.mjs --fixed-dt's virtual frame (ms): `vt += 16.666667` per browser frame.
pub const PAGE_FRAME_MS: f64 = 16.666667;

/// port: ENGINE::RUN-FRAME's sim part (the queued debug commands, then GAME-FRAME's FLOW-UPDATE, GATE-UPDATE and the fixed
/// steps, each with its `LookSink` at FEEDBACK-SYSTEM's place), RDT the frame's real seconds (RUN-FRAME's clamped dt: `raw_dt` in the
/// headless tools, the page's clock in the game); last, LOOK's frame pass (`LookSink::frame`: the immediate calls queued outside a step,
/// a command's or a frame's that ran no step, applied before the draw; the EMITs wait for the next step). The rest of GAME-FRAME is
/// the caller's: the draw (DRAW-SCENE, whose CINE-DRAW runs a script's DURING forms, `cine::cine_draw`), then `frame_end`
/// (`frame_headless` runs all three in that order). False once a Lisp error halted the game (`m.fatal`, M5-R4 a: RUN-FRAME's
/// HANDLER-CASE and SHOW-FATAL): in a debug handler (the frame ends there), GATE-UPDATE (before the steps), or inside a step (the step
/// unwinds at its point, `sim_step`; no later step runs, the frame pass below still applies what the Lisp did at once before the error).
/// A frame called again does nothing and returns false: the caller skips the draw and shows the fatal overlay.
pub fn frame(m: &mut Match, s: &mut Search, input: &mut dyn FrameInput, look: &mut dyn LookSink, rdt: f32) -> bool {
    if m.fatal.is_some() {
        return false;
    }
    m.frame_n += 1;
    // (GATE-UPDATE's rows of the last frame are printed: this frame's, a debug command's GATE-UPDATE and the frame's own, index from 0 in
    // the order the Lisp's LOG-MSG prints them)
    m.pacing.with(|p| p.lines.clear());
    while let Some(c) = m.cmds.pop_front() {
        crate::debug::debug_command(m, s, c);
        if m.fatal.is_some() {
            // (a debug handler's Lisp error: SHOW-FATAL, the frame and the game end there. The sink drops last frame's sounds and
            // lines and applies what the commands did at once, DEBUG-COMMAND's `debug cmd N` among them; at dt 0 its screen effects
            // stand, as GAME-FRAME's SCREEN-FX-UPDATE never runs)
            look.frame_begin(m, 0.0);
            return false;
        }
    }
    // look: screen-fx-update (LookSink::frame_begin; frame time: the drawer's, before the steps; not queued), then onehand-frame (the
    // device's poll)
    look.frame_begin(m, rdt);
    input.poll(m);
    flow_update(m, s, &*input, look, rdt);
    crate::gate::gate_update(m, s);
    if m.fatal.is_some() {
        // (GATE-UPDATE's error, before ADVANCE-SIM: no step runs; main.lisp GAME-FRAME. As the other halts, the immediate calls already
        // queued apply: what the Lisp did at once before the error. On the page's sink `look.frame` may also run the drawer's frame pass
        // (SLOW-DRAW, the fx clock), which the Lisp's aborted GAME-FRAME never reached: harmless, the fatal overlay covers that frame
        // and no frame follows)
        look.frame(m);
        return false;
    }
    if sim_running_p(m) {
        advance_sim(m, s, rdt, input, look);
    } else {
        m.time.step_acc = 0.0;
        if !m.paused && m.ents.alive(m.p1) {
            for e in [m.p1, m.p2] {
                m.look(LookEvent::AnimAdvance { e, dt: rdt }); // look: the menus' fighters idle on real time (ANIM-ADVANCE by RDT)
            }
        }
    }
    // look: slow-draw (it puts back what it moves), the fx clock, the camera (frame time: the drawer's; not queued)
    look.frame(m); // (the immediate calls queued outside a step, before the draw)
    m.fatal.is_none()
}

/// GAME-FRAME's end, after the draw: FQ-MATCH-END's Search half for a GO-RESULTS outside `sim_step` (e.g. M3's cinematic skip in
/// FLOW-UPDATE; a no-op when empty). The HUD (`look:`) is the drawer's, before this.
pub fn frame_end(m: &mut Match, s: &mut Search) {
    crate::cpu::fq::fq_match_end_apply(m, s);
}

/// The headless platform's whole frame (the tools' path; the replayer's order): `frame` (its frame pass included) with `raw_dt` of
/// the next pump, then DRAW-SCENE's CINE-DRAW unless turbo (a played cinematic's DURING
/// forms move the actors: DIVERGENCES §1), then `frame_end`. No drawer: LOOK sees the looks only.
pub fn frame_headless(m: &mut Match, s: &mut Search, input: &mut dyn FrameInput, look: &mut dyn LookSink) -> bool {
    if m.fatal.is_some() {
        return false;
    }
    let rdt = raw_dt(m.frame_n + 1);
    if !frame(m, s, input, look, rdt) {
        return false; // (SHOW-FATAL: the rest of GAME-FRAME does not run)
    }
    if !m.turbo && !m.no_draw[3] {
        cine::cine_draw(m, &mut NoLook); // (DRAW-SCENE's CINE-DRAW: a script's DURING forms, some writing sim state; the rest of the scene a look)
    }
    frame_end(m, s);
    // look: the HUD (frame time: the drawer's, before `frame_end`)
    true
}

/// port: FLOW-UPDATE — the screen timer, the pointer's commands (WEBUI-COMMANDS, WEBHUD-COMMANDS: `LookSink::ui_commands`), the
/// screens (FLOW-SCREENS on INPUT's presses: screens.rs), the look side's models (WEBUI-SYNC, WEBHUD-SYNC: `LookSink::flow_sync`), then
/// `*ui-press*` cleared. Once a frame, real time, never in a rollout; with no device (the headless tools) the screens see no press.
pub fn flow_update(m: &mut Match, s: &mut Search, input: &dyn crate::screens::ScreenInput, look: &mut dyn LookSink, rdt: f32) {
    if !m.paused {
        m.ft += rdt;
    }
    let mut c = crate::screens::UiCmds::default();
    look.ui_commands(m, &mut c);
    crate::screens::ui_commands(m, s, &c);
    crate::screens::flow_screens(m, s, input);
    look.frame(m); // (the screens' immediate looks, a cinematic's start among them, applied before the syncs read them: the Lisp makes them at once)
    look.flow_sync(m);
    m.scr.ui_press = 0;
}

/// port: ADVANCE-SIM (RUN-FIXED-STEPS, or 120 steps in turbo).
pub fn advance_sim(m: &mut Match, s: &mut Search, rdt: f32, input: &mut dyn PilotInput, look: &mut dyn LookSink) {
    if m.turbo {
        for _ in 0..120 {
            if sim_running_p(m) && m.fatal.is_none() {
                sim_step(m, s, input, look);
            }
        }
        return;
    }
    m.time.step_acc += rdt;
    let mut n = 0;
    // (`m.fatal`: a step's Lisp error ends the frame's steps, RUN-FRAME's HANDLER-CASE)
    while m.time.step_acc >= STEP && n < 6 && sim_running_p(m) && m.fatal.is_none() {
        m.time.step_acc -= STEP;
        n += 1;
        sim_step(m, s, input, look);
    }
    if m.time.step_acc >= STEP {
        m.time.step_acc = 0.0;
    }
}

/// A pilot input that reads nothing (the vpads keep what they hold): a rollout's (no device; the recorder's reader skips rollouts),
/// and no press for the screens (the headless tools).
pub struct NoInput;
impl crate::screens::ScreenInput for NoInput {}
impl PilotInput for NoInput {
    fn read(&mut self, _m: &mut Match, _side: usize) {}
    fn step_end(&mut self, _m: &mut Match, _s: &mut Search) {}
    fn rollout_read(&mut self, _m: &mut Match, _side: usize) {}
}

/// port: SIM-STEP: the lean step, then FEEDBACK-SYSTEM (LOOK drains this step's looks), HASH-LOG's `*step-hook*` and MC-FULL-STEP.
pub fn sim_step(m: &mut Match, s: &mut Search, input: &mut dyn PilotInput, look: &mut dyn LookSink) {
    sim_core(m, s, input, look);
    if m.fatal.is_some() {
        return; // (a Lisp error inside the step: FEEDBACK-SYSTEM, HASH-LOG and MC-FULL-STEP never ran; its EMITs stay undrawn)
    }
    crate::cpu::fq::fq_match_end_apply(m, s); // (FQ-MATCH-END's Search half: GO-RESULTS ran in this step)
    look.step(m); // FEEDBACK-SYSTEM's place
    // port: HASH-LOG — CUP-ACC-STEP while `*pacing-log*` (the gate's counters, gate.rs); the 600-tick hash is a log-msg (the page's);
    // the pace line while `*gate-log*`
    if m.pacing_log {
        crate::gate::cup_acc_step(m);
    }
    input.step_end(m, s);
    crate::gate::pace_line(m);
    crate::cpu::mcts::mc_full_step(m, s, input);
    crate::cpu::one::step(m, s, input);
}

/// port: sim-state.lisp SIM-STEP-LEAN — SIM-STEP for a rollout: the sim without the presentation (no slow-motion snapshot, no
/// feedback, no hash log, no full-sim step); TAKE-EVENTS drops the events (`NoLook`; a rollout's match never pushes: `Match::look`).
pub fn sim_step_lean(m: &mut Match, s: &mut Search, input: &mut dyn PilotInput) {
    sim_core(m, s, input, &mut NoLook);
    NoLook.step(m);
}

/// SIM-STEP's and SIM-STEP-LEAN's shared part: the tick, then the cinematic, a hitstop step, a slow-motion wait or the systems.
fn sim_core(m: &mut Match, s: &mut Search, input: &mut dyn PilotInput, look: &mut dyn crate::look::CineLook) {
    m.match_tick += 1;
    if m.cine.is_some() {
        // The user's ruling (2026-12-02 「照建議」, M5_NOTES §11.6 q4; `Rulings::cine_during_per_step`, off for the answer key): the
        // DURING forms' sim writes at the cinematic frame now, which the last draw (CINE-DRAW, once per rendered frame) wrote if it ran:
        // absolute places / yaws of the frame, so a draw's write is rewritten here with the same values before anything reads it, and
        // the step's state no longer depends on how many frames were drawn.
        if m.rulings.cine_during_per_step {
            cine::cine_during(m);
        }
        pilot_read(m, input);
        cine::cine_step(m, look);
    } else if !m.time.step() {
        pilot_read(m, input);
    } else {
        m.slow_acc += m.time.slowmo_scale(false);
        if m.slow_acc >= 1.0 {
            m.slow_acc -= 1.0;
            slow_snapshot(m);
            pilot_system(m, input);
            sim_systems(m, s, input);
            if m.fatal.is_some() {
                return; // (the step's Lisp error unwinds SIM-STEP-LEAN: GOD-UPDATE / PROBE-UPDATE never ran)
            }
        } else {
            pilot_read(m, input);
        }
    }
    crate::debug::scenes::god_update(m);
    crate::debug::scenes::probe_update(m);
}

/// port: main.lisp SLOW-SNAPSHOT — before a sim frame, where each fighter (P1, P2) and hazard (slot order) stands, for the drawer's
/// SLOW-DRAW-BEGIN (the sink keeps it: the places are the ones before the systems move them).
fn slow_snapshot(m: &mut Match) {
    if m.in_rollout {
        return;
    }
    m.look(LookEvent::SlowSnapshot); // look: slow-snapshot (its CLRHASH)
    for e in [m.p1, m.p2] {
        if let Some(t) = m.transform.get(e) {
            let ([x, y, z], yaw) = (t.pos, t.yaw);
            m.look(LookEvent::SlowKeep { e, x, y, z, yaw }); // look: slow-snapshot's KEEP of a fighter
        }
    }
    let top = m.ents.top;
    for slot in 0..top {
        if let Some(h) = m.ents.at(slot)
            && let Some(hz) = m.hazard.get(h)
        {
            let (x, y, z, yaw) = (hz.x, hz.y, hz.z, hz.yaw);
            m.look(LookEvent::SlowKeep { e: h, x, y, z, yaw }); // look: slow-snapshot's KEEP of a hazard
        }
    }
}

/// port: SIM-SYSTEMS (INPUT's `after_brain`: the recorder's hook after BRAIN-SYSTEM).
pub fn sim_systems(m: &mut Match, s: &mut Search, input: &mut dyn PilotInput) {
    crate::cpu::brain_system(m, s, input);
    input.after_brain(m, s);
    fighter_system(m);
    if m.cine.is_none() {
        crate::hazards::hazard_system(m);
    }
    if m.cine.is_none() {
        crate::combat::hit_system(m);
    }
    if m.cine.is_none() {
        crate::gauges::gauge_system(m);
    }
    if m.cine.is_none() {
        match_system(m);
        if m.fatal.is_some() {
            return; // (PRACTICE-STEP's Lisp error, DUMMY-CANCEL-PRESS on a NIL start: CORE-XCH-STEP never ran)
        }
    }
    crate::core_sim::core_xch_step(m);
}

fn side_of(m: &Match, e: Entity) -> usize {
    m.fighter.get(e).map_or(0, |f| f.side as usize)
}

/// port: PILOT-READ: a step without a sim frame reads the devices without advancing the vpad clock.
pub fn pilot_read(m: &mut Match, input: &mut dyn PilotInput) {
    m.do_entities(|m, e| m.pilot.has(e), |m, e| {
        let side = side_of(m, e);
        input.read(m, side);
    });
}

/// port: PILOT-SYSTEM: every brainless fighter's vpad starts the step, then reads.
pub fn pilot_system(m: &mut Match, input: &mut dyn PilotInput) {
    m.do_entities(|m, e| m.pilot.has(e) && m.fighter.has(e), |m, e| {
        if !m.fighter.get(e).unwrap().has_brain() {
            m.pilot.get_mut(e).unwrap().vpad.begin_step();
            let side = side_of(m, e);
            input.read(m, side);
        }
    });
}

pub fn battle_p(m: &Match) -> bool {
    matches!(m.flow, Flow::Intro | Flow::Battle | Flow::Finish)
}

pub fn sim_running_p(m: &Match) -> bool {
    battle_p(m) && !m.paused
}

/// port: SET-FLOW (its LOG-MSG line a look: muted in a rollout, where the Lisp prints it too; the page log only).
pub fn set_flow(m: &mut Match, st: Flow) {
    m.flow = st;
    m.ft = 0.0;
    m.scr.menu = 0;
    m.look(LookEvent::Log(crate::screens::Msg::Flow(st))); // log-msg: "duel -> ~a"
}

/// port: SPAWN-PAIR: a fresh plaza with the picks reset-distance apart, facing.
pub fn spawn_pair(m: &mut Match, cpu1: bool, cpu2: bool) {
    m.clear_entities();
    m.looks.take_events(); // look: (take-events) (`*events*` dropped; the immediate calls stay: the Lisp made them)
    m.look(LookEvent::FxClear); // look: (fx-clear)
    m.time.reset();
    m.look(LookEvent::StageClearCracks); // look: (stage-clear-cracks)
    let [c1, c2]: [Character; 2] = m.picks;
    let h = m.knobs.reset_distance / 2.0;
    let p1 = spawn_fighter(m, 0, c1, -h, 0.0, deg(-90.0), cpu1);
    let p2 = spawn_fighter(m, 1, c2, h, 0.0, deg(90.0), cpu2);
    m.fighter.get_mut(p1).unwrap().opp = p2;
    m.fighter.get_mut(p2).unwrap().opp = p1;
    (m.p1, m.p2) = (p1, p2);
    cine::face_each_other(m, p1, p2, None);
}

/// port: GO-TITLE (START-GAME's last step: the title's pair).
pub fn go_title(m: &mut Match) {
    m.paused = false;
    cine::abort_cine(m);
    spawn_pair(m, false, false);
    for e in [m.p1, m.p2] {
        m.fighter.get_mut(e).unwrap().state = State::Intro;
    }
    m.look(LookEvent::Music { track: "music-title", fade: 0.3 }); // look: (play-music :music-title) (FADE's default)
    set_flow(m, Flow::Title);
}

/// port: START-MATCH (S: MC-FULL-RESET's jobs, stats and picks; then its snapshot slots made, outside the battle).
pub fn start_match(m: &mut Match, s: &mut Search) {
    // (a GO-RESULTS whose FQ-MATCH-END Search half is still queued: applied before FQ-ATTACH! hands this match its copy; Lisp does
    // both halves at once, so nothing can start a match between them)
    crate::cpu::fq::fq_match_end_apply(m, s);
    m.paused = false;
    m.winner = None;
    m.match_tick = 0;
    m.timer = 60 * m.knobs.match_seconds;
    m.pending.clear(); // (*kikons* is not cleared by the Lisp: TAKE-BROKEN-SOULS empties it every HIT-SYSTEM, so it is empty here)
    m.soul_breaks.clear();
    m.slow_acc = 0.0;
    crate::cpu::mcts::mc_full_reset(m, s); // (*mc-next* is not reset)
    cine::abort_cine(m);
    m.look(LookEvent::ClearWords); // look: (clear-words)
    m.rng.seed(m.match_seed);
    // port: SET-CAM-BEHIND *cam-behind* — `(and (or *cam-behind* *one-hand*) (vs-cpu-p) t)`: humans steer by the behind view in VS
    // CPU / PRACTICE (`*cam-behind*` the CAMERA setting, `Match.settings`; *cam-cut* is the camera's, a look)
    m.view_behind = (m.settings.cam_behind() || m.settings.one_hand) && matches!(m.mode, Mode::VsCpu | Mode::Practice);
    m.look(LookEvent::CamCut); // look: SET-CAM-BEHIND's (setf *cam-cut* t)
    spawn_pair(m, m.mode == Mode::CpuCpu, m.mode != Mode::VsPlayer);
    crate::cpu::start_match_cpu(m, s);
    for e in [m.p1, m.p2] {
        m.gauges.get_mut(e).unwrap().konpaku = m.konpaku_start.unwrap_or(m.knobs.konpaku_max); // (*konpaku-start*: debug 2101)
        m.fighter.get_mut(e).unwrap().state = State::Intro;
    }
    if m.mode == Mode::Practice {
        // port: (practice-dummy!) (practice-set! *p1*) (practice-set! *p2*)
        crate::practice::dummy_apply(m);
        crate::practice::set(m, 0);
        crate::practice::set(m, 1);
    }
    m.look(LookEvent::Music { track: "music", fade: 0.2 }); // look: (play-music :music 0.2)
    let (seed, mode, [p1, p2], dif) = (m.match_seed, m.mode, m.picks, m.difficulty);
    m.look(LookEvent::Log(crate::screens::Msg::MatchSeed { seed, mode, p1, p2, dif })); // log-msg
    crate::debug::scenes::debug_knobs_line(m);
    set_flow(m, Flow::Intro);
    let (p1, p2) = (m.p1, m.p2);
    cine::start_cine(m, CineName::Intro, p1, p2, Some(After::BeginBattle));
    s.warm(m); // (not Lisp's: the slots a battle step's snapshot writes, made here so a step allocates nothing)
}

/// port: BEGIN-BATTLE.
pub fn begin_battle(m: &mut Match) {
    for e in [m.p1, m.p2] {
        let kit = KitRef(crate::fighter::kit_of(m, e));
        m.look(LookEvent::RefreshLook { e, kit }); // look: refresh-look
        to_idle(m, e, 0.0);
    }
    m.match_tick = 0;
    let (p1, p2) = (m.p1, m.p2);
    crate::fighter::view_step(m, p1, p2, true);
    let (p, q) = (crate::fighter::pos_of(m, p1), crate::fighter::pos_of(m, p2));
    let hurt = [crate::fighter::hurt_r(m, p1), crate::fighter::hurt_r(m, p2)];
    let (behind_yaw, view_x, view_z, view_behind) = (m.behind_yaw, m.view_x, m.view_z, m.view_behind);
    m.look(LookEvent::CameraSnap { p, q, hurt, behind_yaw, view_x, view_z, view_behind }); // look: (duel-camera *p1* *p2* 0.0 :snap t)
    set_flow(m, Flow::Battle);
}

/// port: MATCH-OVER: WINNER the fighter who won, None a draw. PRACTICE has no match end: both sides' rows restored, the round reset.
pub fn match_over(m: &mut Match, winner: Option<Entity>) {
    if m.mode == Mode::Practice {
        crate::practice::set(m, 0);
        crate::practice::set(m, 1);
        m.look(LookEvent::Log(crate::screens::Msg::Practice(crate::practice::PMsg::KoReset))); // log-msg "duel practice K.O. -> reset"
        let (p1, p2) = (m.p1, m.p2);
        crate::round::reset_round(m, p1, p2);
        return;
    }
    let w = match winner {
        None => Winner::Draw,
        Some(e) if e == m.p1 => Winner::Side(0),
        Some(_) => Winner::Side(1),
    };
    let (we, le) = if w == Winner::Side(1) { (m.p2, m.p1) } else { (m.p1, m.p2) };
    m.winner = Some(w);
    set_flow(m, Flow::Finish);
    cine::start_cine(m, CineName::Ko, we, le, Some(After::GoResults));
}

/// port: TIME-UP.
pub fn time_up(m: &mut Match) {
    crate::gauges::bind_resolve(m, m.p1); // (a bind still up resolves as drained first: no live kit has a :bind hook)
    let (g1, g2) = (m.gauges.get(m.p1).unwrap(), m.gauges.get(m.p2).unwrap());
    let w = match crate::rules::time_up_winner(g1.konpaku, g1.reishi, g1.reishi_max, g2.konpaku, g2.reishi, g2.reishi_max) {
        Some(k) => Winner::Side(k),
        None => Winner::Draw,
    };
    m.winner = Some(w);
    set_flow(m, Flow::Finish);
    let (a, v) = if w == Winner::Side(1) { (m.p2, m.p1) } else { (m.p1, m.p2) };
    cine::start_cine(m, CineName::Time, a, v, Some(After::GoResults));
}

/// port: GO-RESULTS (a rollout's K.O. stops at :finish: no results, no learner).
pub fn go_results(m: &mut Match) {
    if m.in_rollout {
        return;
    }
    crate::cpu::fq::fq_match_end_take(m); // (FQ-MATCH-END: its Search half at this step's end, `sim_step`)
    // MC-FULL-LOG and STRAT-LOG (cost lines with milliseconds, never compared: not ported, `Search.mc_stats` / `strat_stats` hold
    // their counts)
    set_flow(m, Flow::Results);
    let k = |m: &Match, e: Entity| m.gauges.get(e).map_or(0, |g| g.konpaku);
    let (winner, k1, k2, ticks) = (m.winner, k(m, m.p1), k(m, m.p2), m.match_tick);
    m.look(LookEvent::Log(crate::screens::Msg::Results { winner, k1, k2, ticks })); // log-msg: the RESULTS line
    for e in [m.p1, m.p2] {
        let f = m.fighter.get_mut(e).unwrap();
        let won = m.winner == Some(Winner::Side(f.side));
        f.state = if won { State::Win } else { State::Lose };
        let kit = crate::fighter::kit_of(m, e);
        m.look(LookEvent::RefreshLook { e, kit: KitRef(kit) }); // look: refresh-look
        let clip = if !won {
            "sh-lose"
        } else if kit.win.is_empty() {
            kit.stance.as_str()
        } else {
            kit.win.as_str()
        };
        crate::fighter::play_clip(m, e, clip, 8.0); // look: (play-clip e (if won (or (kit-win kit) (kit-stance kit)) :sh-lose) :blend 8)
    }
    let (p1, p2) = (m.p1, m.p2);
    cine::face_each_other(m, p1, p2, None);
    m.look(LookEvent::MusicStop { fade: 1.0 }); // look: (music-stop 1.0) (setf *music* nil)
}

/// port: MATCH-SYSTEM (PRACTICE: no timer, PRACTICE-STEP instead).
pub fn match_system(m: &mut Match) {
    if m.flow == Flow::Battle {
        if m.mode == Mode::Practice {
            crate::practice::step(m);
            return;
        }
        m.timer -= 1;
        if m.timer <= 0 {
            time_up(m);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Null;
    impl PilotInput for Null {
        fn read(&mut self, _m: &mut Match, _side: usize) {}
        fn step_end(&mut self, _m: &mut Match, _s: &mut Search) {}
        fn rollout_read(&mut self, _m: &mut Match, _side: usize) {}
    }

    #[test]
    fn raw_dt_is_under_a_step() {
        assert!(raw_dt(1) < STEP);
        assert_eq!(raw_dt(1), 16_666_666u64 as f32 * 1e-9f32);
        assert_eq!(raw_dt(3), 16_666_667u64 as f32 * 1e-9f32);
    }

    /// cvc-ki-s1's start (START-CVC) and its 300 intro steps: the battle begins at tick 0, both IDLE; step 301 runs
    /// every system, ICHIGO-TICK attaching his ICS (the pacing log on: START-CVC's).
    #[test]
    fn intro_runs_300_steps_into_the_battle() {
        let mut m = crate::hashline::tests::new_match();
        go_title(&mut m);
        crate::gate::start_cvc(&mut m, &mut Search::new(), 1, Some([Character::Kenpachi, Character::Ichigo]));
        assert_eq!((m.flow, m.cine.as_ref().map(|c| c.cf)), (Flow::Intro, Some(0)));
        assert_eq!(m.p1.0, 256); // generation 1: the title's pair was cleared
        for e in [m.p1, m.p2] {
            m.fighter.get_mut(e).unwrap().brain = None; // (the replay's detach)
        }
        let s = &mut Search::new();
        for _ in 0..300 {
            sim_step(&mut m, s, &mut Null, &mut crate::look::NoLook);
        }
        assert_eq!((m.match_tick, m.flow, m.cine.is_none()), (0, Flow::Battle, true));
        assert!([m.p1, m.p2].iter().all(|&e| m.fighter.get(e).unwrap().state == State::Idle));
        assert_eq!(m.fatal, None);
        sim_step(&mut m, s, &mut Null, &mut crate::look::NoLook);
        assert_eq!((m.match_tick, m.fatal, m.pacing_log), (1, None, true));
        assert!(m.ics.has(m.p2) && !m.ics.has(m.p1));
    }
}
