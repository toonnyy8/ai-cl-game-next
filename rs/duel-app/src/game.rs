//! The game loop (M3a Task 10; ruling R17's driver grown into it): one frame = the loop's three calls, `flow::frame` →
//! `duel_look::draw_frame` → `flow::frame_end`, in rs/duel-tools/src/draw.rs's order, with the Scene as the look sink and the keyboard
//! as the frame's device (`input::Keyboard`: the screens' presses and the human pilots' vpads). Debug commands from
//! `Module._debug_cmd(n)` go to the Match's command queue, applied at the start of the frame they are due in. The page boots to the
//! title (ruling M3b-R5) and the screens (duel-sim screens.rs, in FLOW-SCREENS' slot) lead to every mode; `start` (the URL's dev
//! shortcut `?p1= &p2= &cpu=`) plays a VS CPU match from the title on frame 1, as the menus' START does (SELECT-UPDATE: NEW-SEED, then
//! START-MATCH).
//!
//! dt (ruling R17 amended for the page, concern 1 of Task 9): the frozen page's RUN-FRAME dt, `duel_sim::flow::PageClock` (whole-ms
//! Date.now through SDL's gettimeofday fallback on emscripten: 16 / 17 ms frames, a frame now and then with no step or two). The key's
//! `raw_dt` (the headless stub's 16666666 / 16666667 ns) puts the steps, the fx clock and the looks' timers on other frames than the
//! frozen page's (M3A_NOTES §9 "Concern 1"). `duel-tools draw` replays a page-dt scene with the same clock.
//!
//! Pacing (ruling R32, the frozen page's own loop): one game frame per browser frame. index.html's requestAnimationFrame loop bumps a
//! counter (`page::raf_frames`); an update runs a frame only when the counter moved since the last frame, so the extra Bevy updates of
//! one refresh (run.mjs's re-queued callbacks, an input event's) run nothing, and on a 120 Hz or 144 Hz screen every refresh is a
//! frame, as emscripten's main loop makes it one RUN-FRAME. The frame's dt is the page clock's (`PageClock`) at the update; the first
//! frame after the renderer is ready has dt 0 (no backlog of the load is played); a stall is one frame with a big dt, which RUN-FRAME's
//! 0.1 s clamp and RUN-FIXED-STEPS's 6-step cap bound. No `FixedUpdate`.
use crate::input::Keyboard;
use duel_look::hud::menu::{MenuInput, INPUT_KEYS};
use duel_sim::screens::ScreenInput;
use duel_data::Data;
use duel_look::audio::{Bank, Mixer, Player};
use duel_look::{draw_frame, FrameOut, Scene, SceneInputs};
use duel_sim::components::{Character, Difficulty};
use duel_sim::cpu::Search;
use duel_sim::flow;
use duel_sim::state::Match;

/// The title catch-up's first-update bound (15 s of title frames).
pub const TITLE_CATCH_UP: u64 = 900;

/// A VS CPU match as the menus pick it (MODE's VS CPU row, SELECT's two picks and difficulty).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Start {
    pub p1: Character,
    pub p2: Character,
    pub cpu: Difficulty,
}

impl Default for Start {
    /// The page's default: human Kenpachi vs a NORMAL Ichigo.
    fn default() -> Start {
        Start { p1: Character::Kenpachi, p2: Character::Ichigo, cpu: Difficulty::Normal }
    }
}

pub struct Game {
    pub m: Match,
    pub s: Search,
    pub sc: Scene<'static>,
    /// The frame's device: the screens' presses and the pilots' keys.
    pub kb: Keyboard,
    /// Frames run.
    pub frames: i64,
    /// The browser-frame counter and the page time at the last frame run (`refresh`); none before the first.
    raf: Option<u64>,
    last_ms: f64,
    /// The first update runs the title frames since the page's clock started (`refresh`; off under the dev shortcut's match).
    pub title_catch_up: bool,
    /// Debug commands that arrived since the last frame, with their page times (ms; reserved: a run.mjs script sends a few).
    pending: Vec<(i64, f64)>,
    /// The frame about to run applies the commands that arrived before this page time (`rdt_of`).
    cmd_cut: f64,
    /// A match to start at the next frame (the page's start parameters).
    pub start: Option<Start>,
    /// The Lisp error that halted the game (`Match.fatal`, M5-R4 a): the page's fatal overlay names it (`fatal_text`) and no frame
    /// runs after it, as RUN-FRAME's HANDLER-CASE and SHOW-FATAL.
    pub stopped: Option<&'static str>,
    /// Keep the combat log as the commands set it (CLOG's lines in `m.log`, as the frozen page prints them), and HASH-LOG's lines: the
    /// page's `?log` (a diagnostic: the lines allocate). The other LOG-MSG lines in `m.log` print either way (`Match.clog_mute`).
    pub log: bool,
    /// The mouse as the menus' pointer reads it (window px, its motion and a left click since the last frame: `MenuInput`'s).
    pub pointer: MenuInput,
    /// The frozen page's clock (its RUN-FRAME dt).
    clock: flow::PageClock,
    /// On the page (`on_page`): the bridge's page values and pads are read each frame run, the wake lock sent on a change.
    page: bool,
    /// onehand.lisp `*wake*`: the wake lock last asked of the page (page set 0).
    wake: bool,
    /// The sound bank's builder (one sound per startup step: `audio_step`) and the play API (M3B_NOTES §6).
    pub bank: Bank,
    pub player: Player,
    /// Where a kit's art meshes go when it first plays (`load_art`): the render world's upload queue; none in the host tests.
    pub art_sink: Option<crate::render::MeshSrc>,
}

impl Game {
    /// The game at the title (START-GAME: ONEHAND-INIT, then GO-TITLE), no match queued, on no page: nothing saved (the defaults), no
    /// page values or pads (the tests set them by hand).
    pub fn new(data: &'static Data, inputs: SceneInputs) -> Game {
        Game::boot(data, inputs, None, Search::new(), false)
    }

    /// The page's game: `new` over the page bridge (pwa.js's gamePage: the saved SETTINGS, bindings and learned tables read and written
    /// through it; the page values and the pads read each frame run).
    pub fn on_page(data: &'static Data, inputs: SceneInputs) -> Game {
        Game::on_page_with_ids(data, inputs, None)
    }

    /// Same as `on_page`, reusing already-built `mesh::Ids` so startup builds meshes once.
    pub fn on_page_with_ids(data: &'static Data, inputs: SceneInputs, ids: Option<duel_look::mesh::Ids>) -> Game {
        let mut s = Search::new();
        s.page_io = Some(crate::bridge::PAGE_IO);
        Game::boot(data, inputs, ids, s, true)
    }

    fn boot(data: &'static Data, inputs: SceneInputs, ids: Option<duel_look::mesh::Ids>, mut s: Search, page: bool) -> Game {
        let mut m = Match::new(data);
        let mut kb = Keyboard::new(data);
        // port: START-GAME's ONEHAND-INIT: `*coarse*` (page get 0), the saved SETTINGS and bindings, its log line; then GO-TITLE
        kb.deck.page.coarse = duel_sim::cpu::fq::page_get(&s, duel_sim::settings::PG_COARSE) > 0;
        kb.deck.init(&mut m);
        let line = duel_sim::settings::init(&mut m, &mut s);
        if page {
            crate::page::say(&line.to_string()); // (the page's console line; the tests and tools stay quiet)
        }
        m.looks.clear(); // (APPLY-SETTINGS' camera cut: before the first frame, as duel-tools draw's)
        flow::go_title(&mut m);
        let sc = match ids {
            Some(ids) => Scene::new_with_ids(data, inputs, ids),
            None => Scene::new(data, inputs),
        };
        Game {
            m,
            s,
            sc,
            kb,
            frames: 0,
            raf: None,
            last_ms: f64::NAN,
            title_catch_up: false,
            pending: Vec::with_capacity(64),
            cmd_cut: f64::INFINITY,
            start: None,
            stopped: None,
            log: false,
            pointer: MenuInput::default(),
            clock: flow::PageClock::default(),
            page,
            wake: false,
            bank: Bank::default(),
            player: Player::new(Default::default()),
            art_sink: None,
        }
    }

    /// R6 (「出場時在載入」): a fighter of a kit with an art pack is in play (the match the frame just started, PRACTICE, the intro): its
    /// pack is parsed, its meshes built (`Scene::load_art`) and queued for upload, once, before this frame's draw. The sim never reads the
    /// pack, so the first frame of the match is the only place it can cost. Allocates (the build): never inside a counted frame.
    fn load_art(&mut self) {
        for e in [self.m.p1, self.m.p2] {
            // (a table of (Character, kit) when a second kit has a pack: `duel_data::ART_KIT`)
            let barro = self.m.fighter.get(e).and_then(|f| f.kit).is_some_and(|k| k.character == Character::Barro);
            let t0 = crate::page::now_ms();
            if barro && let Some(built) = self.sc.load_art(duel_data::ART_KIT) {
                if self.page {
                    crate::page::say(&format!("art: {} loaded in {:.1} ms ({} meshes, ids to {})", duel_data::ART_KIT, crate::page::now_ms() - t0, built.filled().count(), self.sc.fl.ids.next_id));
                }
                match &self.art_sink {
                    Some(sink) => sink.push(built),
                    None => drop(built),
                }
            }
        }
    }

    /// One startup step of the sound (app.lisp: one DEFSOUND per step) into MX: the next sound synthesized and loaded; after the last,
    /// the player booted with the SETTINGS volume (ONEHAND-INIT's APPLY-SETTINGS; Task 8's saved settings are in `m.settings` by
    /// then). True once the bank is loaded: the frozen page runs no frame before (`*au-ok*` precedes START).
    pub fn audio_step(&mut self, mx: &mut Mixer) -> bool {
        if let Some((i, b)) = self.bank.step(&mut self.player.rng) {
            mx.load(i, b);
            if self.bank.done() {
                self.player.boot(mx, duel_look::audio::play::settings_volume(&self.m));
            }
        }
        self.player.ok
    }

    /// The last frame's sound requests played into MX, in the order the looks made them (M3a's carry: once a game frame, after it).
    pub fn play_sounds(&mut self, mx: &mut Mixer) {
        self.player.drain(mx, &self.sc.sounds);
    }

    /// A debug command: it applies at the start of the next frame run, as main.c's queue hands it to the next RUN-FRAME.
    pub fn queue_cmd(&mut self, c: i64) {
        self.queue_cmd_at(c, f64::NEG_INFINITY);
    }

    /// A debug command that arrived at page time T_MS: the same, but in `?stills`' catch-up (several frames in one update) it waits
    /// for the frame of its arrival, the first one past T_MS.
    pub fn queue_cmd_at(&mut self, c: i64, t_ms: f64) {
        self.pending.push((c, t_ms));
    }

    /// A key event of this update (SC an SDL scancode). While no frame can run (the renderer not ready, the fight stopped) the presses
    /// are dropped after the update (`drop_presses`): KEY-PRESSED sees only the presses of the frame it runs in, so an Enter during the
    /// load must not skip the intro on the first frame (the held keys are still taken).
    pub fn key(&mut self, sc: u16, down: bool) {
        self.kb.deck.keys.key(sc, down);
    }

    /// The presses of an update that runs no frame, dropped (the keys' and the fingers').
    pub fn drop_presses(&mut self) {
        self.kb.deck.end_frame();
        (self.pointer.click, self.pointer.moved, self.pointer.wheel) = (false, false, 0);
    }

    /// One frame: the commands due and the dev shortcut's start, then the loop's three calls; the frame's presses end with it. False
    /// once a Lisp error halted the game (`stopped` names it): that frame skips the draw and FRAME-END (the frozen page draws nothing
    /// after the error, so OUT keeps the last frame drawn); the page then shows the fatal overlay (`fatal_text`); later frames do nothing.
    pub fn frame(&mut self, out: &mut FrameOut, rdt: f32) -> bool {
        if self.stopped.is_some() {
            return false;
        }
        self.frames += 1;
        // the pump: the window, the page's values and the clock the thumb deck reads (TOUCH-NOW, ms); PORTRAIT-P for the commands
        let (i, d) = (self.sc.inputs, &mut self.kb.deck);
        if self.page {
            // the page's values (pwa.js: get 1 is one-shot, so asked once per frame run) and the pads (pf_pump's pad half)
            use duel_sim::settings::{PG_BACK, PG_REDUCED, PG_SAFE_TOP};
            d.page.back_presses = crate::bridge::page_get(PG_BACK);
            for (k, v) in d.page.insets.iter_mut().enumerate() {
                *v = crate::bridge::page_get(PG_SAFE_TOP + k as i64) as f32;
            }
            d.page.reduced_motion = crate::bridge::page_get(PG_REDUCED) == 1;
            crate::bridge::read_pads(&mut d.pads);
        }
        d.win = duel_look::touch::onehand::Win { w: i.width, h: i.height, dpr: i.density };
        d.keys.portrait = i.height > i.width;
        self.m.settings.portrait = d.keys.portrait;
        self.sc.inputs.coarse = d.page.coarse;
        (self.sc.inputs.safe_top, self.sc.inputs.safe_bottom) = (d.page.insets[0], d.page.insets[1]);
        (self.sc.page, self.sc.pads) = (d.page, d.pads.mask());
        if let Some(st) = self.start.take() {
            // port: SELECT-UPDATE's START (MODE set *mode* :vs-cpu; SELECT the picks and *difficulty*): NEW-SEED, START-MATCH
            let seed = (self.kb.deck.keys.now_ms.max(0.0).floor() as i64) % 100000;
            duel_sim::debug::vs_start(&mut self.m, &mut self.s, st.p1, st.p2, st.cpu, seed);
        }
        let due = self.pending.iter().take_while(|c| c.1 < self.cmd_cut).count(); // (in arrival order)
        self.m.cmds.extend(self.pending.drain(..due).map(|c| c.0));
        self.cmd_cut = f64::INFINITY; // (the next frame's `rdt_of` sets it again)
        self.sc.elapsed = self.clock.elapsed();
        self.kb.deck.touch_now = 1000.0 * self.sc.elapsed;
        let key = INPUT_KEYS.iter().any(|&k| self.kb.deck.keys.key_pressed(k));
        self.sc.hud.mn.input = MenuInput { key, pad: duel_look::hud::menu::pad_pressed(&self.kb.deck), ..self.pointer };
        self.pointer.moved = false;
        self.pointer.click = false;
        self.pointer.wheel = 0;
        // (without `?log` CLOG writes nothing, but every LOG-MSG line a sim writer puts in `m.log` stays for the page's driver to print, as
        // the frozen page prints every LOG-MSG line: main.rs drains it after each frame)
        self.m.clog_mute = !self.log;
        let ran = flow::frame(&mut self.m, &mut self.s, &mut self.kb, &mut self.sc, rdt);
        if !ran {
            // port: engine/lisp/app.lisp %FRAME's HANDLER-CASE: SHOW-FATAL, the main loop stops (no END-FRAME, no draw)
            self.stopped = self.m.fatal;
            if !self.log {
                self.m.log_on = false;
            }
            return false; // (the page's driver prints the frame's lines, then shows the fatal overlay: main.rs)
        }
        if self.page && self.kb.deck.wake != self.wake {
            // port: ONEHAND-FRAME's wake lock, on a change (battle on a coarse device): page set 0
            self.wake = self.kb.deck.wake;
            crate::bridge::page_set(duel_sim::settings::PS_WAKE, self.wake as i64);
        }
        self.sc.inputs.scene_scale_cap = self.kb.deck.scene_scale_cap(); // (DECK-UPDATE's, read by the draw)
        self.kb.deck.after_steps(&mut self.m);
        self.load_art();
        draw_frame(&mut self.sc, &mut self.m, rdt, out);
        flow::frame_end(&mut self.m, &mut self.s);
        self.kb.deck.end_frame();
        if !self.log {
            self.m.log_on = false; // (a command turns the combat log on; its lines allocate: the page keeps it off unless asked)
        }
        true
    }

    /// A page event at NOW_MS stamped on the page clock, since its origin (platform.c's `ts - pf_t0`): TOUCH-NOW counts from the same
    /// origin (ELAPSED-TIME), which the default page puts at its first ready frame (M3B_NOTES §11, the finger stamp).
    pub fn stamp_ns(&self, now_ms: f64) -> u64 {
        self.clock.stamp_ns(now_ms)
    }

    /// A `TouchInput` read in the update at UPDATE_MS: stamped when the browser dispatched it (`bridge::take_touch_stamp`), else at the
    /// update (natively, or an event the page's listener missed).
    pub fn page_touch(&mut self, id: u64, ph: duel_look::touch::Phase, x: f32, y: f32, css: (f64, f64), update_ms: f64) {
        let t = crate::bridge::take_touch_stamp(id, ph).unwrap_or(update_ms);
        self.touch(id, ph, x, y, css, t);
    }

    /// platform.c's FOCUS_LOST (also its WINDOW_HIDDEN / WINDOW_MINIMIZED) at the page time NOW_MS: every key released, the touch slots
    /// cleared, FOCUS-LOST-P for the next frame (FLOW-UPDATE opens the pause).
    pub fn focus_lost(&mut self, now_ms: f64) {
        self.kb.deck.keys.lose_focus();
        let ns = self.stamp_ns(now_ms);
        self.kb.deck.fingers.focus_lost(ns);
    }

    /// The window's messages of an update (`input::window_lost`'s arguments) at NOW_MS: platform.c's FOCUS_LOST / WINDOW_HIDDEN when
    /// they mean a loss (`focus_lost`). True when they did. `drive` and the tests both go through it.
    pub fn window_events(&mut self, focused: impl IntoIterator<Item = bool>, occluded: impl IntoIterator<Item = bool>, went_hidden: bool, page_hidden: impl FnOnce() -> bool, now_ms: f64) -> bool {
        let lost = crate::input::window_lost(focused, occluded, went_hidden, page_hidden);
        if lost {
            self.focus_lost(now_ms);
        }
        lost
    }

    /// A touch pointer event at the page time NOW_MS (`Keyboard::touch`, stamped by `stamp_ns`).
    pub fn touch(&mut self, id: u64, ph: duel_look::touch::Phase, x: f32, y: f32, css: (f64, f64), now_ms: f64) {
        let ns = self.stamp_ns(now_ms);
        self.kb.touch(id, ph, x, y, css, ns);
    }

    /// The frames this update runs, the browser-frame counter reading RAF: 1 on the first call (the renderer just became ready: no
    /// backlog of the load) and whenever the counter moved since the last frame, else 0. Several browser frames since the last update
    /// are one frame, with the whole gap as its dt: the frozen page would have run each, but a refresh with no Bevy update is a stall
    /// here (R32), and a frame per missed refresh would play time the player never saw. ponytail: never seen under run.mjs or a live
    /// page, where every refresh runs one Bevy update (winit's redraw request); M3A_NOTES §11.
    ///
    /// Under `?stills` (`title_catch_up`) the first call runs a title frame for every browser frame counted so far but the first (at
    /// most `TITLE_CATCH_UP`). The frozen page's whole startup runs inside one browser frame under run.mjs (its virtual clock stands still
    /// within a frame, so main.c's STARTUP_FRAME_MS budget never runs out) and its title starts with the next; Bevy's renderer is ready
    /// some 15 browser frames after its clock starts. The title frames carry the fx clock into the fight a debug command starts (the
    /// looks' beats: tests/page_clock.rs), so the stills scripts replay the frames the frozen page ran. The model (the startup in the
    /// clock's first browser frame, `now_ms / raf` a browser frame) is run.mjs's, so only `?stills` runs it (main.rs; the lead's ruling,
    /// Task 9b fix round 1): on a live page `now_ms` counts from navigation and `raf` from the rAF loop's start, and the catch-up was a
    /// burst of up to `TITLE_CATCH_UP` frames after a slow load. The default page and the dev shortcut run one frame, at dt 0, with the
    /// clock (ELAPSED-TIME) starting there.
    ///
    /// NOW_MS, the update's page time, guards one case: two Bevy updates in one refresh with the counter's tick between them, which
    /// would see the counter moved at the same page time and run a second frame with dt 0. run.mjs made it before M3b: it re-queued a
    /// held callback winit's cancel could not reach, so after a key step a refresh could run [winit's stale callback, the tick, winit's
    /// new one]. Since run.mjs wraps cancelAnimationFrame (M3B_NOTES §9a) the cancel reaches it, as on a live page (one winit callback
    /// a refresh, a clock that never repeats); the guard stays, inert, for any driver that re-queues.
    pub fn refresh(&mut self, raf: u64, now_ms: f64) -> i64 {
        let n = match self.raf {
            // the frozen page's title has run one frame fewer than the browser: its startup (pf_init: the clock's origin) takes the
            // clock's first browser frame, and the title's first frame is the second's, with that frame's dt (16 ms, not 0). A frame
            // more, at dt 0, moved every later rnd01 draw: the speed lines, debris, sparks and the shake (M3B_NOTES §10).
            // ponytail: a renderer ready in the clock's first frame (raf 1) keeps the plain first frame; Bevy's needs ~15.
            None if self.title_catch_up && raf > 1 => {
                self.clock = flow::PageClock::after_startup(now_ms / raf as f64);
                (raf - 1).min(TITLE_CATCH_UP) as i64
            }
            None => {
                // the default page and the dev shortcut (the lead's ruling, Task 9b fix round 1): the first ready frame starts the
                // clock, at dt 0 and ELAPSED-TIME 0 (no backlog of the load, R32)
                self.clock = flow::PageClock::after_startup(now_ms);
                1
            }
            Some(r) => (r != raf && now_ms != self.last_ms) as i64,
        };
        if n > 0 {
            (self.raf, self.last_ms) = (Some(raf), now_ms);
        }
        n
    }

    /// Frame I (1..=N) of this update's N frames: its dt, the page clock reading NOW_MS: the frozen page's RUN-FRAME dt
    /// (`duel_sim::flow::PageClock`: whole-ms Date.now through SDL's gettimeofday fallback, the first frame 0, clamped to 0.1 s; N > 1
    /// only for `?stills`' first update, its frames spread evenly from the page's start; M3A_NOTES §9).
    ///
    /// It also sets which commands frame I applies: one frame an update applies all that arrived; in `?stills`' catch-up, frame I (a
    /// browser frame apart from the next, the last at NOW_MS) those that arrived at least half a browser frame before it, i.e. by the
    /// frame before it, where run.mjs held the clock to send them (M3A_NOTES §11's re-review minor).
    pub fn rdt_of(&mut self, now_ms: f64, i: i64, n: i64) -> f32 {
        let step = now_ms / self.raf.unwrap_or(1).max(1) as f64; // (the catch-up's browser frame: its update is the first)
        self.cmd_cut = if n > 1 { now_ms - (n - i) as f64 * step - 0.5 * step } else { f64::INFINITY };
        self.clock.rdt(now_ms, i, n)
    }
}

/// The page's fatal overlay text for the Lisp error WHY: engine/lisp/app.lisp SHOW-FATAL's `~a: ~a` of RUN-FRAME's `game-frame`.
pub fn fatal_text(why: &str) -> String {
    format!("game-frame: {why}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use duel_sim::screens::sc;

    fn inputs() -> SceneInputs {
        SceneInputs { width: 640, height: 360, density: 1.0, msaa: 1, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 }
    }

    fn data() -> &'static Data {
        static D: std::sync::OnceLock<Data> = std::sync::OnceLock::new();
        D.get_or_init(Data::embedded)
    }

    /// Ruling R32: one frame per browser frame (the counter moved), none for the extra updates of one refresh; the first frame has
    /// dt 0 however long the load took (review I1: no backlog); a command applies at the next frame run.
    #[test]
    fn one_frame_per_refresh_and_no_load_backlog() {
        let mut g = Game::new(data(), inputs());
        let mut out = FrameOut::default();
        // the frozen page's clock under run.mjs --fixed-dt (Date.now = d0 + Math.round(vt), vt += 16.666667): whole ms, 17 16 17 ...
        let ms = |n: u64| (n * 1_000_000) as f32 * 1e-9f32;
        assert_eq!(g.refresh(40, 6500.0), 1); // the renderer ready at browser frame 40, 6.5 s into the page: one frame, dt 0
        assert_eq!(g.rdt_of(6500.0, 1, 1), 0.0);
        assert_eq!(g.clock.elapsed(), 0.0, "the default page's clock (ELAPSED-TIME) starts at its first ready frame, not at navigation");
        assert_eq!(g.refresh(40, 6500.0), 0, "a second update in the same refresh runs nothing");
        assert_eq!(g.refresh(41, 6500.0), 0, "nor one after the counter's tick at the same page time (run.mjs's re-queued callback)");
        assert_eq!(g.refresh(41, 6500.0 + 16.666667), 1);
        assert_eq!(g.rdt_of(6500.0 + 16.666667, 1, 1), ms(17)); // (6500 -> 6516.67, rounded 6517)
        assert_eq!(g.clock.elapsed(), ms(17));
        assert_eq!(g.refresh(43, 6500.0 + 16.666667 * 3.0), 1, "two refreshes since the last update: one frame");
        assert_eq!(g.rdt_of(6500.0 + 16.666667 * 3.0, 1, 1), ms(33)); // (the whole gap, 6517 -> 6550)
        assert!(g.frame(&mut out, 0.0));
        // ?stills: the first update runs the title frames the frozen page ran since the clock started: one fewer than the browser's
        // (its startup takes the first), the first with the second browser frame's dt
        let mut st = Game::new(data(), inputs());
        st.title_catch_up = true;
        assert_eq!(st.refresh(15, 250.0), 14);
        assert_eq!((st.rdt_of(250.0, 1, 14), st.rdt_of(250.0, 2, 14)), (ms(16), ms(17))); // (16.67 -> 17, 33.33 -> 33, 50 ms)
        assert_eq!(st.clock.elapsed(), ms(33)); // (ELAPSED-TIME from pf_init, the startup's frame at 17 ms)
        assert_eq!(st.refresh(16, 266.67), 1);
        g.queue_cmd(2005);
        assert!(g.frame(&mut out, ms(17)));
        assert!(g.m.cmds.is_empty() && g.pending.is_empty() && g.m.flow != duel_sim::components::Flow::Title, "2005 applied at the next frame");
    }

    /// M5 final review I1: the page without `?log` prints every LOG-MSG line a sim writer puts in `m.log` (main.rs drains it after each
    /// frame), as the frozen page prints every LOG-MSG line (engine/lisp/package.lisp LOG-MSG: muted only in a rollout); only CLOG's
    /// combat lines and HASH-LOG's 600-tick hash stay behind `?log`. 2650 writes `*red-threshold*` 0.5 (START-MATCH's DEBUG-KNOBS-LINE
    /// names it), 2005 starts a match and turns the combat log on (DEBUG-COMMAND), 2107 is a hash line on demand.
    #[test]
    fn log_msg_lines_reach_the_page_without_the_log_flag() {
        let mut g = Game::new(data(), inputs());
        assert!(!g.log, "the default page");
        let mut out = FrameOut::default();
        let mut lines = Vec::new();
        g.queue_cmd(2650);
        g.queue_cmd(2005);
        for f in 0..240 {
            if f == 200 {
                g.queue_cmd(2107);
            }
            assert!(g.frame(&mut out, if f == 0 { 0.0 } else { 1.0 / 60.0 }), "{:?}", g.stopped);
            lines.append(&mut g.m.log); // (main.rs's drain)
        }
        let knobs: Vec<_> = lines.iter().filter(|l| l.starts_with("duel match knobs:")).collect();
        assert_eq!(knobs.len(), 1, "{lines:?}");
        assert!(knobs[0].starts_with("duel match knobs: *RED-THRESHOLD* 0.5 (written "), "{}", knobs[0]);
        assert_eq!(lines.iter().filter(|l| l.starts_with("duel hash t=")).count(), 1, "2107's line alone: {lines:?}");
        assert!(!lines.iter().any(|l| l.starts_with('[')), "no combat line without ?log: {lines:?}");
    }

    /// Review I3: a stall is one frame whose dt RUN-FRAME clamps to 0.1 s, and RUN-FIXED-STEPS runs at most 6 steps of it (engine/lisp/
    /// time.lisp: the rest of the backlog is dropped), through `rdt_of` as the page calls it: after a 200 ms and a 2 s gap the same
    /// steps as the Lisp's, where the grid driver ran 12 and 36. (6 from any accumulator left, checked on time.lisp's RUN-FIXED-STEPS
    /// in the host ECL: rdt 0.1 over residues 0..STEP.)
    #[test]
    fn a_stall_is_one_clamped_frame() {
        // RUN-FIXED-STEPS over single floats, from the accumulator ACC: (incf acc rdt), a step per whole +STEP+ up to 6, then a backlog
        // of a step or more is dropped
        let lisp_steps = |mut acc: f32, rdt: f32| {
            acc += rdt;
            let mut n = 0;
            while acc >= duel_sim::time::STEP && n < 6 {
                acc -= duel_sim::time::STEP;
                n += 1;
            }
            n
        };
        let mut g = Game::new(data(), inputs());
        let mut out = FrameOut::default();
        g.queue_cmd(2005);
        let (mut vt, mut raf) = (1000.0f64, 0u64);
        let mut frame = |g: &mut Game, gap: f64| {
            vt += gap;
            raf += 1;
            assert_eq!(g.refresh(raf, vt), 1);
            let (rdt, acc, t0) = (g.rdt_of(vt, 1, 1), g.m.time.step_acc, g.m.time.tick);
            assert!(g.frame(&mut out, rdt), "{:?}", g.stopped);
            (rdt, acc, g.m.time.tick - t0)
        };
        for _ in 0..600 {
            frame(&mut g, 16.666667); // (into the fight: the intro's 300 frames, then the battle)
        }
        assert!(duel_sim::flow::sim_running_p(&g.m) && !g.m.turbo);
        for (gap, lisp) in [(200.0, 6), (2000.0, 6)] {
            let (rdt, acc, steps) = frame(&mut g, gap);
            assert_eq!(rdt, 0.1, "a {gap} ms gap: RUN-FRAME's clamp");
            assert_eq!((steps, lisp_steps(acc, rdt)), (lisp, lisp), "a {gap} ms gap from step_acc {acc}");
            let (_, _, after) = frame(&mut g, 16.666667);
            assert!(after <= 2, "the frame after the stall plays on at 60 Hz");
        }
    }

    /// M3A_NOTES §11's re-review minor: under `?stills` a command that arrived before the renderer was ready applies in the title frame
    /// of its arrival (the first one past it, as main.c's queue hands it to the next RUN-FRAME), not in the catch-up's first frame. The
    /// catch-up's frames stand a browser frame apart, the last at the update's page time.
    #[test]
    fn an_early_command_applies_at_its_arrival_frame() {
        use duel_sim::components::Flow;
        let mut g = Game::new(data(), inputs());
        g.title_catch_up = true;
        let mut out = FrameOut::default();
        g.queue_cmd_at(2005, 100.0); // (run.mjs held the clock at browser frame 6, 100 ms, and sent it)
        let (raf, now) = (15u64, 250.0);
        let n = g.refresh(raf, now);
        let step = now / raf as f64;
        let want = (1..=n).find(|&i| now - (n - i) as f64 * step > 100.0 + step / 2.0).unwrap();
        let mut at = None;
        for i in 1..=n {
            let rdt = g.rdt_of(now, i, n);
            assert!(g.frame(&mut out, rdt));
            if at.is_none() && g.m.flow != Flow::Title {
                at = Some(i);
            }
        }
        assert_eq!(at, Some(want), "2005 at its arrival frame (of {n})");
        assert!(want > 1 && g.pending.is_empty());
    }

    /// Review F3: an Enter pressed while the page loads (no frame runs) is dropped, so the first frame plays the intro.
    #[test]
    fn a_press_during_the_load_is_dropped() {
        let mut g = Game::new(data(), inputs());
        let mut out = FrameOut::default();
        g.start = Some(Start::default());
        g.key(sc::RETURN, true);
        g.drop_presses();
        for _ in 0..3 {
            g.frame(&mut out, 1.0 / 60.0);
        }
        assert!(g.m.flow == duel_sim::components::Flow::Intro && g.m.cine.is_some(), "the intro plays");
    }

    /// The dev shortcut's start, then the screens on the keyboard: Enter skips the intro, Esc pauses and resumes (the frames between
    /// run no step), and at RESULTS Enter after 2.5 s plays the same match again with a new seed (REMATCH, row 0).
    #[test]
    fn start_screens_and_rematch() {
        use duel_sim::components::Flow;
        let mut g = Game::new(data(), inputs());
        let mut out = FrameOut::default();
        g.start = Some(Start::default());
        g.kb.deck.keys.now_ms = 123456.7;
        assert!(g.frame(&mut out, 1.0 / 60.0));
        assert_eq!((g.m.mode, g.m.picks, g.m.difficulty, g.m.match_seed), (duel_sim::state::Mode::VsCpu, [Character::Kenpachi, Character::Ichigo], Difficulty::Normal, 23456));
        assert!(g.m.fighter.get(g.m.p1).unwrap().brain.is_none() && g.m.fighter.get(g.m.p2).unwrap().brain.is_some());
        assert_eq!(g.m.flow, Flow::Intro);
        let tap = |g: &mut Game, k: u16, out: &mut FrameOut| {
            g.key(k, true);
            g.frame(out, 1.0 / 60.0);
            g.key(k, false);
        };
        tap(&mut g, sc::RETURN, &mut out);
        for _ in 0..3 {
            g.frame(&mut out, 1.0 / 60.0);
        }
        assert_eq!(g.m.flow, Flow::Battle);
        tap(&mut g, sc::ESCAPE, &mut out);
        let t = g.m.match_tick;
        assert!(g.m.paused);
        g.frame(&mut out, 1.0 / 60.0);
        assert_eq!(g.m.match_tick, t);
        assert!(!out.hb.is_empty(), "the pause drawn");
        tap(&mut g, sc::ESCAPE, &mut out);
        assert!(!g.m.paused);
        // at RESULTS (forced here), Enter after 2.5 s plays the same match again with a new seed
        g.m.flow = Flow::Results;
        g.m.ft = 3.0;
        g.kb.deck.keys.now_ms = 500.0;
        tap(&mut g, sc::RETURN, &mut out);
        assert_eq!((g.m.flow, g.m.match_seed, g.m.picks), (Flow::Intro, 500, [Character::Kenpachi, Character::Ichigo]));
    }
}
