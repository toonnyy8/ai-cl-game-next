//! port: duel/lisp/webhud.lisp — the battle screens' model: the two plates, the timer, the combo, the callout, the prompt, the intro
//! and the finish, as integers in `HudModel.v` and strings in `HudModel.s`. `Web::sync` (WEBHUD-SYNC) is the one writer, once a frame
//! at FLOW-UPDATE's end (`LookSink::flow_sync`); the HUD only reads it. Outside the sim step; reads the match, writes nothing of it.
use super::model::HudModel;
use crate::canvas::Bcap;
use duel_data::tuning::Value;
use duel_data::Data;
use duel_sim::cine::CineName;
use duel_sim::components::{Burst, Cls, Contact, Flow, Phase, State};
use duel_sim::ecs::Entity;
use duel_sim::fighter::{gauges_red_p, kit_of, mv};
use duel_sim::kit::{kit_core_move, kit_sp_cost, kit_sp_free_p, mv_total, Role};
use duel_sim::state::{Match, Mode, Winner};

/// E's fighter component.
fn fighter(m: &Match, e: Entity) -> &duel_sim::components::Fighter {
    m.fighter.get(e).expect("a fighter")
}

/// %HROUND: lrintf (ties to even).
#[inline]
fn hround(x: f32) -> i64 {
    x.round_ties_even() as i64
}

/// ICHIGO-HUD-TAG's labels (ichigo.lisp `*ic-bunshin-labels*`).
const BUNSHIN: [&str; 4] = ["BUNSHIN x0", "BUNSHIN x1", "BUNSHIN x2", "BUNSHIN x3"];

/// webhud.lisp's state: the serials it publishes and what it saw last frame.
pub struct Web<'d> {
    /// `*web-refused*` / `*web-break*`: per side, the last refused SP press's / breakthrough's serial (WEBHUD-REFUSED! / -BREAK!).
    pub refused: [i64; 2],
    pub brk: [i64; 2],
    /// `*web-seen*`: [side] the callout's frames last frame, [2 + side] the callout serial, [4 + side] the combo serial, [6 + side]
    /// the combo's hits last frame.
    seen: [i64; 8],
    /// `*web-callout*`: the callout string last seen per side.
    callout: [Option<&'static str>; 2],
    /// `*web-paused*`, and the screens' pause rows serial last written (`*pause-dirty*`).
    paused: bool,
    pause_seen: u32,
    /// `*web-caption*`: the last title of a cinematic whose 2D layer is the HUD's.
    pub caption: Option<Bcap<'d>>,
    /// KEY-PROMPT's texts (:sp-keys :p-key :awaken-keys) per side x device (2 side + 1 for the pad), and the bindings they were made
    /// from (`*prompt-cache*`: made again after a rebind; `refresh_keys`).
    keys: [[String; 3]; 4],
    keys_of: Option<duel_sim::control::Bindings>,
    /// `*web-seen-f*`: [0] TOUCH-GLYPH-T last published, [1] its serial (a float count).
    seen_f: [f32; 2],
    /// The HAND row's place in the SETTINGS (`*hand*` :left = option 0).
    hand_row: usize,
}

/// port: control.lisp BIND-LABEL — how a bound key / pad button NAME reads on screen: `*bind-labels*`' own, KP1 for :kp-1, else its
/// name in capitals.
fn bind_label(d: &Data, name: &str) -> String {
    let labels: &Vec<Value> = d.tuning["*BIND-LABELS*"].as_array().expect("*BIND-LABELS*");
    if let Some(l) = labels.chunks(2).find(|kv| kv[0].as_str() == Some(name)) {
        return l[1].as_str().unwrap().to_string();
    }
    let up = name.to_uppercase();
    if up.len() > 3 && up.starts_with("KP-") { up.replace('-', "") } else { up }
}

impl<'d> Web<'d> {
    pub fn new(d: &Data) -> Web<'d> {
        let rows = d.tuning["*SETTINGS*"].as_array().expect("*SETTINGS*");
        let hand_row = rows.iter().position(|r| r[0] == "hand").expect("the HAND row");
        let keys = Default::default();
        Web { refused: [0; 2], brk: [0; 2], seen: [0; 8], callout: [None; 2], paused: false, pause_seen: 0, caption: None, keys, keys_of: None, seen_f: [0.0; 2], hand_row }
    }

    /// port: control.lisp KEY-PROMPT's cache — the prompt's key strings from M's live bindings, made again only when they changed since
    /// (REBIND / RESET-BINDINGS fill `*prompt-cache*` with NIL): a frame without a rebind allocates nothing.
    pub fn refresh_keys(&mut self, m: &Match) {
        if self.keys_of == Some(m.binds) {
            return;
        }
        let (d, b) = (m.data, &m.binds);
        let name = |list: &str, i: u8| d.tuning[list][i as usize].as_str().expect("a bound name");
        for side in 0..2 {
            for pad in [false, true] {
                // (`*bind-actions*` rows: 4 quick, 6 mod, 7 awaken)
                let n = |r: usize| {
                    bind_label(d, if pad { name("*BIND-PADS*", b.pad[side][r]) } else { name("*BIND-KEYS*", b.key[side][r]) })
                };
                let (md, q, aw) = (n(6), n(4), n(7));
                self.keys[2 * side + pad as usize] = [format!("{md} + {q}"), aw.clone(), format!("{md} + {aw}")];
            }
        }
        self.keys_of = Some(m.binds);
    }

    /// KEY-PROMPT's :sp-keys :p-key :awaken-keys for SIDE on the keyboard or (PAD) his pad (as `refresh_keys` last made them).
    pub fn prompt_keys(&self, side: usize, pad: bool) -> &[String; 3] {
        &self.keys[2 * side + pad as usize]
    }

    /// port: WEBHUD-REFUSED! — SIDE's SP press was refused (feedback's :refused): bump its serial.
    pub fn refused(&mut self, side: usize) {
        self.refused[side] = (self.refused[side] + 1) & 1023;
    }
    /// port: WEBHUD-BREAK! — SIDE lost flash-step to a breakthrough (feedback's :sp-break): bump his serial.
    pub fn brk(&mut self, side: usize) {
        self.brk[side] = (self.brk[side] + 1) & 1023;
    }

    /// port: WEBHUD-SYNC — this frame's battle into MODEL. CAPTION: the cinematic's title now (`*caption*`), WIN the window (px), PADS
    /// the open pads (bit P: PAD-CONNECTED-P of pad P). Some(name): a path not ported yet (a Hisagi / Yamamoto HUD hook: M4).
    pub fn sync(&mut self, md: &mut HudModel, m: &Match, caption: Option<Bcap<'d>>, win: (u32, u32), pads: u8) -> Option<&'static str> {
        self.refresh_keys(m);
        let portrait = win.1 > win.0;
        let mut unported = None;
        let alive = |e: Entity| m.ents.alive(e) && m.fighter.get(e).is_some();
        let battle = duel_sim::flow::battle_p(m) && alive(m.p1) && alive(m.p2);
        let paused = battle && m.paused && m.flow == Flow::Battle;
        let cname = m.cine.as_ref().map(|c| c.name);
        let web_cine = matches!(cname, Some(CineName::Intro | CineName::Ko | CineName::Time));
        let one = m.settings.one_hand;
        let v = &mut md.v;
        v[0] = if battle {
            1 | if m.cine.is_some() { 2 } else { 0 }
                | if paused { 4 } else { 0 }
                | if one && portrait && m.flow == Flow::Battle { 8 } else { 0 }
                | if m.mode == Mode::Practice { 16 } else { 0 }
                | if web_cine { 32 } else { 0 }
                | if one && !portrait { 64 } else { 0 }
        } else {
            0
        };
        if battle {
            if web_cine && let Some(c) = caption {
                if self.caption != Some(c) {
                    md.put_str(30, c.reading.unwrap_or(""));
                    md.put_str(31, c.sub.unwrap_or(""));
                }
                self.caption = Some(c);
            }
            md.v[1] = if m.mode == Mode::Practice { -1 } else { 999.min((m.timer.max(0) + 59) / 60) };
            for (e, o) in [(m.p1, 50), (m.p2, 80)] {
                if let Some(u) = self.side(md, m, e, o) {
                    unported.get_or_insert(u);
                }
            }
            let human = |e: Entity| m.fighter.get(e).is_some_and(|f| f.brain.is_none());
            let h = if human(m.p1) { Some(m.p1) } else if human(m.p2) { Some(m.p2) } else { None };
            match h {
                Some(h) if m.flow == Flow::Battle && m.cine.is_none() && !paused => {
                    let (kind, arg, key, as_) = self.prompt(m, h, pads);
                    (md.v[2], md.v[3]) = (kind, arg);
                    md.put_str(8, key.unwrap_or(""));
                    md.put_str(9, as_.unwrap_or(""));
                }
                _ => md.v[2] = 0,
            }
            if one {
                self.deck(md, m, win);
            }
            md.v[14] = match m.cine.as_ref() {
                Some(c) if c.name == CineName::Intro => match c.cf {
                    ..120 => 1,
                    ..225 => 2,
                    ..250 => 3,
                    _ => 4,
                },
                _ => 0,
            };
            let ko = cname == Some(CineName::Ko);
            let tm = cname == Some(CineName::Time);
            let won = match m.winner {
                Some(Winner::Side(s)) => Some(s),
                _ => None,
            };
            md.v[15] = if ko { 1 } else if tm && won.is_some() { 2 } else if tm { 3 } else { 0 };
            md.v[16] = match (won, m.cine.as_ref()) {
                (Some(s), _) => s,
                (None, Some(c)) if ko && m.fighter.get(c.a).is_some() => fighter(m, c.a).side,
                _ => 2,
            };
            if paused {
                // port: WEBHUD-PAUSE — the rows (S10 + i: flow.lisp PAUSE-ITEMS, V18 of them, a new V19 serial) when the pause opens or
                // a row changed (`*pause-dirty*`: the screens' rows serial moved), the cursor V17 (`*menu*`)
                if !self.paused || self.pause_seen != m.scr.pause_rows {
                    self.pause_seen = m.scr.pause_rows;
                    let mut keys = [duel_sim::screens::PauseKey::Resume; 5];
                    let n = duel_sim::screens::pause_keys(m, &mut keys);
                    for (i, &k) in keys[..n].iter().enumerate() {
                        md.put_str(10 + i, duel_sim::screens::pause_label(m, k));
                    }
                    md.v[18] = n.min(20) as i64;
                    md.v[19] = (md.v[19] + 1) & 1023;
                }
                md.v[17] = m.scr.menu;
            }
        }
        self.paused = paused;
        unported
    }

    /// port: WEBHUD-DECK — the deck's spots in permille of the window W x H (V30-V43: the deck rect, the line's ends, 爆 and 止, the hand,
    /// the pad's top), the last recognised gesture as an event (V5 serial, V6 kind, V7-V8 where, V9-V10 its stroke; not the rest), the
    /// Kikon hold ring under a thumb held in the SP zone during an NS / AS (V11-V13), 爆's state bits (V4).
    fn deck(&mut self, md: &mut HudModel, m: &Match, win: (u32, u32)) {
        let (wf, hf) = (win.0.max(1) as f32, win.1.max(1) as f32);
        let t = &m.thumb;
        let (dk, dr) = (&t.deck, &t.rect);
        let px = |x: f32| hround((1000.0 * x) / wf);
        let py = |y: f32| hround((1000.0 * y) / hf);
        let v = &mut md.v;
        (v[30], v[31], v[32], v[33]) = (px(dr[0]), py(dr[1]), px(dr[2]), py(dr[3]));
        (v[34], v[35]) = (hround(1000.0 * t.split_at[0]), hround(1000.0 * t.split_at[1]));
        (v[36], v[37], v[38]) = (px(dk[4 + 21]), py(dk[5 + 21]), px(dk[6 + 21])); // chip 7
        (v[39], v[40], v[41]) = (px(dk[4 + 18]), py(dk[5 + 18]), px(dk[6 + 18])); // chip 6
        v[42] = (m.settings.ix[self.hand_row] == 0) as i64;
        v[43] = py(dk[1]); // the pad's top: the deck's paper is drawn up to it
        let sf = &mut self.seen_f;
        if t.glyph_t != sf[0] && t.glyph != 5 {
            sf[1] = if sf[1] > 1000.0 { 1.0 } else { 1.0 + sf[1] };
            (v[6], v[7], v[8], v[9], v[10]) = (t.glyph, px(t.glyph_x), py(t.glyph_y), px(t.fx), py(t.fy));
            v[5] = hround(sf[1]);
        }
        sf[0] = t.glyph_t;
        let p1 = m.ents.alive(m.p1).then(|| m.fighter.get(m.p1)).flatten();
        let ring = p1.is_some_and(|f| duel_sim::core_sim::core_touch_sp_p(m) && f.state == State::Move && matches!(f.cls, Some(Cls::Ns | Cls::As)));
        v[11] = ring as i64;
        if ring {
            (v[12], v[13]) = (px(t.ox), py(t.oy));
        }
        let alive = m.ents.alive(m.p1);
        let burst = if alive { m.gauges.get(m.p1).and_then(|g| g.burst) } else { None };
        v[4] = (crate::touch::onehand::rv_ready_p(m) as i64)
            | if t.rv_slot && t.rv_hold && !t.rv_down { 2 } else { 0 }
            | if t.rv_slot { 4 } else { 0 }
            | if alive && duel_sim::gauges::burst_ok_p(m, m.p1).is_some() { 8 } else { 0 }
            | match burst {
                Some(Burst::White) => 16,
                Some(Burst::Blue) => 32,
                Some(Burst::Orange) => 64,
                _ => 0,
            };
    }

    /// port: WEBHUD-SIDE — side E's plate values at offset O.
    fn side(&mut self, md: &mut HudModel, m: &Match, e: Entity, o: usize) -> Option<&'static str> {
        let k = &m.knobs;
        let f = fighter(m, e);
        let g = m.gauges.get(e).expect("gauges");
        let kit = kit_of(m, e);
        let side = f.side as usize;
        let of = m.fighter.get(f.opp);
        let rmax = g.reishi_max.max(1);
        let reishi = g.reishi;
        let (fs, aw) = (g.fs, g.awaken);
        let core = true; // (every kit of the data has :core: kits.json's Core is required)
        let v = &mut md.v;
        v[o] = 1 + m.data.kits.roster.iter().position(|r| r.eq_ignore_ascii_case(&kit.character)).map_or(-1, |p| p as i64);
        v[o + 1] = match reishi {
            duel_sim::cl::Num::I(r) => (1000 * r.max(0)) / rmax,
            duel_sim::cl::Num::F(r) => duel_sim::cl::truncate_f32((1000.0 * r.max(0.0)) / rmax as f32),
        };
        v[o + 2] = gauges_red_p(k, g) as i64;
        v[o + 3] = g.konpaku;
        v[o + 4] = at_stake(m, e);
        v[o + 6] = hround((1000.0 * fs) / k.fs_max);
        v[o + 7] = if g.awakened { hround((1000.0 * g.drive) / k.drive_max) } else { hround((1000.0 * aw) / k.awaken_max) };
        v[o + 8] = if g.awakened || kit.awakening {
            2
        } else if aw >= k.awaken_max {
            1 // (no kit's :core has :no-awaken)
        } else {
            0
        };
        let is_move = f.state == State::Move;
        v[o + 9] = if core { duel_sim::core::core_clamp_pointer(k, if f.tmp > 0 && is_move { f.tmp } else { f.ptr }) } else { 0 };
        v[o + 24] = 0;
        v[o + 25] = if g.burst == Some(Burst::Blue) { hround((1000.0 * g.burn) / k.fs_max) } else { 0 };
        let mv_on = core && is_move && matches!(f.cls, Some(Cls::Ns | Cls::As)) && !f.sp_back;
        let (paid, cost) = if mv_on { (f.sp_paid, f.sp_cost) } else { (0.0, 0.0) };
        let ptr = if core { duel_sim::core::core_clamp_pointer(k, f.ptr) } else { 0 };
        let nmv = (core && ptr > 0 && g.burst.is_none() && !kit_sp_free_p(kit)).then(|| kit_core_move(m.data, kit, Role::Ns, ptr)).flatten();
        let nc = nmv.map_or(0.0, |x| kit_sp_cost(kit, Some(x)).unwrap_or(0.0));
        v[o + 26] = hround((1000.0 * paid) / k.fs_max);
        v[o + 27] = hround((1000.0 * nc) / k.fs_max);
        v[o + 28] = if cost > 0.0 { hround(1000.0 * (0.5 + 0.5 * duel_sim::math::f_min(1.0, paid / cost))) } else { 1000 };
        v[o + 29] = self.refused[side];
        v[o + 5] = self.brk[side];
        v[o + 22] = if g.awakened { 0 } else { hround((1000.0 * g.sub) / k.sub_max) };
        v[o + 23] = if g.awakened {
            if g.drive >= k.drive_max { 3 } else { 2 }
        } else if aw >= k.awaken_max && g.sub > 0.0 {
            1
        } else {
            0
        };
        // the combo E deals: the victim's hits (from the second, PRACTICE's from the first, with damage)
        let seen = &mut self.seen;
        if let Some(of) = of {
            let (hits, dmg) = (of.combo_hits, of.combo_dmg);
            if hits != seen[6 + side] && hits > if m.mode == Mode::Practice { 0 } else { 1 } && dmg > 0 {
                (v[o + 10], v[o + 11]) = (hits, dmg);
                v[o + 12] = hround(1000.0 * duel_sim::rules::combo_scale(k, 1.max(hits - of.combo_from), false));
                seen[4 + side] = (seen[4 + side] + 1) & 1023;
                v[o + 13] = seen[4 + side];
            }
            seen[6 + side] = hits;
        }
        // the callout: a new string, or its frames reset
        let st = f.callout.map(|s| s.0);
        let ct = f.callout_t;
        if let Some(s) = st
            && ct > 0
            && (self.callout[side] != Some(s) || ct > seen[side])
        {
            seen[2 + side] = (seen[2 + side] + 1) & 1023;
            md.v[o + 14] = seen[2 + side];
            md.put_str(2 + 4 * side, s);
        }
        (self.callout[side], self.seen[side]) = (st, ct);
        let base = m.data.kits.kits.get(&kit.character).and_then(|f| f.get("base"));
        let meter = Some(&kit.meter).filter(|x| !meter_nil(x)).or(base.map(|b| &b.meter).filter(|x| !meter_nil(x)));
        let v = &mut md.v;
        v[o + 15] = if meter.is_some() { hround(g.meter) } else { 0 };
        v[o + 16] = meter.and_then(|x| x.max).unwrap_or(0) as i64;
        v[o + 20] = 0; // (no meter has a :ladder)
        v[o + 21] = if kit.burn <= 0.0 { 0 } else if reishi.le(1) { 2 } else { 1 };
        v[o + 17] = g.best_combo;
        v[o + 18] = g.kikons;
        v[o + 19] = if f.brain.is_some() { 0 } else { 1 };
        // the label (KIT-HUD's "NAME  FORM") and the tag (WEBHUD-TAG)
        let s = &mut md.s[4 * side];
        if !(s.starts_with(kit.name.as_str()) && label_rest_eq(&s[kit.name.len()..], kit)) {
            s.clear();
            s.push_str(&kit.name);
            if kit.form != "base" {
                s.push_str("  ");
                s.push_str(&kit.form_name);
            }
        }
        let (tag, un) = webhud_tag(m, e, kit, meter);
        md.put_str(1 + 4 * side, tag);
        un
    }

    /// port: WEBHUD-PROMPT — the prompt for human E: kind (0 none, 1 the Kikon's hold, 2 SP -> AS n, 3 a Burst, 4 the awakening), its
    /// arg, the key string (None on the phone), the AS's romaji.
    fn prompt(&self, m: &Match, e: Entity, pads: u8) -> (i64, i64, Option<&str>, Option<&'static str>) {
        let f = fighter(m, e);
        let side = f.side as usize;
        let kit = kit_of(m, e);
        let touch = m.settings.one_hand && side == 0;
        let pad = pads & (1 << side) != 0; // ((if (pad-connected-p side) :pad :key))
        let key = |k: usize| (!touch).then(|| self.prompt_keys(side, pad)[k].as_str());
        let mvd = f.mv.map(|id| mv(m, id));
        let is_move = f.state == State::Move;
        if let Some(x) = mvd
            && is_move
            && f.phase == Some(Phase::Follow)
            && f.sp_held == duel_sim::components::SpHeld::Held
            && f.hold <= duel_sim::core_sim::core_confirm_frames(m, f, x)
        {
            return (1, duel_sim::core_sim::core_confirm_frames(m, f, x) - f.hold, key(0), None);
        }
        if let Some(x) = mvd
            && is_move
            && matches!(f.cls, Some(Cls::Na | Cls::Sa))
            && f.contact == Some(Contact::Hit)
            && !f.as_done
            && duel_sim::rules::cancel_open_p(f.sf, f.land_sf, mv_total(x), true)
        {
            let n = duel_sim::core_sim::core_next_as(m, e);
            let as_ = kit_core_move(m.data, kit, Role::As, n);
            return (2, n, key(0), as_.and_then(|a| a.callout.as_deref()));
        }
        match duel_sim::gauges::burst_ok_p(m, e) {
            Some(b @ (Burst::Blue | Burst::Orange)) => return (3, if b == Burst::Orange { 2 } else { 1 }, key(1), None),
            _ => {}
        }
        if duel_sim::fighter::awaken_ready_p(m, e) {
            return (4, 0, key(2), None);
        }
        (0, 0, None, None)
    }
}

/// An empty `Meter` is the Lisp's NIL (the form has none).
fn meter_nil(x: &duel_data::kits::Meter) -> bool {
    x.name.is_none() && x.label.is_none() && x.max.is_none() && x.start.is_none() && x.lv.is_none()
}

/// The label's part after the name equals KIT-HUD's ("" for the base form, "  FORM" else).
fn label_rest_eq(rest: &str, kit: &duel_data::Kit) -> bool {
    if kit.form == "base" { rest.is_empty() } else { rest.len() == 2 + kit.form_name.len() && rest.starts_with("  ") && rest.ends_with(kit.form_name.as_str()) }
}

/// port: WEBHUD-TAG — side E's status tag: his kit's :hud-tag hook, else the kit meter's :label, else its :name, else "". The kits'
/// hooks port here per kit (Hisagi's / Yamamoto's: M4).
fn webhud_tag<'a>(m: &'a Match, e: Entity, kit: &'a duel_data::Kit, meter: Option<&'a duel_data::kits::Meter>) -> (&'a str, Option<&'static str>) {
    match kit.hooks.get("hud-tag").map(|s| s.as_str()) {
        Some("ICHIGO-HUD-TAG") => return (BUNSHIN[ichigo_clones_live(m, e).min(3)], None),
        Some(_) => return ("", Some("a :hud-tag hook of an unported kit (Hisagi / Yamamoto: M4)")),
        None => {}
    }
    match meter.and_then(|x| x.label.as_deref()) {
        // port: ken-meter.lisp KEN-HUD-LABEL — the meter's name, NOME or UDE: the CURRENT kit's meter (its own, not inherited)
        Some("KEN-HUD-LABEL") => (kit.meter.name.as_deref().unwrap_or(""), None),
        // port: ichigo.lisp ICHIGO-HUD-LABEL
        Some("ICHIGO-HUD-LABEL") => ("BUNSHIN", None),
        Some(_) => ("", Some("a meter :label of an unported kit (Hisagi / Yamamoto: M4)")),
        None => (meter.and_then(|x| x.name.as_deref()).unwrap_or(""), None),
    }
}

/// port: ichigo.lisp ICHIGO-HUD-TAG's count: E's live clones (CLONE-COUNT without its list).
pub(crate) fn ichigo_clones_live(m: &Match, e: Entity) -> usize {
    m.hazard
        .iter()
        .filter(|(h, hz)| {
            m.ents.alive(*h)
                && hz.owner == e
                && duel_sim::ichigo::clones::clone_p(hz)
                && match hz.data {
                    duel_sim::components::HzData::Icc(i) => duel_sim::ichigo::clones::clone_live_p(&m.iccs[i]),
                    _ => false,
                }
        })
        .count()
}

/// port: webhud.lisp AT-STAKE — E's Konpaku flames the opponent's Kikon would take if it landed now (a core kit's: CORE-KIKON-STAKE).
fn at_stake(m: &Match, e: Entity) -> i64 {
    let o = fighter(m, e).opp;
    let g = m.gauges.get(e).expect("gauges");
    if !(m.ents.alive(o) && m.fighter.get(o).is_some()) {
        return 0;
    }
    let fo = fighter(m, o);
    let ko = kit_of(m, o);
    duel_sim::core::core_kikon_stake(
        &m.knobs,
        g.konpaku,
        ko.kikon_konpaku as i64,
        fo.cls.map(Into::into),
        fo.sp_ptr,
        fo.ptr,
        gauges_red_p(&m.knobs, g),
        fo.follow.then_some(fo.kikon_n),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use duel_sim::control::Dev;

    /// KEY-PROMPT follows CONTROLS: the prompt's key strings per side and device (`:sp-keys :p-key :awaken-keys`) from the live
    /// bindings, rebuilt after a rebind (`*prompt-cache*` filled with NIL), the pad's names when the side's pad is connected.
    #[test]
    fn prompt_keys_follow_rebinds() {
        let d: &'static Data = Box::leak(Box::new(Data::embedded()));
        let mut m = Match::new(d);
        let mut w = Web::new(d);
        let keys = |w: &Web, side: usize, pad: bool| w.prompt_keys(side, pad).clone().map(|s| s.to_string());
        w.refresh_keys(&m);
        assert_eq!(keys(&w, 0, false), ["SHIFT + J", "P", "SHIFT + P"]);
        assert_eq!(keys(&w, 0, true), ["LT + X", "Y", "LT + Y"]);
        assert_eq!(keys(&w, 1, false), ["KP ENTER + KP1", "KP +", "KP ENTER + KP +"]);
        let at = |list: &str, n: &str| d.tuning[list].as_array().unwrap().iter().position(|v| v == n).unwrap() as u8;
        m.binds.rebind(d, 0, 4, Dev::Key, at("*BIND-KEYS*", "k")); // (P1 ATTACK on K: CONTROLS' capture)
        m.binds.rebind(d, 0, 6, Dev::Pad, at("*BIND-PADS*", "dpad-up")); // (P1 FUNCTION on the pad's D-UP; UP takes LT)
        w.refresh_keys(&m);
        assert_eq!(keys(&w, 0, false), ["SHIFT + K", "P", "SHIFT + P"]);
        assert_eq!(keys(&w, 0, true), ["D-UP + X", "Y", "D-UP + Y"]);
        assert_eq!(keys(&w, 1, false), ["KP ENTER + KP1", "KP +", "KP ENTER + KP +"]);
    }
}
