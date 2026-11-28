//! port: flow.lisp's SETTINGS and CONTROLS screens (SETTINGS-SHOWN, SETTINGS-STEP, CONTROLS-UPDATE) and the page writes they make
//! (onehand.lisp SET-SETTING, SAVE-BINDINGS). Split from screens/mod.rs by screen.
use super::{any_pad, back_p, go_mode, left_p, log, menu_nav, mode_row, option_dir, pad, right_p, sc, set_cam_behind, sfx, Msg, ScreenInput};
use crate::control::{Bindings, Dev, BIND_N};
use crate::cpu::Search;
use crate::state::Match;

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

/// port: SETTINGS-STEP — shown row I's option moved by DIR (a wrap).
pub(super) fn settings_step(m: &mut Match, s: &mut Search, i: usize, dir: i64) {
    let mut shown = [0; crate::state::SETTINGS_N];
    settings_shown(m, &mut shown);
    let pos = shown[i];
    let n = setting_opts(m, pos).len() as i64;
    set_setting(m, s, pos, (m.settings.ix[pos] as i64 + dir).rem_euclid(n) as usize);
}

/// port: onehand.lisp SAVE-BINDINGS — every binding of both players to the page (0 where it is the default).
pub(super) fn save_bindings(m: &Match, s: &mut Search) {
    let d = Bindings::defaults(m.data);
    for side in 0..2 {
        for i in 0..BIND_N {
            for (dev, o) in [(Dev::Key, 0), (Dev::Pad, 50)] {
                crate::cpu::fq::page_set(s, 20000 + 100 * side as i64 + i as i64 + o, m.binds.code(&d, side, i, dev));
            }
        }
    }
}

pub(super) fn settings_screen(m: &mut Match, s: &mut Search, i: &dyn ScreenInput) {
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
pub(super) fn controls_update(m: &mut Match, s: &mut Search, i: &dyn ScreenInput) {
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
