//! port: duel/lisp/lhud-data.lisp — the battle HUD's tables (hud.js FIGHTERS / MOVES / CRY / PAUSE, read from tuning.json as the
//! extraction wrote them, never retyped) and their pure lookups. A lookup that makes a string writes it into a caller's buffer
//! (`String` reserved once: 0 allocations in steady state); the rest return slices of the data.
use duel_data::tuning::Value;
use duel_data::Data;

/// One `*LHUD-FIGHTERS*` entry: (NAME KANJI SEALS FORMS FULL); SEALS `[[glyph, name] ...]`, FORMS `[[FORM, [glyph, name] ...] ...]`.
#[derive(Clone, Copy, Debug)]
pub struct Fighter<'d> {
    pub name: &'d str,
    pub kanji: &'d str,
    pub seals: Option<&'d [Value]>,
    pub forms: Option<&'d [Value]>,
    pub full: &'d str,
}

/// A seal `[glyph, name]`'s glyph and name.
pub fn seal(v: &Value) -> (&str, &str) {
    (v[0].as_str().unwrap_or(""), v[1].as_str().unwrap_or(""))
}

/// The tag's segments in drawing order: (text, jade); at most 7 (the form, " · ", three of the tag's, " · ", 近).
#[derive(Debug)]
pub struct Segs {
    pub n: usize,
    pub s: [(String, bool); 7],
}

impl Default for Segs {
    fn default() -> Segs {
        Segs { n: 0, s: std::array::from_fn(|_| (String::with_capacity(48), false)) }
    }
}

impl Segs {
    fn push(&mut self, s: &str, jade: bool) {
        let x = &mut self.s[self.n];
        x.0.clear();
        x.0.push_str(s);
        x.1 = jade;
        self.n += 1;
    }
    pub fn iter(&self) -> impl Iterator<Item = (&str, bool)> {
        self.s[..self.n].iter().map(|(s, j)| (s.as_str(), *j))
    }
}

fn strs(v: &Value) -> Vec<&str> {
    v.as_array().expect("a list").iter().map(|x| x.as_str().expect("a string")).collect()
}
fn pairs(v: &Value) -> Vec<(&str, &str)> {
    v.as_array().expect("a list").iter().map(|x| (x[0].as_str().expect("a string"), x[1].as_str().expect("a string"))).collect()
}

/// The tables (lhud-data.lisp's defparameters and the strings of the views' files), borrowed from tuning.json.
pub struct HudData<'d> {
    pub fighters: Vec<Option<Fighter<'d>>>,
    pub moves: Vec<(&'d str, &'d str)>,
    pub ptr0: &'d [Value],
    pub cry: Vec<(&'d str, &'d str)>,
    pub pause_zh: Vec<(&'d str, &'d str)>,
    pub fin_strs: Vec<&'d str>,
    pub fin_line: Vec<&'d str>,
    /// `*LHUD-WORDS*`: the gesture words and their colour (0 paper, 1 blood, 2 reiatsu).
    pub words: Vec<(&'d str, i64)>,
    pub ck_round: &'d str,
    pub ck_prac: &'d str,
    pub ey_pause: &'d str,
    pub ey_rotate: &'d str,
    pub soul_glyph: &'d str,
    /// lhud-deck.lisp: `*fs-burst*` / `*fs-max*` (爆 armed from one burst cell) and `*lhud-seal-angles*` (the stance ring).
    pub fs_burst: f32,
    pub seal_angles: [f32; 4],
}

impl<'d> HudData<'d> {
    pub fn new(d: &'d Data) -> HudData<'d> {
        let t = |k: &str| d.tuning.get(k).unwrap_or_else(|| panic!("tuning {k}"));
        let s = |k: &str| t(k).as_str().unwrap_or_else(|| panic!("tuning {k}: a string"));
        let fighters = t("*LHUD-FIGHTERS*")
            .as_array()
            .expect("*LHUD-FIGHTERS*")
            .iter()
            .map(|e| {
                e.as_array().map(|e| Fighter {
                    name: e[0].as_str().unwrap(),
                    kanji: e[1].as_str().unwrap(),
                    seals: e[2].as_array().map(|v| v.as_slice()),
                    forms: e[3].as_array().map(|v| v.as_slice()),
                    full: e[4].as_str().unwrap(),
                })
            })
            .collect();
        HudData {
            fighters,
            moves: pairs(t("*LHUD-MOVES*")),
            ptr0: t("*LHUD-PTR0*").as_array().expect("*LHUD-PTR0*"),
            cry: pairs(t("*LHUD-CRY*")),
            pause_zh: pairs(t("*LHUD-PAUSE-ZH*")),
            fin_strs: strs(t("*LHUD-FIN-STRS*")),
            fin_line: strs(t("*LHUD-FIN-LINE*")),
            words: t("*LHUD-WORDS*").as_array().unwrap().iter().map(|w| (w[0].as_str().unwrap(), w[1].as_i64().unwrap())).collect(),
            ck_round: s("*LHUD-CK-ROUND*"),
            ck_prac: s("*LHUD-CK-PRAC*"),
            ey_pause: s("*LHUD-EY-PAUSE*"),
            ey_rotate: s("*LHUD-EY-ROTATE*"),
            soul_glyph: s("+SOUL-GLYPH+"),
            fs_burst: (t("*FS-BURST*").as_f64().unwrap() as f32) / (t("*FS-MAX*").as_f64().unwrap() as f32),
            seal_angles: std::array::from_fn(|i| t("*LHUD-SEAL-ANGLES*")[i].as_f64().unwrap() as f32),
        }
    }

    /// port: LHUD-FIGHTER — the entry of the model's roster value (roster index + 1), or None.
    pub fn fighter(&self, roster1: i64) -> Option<Fighter<'d>> {
        let k = roster1 - 1;
        if 0 <= k && (k as usize) < self.fighters.len() { self.fighters[k as usize] } else { None }
    }

    /// port: LHUD-SEALS — the seals of ENTRY in FORM (its own by FORM + " " + TAG, then FORM), its sealed ones, or PTR0 (a trailing
    /// " KIN" of TAG is not part of it).
    pub fn seals(&self, entry: Option<Fighter<'d>>, form: &str, tag: &str) -> &'d [Value] {
        let Some(e) = entry else { return self.ptr0 };
        let Some(own) = e.seals else { return self.ptr0 };
        let tag = tag_kin(tag).0;
        let forms = e.forms.unwrap_or(&[]);
        fn key(f: &Value) -> &str {
            f[0].as_str().unwrap_or("")
        }
        let full = forms.iter().find(|f| {
            let k = key(f);
            k.len() == form.len() + 1 + tag.len() && k.starts_with(form) && k[form.len()..].starts_with(' ') && k.ends_with(tag)
        });
        match full.or_else(|| forms.iter().find(|f| key(f) == form)) {
            Some(f) => &f.as_array().unwrap()[1..],
            None => own,
        }
    }

    /// port: LHUD-MOVE-KANJI — the kanji of a callout's ROMAJI (case ignored), or None.
    pub fn move_kanji(&self, romaji: &str) -> Option<&'d str> {
        self.moves.iter().find(|(r, _)| r.eq_ignore_ascii_case(romaji)).map(|(_, k)| *k)
    }

    /// port: LHUD-CRY-LINE — the kanji of the line CRY ("斬月 · ZANGETSU"), the line alone when unknown, "" when none: into OUT.
    pub fn cry_line(&self, cry: &str, out: &mut String) {
        out.clear();
        if cry.is_empty() {
            return;
        }
        if let Some((_, k)) = self.cry.iter().find(|(r, _)| *r == cry) {
            out.push_str(k);
            out.push_str(" · ");
        }
        out.push_str(cry);
    }

    /// port: LHUD-PAUSE-ROW — a pause row "EN  value" split at its runs of two or more spaces: EN into EN, the rest joined by one space
    /// into VAL (false: none), and the PAUSE table's zh when there is no value.
    pub fn pause_row(&self, s: &str, en: &mut String, val: &mut String) -> (bool, Option<&'d str>) {
        en.clear();
        val.clear();
        let (mut i, n, mut k) = (0usize, s.len(), 0usize);
        while i < n {
            let cut = s[i..].find("  ").map(|c| c + i);
            let part = s[i..cut.unwrap_or(n)].trim_matches(' ');
            if !part.is_empty() {
                if k == 0 {
                    en.push_str(part);
                } else {
                    if k > 1 {
                        val.push(' ');
                    }
                    val.push_str(part);
                }
                k += 1;
            }
            i = match cut {
                Some(c) => s[c..].find(|ch| ch != ' ').map_or(n, |p| p + c),
                None => n,
            };
        }
        let has = k > 1;
        (has, if has { None } else { self.pause_zh.iter().find(|(e, _)| *e == en.as_str()).map(|(_, z)| *z) })
    }
}

/// port: LHUD-LABEL-NAME — the plate label's first part (before two spaces), upper case; "—" when empty: into OUT.
pub fn label_name(label: &str, out: &mut String) {
    out.clear();
    let n = label[..label.find("  ").unwrap_or(label.len())].trim_matches(' ');
    if n.is_empty() {
        out.push('—');
    } else {
        out.extend(n.chars().flat_map(char::to_uppercase));
    }
}

/// port: LHUD-LABEL-FORM — the plate label's form, after two or more spaces ("" when none).
pub fn label_form(label: &str) -> &str {
    label.find("  ").map_or("", |c| label[c..].trim_matches(' '))
}

/// port: LHUD-TAG-KIN — TAG without a trailing " KIN", and whether it had one.
pub fn tag_kin(tag: &str) -> (&str, bool) {
    if tag.len() > 4 && tag.ends_with(" KIN") { (&tag[..tag.len() - 4], true) } else { (tag, false) }
}

/// port: LHUD-MARK-TAG-P — Yamamoto's Bankai marks tag ("MARK 13")?
pub fn mark_tag_p(tag: &str) -> bool {
    tag.len() > 5 && tag.starts_with("MARK ")
}

/// port: LHUD-MARKS — the marks drawn by the pointer ("MARK 13" -> 東 南): into OUT, their count.
pub fn marks(tag: &str, out: &mut [&str; 3]) -> usize {
    const K: [&str; 3] = ["東", "西", "南"];
    let mut n = 0;
    if mark_tag_p(tag) {
        for (i, k) in K.iter().enumerate() {
            if tag[5..].contains(char::from(b'1' + i as u8)) {
                out[n] = k;
                n += 1;
            }
        }
    }
    n
}

/// port: LHUD-KIT-KIND — the kit strip under the bar by the tag: 1 NOME, 2 UDE, 3 KAIHO, 4 HEAT, 5 GOKUEN, 0 none.
pub fn kit_kind(tag: &str) -> i64 {
    match tag {
        "NOME" => 1,
        "UDE" => 2,
        "KAIHO" => 3,
        "HEAT" => 4,
        "GOKUEN" => 5,
        "COLD" => 6,
        "HAKKA" => 7,
        "FROST0" => 8,
        "FROST1" => 9,
        "FROST2" => 10,
        "FROST3" => 11,
        // Lille's (hud/barro.rs): the base form's pips and eyes, the awakened forms' wings
        _ => super::barro::kind_of(tag),
    }
}

/// port: LHUD-TAG-SEGMENTS — hud.js tagHTML as segments (text, jade), upper case: the form, a jade " · ", then the tag (風死 ·
/// IN HAND / THROWN / RETURNING, 分身 · ×N, nothing for a kit strip's kind or Yamamoto's marks, else the tag itself); a trailing
/// " KIN" adds a jade " · " and 近. Into OUT.
pub fn tag_segments(label: &str, tag: &str, out: &mut Segs) {
    out.n = 0;
    let (tg, kin) = tag_kin(tag);
    let form = label_form(label);
    if !form.is_empty() {
        out.push("", false);
        out.s[0].0.extend(form.chars().flat_map(char::to_uppercase));
        out.push(" · ", true); // (dropped below when no tag follows)
    }
    let at = out.n;
    let digit = (tg.len() > 9 && tg.starts_with("BUNSHIN x")).then(|| tg[9..].chars().next().and_then(|c| c.to_digit(10))).flatten();
    match tg {
        "KAZESHINI IN" | "KAZESHINI OUT" | "KAZESHINI ..." => {
            out.push("風死", false);
            out.push(" · ", true);
            out.push(match tg { "KAZESHINI IN" => "IN HAND", "KAZESHINI OUT" => "THROWN", _ => "RETURNING" }, false);
        }
        _ if digit.is_some() => {
            out.push("分身", false);
            out.push(" · ", true);
            out.push("×", false);
            out.s[out.n - 1].0.push(char::from(b'0' + digit.unwrap() as u8));
        }
        _ if tg.is_empty() || kit_kind(tg) != 0 => {}
        _ if mark_tag_p(tg) => {}
        _ => {
            out.push("", false);
            out.s[out.n - 1].0.extend(tg.chars().flat_map(char::to_uppercase));
        }
    }
    if kin {
        if out.n > at {
            out.push(" · ", true);
        }
        out.push("近", false);
    }
    if at > 0 && out.n == at {
        out.n = 1; // (the form alone)
    }
}

/// port: LHUD-FULL-NAME — the intro's column: the fighter's full name, else LHUD-LABEL-NAME of LABEL. Into OUT.
pub fn full_name(entry: Option<Fighter>, label: &str, out: &mut String) {
    match entry {
        Some(e) => {
            out.clear();
            out.push_str(e.full);
        }
        None => label_name(label, out),
    }
}
