//! The keyboard as the game reads it (engine/c/platform.c's key state, engine/lisp/input.lisp KEY-DOWN / KEY-PRESSED / VPAD-READ!),
//! by SDL scancode: the keys down now and the keys gone down this frame (the same answer however often a frame asks), the window's
//! focus loss (platform.c releases every key), the window's shape and the page clock. One device state for both readers of a frame:
//! the screens (`ScreenInput`) and the human pilots' vpads (`PilotInput`, through `Match.binds`: CONTROLS' live bindings). The page
//! (duel-app) and `duel-tools draw` (the draw key's scripted keys) fill it; the driver clears the presses after the frame's draw.
use crate::control::Bindings;
use crate::cpu::Search;
use crate::flow::PilotInput;
use crate::pads::Pads;
use crate::screens::ScreenInput;
use crate::state::{Match, Mode};
use crate::vpad::Vpad;

#[derive(Clone, Copy, Debug, Default)]
pub struct Keys {
    /// KEY-DOWN and KEY-PRESSED, one bit per scancode (0..511).
    pub down: [u64; 8],
    pub pressed: [u64; 8],
    /// FOCUS-LOST-P this frame; PORTRAIT-P (the window); NOW-MS (the page clock NEW-SEED reads).
    pub focus_lost: bool,
    pub portrait: bool,
    pub now_ms: f64,
}

fn bit(sc: u16) -> (usize, u64) {
    ((sc as usize >> 6) & 7, 1 << (sc & 63))
}

impl Keys {
    pub fn is_down(&self, sc: u16) -> bool {
        let (w, b) = bit(sc);
        self.down[w] & b != 0
    }
    /// A key event: DOWN sets the key held and, for this frame, pressed (platform.c `pf_kdown`; a repeat while held is no press).
    pub fn key(&mut self, sc: u16, down: bool) {
        let (w, b) = bit(sc);
        if down {
            if self.down[w] & b == 0 {
                self.pressed[w] |= b;
            }
            self.down[w] |= b;
        } else {
            self.down[w] &= !b;
        }
    }
    /// platform.c's FOCUS_LOST: every key released, FOCUS-LOST-P for this frame.
    pub fn lose_focus(&mut self) {
        self.down = [0; 8];
        self.focus_lost = true;
    }
    /// The frame's end (after the draw): no press and no focus loss carried into the next frame.
    pub fn end_frame(&mut self) {
        self.pressed = [0; 8];
        self.focus_lost = false;
    }

    /// port: input.lisp VPAD-READ! of SIDE's keyboard bindings (`Match.binds`) on VP: every action in the vpad's order (`:mod` first,
    /// so a press with the modifier in the same step is modified), then the stick from the direction keys (VPAD-STICK!; no analog
    /// stick). The flash / sig / guard / breaker / kikon actions are bound to nothing.
    pub fn read_vpad(&self, b: &Bindings, side: usize, vp: &mut Vpad) {
        self.read_vpad_with(b, side, vp, &Pads::default(), 0.0, 0.0, |_| false);
    }

    /// `read_vpad` with the pads and more inputs: each row's key, then its pad buttons on pad SIDE (fighter.lisp P1-DOWN-P / P2-DOWN-P:
    /// `(pad-down name side)`; the row's CONTROLS button and the defaults' other one, `extra`), then OTHER (action name: P1's thumb deck,
    /// TOUCH-BUTTON, the `(:touch …)` bindings); the analog stick AX AY (P1-READER's `(+ (pad-lx 0) (touch-sx *touch*))`, P2-READER's
    /// `(pad-lx 1)`).
    #[allow(clippy::too_many_arguments)]
    pub fn read_vpad_with(&self, b: &Bindings, side: usize, vp: &mut Vpad, pads: &Pads, ax: f32, ay: f32, mut other: impl FnMut(&str) -> bool) {
        const ROWS: [(&str, usize); 4] = [("quick", 4), ("step", 5), ("mod", 6), ("awaken", 7)];
        let k = |r: usize| self.is_down(b.sc[side][r]) || pads.down(b.pb[side][r], side) || pads.down(b.extra[side][r], side);
        vp.read(|a| ROWS.iter().any(|&(n, r)| n == a && k(r)) || other(a), ax, ay, [k(3), k(2), k(0), k(1)]);
    }
}

/// Is SIDE a human (a vpad with a reader)? port: START-MATCH's SPAWN-PAIR `:cpu1 (eq *mode* :cpu-cpu) :cpu2 (not (eq *mode*
/// :vs-player))`; the reader is P1-READER / P2-READER only for a human. (Not the fighter's brain: the stepping CPU's brain is out of
/// its fighter while it thinks, and its own VPAD-BEGIN-STEP! calls `read` with no reader in the Lisp.)
pub fn human(m: &Match, side: usize) -> bool {
    if side == 0 { m.mode != Mode::CpuCpu } else { m.mode == Mode::VsPlayer }
}

impl PilotInput for Keys {
    fn read(&mut self, m: &mut Match, side: usize) {
        if !human(m, side) {
            return;
        }
        let (e, b) = (if side == 0 { m.p1 } else { m.p2 }, m.binds);
        if let Some(p) = m.pilot.get_mut(e) {
            self.read_vpad(&b, side, &mut p.vpad);
        }
    }
    fn step_end(&mut self, _m: &mut Match, _s: &mut Search) {}
    /// A rollout's read: the same keys again (the Lisp reader reads the same SDL state inside the frame), never a new press.
    fn rollout_read(&mut self, m: &mut Match, side: usize) {
        self.read(m, side);
    }
}

impl ScreenInput for Keys {
    fn key_pressed(&self, sc: u16) -> bool {
        let (w, b) = bit(sc);
        self.pressed[w] & b != 0
    }
    fn focus_lost(&self) -> bool {
        self.focus_lost
    }
    fn portrait(&self) -> bool {
        self.portrait
    }
    fn now_ms(&self) -> f64 {
        self.now_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screens::sc;

    #[test]
    fn vpad_read_as_the_lisp() {
        let m = crate::hashline::tests::new_match();
        let mut vp = Vpad::duel(m.data, &m.knobs).unwrap();
        let mut k = Keys::default();
        for s in [sc::J, 225, sc::D, sc::W] {
            k.key(s, true); // (J, Shift, D, W)
        }
        vp.begin_step();
        k.read_vpad(&m.binds, 0, &mut vp);
        let (q, md) = (vp.index("quick").unwrap(), vp.index("mod").unwrap());
        assert!(vp.down(q) && vp.down(md) && vp.modded_p(q), "J with Shift in the same step is modified (:mod read first)");
        assert_eq!((vp.sx, vp.sy), (std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2));
        // P2's keys move nothing on P1's vpad
        let mut k2 = Keys::default();
        k2.key(sc::KP1, true);
        k2.key(sc::LEFT, true);
        vp.begin_step();
        k2.read_vpad(&m.binds, 0, &mut vp);
        assert!(!vp.down(q) && (vp.sx, vp.sy) == (0.0, 0.0));
        vp.begin_step();
        k2.read_vpad(&m.binds, 1, &mut vp);
        assert!(vp.down(q) && (vp.sx, vp.sy) == (-1.0, 0.0));
        // a press lasts the frame; a held key presses once; the focus loss releases
        assert!(k2.key_pressed(sc::KP1));
        k2.end_frame();
        k2.key(sc::KP1, true);
        assert!(!k2.key_pressed(sc::KP1) && k2.is_down(sc::KP1));
        k2.lose_focus();
        assert!(!k2.is_down(sc::KP1) && k2.focus_lost());
    }
}
