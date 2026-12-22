//! The phone's input (docs/duel/DUEL_MOBILE_DESIGN.md): the gesture recogniser (touch.rs, engine/lisp/touch.lisp), the one-hand deck
//! (onehand.rs, duel/lisp/onehand.lisp), the fingers' way in (`Fingers`: SDL3 emscripten's touch events and platform.c's slots, shared by
//! the page and `duel-tools draw`), the page's values (`PageValues`) and `TouchDeck`, the frame's device: the keyboard (`Keys`), the
//! pads (`Pads`) and the thumb deck, read by the screens (`ScreenInput`) and the human pilots' vpads (`PilotInput`). It writes
//! `Match.thumb` (what the sim and the look read of the deck) and nothing else of the match.
pub mod onehand;
#[allow(clippy::module_inception)] // touch::touch is engine/lisp/touch.lisp's port, named after it
pub mod touch;

use duel_data::Data;
use duel_sim::cpu::Search;
use duel_sim::flow::PilotInput;
use duel_sim::keys::Keys;
use duel_sim::pads::Pads;
use duel_sim::screens::ScreenInput;
use duel_sim::state::Match;
use onehand::{Deck, DeckKnobs, Win};
use touch::Touch;

/// The page's answers (duel/web/pwa.js's gamePage codes): 0 a coarse pointer (a touch-first device: asked once, at start), 1 the back
/// gestures since the last ask (one-shot: the driver zeroes it after the frame), 3-6 the safe-area insets top / bottom / left / right
/// (CSS px), 7 prefers-reduced-motion, the last four asked each frame. The page's bridge fills them (duel-app bridge.rs); a desktop
/// window and the tools answer the defaults (all 0). (The page never reports a render scale: `*render-scale*` moves only by
/// `*auto-render-scale*`'s GPU-time ladder, not ported: DIVERGENCES §2.)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PageValues {
    pub coarse: bool,
    pub back_presses: i64,
    pub insets: [f32; 4],
    pub reduced_motion: bool,
}

/// A finger event's phase as the page sees it (a pointer's start / move / end / cancel).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Start,
    Move,
    End,
    Cancel,
}

/// SDL's fingers (its emscripten backend: a move that changes nothing is dropped, a move of an unknown finger is a FINGER_DOWN, an end
/// that moved sends a MOTION first) and platform.c's (`pf_finger_slot`: 10 slots; `pf_touch_push`: the frame's 64-event queue, a full
/// queue drops a motion and overwrites its last event with anything else). Positions are kept as SDL's normalized x / y and scaled to
/// window px when the frame copies them (`copy_into`: pf_touch_copy). The stubs-draw.c header is the specification.
#[derive(Clone, Copy, Debug)]
pub struct Fingers {
    /// SDL's per finger: its id, down, last x y (normalized). 16 fingers.
    sdl: [(u64, bool, f32, f32); 16],
    nsdl: usize,
    /// platform.c's slots: 0 free, else SDL's finger id + 1.
    fid: [u64; touch::FINGERS],
    ev: [f32; 5 * touch::EVENTS],
    n: usize,
}

impl Default for Fingers {
    fn default() -> Fingers {
        Fingers { sdl: [(0, false, 0.0, 0.0); 16], nsdl: 0, fid: [0; touch::FINGERS], ev: [0.0; 5 * touch::EVENTS], n: 0 }
    }
}

/// SDL3 emscripten's Emscripten_UpdateTouchFromEvent: CSS px X over the client size CSS (`(double)X / (css - 1)`, 0.5 for a 1 px client).
pub fn normalized(x: f32, css: f64) -> f32 {
    if css <= 1.0 { 0.5 } else { (x as f64 / (css - 1.0)) as f32 }
}

impl Fingers {
    /// The pump's start: an empty queue.
    pub fn begin_frame(&mut self) {
        self.n = 0;
    }

    fn push(&mut self, ty: i64, slot: i64, x: f32, y: f32, ns: u64) {
        if self.n >= touch::EVENTS {
            if ty == 1 {
                return;
            }
            self.n = touch::EVENTS - 1;
        }
        let ms = (ns as f64 * 1e-6) as f32;
        self.ev[5 * self.n..5 * self.n + 5].copy_from_slice(&[ty as f32, slot as f32, x, y, ms]);
        self.n += 1;
    }

    /// platform.c pf_touch_event (FID = SDL's id + 1).
    fn event(&mut self, ty: i64, fid: u64, x: f32, y: f32, ns: u64) {
        let mut free = None;
        let mut slot = None;
        for k in 0..touch::FINGERS {
            if self.fid[k] == fid {
                slot = Some(k);
                break;
            }
            if self.fid[k] == 0 && free.is_none() {
                free = Some(k);
            }
        }
        let slot = match slot {
            Some(k) => k,
            None if ty == 0 => match free {
                Some(k) => {
                    self.fid[k] = fid;
                    k
                }
                None => return,
            },
            None => return,
        };
        self.push(ty, slot as i64, x, y, ns);
        if ty >= 2 {
            self.fid[slot] = 0;
        }
    }

    /// One pointer event of finger ID at normalized X Y (`normalized`), stamped NS (SDL's nanoseconds), as SDL turns it into finger
    /// events.
    pub fn pointer(&mut self, id: u64, ph: Phase, x: f32, y: f32, ns: u64) {
        // (a finger SDL let go of is no longer in its table: an entry that is up is as good as a new one)
        let i = match self.sdl[..self.nsdl].iter().position(|f| f.0 == id).or_else(|| self.sdl[..self.nsdl].iter().position(|f| !f.1)) {
            Some(i) => i,
            None if self.nsdl < self.sdl.len() => {
                self.nsdl += 1;
                self.nsdl - 1
            }
            None => return, // ponytail: 16 fingers down at once; SDL's own table has no such cap
        };
        if self.sdl[i].0 != id {
            self.sdl[i] = (id, false, 0.0, 0.0);
        }
        let (_, down, sx, sy) = self.sdl[i];
        let fid = id + 1;
        match ph {
            Phase::Start | Phase::Move => {
                if !down {
                    self.sdl[i] = (id, true, x, y);
                    self.event(0, fid, x, y, ns);
                } else if x != sx || y != sy {
                    self.sdl[i] = (id, true, x, y);
                    self.event(1, fid, x, y, ns);
                }
            }
            Phase::End if down => {
                if x != sx || y != sy {
                    self.event(1, fid, x, y, ns);
                }
                self.sdl[i].1 = false;
                self.event(2, fid, x, y, ns);
            }
            Phase::Cancel if down => {
                self.sdl[i].1 = false;
                self.event(3, fid, sx, sy, ns);
            }
            _ => {}
        }
    }

    /// platform.c's FOCUS_LOST: the slots cleared and a cancel-all event (type 4, slot -1) at NS (SDL's own fingers are kept).
    pub fn focus_lost(&mut self, ns: u64) {
        self.fid = [0; touch::FINGERS];
        self.push(4, -1, 0.0, 0.0, ns);
    }

    /// pf_touch_copy: this frame's events into Q (at most 64), x y scaled to a W x H window; the count.
    pub fn copy_into(&self, q: &mut [f32; 5 * touch::EVENTS], w: u32, h: u32) -> usize {
        q[..5 * self.n].copy_from_slice(&self.ev[..5 * self.n]);
        for i in 0..self.n {
            q[5 * i + 2] *= w as f32;
            q[5 * i + 3] *= h as f32;
        }
        self.n
    }
}

/// The frame's device: the keyboard, the pads and the thumb deck (onehand.lisp's state), with the page's values and the window this
/// frame runs in. The driver fills `keys`, `pads`, `fingers`, `page`, `win` and `touch_now` before each frame (the pump), and clears
/// the presses after it (`end_frame`).
pub struct TouchDeck {
    pub keys: Keys,
    pub pads: Pads,
    pub fingers: Fingers,
    pub page: PageValues,
    pub win: Win,
    /// TOUCH-NOW: the pump's clock in ms (`(* 1000f0 (aref *input* 10))`).
    pub touch_now: f32,
    pub tr: Touch,
    pub deck: Deck,
    pub kn: DeckKnobs,
    /// `*back-press*` this frame, `*wake*` (the wake lock asked for: battle on a coarse device), `*touch-burst*` of P1's read,
    /// `*one-hand*` at the poll (TOUCH-PAUSE-P's), `*glyph-seen*`.
    back: bool,
    pub wake: bool,
    burst: bool,
    one_hand: bool,
    glyph_seen: f32,
}

impl TouchDeck {
    pub fn new(d: &'static Data) -> TouchDeck {
        TouchDeck {
            keys: Keys::default(),
            pads: Pads::default(),
            fingers: Fingers::default(),
            page: PageValues::default(),
            win: Win { w: 1280, h: 720, dpr: 1.0 },
            touch_now: 0.0,
            tr: Touch::default(),
            deck: Deck::default(),
            kn: DeckKnobs::new(d),
            back: false,
            wake: false,
            burst: false,
            one_hand: false,
            glyph_seen: -1e4,
        }
    }

    /// port: ONEHAND-INIT's device part: `*coarse*` from the page (the saved SETTINGS are duel-sim settings.rs `init`'s, next).
    pub fn init(&mut self, m: &mut Match) {
        m.settings.coarse = self.page.coarse;
    }

    /// The frame's end, after the draw: no key press, focus loss or finger event carried into the next frame; the page's one-shot back
    /// count spent.
    pub fn end_frame(&mut self) {
        self.keys.end_frame();
        self.fingers.begin_frame();
        self.page.back_presses = 0;
    }

    /// `Match.thumb` from the recogniser and the deck: what the sim and the look read.
    fn write_thumb(&self, m: &mut Match) {
        let (tr, dk) = (&self.tr, &self.deck);
        let t = &mut m.thumb;
        t.sp = tr.active_p() && tr.hi_at_p(tr.ox, tr.oy);
        t.atk = tr.atk_p();
        (t.active, t.resting, t.ox, t.oy, t.dpx) = (tr.active_p(), tr.resting_p(), tr.ox, tr.oy, tr.dpx);
        t.tap = tr.tapped.then_some([tr.tap_x, tr.tap_y]);
        t.drag = (tr.drag_slot >= 0).then_some(tr.drag_x);
        (t.glyph, t.glyph_t, t.glyph_x, t.glyph_y, t.fx, t.fy) = (tr.glyph, tr.glyph_t, tr.glyph_x, tr.glyph_y, tr.fx, tr.fy);
        (t.rv_slot, t.rv_hold, t.rv_down) = (tr.chip_slot[7] >= 0, tr.chip_hold[7] > 0.0, tr.chip_down_p(7));
        (t.deck, t.rect, t.split_at) = (dk.deck, dk.rect, dk.split_at);
    }

    /// After the frame's steps, before the draw: `Match.thumb` again (a read inside a rollout takes the live recogniser's pulses and
    /// may spend its contact, as the Lisp's; HUD-STICK reads the recogniser as it is then).
    pub fn after_steps(&self, m: &mut Match) {
        self.write_thumb(m);
    }

    /// The scene scale cap DECK-UPDATE keeps (`*scene-scale-cap*`: the scene near 1.6 MP on a phone).
    pub fn scene_scale_cap(&self) -> f32 {
        self.deck.scene_scale_cap
    }
}

impl PilotInput for TouchDeck {
    /// port: ONEHAND-FRAME — the back gesture, the text floor (UI-SCALE's, a pure function of the window here), the wake lock, the
    /// deck, the recogniser's flags, 爆's hold, this frame's fingers (TOUCH-POLL), the pulses taken outside a running match, and the
    /// combat log's gesture line.
    fn poll(&mut self, m: &mut Match) {
        self.back = self.page.back_presses > 0;
        self.wake = self.page.coarse && duel_sim::flow::battle_p(m); // (the page's wake lock: the driver sends a change, set 0)
        let left = self.kn.left_hand(m);
        onehand::apply_settings(&mut self.tr, &self.kn, m);
        onehand::deck_update(&mut self.deck, &mut self.tr, &self.kn, self.win, left, m.settings.one_hand, &self.page);
        let n = self.fingers.copy_into(&mut self.tr.q, self.win.w, self.win.h);
        self.tr.now = self.touch_now;
        onehand::frame(&mut self.tr, m, n);
        self.one_hand = m.settings.one_hand;
        let g = self.tr.glyph_t;
        if m.log_on && g != self.glyph_seen {
            self.glyph_seen = g;
            let name = self.kn.glyph_names[self.tr.glyph as usize];
            if !name.is_empty() {
                duel_sim::clog!(m, "P1 gesture {name}");
            }
        }
        self.write_thumb(m);
    }

    /// port: fighter.lisp P1-READER (TOUCH-READ-BEGIN, then VPAD-READ! with the thumb deck's buttons and stick) / P2-READER.
    fn read(&mut self, m: &mut Match, side: usize) {
        if !duel_sim::keys::human(m, side) {
            return;
        }
        if side != 0 {
            // port: P2-READER (VPAD-READ! of *p2-bindings*, the stick (pad-lx 1) (pad-ly 1))
            let (b, (ax, ay)) = (m.binds, (self.pads.axis(1, 0), self.pads.axis(1, 1)));
            let vp = &mut m.pilot.get_mut(m.p2).expect("P2's pilot").vpad;
            return self.keys.read_vpad_with(&b, 1, vp, &self.pads, ax, ay, |_| false);
        }
        self.burst = onehand::read_begin(&mut self.tr, m);
        let (ax, ay) = (self.pads.axis(0, 0) + self.tr.sx(), self.pads.axis(0, 1) + self.tr.sy()); // ((+ (pad-lx 0) (touch-sx *touch*)))
        // (TOUCH-BUTTON reads the recogniser and the match, never writes them: asked up front, the answers are the same)
        let tb = ["quick", "mod", "step", "awaken"].map(|a| onehand::button(&self.tr, m, self.burst, a));
        let b = m.binds;
        let vp = &mut m.pilot.get_mut(m.p1).expect("P1's pilot").vpad;
        self.keys.read_vpad_with(&b, 0, vp, &self.pads, ax, ay, |a| match a {
            "quick" => tb[0],
            "mod" => tb[1],
            "step" => tb[2],
            "awaken" => tb[3],
            _ => false,
        });
        self.write_thumb(m);
    }

    fn step_end(&mut self, _m: &mut Match, _s: &mut Search) {}

    /// A rollout's read is the Lisp's P1-READER again (the stand-in brain's VPAD-BEGIN-STEP!: DIVERGENCES §1), its TOUCH-TAKE! included.
    fn rollout_read(&mut self, m: &mut Match, side: usize) {
        self.read(m, side);
    }
}

impl ScreenInput for TouchDeck {
    fn key_pressed(&self, sc: u16) -> bool {
        self.keys.key_pressed(sc)
    }
    fn pad_pressed(&self, b: u8, i: usize) -> bool {
        self.pads.pressed(b, i)
    }
    fn back_press(&self) -> bool {
        self.back
    }
    /// TAP-P: a tap ended this frame (menus).
    fn tap(&self) -> bool {
        self.tr.tapped
    }
    fn focus_lost(&self) -> bool {
        self.keys.focus_lost()
    }
    /// TOUCH-PAUSE-P: the pause chip was touched this frame.
    fn touch_pause(&self) -> bool {
        self.one_hand && self.tr.chip_hit_p(6)
    }
    fn portrait(&self) -> bool {
        self.keys.portrait()
    }
    fn now_ms(&self) -> f64 {
        self.keys.now_ms()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn evs(f: &Fingers) -> Vec<[f32; 5]> {
        let mut q = [0.0; 5 * touch::EVENTS];
        let n = f.copy_into(&mut q, 100, 200);
        (0..n).map(|i| q[5 * i..5 * i + 5].try_into().unwrap()).collect()
    }

    /// SDL's and platform.c's rules (stubs-draw.c's header): a still move dropped, a move of an unknown finger a down, an end that moved
    /// a motion first, slots by finger, the cancel at the last place, the copy scaled to the window, a finger let go reused, the full
    /// queue dropping a motion and overwriting its last event otherwise.
    #[test]
    fn fingers_as_sdl_and_platform() {
        let mut f = Fingers::default();
        f.pointer(7, Phase::Move, 0.5, 0.25, 2_000_000); // unknown finger: a down
        f.pointer(7, Phase::Move, 0.5, 0.25, 3_000_000); // unchanged: dropped
        f.pointer(9, Phase::Start, 0.1, 0.1, 3_000_000);
        f.pointer(7, Phase::End, 0.75, 0.25, 4_000_000); // moved: a motion, then the up
        f.pointer(9, Phase::Cancel, 0.9, 0.9, 5_000_000); // canceled at its last place
        let e = evs(&f);
        assert_eq!(e, vec![[0., 0., 50., 50., 2.], [0., 1., 10., 20., 3.], [1., 0., 75., 50., 4.], [2., 0., 75., 50., 4.], [3., 1., 10., 20., 5.]]);
        f.begin_frame();
        for id in 100..120 {
            f.pointer(id, Phase::Start, 0.5, 0.5, 0); // fresh ids (a browser's): the let-go entries are reused
            f.pointer(id, Phase::End, 0.5, 0.5, 0);
        }
        assert_eq!(evs(&f).len(), 40, "every new finger reaches the queue");
        f.begin_frame();
        f.pointer(1, Phase::Start, 0.0, 0.0, 0);
        for k in 0..70 {
            f.pointer(1, Phase::Move, 0.01 * k as f32, 0.0, 0);
        }
        f.pointer(1, Phase::End, 0.9, 0.0, 0);
        let e = evs(&f);
        assert_eq!(e.len(), touch::EVENTS);
        assert_eq!(e[touch::EVENTS - 1][0], 2.0, "the up overwrote the full queue's last event");
        assert_eq!(normalized(195.0, 390.0), (195.0f64 / 389.0) as f32);
    }
}
