//! port: duel/lisp/lhud-menu-data.lisp — the Lisp menus' tables (menu.js's MODES, FIGHTERS cards, SETTINGS, BINDS, KEYS / PADS, COLS,
//! RMENU, SCREENS, the phone's gesture card, the side titles), and lhud-menu.lisp's palette, named animations and brush paths: all read
//! from tuning.json as the extraction wrote them, never retyped. Made once at load.
use super::model::{col, f32s};
use duel_data::tuning::Value;
use duel_data::Data;

fn s<'d>(v: &'d Value) -> &'d str {
    v.as_str().unwrap_or("")
}
fn arr<'d>(d: &'d Data, k: &str) -> &'d [Value] {
    d.tuning[k].as_array().unwrap_or_else(|| panic!("tuning {k}"))
}

/// A MODE row: (EN ZH KANJI SEAL TEXT META).
pub struct ModeRow<'d> {
    pub en: &'d str,
    pub zh: &'d str,
    pub kanji: &'d str,
    pub seal: &'d str,
    pub text: &'d str,
    pub meta: Vec<&'d str>,
}

/// A SELECT card: (EN JP EMBLEM TAGLINE ((THEME ZH) x3)).
pub struct Card<'d> {
    pub en: &'d str,
    pub jp: &'d str,
    pub emblem: &'d str,
    pub tag: &'d str,
    pub ptrs: [(&'d str, &'d str); 3],
}

/// A SETTINGS row: (EN OPTIONS DROPS HELP).
pub struct SetRow<'d> {
    pub en: &'d str,
    pub opts: Vec<&'d str>,
    pub drops: bool,
    pub help: &'d str,
}

/// The phone card's text kinds (`*lm-phone*`'s class).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PhoneText {
    Big,
    Zh,
    Mono,
    Red,
}

macro_rules! cols {
    ($name:ident, $($field:ident = $key:literal),* $(,)?) => {
        /// lhud-menu*.lisp's `+C-…+` colours (tuning.json).
        pub struct $name { $(pub $field: [f32; 4]),* }
        impl $name {
            pub fn new(d: &Data) -> $name { $name { $($field: col(d, $key)),* } }
        }
    };
}

cols!(MPal,
    cap_line = "+C-CAP-LINE+", cap_bg = "+C-CAP-BG+", rule = "+C-RULE+", card_bg = "+C-CARD-BG+", card_foc = "+C-CARD-FOC+",
    ptr_bg = "+C-PTR-BG+", lm_dim = "+C-LM-DIM+", paper_eye = "+C-PAPER-EYE+", tag_line = "+C-TAG-LINE+", desc = "+C-DESC+",
    emb_foc = "+C-EMB-FOC+", press_line = "+C-PRESS-LINE+", paper_dot = "+C-PAPER-DOT+", seal_hi = "+C-SEAL-HI+",
    set_wash = "+C-SET-WASH+", set_wash0 = "+C-SET-WASH0+", bind_foc = "+C-BIND-FOC+", paper0 = "+C-PAPER0+", tone = "+C-TONE+",
    tone0 = "+C-TONE0+", grain = "+C-GRAIN+", wash0 = "+C-WASH0+", wash1 = "+C-WASH1+", streak1 = "+C-STREAK1+",
    streak2 = "+C-STREAK2+", kanji_dot = "+C-KANJI-DOT+", soul_lost = "+C-SOUL-LOST+", card_dot = "+C-CARD-DOT+",
    card_dot0 = "+C-CARD-DOT0+", ptr_front = "+C-PTR-FRONT+", sel_line = "+C-SEL-LINE+", drop = "+C-DROP+", phone = "+C-PHONE+",
    zone_hi = "+C-ZONE-HI+", zone_lo = "+C-ZONE-LO+", zone_lo_line = "+C-ZONE-LO-LINE+", thumb = "+C-THUMB+", slate = "+C-SLATE+",
);

/// The menus' tables, palette, animations and paths.
pub struct MenuData<'d> {
    pub modes: Vec<ModeRow<'d>>,
    /// `*lm-cards*` by roster index (None: no card) and `*lm-card-order*`.
    pub cards: [Option<Card<'d>>; 8],
    pub card_order: [usize; super::menu_geom::NC],
    pub diffs: [&'d str; 3],
    pub settings: Vec<SetRow<'d>>,
    pub set_extra: [(&'d str, Option<&'d str>); 2],
    pub binds: Vec<(&'d str, &'d str)>,
    pub keys: Vec<&'d str>,
    pub pads: Vec<&'d str>,
    pub cols: [&'d str; 4],
    pub kbd_rows: Vec<Vec<&'d str>>,
    pub rmenu: [(&'d str, &'d str, &'d str); 3],
    pub screens: [Option<(&'d str, &'d str)>; 7],
    pub title_sub: [&'d str; 2],
    pub title_vert: &'d str,
    pub set_p: &'d str,
    pub ctl_p: &'d str,
    pub ctl_p_phone: &'d str,
    pub combos: [(&'d str, &'d str); 3],
    pub phone: Vec<(f32, f32, PhoneText, &'d str)>,
    pub sel_who: [[&'d str; 2]; 4],
    pub c: MPal,
    pub rise: Vec<f32>,
    pub slash: Vec<f32>,
    pub pulse: Vec<f32>,
    pub inkin: Vec<f32>,
    pub hanko: Vec<f32>,
    pub stamp: Vec<f32>,
    pub thumb: Vec<f32>,
    pub pulse1: Vec<f32>,
    pub cut_ink: Vec<f32>,
    pub cut_line: Vec<f32>,
    pub brush: Vec<f32>,
    pub streak1: Vec<f32>,
    pub streak2: Vec<f32>,
    pub slash_pts: Vec<f32>,
    /// `*lm-wash-st*` / `*lm-world-st*`: the radial gradients' stops (t r g b a x 3).
    pub wash_st: [f32; 15],
    pub world_st: [f32; 15],
}

impl<'d> MenuData<'d> {
    pub fn new(d: &'d Data) -> MenuData<'d> {
        let strs = |v: &'d Value| -> Vec<&'d str> { v.as_array().map_or(vec![], |a| a.iter().map(s).collect()) };
        let modes = arr(d, "*LM-MODES*")
            .iter()
            .map(|r| ModeRow { en: s(&r[0]), zh: s(&r[1]), kanji: s(&r[2]), seal: s(&r[3]), text: s(&r[4]), meta: strs(&r[5]) })
            .collect();
        let mut cards: [Option<Card<'d>>; 8] = Default::default();
        for c in arr(d, "*LM-CARDS*") {
            let p = |i: usize| (s(&c[5][i][0]), s(&c[5][i][1]));
            cards[c[0].as_u64().unwrap() as usize] = Some(Card { en: s(&c[1]), jp: s(&c[2]), emblem: s(&c[3]), tag: s(&c[4]), ptrs: [p(0), p(1), p(2)] });
        }
        let ord = arr(d, "*LM-CARD-ORDER*");
        assert_eq!(ord.len(), super::menu_geom::NC, "*lm-card-order*: +LM-NC+ cards");
        let a3 = |k: &str| -> [&'d str; 3] { std::array::from_fn(|i| s(&arr(d, k)[i])) };
        let settings = arr(d, "*LM-SETTINGS*")
            .iter()
            .map(|r| SetRow { en: s(&r[0]), opts: strs(&r[1]), drops: r[2].as_bool() == Some(true), help: s(&r[3]) })
            .collect();
        let ex = arr(d, "*LM-SET-EXTRA*");
        let pair = |v: &'d Value| (s(&v[0]), s(&v[1]));
        let screens = std::array::from_fn(|i| arr(d, "*LM-SCREENS*").get(i).and_then(|v| v.as_array()).map(|v| (s(&v[0]), s(&v[1]))));
        let phone = arr(d, "*LM-PHONE*")
            .iter()
            .map(|r| {
                let kind = match s(&r[2]) {
                    "big" => PhoneText::Big,
                    "zh" => PhoneText::Zh,
                    "red" => PhoneText::Red,
                    _ => PhoneText::Mono,
                };
                (r[0].as_f64().unwrap() as f32, r[1].as_f64().unwrap() as f32, kind, s(&r[3]))
            })
            .collect();
        let cl = |r: f32, g: f32, b: f32| [r / 255.0, g / 255.0, b / 255.0];
        let st = |t: [f32; 3], c: [[f32; 3]; 3], a: [f32; 3]| -> [f32; 15] {
            std::array::from_fn(|i| {
                let (k, j) = (i / 5, i % 5);
                if j == 0 { t[k] } else if j == 4 { a[k] } else { c[k][j - 1] }
            })
        };
        MenuData {
            modes,
            cards,
            card_order: std::array::from_fn(|i| ord[i].as_u64().unwrap() as usize),
            diffs: a3("*LM-DIFFS*"),
            settings,
            set_extra: [(s(&ex[0][0]), ex[0][1].as_str()), (s(&ex[1][0]), ex[1][1].as_str())],
            binds: arr(d, "*LM-BINDS*").iter().map(pair).collect(),
            keys: arr(d, "*LM-KEYS*").iter().map(s).collect(),
            pads: arr(d, "*LM-PADS*").iter().map(s).collect(),
            cols: std::array::from_fn(|i| s(&arr(d, "*LM-COLS*")[i])),
            kbd_rows: arr(d, "*LM-KBD-ROWS*").iter().map(strs).collect(),
            rmenu: std::array::from_fn(|i| {
                let r = &arr(d, "*LM-RMENU*")[i];
                (s(&r[0]), s(&r[1]), s(&r[2]))
            }),
            screens,
            title_sub: std::array::from_fn(|i| s(&arr(d, "*LM-TITLE-SUB*")[i])),
            title_vert: s(&d.tuning["*LM-TITLE-VERT*"]),
            set_p: s(&d.tuning["*LM-SET-P*"]),
            ctl_p: s(&d.tuning["*LM-CTL-P*"]),
            ctl_p_phone: s(&d.tuning["*LM-CTL-P-PHONE*"]),
            combos: std::array::from_fn(|i| pair(&arr(d, "*LM-COMBOS*")[i])),
            phone,
            sel_who: std::array::from_fn(|i| {
                let r = &arr(d, "*LM-SEL-WHO*")[i];
                [s(&r[0]), s(&r[1])]
            }),
            c: MPal::new(d),
            rise: f32s(d, "*LM-RISE*"),
            slash: f32s(d, "*LM-SLASH*"),
            pulse: f32s(d, "*LM-PULSE*"),
            inkin: f32s(d, "*LM-INKIN*"),
            hanko: f32s(d, "*LM-HANKO*"),
            stamp: f32s(d, "*LM-STAMP*"),
            thumb: f32s(d, "*LM-THUMB*"),
            pulse1: f32s(d, "*LM-PULSE1*"),
            cut_ink: f32s(d, "*LM-CUT-INK*"),
            cut_line: f32s(d, "*LM-CUT-LINE*"),
            brush: f32s(d, "*LM-BRUSH*"),
            streak1: f32s(d, "*LM-STREAK1*"),
            streak2: f32s(d, "*LM-STREAK2*"),
            slash_pts: f32s(d, "*LM-SLASH-PTS*"),
            // (lhud-menu.lisp's literals: (/ 11 255f0) …)
            wash_st: st([0.0, 0.7, 1.0], [cl(11.0, 11.0, 16.0); 3], [0.28, 0.74, 0.74]),
            world_st: st([0.0, 0.45, 1.0], [cl(34.0, 38.0, 52.0), cl(22.0, 25.0, 34.0), cl(11.0, 11.0, 16.0)], [1.0; 3]),
        }
    }

    /// port: LM-CARD-NAME — the card's name of roster index R, or the dash.
    pub fn card_name(&self, r: i64) -> &'d str {
        usize::try_from(r).ok().and_then(|r| self.cards.get(r)).and_then(|c| c.as_ref()).map_or("—", |c| c.en)
    }

    /// port: LM-BIND-NAME — the name of binding CODE (1-based) in the keys' or the pads' list, else the dash.
    pub fn bind_name(&self, code: i64, pad: bool) -> &'d str {
        let l = if pad { &self.pads } else { &self.keys };
        if 0 < code && code <= l.len() as i64 { l[code as usize - 1] } else { "—" }
    }
}

/// port: LM-SEL-TITLE — SELECT's heading for phase PH and mode MODE.
pub fn sel_title(ph: i64, mode: i64) -> &'static str {
    match ph {
        0 => {
            if mode == 3 {
                "CHOOSE THE FIRST CPU"
            } else {
                "CHOOSE YOUR FIGHTER"
            }
        }
        1 => match mode {
            2 => "PLAYER 2, CHOOSE",
            1 => "CHOOSE THE DUMMY",
            3 => "CHOOSE THE SECOND CPU",
            _ => "CHOOSE THE CPU",
        },
        _ => "READY",
    }
}
