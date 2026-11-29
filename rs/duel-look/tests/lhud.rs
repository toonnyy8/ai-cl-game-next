//! The battle HUD's host checks, ported from tests/duel-rules/lhud-geom.lisp (58: the tables, the overlays' tables, the handheld
//! geometry, the BLUE burst's span) and tests/duel-rules/lhud-charset.lisp (5: the baked atlas holds every character the HUD can
//! show), with the same values and tolerances. Plus the extracted tables' sanity (a tween equal to MAKE-TWEEN of its keys).
use duel_data::Data;
use duel_look::hud::data::{self, HudData, Segs};
use duel_look::hud::geom;

struct Ck(usize);
impl Ck {
    #[track_caller]
    fn t(&mut self, ok: bool) {
        self.0 += 1;
        assert!(ok, "check {}", self.0);
    }
    #[track_caller]
    fn near(&mut self, got: f64, want: f64, eps: f64) {
        self.0 += 1;
        assert!((got - want).abs() <= eps, "check {}: got {got}, want {want} (eps {eps})", self.0);
    }
}

fn seal_glyphs(v: &[duel_data::tuning::Value]) -> Vec<&str> {
    v.iter().map(|s| data::seal(s).0).collect()
}
fn segs(label: &str, tag: &str) -> Vec<(String, bool)> {
    let mut s = Segs::default();
    data::tag_segments(label, tag, &mut s);
    s.iter().map(|(a, b)| (a.to_string(), b)).collect()
}
fn sg(v: &[(&str, bool)]) -> Vec<(String, bool)> {
    v.iter().map(|(a, b)| (a.to_string(), *b)).collect()
}
fn pause_row(hd: &HudData, s: &str) -> (String, Option<String>, Option<String>) {
    let (mut en, mut val) = (String::new(), String::new());
    let (has, zh) = hd.pause_row(s, &mut en, &mut val);
    (en, has.then_some(val), zh.map(String::from))
}

#[test]
fn lhud_geom_checks() {
    let d = Data::embedded();
    let hd = HudData::new(&d);
    let mut c = Ck(0);
    let mut s = String::new();
    // tables (23)
    c.t(hd.fighter(4).unwrap().name == "ICHIGO");
    c.t(hd.fighter(2).unwrap().kanji == "更木");
    c.t(hd.fighter(6).is_none());
    c.t(hd.fighter(0).is_none());
    data::label_name("SHIKAI", &mut s);
    c.t(s == "SHIKAI");
    c.t(data::label_form("ICHIGO  KESSA") == "KESSA");
    c.t(data::label_form("ICHIGO").is_empty());
    c.t(seal_glyphs(hd.seals(hd.fighter(2), "", "")) == ["拖", "肩", "構"]);
    c.t(seal_glyphs(hd.seals(hd.fighter(2), "SHIKAI", "")) == ["旋", "墜"]);
    c.t(seal_glyphs(hd.seals(hd.fighter(4), "KESSA", "BUNSHIN x2")) == ["鎖", "月", "影"]);
    c.t(seal_glyphs(hd.seals(hd.fighter(8), "FUSHI NO KOJO", "BIND")) == ["鎌", "絞"]);
    c.t(seal_glyphs(hd.seals(hd.fighter(3), "", "")) == ["一", "二", "三"]);
    c.t(seal_glyphs(hd.seals(hd.fighter(1), "", "")) == ["火", "城", "撫"]);
    c.t(data::seal(&hd.seals(hd.fighter(4), "", "")[0]).1 == "重 · CLEAVER");
    c.t(hd.move_kanji("Getsuga Tensho") == Some("月牙天衝"));
    c.t(hd.move_kanji("NOTHING").is_none());
    c.t(segs("ICHIGO  KESSA", "BUNSHIN x3") == sg(&[("KESSA", false), (" · ", true), ("分身", false), (" · ", true), ("×3", false)]));
    c.t(segs("HISAGI", "KAZESHINI OUT") == sg(&[("風死", false), (" · ", true), ("THROWN", false)]));
    c.t(segs("KENPACHI  SHIKAI", "KAIHO") == sg(&[("SHIKAI", false)]));
    c.t(segs("KENPACHI", "").is_empty());
    c.t(segs("X", "kosei x2.4") == sg(&[("KOSEI X2.4", false)]));
    c.near(data::kit_kind("UDE") as f64, 2.0, 1e-3);
    c.near(data::kit_kind("BUNSHIN x1") as f64, 0.0, 1e-3);
    // the overlays' tables (10)
    data::full_name(hd.fighter(2), "KENPACHI", &mut s);
    c.t(s == "更木剣八");
    data::full_name(None, "ABC  FORM", &mut s);
    c.t(s == "ABC");
    hd.cry_line("ZANGETSU", &mut s);
    c.t(s == "斬月 · ZANGETSU");
    hd.cry_line("OTHER", &mut s);
    c.t(s == "OTHER");
    hd.cry_line("", &mut s);
    c.t(s.is_empty());
    let r = |a: &str, b: Option<&str>, z: Option<&str>| (a.to_string(), b.map(String::from), z.map(String::from));
    c.t(pause_row(&hd, "RESUME") == r("RESUME", None, Some("繼續")));
    c.t(pause_row(&hd, "DUMMY  STAND") == r("DUMMY", Some("STAND"), None));
    c.t(pause_row(&hd, "P1 HP  100%") == r("P1 HP", Some("100%"), None));
    c.t(pause_row(&hd, "CAMERA  SIDE  X") == r("CAMERA", Some("SIDE X"), None));
    c.t(pause_row(&hd, "CHARACTER SELECT") == r("CHARACTER SELECT", None, Some("換角色")));
    // geometry (15): 453 x 823 CSS at dpr 3, V30-V35 = 0 630 1000 1000 -124 448
    let (w, h) = (3.0f32 * 453.0, 3.0f32 * 823.0);
    let g = geom::deck_line(w, h, 0, 630, 1000, 1000, -124, 448, false);
    c.near((g[0] / 3.0) as f64, 0.0, 1e-3);
    c.near((g[1] / 3.0) as f64, 823.0 * 0.63 + 304.51 * -0.124, 0.01);
    c.near((g[2] / 3.0) as f64, 485.33, 0.05);
    c.near(g[3] as f64, 0.36712, 1e-4);
    c.near((g[7] / 3.0) as f64, 304.51, 0.01);
    let g = geom::deck_line(w, h, 0, 630, 1000, 1000, -124, 448, true);
    c.near((g[0] / 3.0) as f64, 453.0, 1e-3);
    c.near(g[3] as f64, -0.36712, 1e-4);
    let ang: [f32; 4] = {
        let v = d.tuning["*LHUD-SEAL-ANGLES*"].as_array().unwrap();
        std::array::from_fn(|i| v[i].as_f64().unwrap() as f32)
    };
    let g = geom::seal_ring(381.43, 697.08, 66.285, false, &ang);
    let rad = 56.0f64.to_radians();
    c.near(g[0] as f64, 381.43 - 66.285 * rad.sin(), 0.01);
    c.near(g[1] as f64, 697.08 - 66.285 * rad.cos(), 0.01);
    c.near(g[2] as f64, 381.43 - 66.285, 0.01);
    c.near(g[3] as f64, 697.08, 0.01);
    c.t(g[7] > 697.08);
    let g = geom::seal_ring(381.43, 697.08, 66.285, true, &ang);
    c.near(g[2] as f64, 381.43 + 66.285, 0.01);
    c.near(geom::deck_bottom(823.0, 630, true) as f64, 518.49, 0.01);
    c.near(geom::deck_bottom(823.0, 630, false) as f64, 0.96 * 823.0, 0.01);
    // the BLUE burst's span (6) and 爆's band (4)
    c.near(geom::cell_burn(2.0, 2, 1.0) as f64, 0.0, 1e-5);
    c.near(geom::cell_burn(2.0, 1, 1.0) as f64, 1.0, 1e-5);
    c.near(geom::cell_burn(1.3, 1, 1.0) as f64, 0.3, 1e-5);
    c.near(geom::cell_burn(1.3, 2, 0.766667) as f64, 0.0, 1e-5);
    c.near(geom::cell_burn(1.3, 0, 1.0) as f64, 1.0, 1e-5);
    c.near(geom::cell_burn(2.5, 2, 0.4) as f64, 0.4, 1e-5);
    c.near(geom::dial_band(1.0, 0.333333) as f64, 0.666667, 1e-5);
    c.near(geom::dial_band(0.766667, 0.333333) as f64, 0.433333, 1e-5);
    c.near(geom::dial_band(0.2, 0.333333) as f64, 0.0, 1e-5);
    c.near(geom::dial_band(0.9, 0.0) as f64, 1.0, 1e-5);
    assert_eq!(c.0, 58, "lhud-geom.lisp's 58 checks");
}

// ---------------------------------------------------------------- the charset (tests/duel-rules/lhud-charset.lisp)

fn repo(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)
}

/// LC-STRIP's Lisp half: comments blanked (a `;` to the line's end outside a string).
fn lisp_strip(t: &str) -> String {
    let (mut o, mut in_str, mut esc, mut cmt) = (String::with_capacity(t.len()), false, false, false);
    for ch in t.chars() {
        if cmt {
            if ch == '\n' {
                cmt = false;
                o.push(ch);
            }
            continue;
        }
        if in_str {
            o.push(ch);
            if esc {
                esc = false;
            } else if ch == '\\' {
                esc = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            ';' => cmt = true,
            '"' => {
                in_str = true;
                o.push(ch);
            }
            _ => o.push(ch),
        }
    }
    o
}

/// LC-FORMS: the (tag "string") forms of the stripped TEXT.
fn lisp_forms(text: &str) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    for tag in ["lhud-shape", "bigkj", "kj", "zh", "big"] {
        let pat = format!("({tag}");
        let mut i = 0;
        while let Some(p) = text[i..].find(&pat) {
            let j = i + p + pat.len();
            i = j;
            let rest = &text[j..];
            if !rest.starts_with([' ', '\n', '\t']) {
                continue;
            }
            let k = rest.trim_start_matches([' ', '\n', '\t']);
            if let Some(body) = k.strip_prefix('"') {
                let mut s = String::new();
                let mut it = body.chars();
                while let Some(c) = it.next() {
                    match c {
                        '\\' => s.extend(it.next()),
                        '"' => break,
                        _ => s.push(c),
                    }
                }
                out.push((tag, s));
            }
        }
    }
    out
}

/// The non-ASCII characters of the string literals of the Rust source TEXT (`//` comments and doc comments left out).
fn rust_literal_chars(text: &str, acc: &mut Vec<char>) {
    for line in text.lines() {
        let code = match line.find("//") {
            Some(p) if !line[..p].contains('"') => &line[..p],
            _ => line,
        };
        let mut in_str = false;
        let mut esc = false;
        for ch in code.chars() {
            if in_str {
                if esc {
                    esc = false;
                } else if ch == '\\' {
                    esc = true;
                } else if ch == '"' {
                    in_str = false;
                } else if ch as u32 > 127 && !acc.contains(&ch) {
                    acc.push(ch);
                }
            } else if ch == '"' {
                in_str = true;
            }
        }
    }
}

#[test]
fn lhud_charset_checks() {
    let d = Data::embedded();
    let mut c = Ck(0);
    // LC-GLYPHS: metrics.bin's keys ((tier * 4 + face) * 65536 + code) and its header
    let b = duel_data::HUD_METRICS;
    let u16w = |w: usize| b[2 * w] as u32 | (b[2 * w + 1] as u32) << 8;
    let n = u16w(2) as usize;
    let g0 = 16 + 4 * u16w(8) as usize;
    let tab: std::collections::HashSet<u64> = (0..n).map(|k| (u16w(g0 + 9 * k + 1) as u64) * 65536 + u16w(g0 + 9 * k) as u64).collect();
    c.t(u16w(0) == 0x4453 && u16w(1) == 1 && n > 0 && b.len() == 32 + 8 * u16w(8) as usize + 18 * n);
    let has = |ft: u64, ch: char| tab.contains(&(ft * 65536 + ch as u64));
    // the frozen Lisp HUD's tag forms (duel/lisp/lhud-*.lisp: what the bake read)
    let mut files: Vec<_> = std::fs::read_dir(repo("duel/lisp")).unwrap().filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| {
        p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("lhud-") && n.ends_with(".lisp"))
    }).collect();
    files.sort();
    c.t(files.len() >= 2);
    let forms: Vec<_> = files.iter().flat_map(|f| lisp_forms(&lisp_strip(&std::fs::read_to_string(f).unwrap()))).collect();
    let shapes: Vec<char> = forms.iter().filter(|(t, _)| *t == "lhud-shape").flat_map(|(_, s)| s.chars()).collect();
    // the port's string literals (rs/duel-look/src/hud/*.rs): what it can put on screen beside the data
    let mut lit = Vec::new();
    for e in std::fs::read_dir(repo("rs/duel-look/src/hud")).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "rs") {
            rust_literal_chars(&std::fs::read_to_string(&p).unwrap(), &mut lit);
        }
    }
    lit.retain(|ch| !shapes.contains(ch));
    c.t(lit.contains(&'·')); // the scan sees the jade dot (" · ")
    // what the kits put on screen: each form's name, form name, intro line; each move's callout
    let mut kit_text: Vec<&str> = Vec::new();
    for forms in d.kits.kits.values() {
        for k in forms.values() {
            kit_text.extend([k.name.as_str(), k.form_name.as_str()]);
            kit_text.extend(k.intro_callout.as_deref());
            for (_, ix) in &k.move_ix {
                if let Some(i) = ix {
                    kit_text.extend(d.moves[*i as usize].callout.as_deref());
                }
            }
        }
    }
    c.t(kit_text.len() > 100);
    let mut miss = Vec::new();
    for code in 32u8..=126 {
        for ft in [0, 1, 3] {
            if !has(ft, code as char) {
                miss.push(format!("ASCII face {ft}: {:?}", code as char));
            }
        }
    }
    for (tag, s) in &forms {
        for ch in s.chars().filter(|&ch| ch != ' ') {
            let ok = match *tag {
                "kj" => has(2, ch),
                "bigkj" => has(6, ch),
                "big" => has(4, ch),
                "zh" => has(3, ch) || has(2, ch),
                _ => true,
            };
            if !ok {
                miss.push(format!("{tag}: {ch} (U+{:04X})", ch as u32));
            }
        }
    }
    for &ch in &lit {
        if !(has(3, ch) || has(2, ch)) {
            miss.push(format!("string literal: {ch} (U+{:04X})", ch as u32));
        }
    }
    for s in &kit_text {
        for ch in s.chars().filter(|&ch| ch as u32 > 127) {
            if !(has(3, ch) || has(2, ch)) {
                miss.push(format!("kit text {s:?}: {ch}"));
            }
        }
    }
    c.t(miss.is_empty());
    assert!(miss.is_empty(), "missing from metrics.bin: {miss:?}");
    assert_eq!(c.0, 5, "lhud-charset.lisp's 5 checks");
}

/// The extracted animations are MAKE-TWEEN's output (hd-stamp from its keys, tuning.json's `*LHUD-STAMP*`).
#[test]
fn extracted_tween_is_make_tween() {
    use duel_look::hud::tween::{make_tween, TweenOpts, EASE_SNAP};
    let d = Data::embedded();
    let got: Vec<f32> = d.tuning["*LHUD-STAMP*"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect();
    let want = make_tween(&[(0.0, None, &[1.5, -6.0]), (1.0, None, &[1.0, 0.0])], TweenOpts { dur: 0.24, curve: EASE_SNAP, base: Some(&[1.0, 0.0]), ..TweenOpts::default() });
    assert_eq!(got.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), want.iter().map(|x| x.to_bits()).collect::<Vec<_>>());
}
