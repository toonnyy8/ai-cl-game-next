//! M3b Task 8: the saved SETTINGS and CONTROLS bindings (onehand.lisp ONEHAND-INIT / SET-SETTING / SAVE-BINDINGS / LOAD-BINDINGS over
//! pwa.js's gamePage codes: 10 + i a SETTINGS row as option index + 1, 20000 + 100 side + i (+ 50 the pad) a BIND-CODE; 0 = never saved,
//! or no storage), on the page store (`Search.page`: the page's map natively, gamePage through `Search.page_io` on the page).
use duel_data::Data;
use duel_sim::control::{Bindings, Dev, BIND_N};
use duel_sim::cpu::Search;
use duel_sim::screens::{setting_opts, Msg};
use duel_sim::settings;
use duel_sim::state::{Match, SETTINGS_N};

fn data() -> &'static Data {
    static D: std::sync::OnceLock<Data> = std::sync::OnceLock::new();
    D.get_or_init(Data::embedded)
}

/// A fresh boot on PAGE (START-GAME's ONEHAND-INIT): the match it starts, its boot line.
fn boot(page: &std::collections::BTreeMap<i64, i64>) -> (Match, Msg) {
    let mut m = Match::new(data());
    let mut s = Search::new();
    s.page = page.clone();
    let msg = settings::init(&mut m, &mut s);
    (m, msg)
}

/// Every SETTINGS row moved off its default and every CONTROLS binding of both players moved (keys and pads, rebinds swapping as the
/// Lisp's), each saved as the screens save it; a fresh boot on that page reads every one back, the CAMERA in force (SET-CAM-BEHIND's
/// view only in VS CPU, so the setting itself), and the boot line names them.
#[test]
fn saved_settings_roundtrip() {
    let mut m = Match::new(data());
    let mut s = Search::new();
    for pos in 0..SETTINGS_N {
        let n = setting_opts(&m, pos).len();
        let i = (m.settings.ix[pos] as usize + 1) % n;
        settings::set_setting(&mut m, &mut s, pos, i);
    }
    let (nk, np) = (data().tuning["*BIND-KEYS*"].as_array().unwrap().len(), data().tuning["*BIND-PADS*"].as_array().unwrap().len());
    for side in 0..2 {
        for i in 0..BIND_N {
            m.binds.rebind(data(), side, i, Dev::Key, ((7 * i + 13 * side + 3) % nk) as u8);
            m.binds.rebind(data(), side, i, Dev::Pad, ((5 * i + side + 1) % np) as u8);
        }
    }
    settings::save_bindings(&m, &mut s);
    let d = Bindings::defaults(data());
    assert!(m.binds != d && (0..2).all(|side| (0..BIND_N).any(|i| m.binds.code(&d, side, i, Dev::Pad) != 0)), "bindings moved on both");
    assert!((0..SETTINGS_N).all(|p| s.page.contains_key(&(10 + p as i64))), "every row saved");
    assert_eq!(s.page.range(20000..20200).count(), 2 * 2 * BIND_N, "every binding saved, 0 where it is the default");

    let (b, msg) = boot(&s.page);
    assert_eq!(b.settings.ix, m.settings.ix, "the SETTINGS read back");
    assert_eq!(b.binds, m.binds, "the bindings read back (keys, their scancodes, pad buttons)");
    assert!(!b.settings.cam_behind(), "CAMERA SIDE in force");
    assert_eq!(msg.to_string(), format!("duel page: coarse NIL hand LEFT settings ({})", m.settings.ix.map(|v| v.to_string()).join(" ")));

    // nothing saved: the defaults, as the frozen key's boot line prints them, plus PAINT FLAKES ON (a 12th value: the key's line
    // retired, docs/bevy/PARITY_RETIRED.md, STYLE_OIL §5)
    let (b, msg) = boot(&Default::default());
    assert_eq!((b.settings, b.binds), (Match::new(data()).settings, d));
    assert_eq!(msg.to_string(), "duel page: coarse NIL hand RIGHT settings (0 1 2 2 0 0 0 0 0 0 5 0)");
    // settings-saved's page (INDEX: 11=1 HAND LEFT, 14=2 CAMERA SIDE, 16=1 HINT OFF, 20=3 VOLUME 2): its .log's line
    let page = [(11, 1), (14, 2), (16, 1), (20, 3)].into_iter().collect();
    assert_eq!(boot(&page).1.to_string(), "duel page: coarse NIL hand LEFT settings (0 0 2 2 1 0 0 0 0 0 2 0)");
}

/// Review Focus 4: storage blocked (pwa.js answers 0), a value past a row's options, a negative one, a binding code that is no key or
/// pad button (past the list, negative, 257: a u8 truncation would make it key 1): the game's defaults, no panic.
#[test]
fn saved_junk_reads_as_default() {
    let mut page = std::collections::BTreeMap::new();
    for (p, row) in data().tuning["*SETTINGS*"].as_array().unwrap().iter().enumerate() {
        let n = row[2].as_array().unwrap().len() as i64;
        page.insert(10 + p as i64, [n + 1, -1, 257, 1 << 20][p % 4]);
    }
    let (nk, np) = (data().tuning["*BIND-KEYS*"].as_array().unwrap().len() as i64, data().tuning["*BIND-PADS*"].as_array().unwrap().len() as i64);
    for side in 0..2 {
        for i in 0..BIND_N as i64 {
            page.insert(20000 + 100 * side + i, [nk + 1, -5, 257, 1 << 20][i as usize % 4]);
            page.insert(20050 + 100 * side + i, [np + 1, -5, 257 + 2, 1 << 20][i as usize % 4]);
        }
    }
    let (b, _) = boot(&page);
    let fresh = Match::new(data());
    assert_eq!(b.settings.ix, fresh.settings.ix, "every junk row reads as its default");
    assert_eq!(b.binds, Bindings::defaults(data()), "every junk binding reads as the default");
}
