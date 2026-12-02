//! port: duel/lisp/flow.lisp's screens — FLOW-SCREENS and its helpers (MENU-NAV, CYCLE, SELECT-UPDATE, CONTROLS-UPDATE, PAUSE-KEYS /
//! PAUSE-DO, SETTINGS-STEP), WEBUI-COMMAND (webui.lisp: the Lisp menus' pointer commands) and the SETTINGS / CONTROLS writes they make
//! (onehand.lisp SET-SETTING / SAVE-BINDINGS). `flow::flow_update` runs them in FLOW-SCREENS' slot (ruling R30's hook), on the frame's
//! presses (`ScreenInput`); never in a rollout. Their sounds and LOG-MSG lines go out as looks (`LookEvent::Sfx`, `LookEvent::Log`).
//! Every mode on MODE plays (PRACTICE since M5 Task 6: its pause rows write `Match.practice` through practice.rs), every fighter on
//! SELECT too (Hisagi since M4a Task 10, Yamamoto since M4b Task 8).
use crate::components::{Character, Difficulty, Flow};
use crate::control::Dev;
use crate::cpu::Search;
use crate::flow::{go_title, set_flow, spawn_pair, start_match};
use crate::look::LookEvent;
use crate::practice::{self, LabelBuf, Opt};
use crate::state::{Match, Mode, Winner};
use std::fmt;

mod select;
mod set;
use select::select_update;
use set::{controls_update, settings_screen};
pub use set::{setting_opts, settings_shown};
use crate::settings::set_setting;

/// SDL scancodes of the keys the screens read (platform.lisp `*scancodes*`; `scancodes_are_the_tables` pins them).
pub mod sc {
    pub const W: u16 = 26;
    pub const S: u16 = 22;
    pub const A: u16 = 4;
    pub const D: u16 = 7;
    pub const J: u16 = 13;
    pub const K: u16 = 14;
    pub const UP: u16 = 82;
    pub const DOWN: u16 = 81;
    pub const LEFT: u16 = 80;
    pub const RIGHT: u16 = 79;
    pub const RETURN: u16 = 40;
    pub const ESCAPE: u16 = 41;
    pub const SPACE: u16 = 44;
    pub const KP1: u16 = 89;
    pub const KP2: u16 = 90;
    pub const KP_ENTER: u16 = 88;
}

/// SDL gamepad buttons the screens read (the draw key's `pad_map`).
pub mod pad {
    pub const A: u8 = 0;
    pub const B: u8 = 1;
    pub const START: u8 = 6;
    pub const DPAD_UP: u8 = 11;
    pub const DPAD_DOWN: u8 = 12;
    pub const DPAD_LEFT: u8 = 13;
    pub const DPAD_RIGHT: u8 = 14;
}

/// This frame's devices as the menus read them: the Lisp's KEY-PRESSED / PAD-PRESSED (gone down this frame; the same answer however
/// often asked within a frame), the browser's back (`*back-press*`), a tap ended (TAP-P), the window's focus lost (FOCUS-LOST-P), the
/// deck's pause chip (TOUCH-PAUSE-P), the window's shape (PORTRAIT-P) and the page clock NEW-SEED reads (NOW-MS). Every method defaults
/// to "nothing": the headless tools press nothing. The keyboard implements it (duel-app, duel-tools draw); touch and pads in Tasks 7 / 8.
pub trait ScreenInput {
    fn key_pressed(&self, _sc: u16) -> bool {
        false
    }
    /// PAD-PRESSED of button B on pad I.
    fn pad_pressed(&self, _b: u8, _i: usize) -> bool {
        false
    }
    fn back_press(&self) -> bool {
        false
    }
    fn tap(&self) -> bool {
        false
    }
    fn focus_lost(&self) -> bool {
        false
    }
    fn touch_pause(&self) -> bool {
        false
    }
    fn portrait(&self) -> bool {
        false
    }
    fn now_ms(&self) -> f64 {
        0.0
    }
}

/// The screens' state (flow.lisp's defvars that only the screens and the menus read): `*menu*`, `*select-phase*`, `*bind-col*`,
/// `*capture*`, this frame's pointer presses `*ui-press*` (bits: 1 up 2 down 4 left 8 right 16 confirm 32 back; cleared at FLOW-UPDATE's
/// end) and the pause rows' serial (`*pause-dirty*`: PAUSE-DO bumps it; webhud's sync writes the rows again when it moved).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Screens {
    pub menu: i64,
    pub select_phase: i64,
    pub bind_col: i64,
    pub capture: bool,
    pub ui_press: u8,
    pub pause_rows: u32,
}

/// FLOW-UPDATE's WEBUI-COMMANDS / WEBHUD-COMMANDS input: the look side's pointer commands this frame (`LookSink::ui_commands`), as
/// (CMD, ARG): the menus' (webui.lisp's queue, already drained by its rule) and the pause rows' (LHUD-PAUSE-POINTER).
#[derive(Clone, Copy, Debug, Default)]
pub struct UiCmds {
    pub menu: [(i64, i64); 8],
    pub n_menu: usize,
    pub pause: [(i64, i64); 5],
    pub n_pause: usize,
}

/// A LOG-MSG line of the screens and the flow (the page prints it: `Display`); plain data so the sim formats nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Msg {
    /// SET-FLOW's `duel -> STATE`.
    Flow(Flow),
    /// START-MATCH's `duel match seed N MODE P1 vs P2 DIFF`.
    MatchSeed { seed: i64, mode: Mode, p1: Character, p2: Character, dif: Difficulty },
    /// GO-RESULTS' `duel -> RESULTS winner …`.
    Results { winner: Option<Winner>, k1: i64, k2: i64, ticks: i64 },
    /// SET-SETTING's `duel setting KEY OPTION` (the row's keyword and option label, tuning.json's).
    Setting { key: &'static str, opt: &'static str },
    /// TOGGLE-CAM's `duel camera CAMERA  BEHIND|SIDE`.
    Camera { behind: bool },
    /// CONTROLS' `duel bind P1 QUICK KEY K`.
    Bind { side: usize, action: &'static str, dev: Dev, name: &'static str },
    BindReset,
    /// OPEN-MANUAL's `duel manual` (the page opens manual.html: page set 1).
    Manual,
    /// ONEHAND-INIT's `duel page: coarse T|NIL hand LEFT|RIGHT settings (I …)` (`*setting-ix*` as loaded).
    Page { coarse: bool, left: bool, ix: [u8; crate::state::SETTINGS_N] },
    /// FQ-RESET-ALL's `duel fq reset`.
    FqReset,
    /// GATE-UPDATE's rows (gate.lisp: the gate row, the evo line, the cups / Ichigo / Hisagi lines, the per-pairing summary), formatted
    /// once a match into `Match.pacing` (gate.rs `PacingCell::line`): every printer prints line I through `Msg::text`.
    GateLine(u16),
    /// fq-online.lisp FQ-TABLE's `duel fq load ME VS page|fresh matches M checksum C` (a cell made: from the page or fresh).
    FqLoad { me: i64, vs: i64, page: bool, matches: i64, checksum: i64 },
    /// PRACTICE's lines (practice.rs, M5 Task 2).
    Practice(crate::practice::PMsg),
    /// masher.lisp MASHER-APPLY!'s `duel masher P1|P2` (the side, M5 Task 3).
    Masher(usize),
    /// debug.lisp DEBUG-COMMAND's `debug cmd C` (logged before the command runs).
    DebugCmd(i64),
    /// debug.lisp FRAME-PROBE-LINE (debug 2700 with the probe on): the window W x H and its CSS size, `*band*` [2] [3], the probe's
    /// samples, P1 in, P2 in, both in, and the text floor `(ceiling (* 11 (pixel-density)) 7)`. (`*text-min*` is always 1000 / NIL
    /// here: only debug-hud's words note a glyph size, and the port draws none of them.)
    FrameLine { w: u32, h: u32, css: [i64; 2], band: [f32; 2], counts: [i64; 4], floor: i64 },
    /// debug.lisp PORTRAIT-TEST 0's `duel frame boxes (css)` line: each fighter's FIGHTER-SCREEN-BOX over the density (zeros when a
    /// corner is behind the camera), the camera's FOV in degrees and lens shift, `*cam-eye*`, `*cam-at*`.
    FrameBoxes { boxes: [[f32; 4]; 2], fov: f32, shift: f32, eye: [f32; 3], at: [f32; 3] },
    /// debug.lisp PORTRAIT-TEST 4's `portrait consing` line. The port's calls allocate nothing, so its bytes are 0 (ECL's boxing made
    /// the frozen page's 312 / 808 B: DIVERGENCES §2).
    PortraitConsing,
}

impl Msg {
    /// The line the page prints: `Display`'s, but a `GateLine`'s, which is the match's (`Match.pacing`, formatted at GATE-UPDATE).
    /// Every printer of the messages goes through this (the page, `duel-tools draw --log`, the tests).
    pub fn text(&self, m: &Match) -> String {
        match *self {
            Msg::GateLine(i) => m.pacing.line(i),
            _ => self.to_string(),
        }
    }
}

fn mode_name(m: Mode) -> &'static str {
    match m {
        Mode::VsCpu => "VS-CPU",
        Mode::Practice => "PRACTICE",
        Mode::VsPlayer => "VS-PLAYER",
        Mode::CpuCpu => "CPU-CPU",
    }
}

impl fmt::Display for Msg {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            Msg::Flow(s) => write!(f, "duel -> {s}"),
            Msg::MatchSeed { seed, mode, p1, p2, dif } => write!(f, "duel match seed {seed} {} {p1} vs {p2} {dif}", mode_name(mode)),
            Msg::Results { winner, k1, k2, ticks } => {
                let w = match winner {
                    Some(Winner::Side(0)) => "P1",
                    Some(Winner::Side(_)) => "P2",
                    _ => "DRAW",
                };
                write!(f, "duel -> RESULTS winner {w} konpaku {k1}-{k2} ticks {ticks} secs {}", crate::cl::fmt_fixed_f32(ticks as f32 / 60.0, 1))
            }
            Msg::Setting { key, opt } => write!(f, "duel setting {} {opt}", key.to_ascii_uppercase()),
            Msg::Camera { behind } => write!(f, "duel camera {}", camera_label(behind)),
            Msg::Bind { side, action, dev, name } => {
                let d = if dev == Dev::Key { "KEY" } else { "PAD" };
                write!(f, "duel bind P{} {} {d} {}", side + 1, action.to_ascii_uppercase(), name.to_ascii_uppercase())
            }
            Msg::BindReset => f.write_str("duel bind reset"),
            Msg::Manual => f.write_str("duel manual"),
            Msg::FqReset => f.write_str("duel fq reset"),
            Msg::GateLine(i) => write!(f, "duel gate line {i}"), // (its text is the match's: print through `Msg::text`)
            Msg::FqLoad { me, vs, page, matches, checksum } => {
                write!(f, "duel fq load {me} {vs} {} matches {matches} checksum {checksum}", if page { "page" } else { "fresh" })
            }
            Msg::Page { coarse, left, ix } => {
                write!(f, "duel page: coarse {} hand {} settings (", if coarse { "T" } else { "NIL" }, if left { "LEFT" } else { "RIGHT" })?;
                for (k, v) in ix.iter().enumerate() {
                    write!(f, "{}{v}", if k > 0 { " " } else { "" })?;
                }
                f.write_str(")")
            }
            Msg::Practice(p) => p.fmt(f),
            Msg::Masher(side) => write!(f, "duel masher P{}", side + 1),
            Msg::DebugCmd(c) => write!(f, "debug cmd {c}"),
            Msg::FrameLine { w, h, css, band, counts: [n, a, b, ab], floor } => {
                let fx = crate::cl::fmt_fixed_f32;
                let pct = (100.0 * ab as f32) / n.max(1) as f32; // ((/ (* 100.0 both) (max 1 samples)))
                write!(
                    f,
                    "duel frame {w}x{h} (css {}x{}) band {}-{}: p1 {a}/{n} p2 {b}/{n} both {ab}/{n} ({} %); text min 1000 px in NIL, floor {floor} px",
                    css[0], css[1], fx(band[0], 3), fx(band[1], 3), fx(pct, 1)
                )
            }
            Msg::FrameBoxes { boxes, fov, shift, eye, at } => {
                let j = |v: &[f32], d: u32| v.iter().map(|&x| crate::cl::fmt_fixed_f32(x, d)).collect::<Vec<_>>().join(" ");
                write!(
                    f,
                    "duel frame boxes (css): p1 {} p2 {} fov {} shift {} eye {} at {}",
                    j(&boxes[0], 0), j(&boxes[1], 0), crate::cl::fmt_fixed_f32(fov, 1), crate::cl::fmt_fixed_f32(shift, 3), j(&eye, 2), j(&at, 2)
                )
            }
            Msg::PortraitConsing => f.write_str("portrait consing: 100 x camera 0 B, 100 x dolly 0 B"),
        }
    }
}

pub(crate) fn log(m: &mut Match, msg: Msg) {
    m.look(LookEvent::Log(msg));
}

/// port: PLAY-SFX (a menu sound: the look side plays it).
pub(super) fn sfx(m: &mut Match, key: &'static str) {
    m.look(LookEvent::Sfx(key));
}

/// port: flow.lisp CAMERA-LABEL.
pub fn camera_label(behind: bool) -> &'static str {
    if behind { "CAMERA  BEHIND" } else { "CAMERA  SIDE" }
}

/// port: flow.lisp VS-CPU-P.
pub fn vs_cpu_p(m: &Match) -> bool {
    matches!(m.mode, Mode::VsCpu | Mode::Practice)
}

// ---------------------------------------------------------------- the presses (flow.lisp's predicates)

pub(super) fn any_pad(i: &dyn ScreenInput, b: u8) -> bool {
    (0..4).any(|k| i.pad_pressed(b, k))
}
pub(super) fn ui(m: &Match, bit: u8) -> bool {
    m.scr.ui_press & bit != 0
}
pub(super) fn up_p(m: &Match, i: &dyn ScreenInput) -> bool {
    i.key_pressed(sc::W) || i.key_pressed(sc::UP) || any_pad(i, pad::DPAD_UP) || ui(m, 1)
}
pub(super) fn down_p(m: &Match, i: &dyn ScreenInput) -> bool {
    i.key_pressed(sc::S) || i.key_pressed(sc::DOWN) || any_pad(i, pad::DPAD_DOWN) || ui(m, 2)
}
pub(super) fn left_p(m: &Match, i: &dyn ScreenInput) -> bool {
    i.key_pressed(sc::A) || i.key_pressed(sc::LEFT) || any_pad(i, pad::DPAD_LEFT) || ui(m, 4)
}
pub(super) fn right_p(m: &Match, i: &dyn ScreenInput) -> bool {
    i.key_pressed(sc::D) || i.key_pressed(sc::RIGHT) || any_pad(i, pad::DPAD_RIGHT) || ui(m, 8)
}
pub(super) fn confirm_p(m: &Match, i: &dyn ScreenInput) -> bool {
    [sc::RETURN, sc::J, sc::KP1, sc::KP_ENTER].iter().any(|&k| i.key_pressed(k)) || any_pad(i, pad::A) || ui(m, 16)
}
pub(super) fn back_p(m: &Match, i: &dyn ScreenInput) -> bool {
    [sc::ESCAPE, sc::K, sc::KP2].iter().any(|&k| i.key_pressed(k)) || any_pad(i, pad::B) || i.back_press() || ui(m, 32)
}
fn pause_p(i: &dyn ScreenInput) -> bool {
    i.key_pressed(sc::ESCAPE) || any_pad(i, pad::START) || i.back_press()
}
/// OPTION-DIR: left / right this frame.
pub(super) fn option_dir(m: &Match, i: &dyn ScreenInput) -> Option<i64> {
    if left_p(m, i) {
        Some(-1)
    } else if right_p(m, i) {
        Some(1)
    } else {
        None
    }
}

/// port: MENU-NAV — up / down move the cursor over N items; the index on confirm.
pub(super) fn menu_nav(m: &mut Match, i: &dyn ScreenInput, n: i64) -> Option<i64> {
    if up_p(m, i) {
        m.scr.menu = (m.scr.menu - 1).rem_euclid(n);
        sfx(m, "select");
    }
    if down_p(m, i) {
        m.scr.menu = (m.scr.menu + 1).rem_euclid(n);
        sfx(m, "select");
    }
    confirm_p(m, i).then(|| {
        sfx(m, "confirm");
        m.scr.menu
    })
}

/// port: CYCLE — the element DIR places after ITEM in LIST (a wrap); ITEM not in LIST: the first.
pub(super) fn cycle<T: Copy + PartialEq>(item: T, list: &[T], dir: i64) -> T {
    let p = list.iter().position(|&x| x == item).map_or(if dir > 0 { -1 } else { 0 }, |p| p as i64);
    list[(p + dir).rem_euclid(list.len() as i64) as usize]
}

/// port: kit.lisp PLAYABLE-ROSTER — `*roster*` (the enum's order) without `*retired*`, into OUT; its length.
pub fn playable_roster(m: &Match, out: &mut [Character; 8]) -> usize {
    let mut n = 0;
    for &c in Character::ALL {
        if !m.knobs.retired.has(c.name()) {
            out[n] = c;
            n += 1;
        }
    }
    n
}

// ---------------------------------------------------------------- the screens' moves (flow.lisp)

/// port: GO-MODE — the MODE screen, the cursor on ROW.
pub fn go_mode(m: &mut Match, row: i64) {
    set_flow(m, Flow::Mode);
    m.scr.menu = row;
}

/// port: GO-SELECT.
pub fn go_select(m: &mut Match) {
    m.paused = false;
    m.scr.select_phase = 0;
    crate::cine::abort_cine(m);
    select_respawn(m);
    m.look(LookEvent::Music { track: "music-title", fade: 0.3 }); // look: (play-music :music-title) (FADE's default)
    set_flow(m, Flow::Select);
}

/// port: SELECT-RESPAWN — the plaza again with the picks.
pub fn select_respawn(m: &mut Match) {
    spawn_pair(m, false, false);
    for e in [m.p1, m.p2] {
        m.fighter.get_mut(e).unwrap().state = crate::components::State::Intro;
    }
}

/// port: NEW-SEED — a match seed from the page clock: `(mod (floor (now-ms)) 100000)`.
pub(super) fn new_seed(m: &mut Match, i: &dyn ScreenInput) {
    m.match_seed = (i.now_ms().floor() as i64).rem_euclid(100000);
}

/// port: MODE-ROW over `*mode-rows*`' keys (tuning.json).
fn mode_rows(m: &Match) -> &'static [duel_data::tuning::Value] {
    m.data.tuning["*MODE-ROWS*"].as_array().expect("*mode-rows*")
}
pub(super) fn mode_row(m: &Match, key: &str) -> i64 {
    mode_rows(m).iter().position(|r| r[0].as_str() == Some(key)).expect("a MODE row") as i64
}

/// port: flow.lisp SET-CAM-BEHIND — humans steer by the behind view only in VS CPU / PRACTICE, always behind one-handed.
pub fn set_cam_behind(m: &mut Match, on: bool) {
    m.view_behind = (on || m.settings.one_hand) && vs_cpu_p(m);
    m.look(LookEvent::CamCut); // look: (setf *cam-cut* t)
}

/// port: TOGGLE-CAM — the CAMERA option flips (saved as the setting).
pub(crate) fn toggle_cam(m: &mut Match, s: &mut Search) {
    let pos = m.data.tuning["*SETTINGS*"].as_array().unwrap().iter().position(|r| r[0] == "camera").expect("CAMERA");
    let to = if m.settings.cam_behind() { 1 } else { 0 };
    set_setting(m, s, pos, to);
    log(m, Msg::Camera { behind: m.settings.cam_behind() });
}

/// port: ONE-HAND-EFFECTIVE-P.
fn one_hand_effective_p(m: &Match, i: &dyn ScreenInput) -> bool {
    crate::control::one_hand_on_p(m.settings.ix[0], m.settings.coarse, i.portrait())
}

/// port: PAUSE-KEYS' rows: PRACTICE's RESET POSITION and its ten option rows (`practice::Opt`) besides the rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PauseKey {
    Resume,
    Restart,
    Reset,
    Opt(Opt),
    Select,
    Title,
    Camera,
}
/// The most pause rows: PRACTICE's 14 and two-handed CAMERA.
pub const PAUSE_MAX: usize = 15;
/// port: PAUSE-KEYS — the pause menu's rows into OUT, their count: PRACTICE's options replace RESTART; VS CPU / PRACTICE with two hands
/// add the CAMERA toggle.
pub fn pause_keys(m: &Match, out: &mut [PauseKey; PAUSE_MAX]) -> usize {
    let mut n = 0;
    let mut push = |k| {
        out[n] = k;
        n += 1;
    };
    push(PauseKey::Resume);
    if m.mode == Mode::Practice {
        push(PauseKey::Reset);
        Opt::ALL.into_iter().for_each(|o| push(PauseKey::Opt(o)));
    } else {
        push(PauseKey::Restart);
    }
    push(PauseKey::Select);
    push(PauseKey::Title);
    if vs_cpu_p(m) && !m.settings.one_hand {
        push(PauseKey::Camera);
    }
    n
}
/// port: PAUSE-LABEL — row K's label: a fixed string, or an option row's written into BUF (no allocation).
pub fn pause_label<'a>(m: &Match, k: PauseKey, buf: &'a mut LabelBuf) -> &'a str {
    match k {
        PauseKey::Resume => "RESUME",
        PauseKey::Restart => "RESTART",
        PauseKey::Reset => "RESET POSITION",
        PauseKey::Select => "CHARACTER SELECT",
        PauseKey::Title => "TITLE",
        PauseKey::Camera => camera_label(m.settings.cam_behind()),
        PauseKey::Opt(o) => {
            practice::option_label(m, o, buf);
            buf.as_str()
        }
    }
}
/// port: PAUSE-DO — row K chosen (DIR 1) or an option row moved by left / right (DIR -1 / 1); the rows written again (`*pause-dirty*`).
/// An option row's `duel practice <label>` line is `practice::option_do`'s.
fn pause_do(m: &mut Match, s: &mut Search, k: PauseKey, dir: i64) {
    match k {
        PauseKey::Resume => m.paused = false,
        PauseKey::Restart => start_match(m, s),
        PauseKey::Select => go_select(m),
        PauseKey::Title => go_title(m),
        PauseKey::Camera => toggle_cam(m, s),
        PauseKey::Reset => practice::reset(m),
        PauseKey::Opt(o) => practice::option_do(m, o, dir),
    }
    m.scr.pause_rows = m.scr.pause_rows.wrapping_add(1);
}

// ---------------------------------------------------------------- the pointer's commands (webui.lisp)

/// port: webui.lisp UI-PRESS-CMD — 1 the cursor to ARG, 2 confirm, 4 left, 5 right. True when CMD was one of them.
fn ui_press_cmd(m: &mut Match, cmd: i64, arg: i64) -> bool {
    match cmd {
        1 => m.scr.menu = arg,
        2 => m.scr.ui_press |= 16,
        4 => m.scr.ui_press |= 4,
        5 => m.scr.ui_press |= 8,
        _ => return false,
    }
    true
}

/// port: webui.lisp WEBUI-COMMAND — one pointer command of the menus, on this screen: also 3 back, 6 SELECT's pick (roster index
/// ARG), 7 a SETTINGS row's option (10 row + option), 8 CONTROLS' column.
fn webui_command(m: &mut Match, s: &mut Search, cmd: i64, arg: i64) {
    if ui_press_cmd(m, cmd, arg) {
        return;
    }
    match cmd {
        3 => m.scr.ui_press |= 32,
        6 => {
            let mut pr = [Character::Kenpachi; 8];
            let n = playable_roster(m, &mut pr);
            let side = m.scr.select_phase.min(1) as usize;
            if let Some(&c) = Character::ALL.get(arg as usize)
                && m.scr.select_phase < 2
                && pr[..n].contains(&c)
                && c != m.picks[side]
            {
                m.picks[side] = c;
                sfx(m, "select");
                select_respawn(m);
            }
        }
        7 => {
            let (r, o) = (arg.div_euclid(10) as usize, arg.rem_euclid(10) as usize);
            let mut shown = [0; crate::state::SETTINGS_N];
            let n = settings_shown(m, &mut shown);
            if r < n && o < setting_opts(m, shown[r]).len() {
                m.scr.menu = r as i64;
                sfx(m, "select");
                set_setting(m, s, shown[r], o);
            }
        }
        8 if arg < 4 && !m.scr.capture => {
            m.scr.bind_col = arg;
            sfx(m, "select");
        }
        _ => {}
    }
}

/// FLOW-UPDATE's WEBUI-COMMANDS and WEBHUD-COMMANDS: the look side's commands applied (a pause command only while the pause is up:
/// WEBHUD-PAUSE-CMD).
pub fn ui_commands(m: &mut Match, s: &mut Search, c: &UiCmds) {
    for &(cmd, arg) in &c.menu[..c.n_menu] {
        webui_command(m, s, cmd, arg);
    }
    for &(cmd, arg) in &c.pause[..c.n_pause] {
        if m.paused && m.flow == Flow::Battle {
            ui_press_cmd(m, cmd, arg);
        }
    }
}

// ---------------------------------------------------------------- the screens (FLOW-SCREENS)

/// port: FLOW-SCREENS — FLOW-UPDATE's screen by screen part.
pub fn flow_screens(m: &mut Match, s: &mut Search, i: &dyn ScreenInput) {
    match m.flow {
        Flow::Title => {
            if m.ft > 0.3 && (confirm_p(m, i) || i.key_pressed(sc::SPACE) || any_pad(i, pad::START)) {
                sfx(m, "confirm");
                go_mode(m, 0);
            }
        }
        Flow::Mode => mode_screen(m, i),
        Flow::Settings => settings_screen(m, s, i),
        Flow::Controls => {
            if m.settings.coarse || i.portrait() {
                // (ONE-HAND-OFFERED-P: a phone's gestures page)
                if back_p(m, i) || confirm_p(m, i) {
                    sfx(m, "back");
                    go_mode(m, mode_row(m, "controls"));
                }
            } else {
                controls_update(m, s, i);
            }
        }
        Flow::Select => select_update(m, s, i),
        Flow::Intro | Flow::Finish => {
            if m.cine.is_some() && (pause_p(i) || confirm_p(m, i) || i.tap()) {
                crate::cine::skip_cine(m);
            }
        }
        Flow::Battle => battle_screen(m, s, i),
        Flow::Results => {
            if m.ft > 2.5 {
                match menu_nav(m, i, 3) {
                    Some(0) => {
                        new_seed(m, i);
                        start_match(m, s);
                    }
                    Some(1) => go_select(m),
                    Some(2) => go_title(m),
                    _ => {}
                }
            }
        }
    }
}

fn mode_screen(m: &mut Match, i: &dyn ScreenInput) {
    let rows = mode_rows(m);
    if let Some(r) = menu_nav(m, i, rows.len() as i64) {
        let key = rows[r as usize][0].as_str().expect("a mode key");
        let mode = match key {
            "vs-cpu" => Some(Mode::VsCpu),
            "practice" => Some(Mode::Practice),
            "vs-player" => Some(Mode::VsPlayer),
            "cpu-cpu" => Some(Mode::CpuCpu),
            _ => None,
        };
        match (mode, key) {
            (Some(k), _) => {
                m.mode = k;
                m.settings.one_hand = matches!(k, Mode::VsCpu | Mode::Practice) && one_hand_effective_p(m, i);
                go_select(m);
            }
            (None, "settings") => set_flow(m, Flow::Settings),
            (None, "controls") => set_flow(m, Flow::Controls),
            (None, _) => log(m, Msg::Manual), // OPEN-MANUAL (the page's page set 1: manual.html)
        }
    }
    if back_p(m, i) {
        sfx(m, "back");
        go_title(m);
    }
}

fn battle_screen(m: &mut Match, s: &mut Search, i: &dyn ScreenInput) {
    if m.paused {
        if pause_p(i) {
            m.paused = false;
        } else {
            let mut keys = [PauseKey::Resume; PAUSE_MAX];
            let n = pause_keys(m, &mut keys);
            let nav = menu_nav(m, i, n as i64);
            let d = option_dir(m, i);
            let k = usize::try_from(nav.unwrap_or(m.scr.menu)).ok().filter(|&r| r < n).map(|r| keys[r]); // ((nth (or i *menu*) keys))
            match (nav, k, d) {
                (Some(_), Some(k), _) => pause_do(m, s, k, 1),
                (None, Some(k @ (PauseKey::Camera | PauseKey::Opt(_))), Some(d)) => {
                    sfx(m, "select");
                    pause_do(m, s, k, d);
                }
                _ => {}
            }
        }
    } else if pause_p(i) || i.focus_lost() || i.touch_pause() || (m.settings.one_hand && !i.portrait()) {
        // battle cinematics can't be skipped: Start pauses them like play; ONE-HAND turned to landscape: ROTATE TO PORTRAIT
        m.paused = true;
        m.scr.menu = 0;
        sfx(m, "select");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::Bindings;

    #[test]
    fn scancodes_are_the_tables() {
        let m = crate::hashline::tests::new_match();
        for (k, v) in [("w", sc::W), ("s", sc::S), ("a", sc::A), ("d", sc::D), ("j", sc::J), ("k", sc::K), ("up", sc::UP), ("down", sc::DOWN),
            ("left", sc::LEFT), ("right", sc::RIGHT), ("return", sc::RETURN), ("escape", sc::ESCAPE), ("space", sc::SPACE), ("kp-1", sc::KP1),
            ("kp-2", sc::KP2), ("kp-enter", sc::KP_ENTER)]
        {
            assert_eq!(crate::control::scancode(m.data, k), v, "{k}");
        }
    }

    #[test]
    fn cycle_wraps_and_starts_outside() {
        assert_eq!(cycle(2, &[1, 2, 3], 1), 3);
        assert_eq!(cycle(3, &[1, 2, 3], 1), 1);
        assert_eq!(cycle(1, &[1, 2, 3], -1), 3);
        assert_eq!(cycle(9, &[1, 2, 3], 1), 1);
        assert_eq!(cycle(9, &[1, 2, 3], -1), 3);
    }

    #[test]
    fn rebind_swaps_over_both_keyboards() {
        let m = crate::hashline::tests::new_match();
        let mut b = Bindings::defaults(m.data);
        let d = b;
        let k = m.data.tuning["*BIND-KEYS*"].as_array().unwrap().iter().position(|v| v == "k").unwrap() as u8;
        let j = d.key[0][4];
        assert!(b.rebind(m.data, 0, 4, Dev::Key, k));
        assert_eq!((b.key[0][4], b.sc[0][4], b.code(&d, 0, 4, Dev::Key)), (k, sc::K, 11));
        // P2's up arrow onto P1's quick: P2's up takes K (P1's old one)
        let up = d.key[1][0];
        assert!(b.rebind(m.data, 0, 4, Dev::Key, up));
        assert_eq!((b.key[0][4], b.key[1][0]), (up, k));
        assert!(!b.rebind(m.data, 0, 4, Dev::Key, up));
        assert_ne!(j, k);
    }
}
