//! port: duel/lisp/lhud-battle.lisp — the battle HUD drawn into the paint stream: its state (`Hud`: every element's component data,
//! made once), the frame's layout (LHUD-FRAME), the systems (LHUD-SYSTEMS: the model's changes into each element's state, once a
//! frame before any view) and the views back to front (LHUD-DRAW), then LHUD-CANVAS-GRADE!. The elements live in plate.rs, clock.rs,
//! fx.rs and overlay.rs (impl blocks of `Hud`); the model in model.rs / webhud.rs. 0 allocations a frame in steady state.
//! ponytail: debug 2518's legibility card and phase-1c rows (LHUD-CARD, LHUD-CARD-DEMO) and 2509's shapes card are debug views, not
//! ported.
use super::data::HudData;
use super::hot::Hot;
use super::layout::Lay;
use super::model::{self, HudModel, Pal, Side, Tweens};
use super::paint::Paint;
use super::tween::Transitions;
use super::webhud::Web;
use crate::draw::frame::FrameOut;
use duel_data::Data;

/// +TR-SIDE+: transition slots per side in the plates' pool.
pub(crate) const TR_SIDE: usize = 40;
/// +FX-N+: slots of the touch ink's ring.
pub(crate) const FX_N: usize = 12;

/// The battle HUD's whole state (lhud-*.lisp's defvars) and the paint engine it draws through.
pub struct Hud<'d> {
    pub p: Paint,
    pub hot: Hot,
    /// `*lay*`: this frame's layout (LHUD-FRAME).
    pub lay: Lay,
    pub d: HudData<'d>,
    pub c: Pal,
    pub tw: Tweens,
    pub(crate) flame: [Vec<f32>; 3],
    /// `*sh-inf*`: the practice clock's infinity (PATH-POINTS +INF-PATH+ :segs 8).
    pub(crate) sh_inf: Vec<f32>,
    pub model: HudModel,
    pub web: Web<'d>,
    pub sides: [Side<'d>; 2],
    /// `*reduced-motion*` (page get 7; false on a desktop window with nothing saved).
    pub reduced: bool,
    /// The left / right safe-area insets, CSS px (page get 5 / 6).
    pub insets_lr: [f32; 2],
    /// LHUD-FRAME's key: the window size the page was last asked at.
    page_wh: (u32, u32),
    /// The mouse (LHUD-PAUSE-UPDATE keeps where it was when the pause opened; the pointer is Task 5's).
    pub mouse: [f32; 2],
    /// `*lhud-v0*`: V0 at the last draw (its battle bit off: the next frame is fresh).
    pub(crate) v0: i64,
    /// `*lhud-lay-tr*`: [0] .hudl's opacity, [1] the deck's, [2] the clock tab's, [3] the paused grade.
    pub(crate) lay_tr: Transitions,
    // the plates (lhud-plate.lisp)
    pub(crate) tr: Transitions,
    pub(crate) pl: [f32; 24],
    pub(crate) pli: [i64; 8],
    pub(crate) pts: [f32; 32],
    // the clock
    pub(crate) ck_f: f32,
    pub(crate) ck_i: i64,
    // the combo, the move name, the prompt (lhud-fx.lisp)
    pub(crate) cb_f: [f32; 16],
    pub(crate) cb_i: [i64; 12],
    pub(crate) cl_f: [f32; 8],
    pub(crate) cl_i: [i64; 8],
    pub(crate) pr_f: Transitions,
    pub(crate) pr_t: [f32; 2],
    pub(crate) pr_i: [i64; 3],
    pub(crate) pr_rom: String,
    pub(crate) pr_key: String,
    pub(crate) pr_key_on: bool,
    /// `*lhud-pr-kc*`: the prompt's romaji and its kanji.
    pub(crate) pr_kc: (String, Option<&'d str>, bool),
    // the touch ink
    pub(crate) fx_f: [f32; 6 * FX_N],
    pub(crate) fx_i: [i64; 4 + 2 * FX_N],
    pub(crate) fx_ring: [f32; 3],
    // the deck (lhud-deck.lisp): `*lhud-dk-tr*`, `*lhud-dk-t*`, `*lhud-dk-i*`, `*lhud-circ*` and its placed copy
    pub(crate) dk_tr: Transitions,
    pub(crate) dk_t: [f32; 8],
    pub(crate) dk_i: [i64; 5],
    pub(crate) circ: [f32; 96],
    pub(crate) circ_p: [f32; 96],
    // the overlays (lhud-overlay.lisp)
    pub(crate) ov_t: [f32; 9],
    pub(crate) ov_i: [i64; 10],
    /// `*lhud-ov-s*` [0..2]: the name column, its reading, its line; [3..5] the finish's words (data slices).
    pub(crate) ov_s: [String; 3],
    pub(crate) ov_fin: [&'d str; 3],
    /// `*lhud-ov-w*`: the reading's and the line's words (byte ranges into `ov_s[1]` / `ov_s[2]`).
    pub(crate) ov_w: [([(u16, u16); 24], usize); 2],
    /// `*lhud-pz*`: per pause row its English, its value (or none) and its zh.
    pub(crate) pz: [(String, String, bool, Option<&'d str>); 20],
    pub(crate) pz_tr: Transitions,
    pub(crate) pz_m: [f32; 60],
    /// The first view path not ported yet this frame (a Hisagi / Yamamoto hook: M4).
    pub unported: Option<&'static str>,
    /// The menus (lhud-menu*.lisp): their state, their tables (shared, so a view holds them while it draws) and their model.
    pub mn: super::menu::Menu,
    pub md: std::rc::Rc<super::menu_data::MenuData<'d>>,
    pub ui: super::webui::Ui,
}

impl<'d> Hud<'d> {
    pub fn new(d: &'d Data) -> Hud<'d> {
        let hd = HudData::new(d);
        let sides = [Side::new(&hd), Side::new(&hd)];
        let inf = d.tuning["+INF-PATH+"].as_str().expect("+INF-PATH+");
        let mut cl_i = [0; 8];
        (cl_i[6], cl_i[7]) = (1000, 1000);
        let mut ov_i = [0; 10];
        (ov_i[5], ov_i[6]) = (-1, -1);
        Hud {
            p: Paint::new(d),
            hot: Hot::default(),
            lay: Lay::default(),
            c: Pal::new(d),
            tw: Tweens::new(d),
            flame: model::flames(d),
            sh_inf: super::shapes::path_points(inf, 8),
            model: HudModel::default(),
            web: Web::new(d),
            sides,
            d: hd,
            reduced: false,
            insets_lr: [0.0; 2],
            page_wh: (0, 0),
            mouse: [0.0; 2],
            v0: 0,
            lay_tr: Transitions::new(4, 1.0),
            tr: Transitions::new(2 * TR_SIDE, 0.0),
            pl: [-1e30; 24],
            pli: [-1; 8],
            pts: [0.0; 32],
            ck_f: 0.0,
            ck_i: 0,
            cb_f: [0.0; 16],
            cb_i: [0; 12],
            cl_f: [0.0; 8],
            cl_i,
            pr_f: Transitions::new(2, 0.0),
            pr_t: [0.0; 2],
            pr_i: [0; 3],
            pr_rom: String::with_capacity(64),
            pr_key: String::with_capacity(64),
            pr_key_on: false,
            pr_kc: (String::with_capacity(64), None, false),
            fx_f: [-1e30; 6 * FX_N],
            fx_i: [0; 4 + 2 * FX_N],
            fx_ring: [0.0; 3],
            dk_tr: Transitions::new(10, 0.0),
            dk_t: [-1e30; 8],
            dk_i: [-1; 5],
            circ: super::deck::unit_circle(),
            circ_p: [0.0; 96],
            ov_t: [-1e30; 9],
            ov_i,
            ov_s: std::array::from_fn(|_| String::with_capacity(96)),
            ov_fin: [""; 3],
            ov_w: [([(0, 0); 24], 0); 2],
            pz: std::array::from_fn(|_| (String::with_capacity(48), String::with_capacity(48), false, None)),
            pz_tr: Transitions::new(20, 0.0),
            pz_m: [0.0; 60],
            unported: None,
            mn: super::menu::Menu::default(),
            md: std::rc::Rc::new(super::menu_data::MenuData::new(d)),
            ui: super::webui::Ui::default(),
        }
    }

    /// The UI clock now (`*ui-clock*` [0]).
    #[inline]
    pub(crate) fn now(&self) -> f32 {
        self.p.ui_clock
    }

    /// LAYER-OP: layer K's fade now.
    #[inline]
    pub(crate) fn layer_op(&self, k: usize) -> f32 {
        self.lay_tr.value(k, self.p.ui_clock, self.reduced)
    }

    /// port: LHUD-FRAME — this frame's layout from the window W x H, the density, the four safe-area insets (top / bottom as
    /// DECK-UPDATE keeps them, CSS px) and the hot boxes started over. The page is asked for the left / right insets and reduced motion
    /// (PAGE's codes 5 / 6 / 7) only when the window's size changed.
    pub fn frame(&mut self, w: u32, h: u32, dpr: f32, safe_top: f32, safe_bot: f32, page: &crate::touch::PageValues) {
        if self.page_wh != (w, h) {
            self.page_wh = (w, h);
            (self.insets_lr, self.reduced) = ([page.insets[2], page.insets[3]], page.reduced_motion);
        }
        self.p.density = dpr;
        self.lay = Lay::frame(w as f32, h as f32, dpr, safe_top, safe_bot, self.insets_lr[0], self.insets_lr[1]);
        self.hot.begin_frame();
    }

    /// port: LHUD-SYSTEMS — every element's system, once a frame before any view.
    fn systems(&mut self, fresh: bool) {
        model::model_update(&self.d, &self.model, &mut self.sides);
        self.layers_update(fresh);
        self.plate_update(0);
        self.plate_update(1);
        self.combo_update(0);
        self.combo_update(1);
        self.callout_update(0);
        self.callout_update(1);
        self.prompt_update();
        self.deck_update();
        self.clock_update();
        self.fx_update();
        self.intro_update(fresh);
        self.finish_update();
        self.pause_update();
    }

    /// port: LHUD-DRAW — the battle HUD of this frame (after HUD-DRAW advanced the UI clock: `Paint::clock_advance`) while a battle is
    /// up (V0 bit 1): the systems, then the views back to front as hud.css stacks them. The frame's layout first (`frame`).
    pub fn draw(&mut self, out: &mut FrameOut) {
        let v0 = self.model.hv(0);
        let deck = self.lay.portrait() && v0 & 8 != 0;
        let fresh = self.v0 & 1 == 0;
        self.v0 = v0;
        if v0 & 1 != 0 {
            self.systems(fresh);
            self.dim(out);
            if deck {
                self.deck(out);
            }
            if self.layer_op(0) > 0.002 {
                if deck {
                    self.plate_line(out);
                } else {
                    self.plate(out, 0);
                }
                self.plate(out, 1);
            }
            self.clock(out);
            self.callout(out, 0);
            self.callout(out, 1);
            self.combo(out, 0);
            self.combo(out, 1);
            self.prompt(out);
            if deck {
                self.dial(out);
                self.ring(out);
                self.touch_ink(out);
            }
            self.intro(out);
            self.finish(out);
            self.ready(out);
            self.pause(out);
        }
    }

    /// port: lhud-fx.lisp LHUD-CANVAS-GRADE! — the paused scene's desaturation for the composite (`*grade-desat*`), in a battle and
    /// outside a cinematic (which owns the grade); None: leave it.
    pub fn canvas_grade(&self, cine: bool) -> Option<f32> {
        let g = 0.9 * self.layer_op(3);
        (g > 0.0 && self.model.hv(0) & 1 != 0 && !cine).then_some(g)
    }
}
