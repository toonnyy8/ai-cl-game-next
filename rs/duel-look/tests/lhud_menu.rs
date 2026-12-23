//! M3b Task 5: tests/duel-rules/lhud-menu.lisp ported (its 51 check forms; the fit loop's three run once per window size, 57 checks):
//! the menus' tables (menu_data.rs, read from tuning.json) against the model's rows, and the pure layout (menu_geom.rs) against Chrome's
//! getBoundingClientRect of the HTML menus (1280 x 720 and 390 x 844, CSS px), with the Lisp test's values and tolerance.
use duel_data::Data;
use duel_look::hud::menu_data::{sel_title, MenuData};
use duel_look::hud::menu_geom::{self as geom, G};

fn data() -> &'static Data {
    static D: std::sync::OnceLock<Data> = std::sync::OnceLock::new();
    D.get_or_init(Data::embedded)
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.2
}

/// LMG-AT: the content box of a CW x CH window with no insets, then F's boxes.
fn at(cw: f32, ch: f32, f: impl FnOnce(&mut G, f32, f32)) -> G {
    let mut g = [0.0; 32];
    geom::content(&mut g, cw, ch, 0.0, 0.0, 0.0, 0.0);
    f(&mut g, cw, ch);
    g
}

#[test]
fn tables_count_the_models_rows() {
    let md = MenuData::new(data());
    let mut n = 0;
    let mut check = |ok: bool, what: &str| {
        n += 1;
        assert!(ok, "{what}");
    };
    check(md.modes.len() == 7, "MODE's seven rows");
    check(md.modes.iter().map(|m| m.en).eq(["VS CPU", "PRACTICE", "VS PLAYER", "CPU VS CPU", "SETTINGS", "CONTROLS", "MANUAL"]), "MODE's rows");
    check(md.settings.len() == 7, "SETTINGS-SHOWN");
    check(md.settings[6].en == "VOLUME", "VOLUME last");
    check(md.settings.iter().map(|r| r.opts.len()).eq([3, 2, 5, 2, 2, 2, 6]), "options per row");
    check(md.binds.len() == 10, "the bindings' rows");
    check(md.bind_name(10, false) == "J", "key 10");
    check(md.bind_name(37, false) == "SPACE", "key 37");
    check(md.bind_name(1, true) == "A", "pad 1");
    check(md.bind_name(0, false) == "—", "no key");
    check(md.card_name(3) == "ICHIGO", "card 3");
    check(md.card_name(2) == "RUKIA", "card 2 (DEVLOG §910)");
    check(md.card_name(4) == "—", "a retired roster index");
    check(sel_title(1, 1) == "CHOOSE THE DUMMY", "SELECT's title");
    check(md.screens[3].map(|s| s.1) == Some("SETTINGS"), "the crumb");
    assert_eq!(n, 15);
}

#[test]
fn layout_matches_the_html_boxes() {
    let mut n = 0;
    let mut check = |ok: bool, what: &str| {
        n += 1;
        assert!(ok, "{what}");
    };
    let g = at(1280.0, 720.0, geom::title);
    check(near(g[0], 16.0) && near(g[1], 64.0) && near(g[2], 1264.0) && near(g[3], 660.0), "TITLE's content box");
    check(near(g[4], 217.6) && near(g[5], 114.5), ".wordmark");
    check(near(g[6], 331.2) && near(g[7], 932.8) && near(g[8], 112.2), ".big-kanji");
    check(near(g[9], 1098.4) && near(g[10], 424.6), ".t-vert");
    check(near(g[11], 544.8) && near(g[12], 591.6), ".t-sub, .press");
    let g = at(390.0, 844.0, geom::title);
    check(near(g[4], 120.9) && near(g[5], 415.7), "TITLE phone: .wordmark");
    check(near(g[6], 388.24) && near(g[7], -14.24) && near(g[8], 67.52) && g[9] < 0.0, "TITLE phone: the kanji");
    check(near(g[11], 666.3) && near(g[12], 713.1), "TITLE phone: .t-sub, .press");
    let g = at(1280.0, 720.0, |g, w, h| geom::mode(g, w, h, 2, 1));
    check(near(g[4], 158.4) && near(g[5], 16.0) && near(g[6], 209.9), "MODE: the kanji");
    check(near(g[7], 212.8) && near(g[8], 257.7) && near(g[9], 349.9) && near(g[10], 208.5), "MODE: the card");
    check(near(g[11], 680.2) && near(g[12], 98.1) && near(g[13], 583.8) && near(g[14], 73.7), "MODE: the list");
    let g = at(390.0, 844.0, |g, w, h| geom::mode(g, w, h, 2, 2));
    check(near(g[4], 76.0) && near(g[6], 263.6), "MODE phone: the kanji");
    check(near(g[7], 106.0) && near(g[8], 251.1) && near(g[9], 268.0) && near(g[10], 170.9), "MODE phone: the card");
    check(near(g[11], 16.0) && near(g[12], 440.1) && near(g[14], 47.4), "MODE phone: the list");
    let rows = |cmp: f32, h0: f32| (0..9).map(move |i| geom::set_row_h(i, cmp, if i == 0 { h0 } else { 0.0 }));
    check(rows(0.0, 1.0).zip([85.2, 66.0, 63.0, 66.0, 66.0, 66.0, 63.0, 57.0, 51.0]).all(|(a, b)| near(a, b)), "SETTINGS' rows");
    check(rows(0.5, 0.0).zip([58.0, 58.0, 55.0, 58.0, 58.0, 58.0, 55.0, 49.0, 43.0]).all(|(a, b)| near(a, b)), "compacted rows");
    check(rows(1.0, 0.0).zip([56.0, 56.0, 53.0, 56.0, 56.0, 56.0, 53.0, 44.0, 38.0]).all(|(a, b)| near(a, b)), "narrow rows");
    let mut h = [0.0f32; 16];
    h[0] = 1.0;
    let g = at(1280.0, 720.0, |g, w, ch| geom::settings(g, w, ch, &h[..9]));
    check(near(g[11], 0.5), "desktop 720: compacted");
    check(g[24] + geom::set_row_h(8, 0.5, 0.0) <= 660.0, "BACK inside the content box");
    check(near(g[4], 606.2) && near(g[5], 657.8), "the list");
    let z = [0.0f32; 16];
    let g = at(1440.0, 900.0, |g, w, ch| geom::settings(g, w, ch, &z[..9]));
    check(near(g[11], 0.0), "1440 x 900: as the CSS was");
    check(g[24] + 51.0 <= 840.0, "1440 x 900: BACK inside");
    let g = at(390.0, 844.0, |g, w, ch| geom::settings(g, w, ch, &h[..9]));
    check(near(g[11], 1.0), "phone: narrow");
    check(near(g[24] + 38.0, 784.0), "phone: bottom-aligned");
    check(g[8] >= 64.0, "phone: the title over the list");
    // the fit (DUEL_LISP_HUD §16): the next frame's zoom fits the whole stack in the content box
    for (w, ht) in [(360.0f32, 640.0f32), (320.0, 568.0), (844.0, 390.0)] {
        let g = at(w, ht, |g, cw, ch| geom::settings(g, cw, ch, &z[..9]));
        let k = geom::fit_k(g[31], ht, 0.0, 0.0);
        check(k < 1.0, "the stack overflows at zoom 1");
        let g1 = at(w / k, ht / k, |g, cw, ch| geom::settings(g, cw, ch, &z[..9]));
        let k2 = geom::fit_k(g1[31], ht, 0.0, 0.0);
        let g2 = at(w / k2, ht / k2, |g, cw, ch| geom::settings(g, cw, ch, &z[..9]));
        let cmp = g2[11];
        check(g2[24] + geom::set_row_h(8, cmp, 0.0) <= g2[3] + 0.5, "BACK inside at the fit");
        check(g2[6].min(g2[8]) >= g2[1] - 0.5, "the top inside at the fit");
    }
    let g = at(390.0, 844.0, |g, cw, ch| geom::settings(g, cw, ch, &z[..9]));
    check(geom::fit_k(g[31], 844.0, 0.0, 0.0) == 1.0, "a tall phone keeps zoom 1");
    check(geom::fit_k(0.0, 300.0, 0.0, 0.0) == 1.0, "not measured: no zoom");
    let g = at(1280.0, 720.0, |g, cw, ch| geom::controls(g, cw, ch, false));
    check(near(g[4], 606.2) && near(g[5], 657.8) && near(g[6], 85.0) && near(g[11], 1.0), "CONTROLS: the body");
    check(near(g[8], 223.3), "CONTROLS: the title");
    let g = at(390.0, 844.0, |g, cw, ch| geom::controls(g, cw, ch, true));
    check(near(g[6], 573.0) && near(g[8], 467.5) && near(g[11], 358.0 / 560.0), "CONTROLS phone: the gestures card");
    // SELECT's paper scroll (DUEL_LISP_HUD §18): the paper, the fighter's words, the seals and the last page's row never overlap and stay
    // inside the content box, at every size and on the way to the last page
    check(MenuData::new(data()).card_order.len() == geom::NC, "SELECT's fighters");
    for (w, ht) in [(1280.0f32, 720.0f32), (1920.0, 1080.0), (1024.0, 768.0), (844.0, 390.0), (390.0, 844.0), (360.0, 640.0), (320.0, 568.0)] {
        let (narrow, short) = (geom::narrow_p(w), ht <= 560.0);
        for last in [0.0f32, 0.5, 1.0] {
            let g = at(w, ht, |g, cw, ch| geom::select(g, cw, ch, last));
            let ok = g[6] - g[5] >= 100.0 && g[5] - g[9] >= g[4] && g[14] + 0.5 * g[15] <= g[3] + 0.5;
            check(ok, "SELECT: the paper between the head and the seals");
            check(if narrow { g[12] >= g[6] + g[9] } else { g[11] + g[13] <= g[10] - 130.0 && g[16] >= g[10] + 130.0 && g[16] + g[17] <= w }, "SELECT: the words clear of the fighter");
            let row = if narrow { 108.0 } else { 54.0 };
            check(last < 1.0 || (g[7] + row <= g[3] + 0.5 && g[7] >= g[6] + g[9]), "SELECT: the last page's row under the paper");
            check(narrow || short || last < 1.0 || g[14] + 0.5 * g[15] <= g[7], "SELECT: the seals over the last page's row");
        }
    }
    assert_eq!(n, 124); // (40 before SELECT's: its 1 + 7 sizes x 3 x 4)
}
