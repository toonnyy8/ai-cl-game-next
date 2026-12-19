//! port: duel/lisp/onehand.lisp — 片手 ONE-HAND, the portrait one-thumb mode: the deck's layout (DECK-LAYOUT, DECK-UPDATE), the frame's
//! work before the flow (ONEHAND-FRAME: the page's back gesture, the deck, the recogniser's game flags, 爆's hold, this frame's fingers)
//! and P1's read (TOUCH-READ-BEGIN, TOUCH-BUTTON: the gestures as vpad buttons). The page's values come in as `PageValues`; the sim is
//! read, never written (its one input from here is `Match.thumb`, written by `TouchDeck`).
use super::touch::{Touch, TP_FLICK, TP_HOHO, TP_TAP, TP_TAP_HI};
use super::PageValues;
use duel_data::Data;
use duel_sim::components::{Burst, Cls, State};
use duel_sim::state::Match;

/// The deck's knobs (onehand.lisp's defparameters, tuning.json) and the SETTINGS rows APPLY-SETTINGS reads.
#[derive(Clone, Debug)]
pub struct DeckKnobs {
    /// `*chip-spots*`: per chip x, its place (None: CSS px from the bottom; Some(0) :clock, Some(1) :rv) with y, radius.
    spots: [(f32, Option<u8>, f32, f32); 8],
    deck_frac: f32,
    split: [f32; 2],
    split_lift: [f32; 2],
    clock_tab_mid: f32,
    rv_under_line: f32,
    pub chip_holds: [f32; 8],
    /// `*glyph-names*` (the combat log's gesture names).
    pub glyph_names: [&'static str; 8],
    /// The SETTINGS rows: TAP SPLIT's values, SENSITIVITY's values; `*input-buffer*`.
    tap_row: usize,
    tap_vals: Vec<f32>,
    flick_row: usize,
    flick_vals: Vec<f32>,
    input_buffer: i64,
}

fn f(v: &duel_data::tuning::Value) -> f32 {
    v.as_f64().expect("a number") as f32
}

impl DeckKnobs {
    pub fn new(d: &'static Data) -> DeckKnobs {
        let t = &d.tuning;
        let spots = std::array::from_fn(|i| {
            let s = &t["*CHIP-SPOTS*"][i];
            let place = match s[1].as_str() {
                Some("clock") => (Some(0), 0.0),
                Some("rv") => (Some(1), 0.0),
                _ => (None, f(&s[1])),
            };
            (f(&s[0]), place.0, place.1, f(&s[2]))
        });
        let pair = |k: &str| [f(&t[k][0]), f(&t[k][1])];
        let rows = t["*SETTINGS*"].as_array().expect("*SETTINGS*");
        let row = |k: &str| rows.iter().position(|r| r[0] == k).expect("a SETTINGS row");
        let vals = |i: usize| rows[i][4].as_array().expect("a row's values").iter().map(f).collect();
        let (tap_row, flick_row) = (row("tap-split"), row("flick"));
        DeckKnobs {
            spots,
            deck_frac: f(&t["*DECK-FRAC*"]),
            split: pair("*DECK-SPLIT*"),
            split_lift: pair("*DECK-SPLIT-LIFT*"),
            clock_tab_mid: f(&t["*CLOCK-TAB-MID*"]),
            rv_under_line: f(&t["*RV-UNDER-LINE*"]),
            chip_holds: std::array::from_fn(|i| f(&t["*CHIP-HOLDS*"][i])),
            glyph_names: std::array::from_fn(|i| t["*GLYPH-NAMES*"][i].as_str().expect("a glyph name")),
            tap_row,
            tap_vals: vals(tap_row),
            flick_row,
            flick_vals: vals(flick_row),
            input_buffer: t["*INPUT-BUFFER*"].as_i64().expect("*INPUT-BUFFER*"),
        }
    }

    /// `*hand*` = :left (APPLY-SETTINGS: HAND option 0; debug 2507 flips it for the run).
    pub fn left_hand(&self, m: &Match) -> bool {
        m.settings.left
    }
}

/// port: DECK-LAYOUT — the pad (x0 y0 x1 y1), the chips (cx cy r) and the deck (x0 y0 x1 y1), window px, for a W x H window at density
/// D, the hand and the safe-area insets ST / SB (CSS px, whole numbers as the page answers them).
pub fn deck_layout(kn: &DeckKnobs, ww: u32, wh: u32, d: f32, left: bool, st: f32, sb: f32) -> ([f32; 4], [[f32; 3]; 8], [f32; 4]) {
    let (w, h) = (ww as f32 / d, wh as f32 / d);
    let u = 0.0236 * w;
    let dh = kn.deck_frac * h;
    let dt = h - dh;
    let x = |from_right: f32| d * if left { from_right } else { w - from_right };
    let px = |v: f32| d * v;
    let pad = [
        if left { px(32.0) } else { px(16.0) },
        px(h - 460.0),
        if left { px(w - 16.0) } else { px(w - 32.0) },
        px(h - 50f32.max(sb + 16.0)), // ((max 50 (+ *safe-bot* 16)): integers)
    ];
    let chips = kn.spots.map(|(cx, place, cy, r)| match place {
        Some(0) => [px(cx * u), px(st + kn.clock_tab_mid * u), px(r * u)],
        Some(_) => {
            let tt = 1.0 - (cx * u) / w;
            let y = ((dt + (1.0 - tt) * (kn.split[0] * dh - kn.split_lift[0])) + tt * (kn.split[1] * dh - kn.split_lift[1]))
                + kn.rv_under_line * u;
            [x(cx * u), px(y), px(r * u)]
        }
        None => [x(cx), px(h - cy), px(r)],
    });
    (pad, chips, [0.0, px(dt), px(w), px(h)])
}

/// DECK-UPDATE's key (`*deck-key*`): the window, the density, the hand, the mode, the insets top / bottom and the UI scale.
type DeckKey = (u32, u32, u32, bool, bool, i64, i64, i64);

/// The laid-out deck (`*deck*`, `*deck-rect*`, `*deck-split-at*`) and `*scene-scale-cap*` (G7: the scene near 1.6 MP on a phone).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deck {
    key: Option<DeckKey>,
    /// The pad x0 y0 x1 y1, then cx cy r per chip (window px).
    pub deck: [f32; 28],
    pub rect: [f32; 4],
    pub split_at: [f32; 2],
    pub scene_scale_cap: f32,
}

impl Default for Deck {
    fn default() -> Deck {
        Deck { key: None, deck: [0.0; 28], rect: [0.0; 4], split_at: [0.0; 2], scene_scale_cap: 1.0 }
    }
}

/// The window a frame runs in: pf_width / pf_height (px) and pf_density.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Win {
    pub w: u32,
    pub h: u32,
    pub dpr: f32,
}

impl Win {
    /// PORTRAIT-P.
    pub fn portrait(&self) -> bool {
        self.h > self.w
    }
}

/// port: DECK-UPDATE — re-lay the deck when the window, the density, the hand, the mode, the insets or the UI scale changed (TR's pad,
/// chips and tap line with it); outside ONE-HAND no pad and no chip. `*band*` / `*pcam*` [1] are the camera's (draw/camera.rs `band`,
/// a pure function of the same inputs).
pub fn deck_update(dk: &mut Deck, tr: &mut Touch, kn: &DeckKnobs, win: Win, left: bool, one_hand: bool, pg: &PageValues) {
    let (st, sb) = (pg.insets[0], pg.insets[1]);
    let s = crate::canvas::ui_scale(win.w, win.h, win.dpr);
    let key = (win.w, win.h, win.dpr.to_bits(), left, one_hand, st as i64, sb as i64, s);
    if dk.key == Some(key) {
        return;
    }
    dk.key = Some(key);
    let (pad, chips, rect) = deck_layout(kn, win.w, win.h, win.dpr, left, st, sb);
    dk.deck[..4].copy_from_slice(&pad);
    for (i, c) in chips.iter().enumerate() {
        dk.deck[4 + 3 * i..7 + 3 * i].copy_from_slice(c);
    }
    dk.rect = rect;
    let dh = f32::max(1.0, (rect[3] - rect[1]) / win.dpr);
    for i in 0..2 {
        dk.split_at[i] = kn.split[i] - kn.split_lift[i] / dh;
    }
    if one_hand {
        let (fl, fr) = if left { (dk.split_at[1], dk.split_at[0]) } else { (dk.split_at[0], dk.split_at[1]) };
        tr.layout(win.dpr, pad, &chips, &kn.chip_holds);
        tr.set_split([rect[0], rect[1], rect[2], rect[3], fl, fr]);
    } else {
        tr.layout(win.dpr, [0.0, 0.0, -1.0, -1.0], &[], &[]);
        tr.set_split([0.0; 6]);
    }
    let wh = (win.w as i64 * win.h as i64).max(1);
    dk.scene_scale_cap = if pg.coarse || one_hand { f32::min(1.0, (1.6e6f32 / wh as f32).sqrt()) } else { 1.0 };
}

/// port: APPLY-SETTINGS' part on the recogniser: TAP SPLIT, SENSITIVITY (the flick's distance) and the flick's reads (`*input-buffer*`).
pub fn apply_settings(tr: &mut Touch, kn: &DeckKnobs, m: &Match) {
    tr.cfg.tap_split = kn.tap_vals[m.settings.ix[kn.tap_row] as usize];
    tr.cfg.flick_min = kn.flick_vals[m.settings.ix[kn.flick_row] as usize];
    tr.cfg.flick_reads = kn.input_buffer;
}

fn p1_alive(m: &Match) -> bool {
    m.ents.alive(m.p1) && m.fighter.get(m.p1).is_some()
}

/// port: PERFECT-UP-P — would a Hoho by E (in state ST) started now be PERFECT? (The deck asks for P1, PERFECT HINT for each human.)
pub(crate) fn perfect_up_p(m: &mut Match, e: duel_sim::ecs::Entity, st: Option<State>) -> bool {
    matches!(st, Some(State::Idle | State::Guard | State::Run))
        && duel_sim::flow::battle_p(m)
        && duel_sim::fighter::hoho_ready_p(m, e)
        && duel_sim::combat::perfect_now_p(m, e)
}

/// port: RV-READY-P — 爆 (chip 7) is the awakening's hold now (the awakening ready: AWAKEN-HOLD-READY-P).
pub fn rv_ready_p(m: &Match) -> bool {
    m.settings.one_hand && p1_alive(m) && duel_sim::fighter::awaken_ready_p(m, m.p1)
}

/// port: RV-HOLDING-P — 爆 is pressed, its awakening hold under way (not yet the awakening).
pub fn rv_holding_p(tr: &Touch) -> bool {
    tr.chip_slot[7] >= 0 && tr.chip_hold[7] > 0.0 && !tr.chip_down_p(7)
}

/// port: ONEHAND-FRAME's recogniser part, after DECK-UPDATE (the page and the wake lock are `TouchDeck::poll`'s): the game's flags on
/// TR from P1's state (a rested up-flick is a Hoho from neutral / guard, any up-flick while attacking, a tap fires on the press in his
/// own move), 爆's hold, this frame's events (`tr.q`, N of them, at TOUCH-NOW `tr.now`), and outside a running match the pulses taken.
pub fn frame(tr: &mut Touch, m: &mut Match, n: usize) {
    let st = if m.settings.one_hand && p1_alive(m) { duel_sim::fighter::state_of(m, m.p1) } else { None };
    tr.rest_up_ok = matches!(st, Some(State::Idle | State::Guard));
    let branch = st == Some(State::Move)
        && m.fighter.get(m.p1).and_then(|f| f.mv).is_some_and(|id| duel_sim::fighter::mv(m, id).flags.iter().any(|x| x == "step-branch"));
    let p1 = m.p1;
    let perfect = perfect_up_p(m, p1, st);
    tr.up_hoho = st.is_some_and(|s| duel_sim::control::up_flick_hoho_p(s, branch, perfect));
    tr.press_tap = st == Some(State::Move);
    // her J hold from neutral: in absolute zero a finger in the attack zone fires J after press_ms, not on the lift (ponytail: a thumb
    // resting there for 40 ms is a J now, so in zero the rest-flick Hoho needs the upper zone)
    tr.press_tap_lo = st.is_some_and(|s| matches!(s, State::Idle | State::Run | State::Guard))
        && m.fighter.get(m.p1).is_some_and(|f| f.form == duel_sim::components::Form::Zero);
    if m.settings.one_hand {
        tr.chip_hold_set(7, if rv_ready_p(m) { 300.0 } else { 0.0 });
    }
    tr.feed(n);
    if !duel_sim::flow::sim_running_p(m) {
        tr.take(); // (menus / pause: no gesture pulse waits for the match)
    }
}

/// port: TOUCH-READ-BEGIN — the start of P1's read: this read's pulses, and whether a down-flick is a Burst (P1 in hit / stun / air,
/// or his move's hit landed: ORANGE); a Burst spends the contact. Returns `*touch-burst*`.
pub fn read_begin(tr: &mut Touch, m: &Match) -> bool {
    tr.take();
    let burst = tr.pulse_p(TP_FLICK)
        && tr.flick_down_p()
        && m.fighter.get(m.p1).is_some()
        && (matches!(duel_sim::fighter::state_of(m, m.p1), Some(State::Stun | State::Air))
            || duel_sim::gauges::burst_ok_p(m, m.p1) == Some(Burst::Orange));
    if burst {
        tr.spend();
        tr.glyph = 7;
    }
    burst
}

/// port: SWITCH-FLICK-P — the live flick is a sideways one in an NS gap that can switch the pointer: the SP press with its direction.
fn switch_flick_p(tr: &Touch, m: &Match) -> bool {
    m.settings.one_hand
        && p1_alive(m)
        && tr.pulse_p(TP_FLICK)
        && tr.fx.abs() > 1.73 * tr.fy.abs()
        && m.fighter.get(m.p1).is_some_and(|f| f.cls == Some(Cls::Ns) && f.state == State::Move)
        && duel_sim::core_sim::core_switch_open_p(m, m.p1)
}

/// port: TOUCH-BUTTON — is vpad action NAME down from the thumb deck (BURST: this read's `*touch-burst*`)?
pub fn button(tr: &Touch, m: &Match, burst: bool, name: &str) -> bool {
    let pulse = |b| tr.pulse_p(b);
    let rv = || duel_sim::control::rv_buttons(tr.chip_down_p(7), tr.chip_hold[7] > 0.0, tr.chip_tap_p(7));
    match name {
        "quick" => pulse(TP_TAP) || pulse(TP_TAP_HI) || switch_flick_p(tr, m),
        "mod" => pulse(TP_HOHO) || pulse(TP_TAP_HI) || switch_flick_p(tr, m) || rv().0,
        "step" => !burst && !switch_flick_p(tr, m) && (pulse(TP_FLICK) || pulse(TP_HOHO) || tr.step_held_p()),
        "awaken" => burst || rv().1,
        _ => false,
    }
}
