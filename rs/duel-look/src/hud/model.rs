//! port: duel/lisp/lhud-model.lisp — the battle HUD's view of the model and its shared look: the model (webhud.lisp's `*hud-sent*`
//! / `*hud-strs*`: what WEBHUD-SYNC writes, the one thing the HUD reads of the game), the per-side derived strings (remade only when
//! a source string changed), the palette and the named animations (tuning.json's, as extracted), and the small helpers of every view.
use super::data::{self, Fighter, HudData, Segs};
use super::paint::Paint;
use duel_data::tuning::Value;
use duel_data::Data;

/// The model's value count (`*hud-sent*`: DUEL_WEBUI §7's 30100 + i) and string count (`*hud-strs*`: 30220 + i).
pub const HV_N: usize = 200;
pub const HS_N: usize = 64;

/// webhud.lisp `*hud-sent*` (every value -1 at load) and `*hud-strs*` ("" for NIL: the views read NIL and "" alike).
pub struct HudModel {
    pub v: [i64; HV_N],
    pub s: [String; HS_N],
}

impl Default for HudModel {
    fn default() -> HudModel {
        HudModel { v: [-1; HV_N], s: std::array::from_fn(|_| String::with_capacity(64)) }
    }
}

impl HudModel {
    /// HV.
    #[inline]
    pub fn hv(&self, k: usize) -> i64 {
        self.v[k]
    }
    /// HSTR.
    #[inline]
    pub fn hstr(&self, i: usize) -> &str {
        &self.s[i]
    }
    /// port: webhud.lisp WEBHUD-PUT-STR — the model's string I := S (written only when it differs: 0 allocations once reserved).
    pub fn put_str(&mut self, i: usize, s: &str) {
        if self.s[i] != s {
            self.s[i].clear();
            self.s[i].push_str(s);
        }
    }
    /// HV-DECK-P: the phone's deck up (V0 bit 8).
    pub fn deck_p(&self) -> bool {
        self.v[0] & 8 != 0
    }
    /// HV-LEFT-P: the left hand (V42).
    pub fn left_p(&self) -> bool {
        self.v[42] == 1
    }
    /// HV-PRACTICE-P (V0 bit 16).
    pub fn practice_p(&self) -> bool {
        self.v[0] & 16 != 0
    }
}

/// SIDE-O: the side's offset in the model.
#[inline]
pub fn side_o(side: usize) -> usize {
    50 + 30 * side
}

/// `*lhud-side*`'s entry: the derived strings of one side, remade by LHUD-MODEL-UPDATE when the label, tag, roster or callout changed.
pub struct Side<'d> {
    /// [0] [1] [9]: what they were made from (`fresh`: never made: the Lisp's :none).
    pub label: String,
    pub tag: String,
    pub roster: i64,
    pub fresh: bool,
    /// [2] the fighter entry, [3] the name, [4] the tag segments, [5] the seals, [8] the kit strip's kind, [10] Yamamoto's marks.
    pub entry: Option<Fighter<'d>>,
    pub name: String,
    pub segs: Segs,
    pub seals: &'d [Value],
    pub kind: i64,
    pub marks: [&'static str; 3],
    pub nmarks: usize,
    /// [6] the callout romaji seen, [7] its kanji.
    pub rom: String,
    pub kan: Option<&'d str>,
}

impl<'d> Side<'d> {
    pub fn new(hd: &HudData<'d>) -> Side<'d> {
        Side {
            label: String::with_capacity(64),
            tag: String::with_capacity(64),
            roster: 0,
            fresh: true,
            entry: None,
            name: String::with_capacity(64),
            segs: Segs::default(),
            seals: hd.ptr0,
            kind: 0,
            marks: [""; 3],
            nmarks: 0,
            rom: String::with_capacity(64),
            kan: None,
        }
    }
}

/// port: LHUD-MODEL-UPDATE — each side's derived strings when the model's label, tag, roster or callout changed (by content: the
/// strings are a pure function of them).
pub fn model_update<'d>(hd: &HudData<'d>, m: &HudModel, sides: &mut [Side<'d>; 2]) {
    for (side, c) in sides.iter_mut().enumerate() {
        let o = side_o(side);
        let (label, tag, r, rom) = (m.hstr(4 * side), m.hstr(4 * side + 1), m.hv(o), m.hstr(4 * side + 2));
        if c.fresh || c.label != label || c.tag != tag || c.roster != r {
            let entry = hd.fighter(r);
            c.fresh = false;
            c.label.clear();
            c.tag.clear();
            c.label.push_str(label);
            c.tag.push_str(tag);
            c.roster = r;
            c.entry = entry;
            match entry {
                Some(e) => {
                    c.name.clear();
                    c.name.push_str(e.name);
                }
                None => data::label_name(label, &mut c.name),
            }
            data::tag_segments(label, tag, &mut c.segs);
            c.seals = hd.seals(entry, data::label_form(label), tag);
            c.kind = data::kit_kind(tag);
            c.nmarks = data::marks(tag, &mut c.marks);
        }
        if c.rom != rom {
            c.rom.clear();
            c.rom.push_str(rom);
            c.kan = hd.move_kanji(rom);
        }
    }
}

// ---------------------------------------------------------------- the look: colours and named animations (tuning.json)

pub(crate) fn col(d: &Data, k: &str) -> [f32; 4] {
    let v = d.tuning.get(k).and_then(|v| v.as_array()).unwrap_or_else(|| panic!("tuning {k}: a colour"));
    std::array::from_fn(|i| v[i].as_f64().unwrap() as f32)
}

pub(crate) fn f32s(d: &Data, k: &str) -> Vec<f32> {
    d.tuning.get(k).and_then(|v| v.as_array()).unwrap_or_else(|| panic!("tuning {k}: a vector")).iter().map(|x| x.as_f64().unwrap() as f32).collect()
}

macro_rules! table {
    ($name:ident, $ty:ty, $f:ident, $($field:ident = $key:literal),* $(,)?) => {
        /// The `+C-…+` / `*LH…*` values the views use, read from tuning.json.
        pub struct $name { $(pub $field: $ty),* }
        impl $name {
            pub fn new(d: &Data) -> $name { $name { $($field: $f(d, $key)),* } }
        }
    };
}

table!(Pal, [f32; 4], col,
    paper = "+C-PAPER+", steel = "+C-STEEL+", stone = "+C-STONE+", blood = "+C-BLOOD+", jade = "+C-JADE+", white = "+C-WHITE+",
    ink = "+C-INK+", reiatsu = "+C-REIATSU+", burst_b = "+C-BURST-B+", burst_o = "+C-BURST-O+", shade = "+C-SHADE+",
    bar_bg = "+C-BAR-BG+", bar_line = "+C-BAR-LINE+", fill_lo = "+C-FILL-LO+", low_hi = "+C-LOW-HI+", grid = "+C-GRID+",
    slash = "+C-SLASH+", dot = "+C-DOT+", glow = "+C-GLOW+", reserve = "+C-RESERVE+", reserve_tick = "+C-RESERVE-TICK+",
    cell = "+C-CELL+", pink = "+C-PINK+", drive = "+C-DRIVE+", redlab = "+C-REDLAB+", seal_line = "+C-SEAL-LINE+",
    pip = "+C-PIP+", pip_line = "+C-PIP-LINE+", kai0 = "+C-KAI0+", kai2 = "+C-KAI2+", ude0 = "+C-UDE0+", ude2 = "+C-UDE2+",
    heat_hot = "+C-HEAT-HOT+", tab = "+C-TAB+", tab_line = "+C-TAB-LINE+", tab_dot = "+C-TAB-DOT+", clock_shade = "+C-CLOCK-SHADE+",
    scale_mark = "+C-SCALE-MARK+", ringbg = "+C-RINGBG+", hkey = "+C-HKEY+", trail0 = "+C-TRAIL0+", word_shadow = "+C-WORD-SHADOW+",
    black = "+C-BLACK+", shade5 = "+C-SHADE5+", shade45 = "+C-SHADE45+", fin0 = "+C-FIN0+", fin1 = "+C-FIN1+", pz_ey = "+C-PZ-EY+",
    pz_no = "+C-PZ-NO+", pz_rule = "+C-PZ-RULE+", blot = "+C-BLOT+", dim = "+C-DIM+",
    deck0 = "+C-DECK0+", deck1 = "+C-DECK1+", deck2 = "+C-DECK2+", deckdot = "+C-DECKDOT+", zl = "+C-ZL+", zlk = "+C-ZLK+",
    sp_empty = "+C-SP-EMPTY+", sp_short = "+C-SP-SHORT+", rv_rim = "+C-RV-RIM+", rv_ring1 = "+C-RV-RING1+", lvl0 = "+C-LVL0+",
    lvl1 = "+C-LVL1+", lvlw1 = "+C-LVLW1+", tick = "+C-TICK+", tick_in = "+C-TICK-IN+", trk = "+C-TRK+", readyglow = "+C-READYGLOW+",
    night = "+C-NIGHT+", burst_w = "+C-BURST-W+", seal_bg = "+C-SEAL-BG+",
);

table!(Tweens, Vec<f32>, f32s,
    shatter = "*LHUD-SHATTER*", stake = "*LHUD-STAKE*", write = "*LHUD-WRITE*", ink = "*LHUD-INK*", trail = "*LHUD-TRAIL*",
    trail_cut = "*LHUD-TRAIL-CUT*", gname = "*LHUD-GNAME*", gname_y = "*LHUD-GNAME-Y*", brush_kv = "*LH-BRUSH-KV*",
    fade_side = "*LH-FADE-SIDE*", fade_vs = "*LH-FADE-VS*", ready_r = "*LH-READY-R*", ready_k = "*LH-READY-K*", slash = "*LH-SLASH*",
    brush_kk = "*LH-BRUSH-KK*", splat = "*LH-SPLAT*", fade_ko = "*LH-FADE-KO*", rise = "*LH-RISE*", strip = "*LH-STRIP*",
    fromtab = "*LH-FROMTAB*", pool = "*LHUD-POOL*", blot = "*LHUD-BLOT*", splat_pts = "*LHUD-SPLAT-PTS*",
    arm = "*LHUD-ARM*", deny = "*LHUD-DENY*", dip = "*LHUD-DIP*", kak = "*LHUD-KAK*", stamp = "*LHUD-STAMP*",
);

/// `*lhud-flame*`'s three hd-flame tweens (by nth-child).
pub fn flames(d: &Data) -> [Vec<f32>; 3] {
    let v = d.tuning.get("*LHUD-FLAME*").and_then(|v| v.as_array()).expect("tuning *LHUD-FLAME*");
    std::array::from_fn(|i| v[i].as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect())
}

/// The faces (+F-DISPLAY+ … +F-SANS+).
pub const F_DISPLAY: i32 = 0;
pub const F_MONO: i32 = 1;
pub const F_KANJI: i32 = 2;
pub const F_SANS: i32 = 3;

// ---------------------------------------------------------------- small helpers of every view

/// F-FLOOR+: the nearest whole device pixel, `floorf(x + 0.5f)`.
#[inline]
pub fn ffl(x: f32) -> f32 {
    duel_sim::math::f_floor(x + 0.5)
}

/// COL-MIX!: A blended toward B by K (every channel and the alpha).
#[inline]
pub fn col_mix(a: [f32; 4], b: [f32; 4], k: f32) -> [f32; 4] {
    std::array::from_fn(|i| a[i] + k * (b[i] - a[i]))
}

/// COL-ALPHA! on a copy.
#[inline]
pub fn alpha(mut c: [f32; 4], a: f32) -> [f32; 4] {
    c[3] = a;
    c
}

/// TW: a CSS transition's value, FROM -> TO along curve K over DUR s from T0 (before T0: FROM).
#[inline]
pub fn tw(k: i32, from: f32, to: f32, t0: f32, dur: f32, now: f32) -> f32 {
    let u = (now - t0) / dur;
    if u <= 0.0 {
        from
    } else if u >= 1.0 {
        to
    } else {
        from + (to - from) * super::tween::ease(k, u)
    }
}

impl Paint {
    /// TEXT-W: the advance of S in FACE at SIZE px with letter SPACING (em).
    pub fn text_w(&mut self, s: &str, face: i32, size: f32, spacing: f32) -> f32 {
        self.pen(0.0, 0.0, size).spacing(spacing);
        self.measure(s, face);
        self.pen.width
    }

    /// ROW-H: a flex row's height with align-items: baseline; ITEMS are (FACE SIZE LH) line boxes. The height and the baseline's depth
    /// from the row's top (`*lhud-row*` [0]).
    pub fn row_h(&self, items: &[(i32, f32, f32)]) -> (f32, f32) {
        let mut amax = f32::NAN;
        for (i, &(f, s, l)) in items.iter().enumerate() {
            let a = self.line_baseline(f, s, l);
            amax = if i == 0 { a } else { duel_sim::math::f_max(amax, a) };
        }
        let mut d = f32::NAN;
        for (i, &(f, s, l)) in items.iter().enumerate() {
            let x = s * l - self.line_baseline(f, s, l);
            d = if i == 0 { x } else { duel_sim::math::f_max(d, x) };
        }
        (amax + d, amax)
    }
}

/// CL ROUND of an integer by a positive integer (ties to even).
pub fn round_div(a: i64, b: i64) -> i64 {
    let q = a.div_euclid(b);
    let r2 = 2 * (a - q * b);
    if r2 > b || (r2 == b && q % 2 != 0) { q + 1 } else { q }
}
