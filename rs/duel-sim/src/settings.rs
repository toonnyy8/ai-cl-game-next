//! port: duel/lisp/onehand.lisp's page half — the saved SETTINGS and CONTROLS bindings over the page's codes (duel/web/pwa.js's
//! gamePage, through `cpu::fq::page_get` / `page_set`: the bridge on the page, the map in the tools): ONEHAND-INIT's reads at start
//! (`init`), SETTING-FROM-PAGE, APPLY-SETTINGS' sim part, SET-SETTING, LOAD-BINDINGS / SAVE-BINDINGS (control.lisp REBIND,
//! BIND-CODE / BIND-FROM-CODE: `control::Bindings`). The rows and the bindings are tuning.json's (`*settings*`, `*bind-keys*`,
//! `*bind-pads*`, the default plists). APPLY-SETTINGS' HAND, tap split, flick and VOLUME are the look side's: the touch deck reads
//! `Match.settings` each frame (duel-look touch/onehand.rs `apply_settings`), the player's volume follows `Msg::Setting` and the boot.
use crate::control::{Bindings, Dev, BIND_N};
use crate::cpu::fq::{page_get, page_set};
use crate::cpu::Search;
use crate::screens::{log, set_cam_behind, Msg};
use crate::state::{Match, SETTINGS_N};

/// onehand.lisp's page codes (pwa.js's header): get 0 a coarse pointer, 1 the back gestures since the last ask, 3 / 4 / 5 / 6 the
/// safe-area insets top / bottom / left / right (CSS px), 7 reduced motion; set 0 the wake lock (battle on / off), set 1 open the
/// manual; get / set 10 + i SETTINGS row i (option index + 1; 0 never saved), 20000 + 100 side + i (+ 50 the pad) a BIND-CODE.
pub const PG_COARSE: i64 = 0;
pub const PG_BACK: i64 = 1;
pub const PG_SAFE_TOP: i64 = 3;
pub const PG_REDUCED: i64 = 7;
pub const PS_WAKE: i64 = 0;
pub const PS_MANUAL: i64 = 1;
pub const PG_SETTING: i64 = 10;
pub const PG_BIND: i64 = 20000;

/// port: control.lisp SETTING-FROM-PAGE — the option index a page value V stands for in row POS: V - 1 when it names one of the row's
/// options, else the row's default.
pub fn setting_from_page(m: &Match, pos: usize, v: i64) -> u8 {
    let row = &m.data.tuning["*SETTINGS*"][pos];
    let n = row[2].as_array().expect("a setting's options").len() as i64;
    if 0 < v && v < n + 1 { (v - 1) as u8 } else { row[3].as_u64().expect("a setting's default") as u8 }
}

/// port: onehand.lisp BIND-PAGE-KEY.
pub fn bind_page_key(side: usize, i: usize, dev: Dev) -> i64 {
    PG_BIND + 100 * side as i64 + i as i64 + if dev == Dev::Pad { 50 } else { 0 }
}

/// port: control.lisp BIND-FROM-CODE — the place in `*bind-keys*` / `*bind-pads*` a saved CODE stands for (None: the default, or a
/// code out of range).
fn bind_from_code(m: &Match, code: i64, dev: Dev) -> Option<u8> {
    let n = m.data.tuning[if dev == Dev::Key { "*BIND-KEYS*" } else { "*BIND-PADS*" }].as_array().expect("the bindable names").len() as i64;
    (0 < code && code <= n).then(|| (code - 1) as u8)
}

/// port: onehand.lisp LOAD-BINDINGS — the saved keys and pad buttons (0 or a code out of range: the default), applied as rebinds in
/// row order (side, row, the key then the pad: REBIND swaps, so the order is the Lisp's).
pub fn load_bindings(m: &mut Match, s: &Search) {
    for side in 0..2 {
        for i in 0..BIND_N {
            for dev in [Dev::Key, Dev::Pad] {
                if let Some(n) = bind_from_code(m, page_get(s, bind_page_key(side, i, dev)), dev) {
                    m.binds.rebind(m.data, side, i, dev, n);
                }
            }
        }
    }
}

/// port: onehand.lisp SAVE-BINDINGS — every binding of both players to the page (0 where it is the default).
pub fn save_bindings(m: &Match, s: &mut Search) {
    let d = Bindings::defaults(m.data);
    for side in 0..2 {
        for i in 0..BIND_N {
            for dev in [Dev::Key, Dev::Pad] {
                page_set(s, bind_page_key(side, i, dev), m.binds.code(&d, side, i, dev));
            }
        }
    }
}

/// port: onehand.lisp APPLY-SETTINGS' sim part: the CAMERA option (SET-CAM-BEHIND).
fn apply_settings(m: &mut Match) {
    let on = m.settings.cam_behind();
    set_cam_behind(m, on);
}

/// port: onehand.lisp SET-SETTING — row POS to option I: in force now (APPLY-SETTINGS), saved on the page (10 + POS := I + 1), logged.
pub fn set_setting(m: &mut Match, s: &mut Search, pos: usize, i: usize) {
    m.settings.ix[pos] = i as u8;
    apply_settings(m);
    page_set(s, PG_SETTING + pos as i64, 1 + i as i64);
    let row = &m.data.tuning["*SETTINGS*"][pos];
    let (key, opt) = (row[0].as_str().expect("a key"), row[2][i].as_str().expect("an option"));
    log(m, Msg::Setting { key, opt });
}

/// port: onehand.lisp ONEHAND-INIT, once at start (main.lisp START-GAME, before GO-TITLE), after the device's `*coarse*` (page get 0,
/// in `m.settings.coarse`: the touch deck's `init`): every SETTINGS row from the page (SETTING-FROM-PAGE: a missing or blocked storage
/// answers 0, the defaults), APPLY-SETTINGS, LOAD-BINDINGS. Returns its log line (`duel page: coarse … hand … settings (…)`), which the
/// caller prints. (`*auto-render-scale*` on a coarse pointer is not ported: DIVERGENCES §2.)
pub fn init(m: &mut Match, s: &mut Search) -> Msg {
    for pos in 0..SETTINGS_N {
        m.settings.ix[pos] = setting_from_page(m, pos, page_get(s, PG_SETTING + pos as i64));
    }
    apply_settings(m);
    load_bindings(m, s);
    let hand = m.data.tuning["*SETTINGS*"].as_array().expect("*settings*").iter().position(|r| r[0] == "hand").expect("the HAND row");
    Msg::Page { coarse: m.settings.coarse, left: m.settings.ix[hand] == 0, ix: m.settings.ix }
}
