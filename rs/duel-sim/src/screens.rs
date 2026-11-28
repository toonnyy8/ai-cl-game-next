//! port: duel/lisp/flow.lisp's screens — FLOW-SCREENS and its helpers (MENU-NAV, CYCLE, SELECT-UPDATE, CONTROLS-UPDATE, PAUSE-KEYS /
//! PAUSE-DO, SETTINGS-STEP), WEBUI-COMMAND (webui.lisp: the Lisp menus' pointer commands) and the SETTINGS / CONTROLS writes they make
//! (onehand.lisp SET-SETTING / SAVE-BINDINGS). `flow::flow_update` runs them in FLOW-SCREENS' slot (ruling R30's hook), on the frame's
//! presses (`ScreenInput`); never in a rollout. Their sounds and LOG-MSG lines go out as looks (`LookEvent::Sfx`, `LookEvent::Log`).
//! Ruling M3b-R1: a pick of an unported fighter (Hisagi, Yamamoto: M4) or PRACTICE (M5) is refused (`:back`, a log line), never stopped.
use crate::components::{Character, Difficulty, Flow};
use crate::control::{Bindings, Dev, BIND_N};
use crate::cpu::Search;
use crate::flow::{go_title, set_flow, spawn_pair, start_match};
use crate::look::LookEvent;
use crate::state::{Match, Mode, Winner};
use std::fmt;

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
    /// FQ-RESET-ALL's `duel fq reset`.
    FqReset,
    /// Ruling M3b-R1: `duel: NAME is not ported yet (M4|M5)`.
    Refused { name: &'static str, milestone: &'static str },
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
                write!(f, "duel -> RESULTS winner {w} konpaku {k1}-{k2} ticks {ticks} secs {:.1}", ticks as f32 / 60.0)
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
            Msg::Refused { name, milestone } => write!(f, "duel: {name} is not ported yet ({milestone})"),
        }
    }
}

fn log(m: &mut Match, msg: Msg) {
    m.look(LookEvent::Log(msg));
}

/// port: PLAY-SFX (a menu sound: the look side plays it).
fn sfx(m: &mut Match, key: &'static str) {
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

/// Ruling M3b-R1: the fighters this port plays (the others are M4's).
pub fn ported(c: Character) -> bool {
    matches!(c, Character::Kenpachi | Character::Ichigo)
}

// ---------------------------------------------------------------- the presses (flow.lisp's predicates)

fn any_pad(i: &dyn ScreenInput, b: u8) -> bool {
    (0..4).any(|k| i.pad_pressed(b, k))
}
fn ui(m: &Match, bit: u8) -> bool {
    m.scr.ui_press & bit != 0
}
fn up_p(m: &Match, i: &dyn ScreenInput) -> bool {
    i.key_pressed(sc::W) || i.key_pressed(sc::UP) || any_pad(i, pad::DPAD_UP) || ui(m, 1)
}
fn down_p(m: &Match, i: &dyn ScreenInput) -> bool {
    i.key_pressed(sc::S) || i.key_pressed(sc::DOWN) || any_pad(i, pad::DPAD_DOWN) || ui(m, 2)
}
fn left_p(m: &Match, i: &dyn ScreenInput) -> bool {
    i.key_pressed(sc::A) || i.key_pressed(sc::LEFT) || any_pad(i, pad::DPAD_LEFT) || ui(m, 4)
}
fn right_p(m: &Match, i: &dyn ScreenInput) -> bool {
    i.key_pressed(sc::D) || i.key_pressed(sc::RIGHT) || any_pad(i, pad::DPAD_RIGHT) || ui(m, 8)
}
fn confirm_p(m: &Match, i: &dyn ScreenInput) -> bool {
    [sc::RETURN, sc::J, sc::KP1, sc::KP_ENTER].iter().any(|&k| i.key_pressed(k)) || any_pad(i, pad::A) || ui(m, 16)
}
fn back_p(m: &Match, i: &dyn ScreenInput) -> bool {
    [sc::ESCAPE, sc::K, sc::KP2].iter().any(|&k| i.key_pressed(k)) || any_pad(i, pad::B) || i.back_press() || ui(m, 32)
}
fn pause_p(i: &dyn ScreenInput) -> bool {
    i.key_pressed(sc::ESCAPE) || any_pad(i, pad::START) || i.back_press()
}
/// OPTION-DIR: left / right this frame.
fn option_dir(m: &Match, i: &dyn ScreenInput) -> Option<i64> {
    if left_p(m, i) {
        Some(-1)
    } else if right_p(m, i) {
        Some(1)
    } else {
        None
    }
}

/// port: MENU-NAV — up / down move the cursor over N items; the index on confirm.
fn menu_nav(m: &mut Match, i: &dyn ScreenInput, n: i64) -> Option<i64> {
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
fn cycle<T: Copy + PartialEq>(item: T, list: &[T], dir: i64) -> T {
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
    m.look(LookEvent::Music { track: "music-title", gain: 1.0 }); // look: (play-music :music-title)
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
fn new_seed(m: &mut Match, i: &dyn ScreenInput) {
    m.match_seed = (i.now_ms().floor() as i64).rem_euclid(100000);
}

/// port: MODE-ROW over `*mode-rows*`' keys (tuning.json).
fn mode_rows(m: &Match) -> &'static [duel_data::tuning::Value] {
    m.data.tuning["*MODE-ROWS*"].as_array().expect("*mode-rows*")
}
fn mode_row(m: &Match, key: &str) -> i64 {
    mode_rows(m).iter().position(|r| r[0].as_str() == Some(key)).expect("a MODE row") as i64
}

/// port: SETTINGS-SHOWN — the shown SETTINGS rows' places in `*settings*`, into OUT; their count.
pub fn settings_shown(m: &Match, out: &mut [usize; crate::state::SETTINGS_N]) -> usize {
    let t = &m.data.tuning;
    let hidden = t["*SETTINGS-HIDDEN*"].as_array().expect("*settings-hidden*");
    let mut n = 0;
    for (i, r) in t["*SETTINGS*"].as_array().expect("*settings*").iter().enumerate() {
        if !hidden.contains(&r[0]) {
            out[n] = i;
            n += 1;
        }
    }
    n
}

/// SETTINGS row POS's option labels (`*settings*`' third column).
pub fn setting_opts(m: &Match, pos: usize) -> &'static [duel_data::tuning::Value] {
    m.data.tuning["*SETTINGS*"][pos][2].as_array().expect("a setting's options")
}

/// port: onehand.lisp SET-SETTING — row POS to option I: in force now (APPLY-SETTINGS' CAMERA: SET-CAM-BEHIND), saved on the page
/// (10 + POS := I + 1), logged. (APPLY-SETTINGS' HAND, tap split, flick and VOLUME are the look side's: Tasks 6 / 7.)
pub fn set_setting(m: &mut Match, s: &mut Search, pos: usize, i: usize) {
    m.settings.ix[pos] = i as u8;
    let on = m.settings.cam_behind();
    set_cam_behind(m, on);
    crate::cpu::fq::page_set(s, 10 + pos as i64, 1 + i as i64);
    let row = &m.data.tuning["*SETTINGS*"][pos];
    let (key, opt) = (row[0].as_str().expect("a key"), row[2][i].as_str().expect("an option"));
    log(m, Msg::Setting { key, opt });
}

/// port: flow.lisp SET-CAM-BEHIND — humans steer by the behind view only in VS CPU / PRACTICE, always behind one-handed.
pub fn set_cam_behind(m: &mut Match, on: bool) {
    m.view_behind = (on || m.settings.one_hand) && vs_cpu_p(m);
    m.look(LookEvent::CamCut); // look: (setf *cam-cut* t)
}

/// port: TOGGLE-CAM — the CAMERA option flips (saved as the setting).
fn toggle_cam(m: &mut Match, s: &mut Search) {
    let pos = m.data.tuning["*SETTINGS*"].as_array().unwrap().iter().position(|r| r[0] == "camera").expect("CAMERA");
    let to = if m.settings.cam_behind() { 1 } else { 0 };
    set_setting(m, s, pos, to);
    log(m, Msg::Camera { behind: m.settings.cam_behind() });
}

/// port: SETTINGS-STEP — shown row I's option moved by DIR (a wrap).
fn settings_step(m: &mut Match, s: &mut Search, i: usize, dir: i64) {
    let mut shown = [0; crate::state::SETTINGS_N];
    settings_shown(m, &mut shown);
    let pos = shown[i];
    let n = setting_opts(m, pos).len() as i64;
    set_setting(m, s, pos, (m.settings.ix[pos] as i64 + dir).rem_euclid(n) as usize);
}

/// port: ONE-HAND-EFFECTIVE-P.
fn one_hand_effective_p(m: &Match, i: &dyn ScreenInput) -> bool {
    crate::control::one_hand_on_p(m.settings.ix[0], m.settings.coarse, i.portrait())
}

/// port: onehand.lisp SAVE-BINDINGS — every binding of both players to the page (0 where it is the default).
fn save_bindings(m: &Match, s: &mut Search) {
    let d = Bindings::defaults(m.data);
    for side in 0..2 {
        for i in 0..BIND_N {
            for (dev, o) in [(Dev::Key, 0), (Dev::Pad, 50)] {
                crate::cpu::fq::page_set(s, 20000 + 100 * side as i64 + i as i64 + o, m.binds.code(&d, side, i, dev));
            }
        }
    }
}

/// port: PAUSE-KEYS — the pause rows (PRACTICE's are M5's: refused at MODE, M3b-R1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PauseKey {
    Resume,
    Restart,
    Select,
    Title,
    Camera,
}
pub fn pause_keys(m: &Match, out: &mut [PauseKey; 5]) -> usize {
    *out = [PauseKey::Resume, PauseKey::Restart, PauseKey::Select, PauseKey::Title, PauseKey::Camera];
    if vs_cpu_p(m) && !m.settings.one_hand { 5 } else { 4 }
}
/// port: PAUSE-LABEL.
pub fn pause_label(m: &Match, k: PauseKey) -> &'static str {
    match k {
        PauseKey::Resume => "RESUME",
        PauseKey::Restart => "RESTART",
        PauseKey::Select => "CHARACTER SELECT",
        PauseKey::Title => "TITLE",
        PauseKey::Camera => camera_label(m.settings.cam_behind()),
    }
}
/// port: PAUSE-DO — row K chosen (DIR 1) or moved by left / right; the rows written again (`*pause-dirty*`).
fn pause_do(m: &mut Match, s: &mut Search, k: PauseKey) {
    match k {
        PauseKey::Resume => m.paused = false,
        PauseKey::Restart => start_match(m, s),
        PauseKey::Select => go_select(m),
        PauseKey::Title => go_title(m),
        PauseKey::Camera => toggle_cam(m, s),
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
        8 => {
            if arg < 4 && !m.scr.capture {
                m.scr.bind_col = arg;
                sfx(m, "select");
            }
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
            (Some(Mode::Practice), _) => {
                // ruling M3b-R1: PRACTICE's sim step and rows are M5's
                sfx(m, "back");
                log(m, Msg::Refused { name: "PRACTICE", milestone: "M5" });
            }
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

fn settings_screen(m: &mut Match, s: &mut Search, i: &dyn ScreenInput) {
    let mut shown = [0; crate::state::SETTINGS_N];
    let n = settings_shown(m, &mut shown) as i64;
    let nav = menu_nav(m, i, n + 2);
    let d = option_dir(m, i);
    match nav {
        Some(k) if k == n + 1 => go_mode(m, mode_row(m, "settings")),
        Some(k) if k == n => {
            crate::cpu::fq::fq_reset_all(m, s);
            log(m, Msg::FqReset);
            sfx(m, "confirm");
        }
        Some(k) => settings_step(m, s, k as usize, 1),
        None => {
            if let Some(d) = d
                && m.scr.menu < n
            {
                sfx(m, "select");
                settings_step(m, s, m.scr.menu as usize, d);
            }
        }
    }
    if back_p(m, i) {
        sfx(m, "back");
        go_mode(m, mode_row(m, "settings"));
    }
}

/// port: CONTROLS-UPDATE (the keyboard's and the pads' rebinding; the page codes are SAVE-BINDINGS').
fn controls_update(m: &mut Match, s: &mut Search, i: &dyn ScreenInput) {
    let n = BIND_N as i64;
    let action = |m: &Match| m.data.tuning["*BIND-ACTIONS*"][m.scr.menu as usize].as_str().expect("an action");
    if m.scr.capture {
        let side = m.scr.bind_col.div_euclid(2) as usize;
        let dev = if m.scr.bind_col % 2 == 0 { Dev::Key } else { Dev::Pad };
        if i.key_pressed(sc::ESCAPE) || any_pad(i, pad::START) || i.back_press() {
            m.scr.capture = false;
            sfx(m, "back");
            return;
        }
        let t = &m.data.tuning;
        let list = t[if dev == Dev::Key { "*BIND-KEYS*" } else { "*BIND-PADS*" }].as_array().expect("the bindable names");
        let hit = list.iter().position(|v| {
            let name = v.as_str().expect("a name");
            match dev {
                Dev::Key => i.key_pressed(crate::control::scancode(m.data, name)),
                Dev::Pad => i.pad_pressed(pad_button(name), side),
            }
        });
        if let Some(k) = hit {
            m.scr.capture = false;
            let row = m.scr.menu as usize;
            m.binds.rebind(m.data, side, row, dev, k as u8);
            save_bindings(m, s);
            sfx(m, "confirm");
            let name = list[k].as_str().unwrap();
            log(m, Msg::Bind { side, action: action(m), dev, name });
        }
        return;
    }
    let nav = menu_nav(m, i, n + 2);
    if m.scr.menu < n && (left_p(m, i) || right_p(m, i)) {
        m.scr.bind_col = (m.scr.bind_col + if left_p(m, i) { -1 } else { 1 }).rem_euclid(4);
        sfx(m, "select");
    }
    match nav {
        Some(k) if k == n + 1 => go_mode(m, mode_row(m, "controls")),
        Some(k) if k == n => {
            m.binds = Bindings::defaults(m.data); // RESET-BINDINGS
            save_bindings(m, s);
            log(m, Msg::BindReset);
        }
        Some(_) => m.scr.capture = true,
        None => {}
    }
    if back_p(m, i) {
        sfx(m, "back");
        go_mode(m, mode_row(m, "controls"));
    }
}

/// An SDL gamepad button of a `*bind-pads*` name (the draw key's `pad_map`).
fn pad_button(name: &str) -> u8 {
    match name {
        "a" => 0,
        "b" => 1,
        "x" => 2,
        "y" => 3,
        "back" => 4,
        "ls" => 7,
        "rs" => 8,
        "lb" => 9,
        "rb" => 10,
        "dpad-up" => 11,
        "dpad-down" => 12,
        "dpad-left" => 13,
        "dpad-right" => 14,
        "lt" => 16,
        "rt" => 17,
        _ => 255,
    }
}

/// port: SELECT-ROWS — the last page's rows: the difficulty, VS CPU's camera (two hands).
fn select_rows(m: &Match) -> (bool, bool) {
    (true, vs_cpu_p(m) && !m.settings.one_hand)
}

/// port: SELECT-UPDATE — P1 picks, then P2 / the CPU, then the difficulty (and the camera); ruling M3b-R1 refuses an unported pick.
fn select_update(m: &mut Match, s: &mut Search, i: &dyn ScreenInput) {
    let side = m.scr.select_phase.min(1) as usize;
    match m.scr.select_phase {
        0 | 1 => {
            if left_p(m, i) || right_p(m, i) {
                let mut pr = [Character::Kenpachi; 8];
                let n = playable_roster(m, &mut pr);
                m.picks[side] = cycle(m.picks[side], &pr[..n], if left_p(m, i) { -1 } else { 1 });
                sfx(m, "select");
                select_respawn(m);
            }
            if confirm_p(m, i) {
                let c = m.picks[side];
                if !ported(c) {
                    sfx(m, "back");
                    log(m, Msg::Refused { name: c.name(), milestone: "M4" });
                } else {
                    sfx(m, "confirm");
                    let e = if side == 0 { m.p1 } else { m.p2 };
                    let kit = crate::fighter::kit_of(m, e);
                    let clip = if kit.intro.is_empty() { kit.stance.as_str() } else { kit.intro.as_str() };
                    crate::fighter::play_clip(m, e, clip, 4.0);
                    m.scr.select_phase = if m.scr.select_phase == 1 && m.mode == Mode::VsPlayer { 3 } else { m.scr.select_phase + 1 };
                    m.scr.menu = 0;
                }
            }
        }
        2 => {
            let (_, cam) = select_rows(m);
            let n = 1 + cam as i64;
            let (row, dir) = (m.scr.menu.rem_euclid(n), if left_p(m, i) { -1 } else { 1 }); // (bound before the cursor moves)
            if n > 1 && up_p(m, i) {
                m.scr.menu = (m.scr.menu - 1).rem_euclid(n);
                sfx(m, "select");
            }
            if n > 1 && down_p(m, i) {
                m.scr.menu = (m.scr.menu + 1).rem_euclid(n);
                sfx(m, "select");
            }
            if left_p(m, i) || right_p(m, i) {
                if row == 1 {
                    toggle_cam(m, s);
                } else {
                    m.difficulty = cycle(m.difficulty, Difficulty::ALL, dir);
                }
                sfx(m, "select");
            }
            if confirm_p(m, i) {
                sfx(m, "confirm");
                m.scr.select_phase = 3;
            }
        }
        _ => {}
    }
    if m.scr.select_phase >= 3 {
        new_seed(m, i);
        start_match(m, s);
    }
    if back_p(m, i) {
        sfx(m, "back");
        if m.scr.select_phase == 0 { go_mode(m, 0) } else { m.scr.select_phase -= 1 }
    }
}

fn battle_screen(m: &mut Match, s: &mut Search, i: &dyn ScreenInput) {
    if m.paused {
        if pause_p(i) {
            m.paused = false;
        } else {
            let mut keys = [PauseKey::Resume; 5];
            let n = pause_keys(m, &mut keys);
            let nav = menu_nav(m, i, n as i64);
            let d = option_dir(m, i);
            let k = keys.get(nav.unwrap_or(m.scr.menu) as usize).filter(|_| (nav.unwrap_or(m.scr.menu) as usize) < n).copied();
            match (nav, k) {
                (Some(_), Some(k)) => pause_do(m, s, k),
                (None, Some(PauseKey::Camera)) if d.is_some() => {
                    sfx(m, "select");
                    pause_do(m, s, PauseKey::Camera);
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
