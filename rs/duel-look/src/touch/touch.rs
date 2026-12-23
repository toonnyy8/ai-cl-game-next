//! port: engine/lisp/touch.lisp — the one-thumb gesture recogniser (docs/duel/DUEL_MOBILE_DESIGN.md §3.2): plain data and pure steps,
//! host-tested (tests/touch.rs = tests/touch-test.lisp). `feed` processes a frame's finger events (TOUCH-Q: type slot x y ms, window
//! px) and runs the clock to `now`; the reads are TOUCH-PULSE-P, TOUCH-RESTING-P, TOUCH-STEP-HELD-P, the stick, the chips, the menu tap
//! and the tap zones' line. Knobs are CSS px and ms, scaled by `dpx`. Timing uses the events' own stamps. Nothing allocates.

/// +TP-TAP+ (the low zone), +TP-FLICK+, +TP-TAP-HI+, +TP-HOHO+: the pulse bits.
pub const TP_TAP: u32 = 1;
pub const TP_FLICK: u32 = 2;
pub const TP_TAP_HI: u32 = 4;
pub const TP_HOHO: u32 = 8;
/// +TOUCH-FINGERS+, +TOUCH-CHIPS+, +TOUCH-EVENTS+.
pub const FINGERS: usize = 10;
pub const CHIPS: usize = 8;
pub const EVENTS: usize = 64;

/// port: GESTURE-CONFIG — the recogniser's knobs (design §3.8): px are CSS pixels, times ms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GestureConfig {
    pub tap_ms: f32,
    pub slop: f32,
    pub flick_min: f32,
    pub flick_window: f32,
    pub up_cone: f32,
    pub tap_split: f32,
    pub press_ms: f32,
    pub stick_r: f32,
    pub run_ring: f32,
    pub run_release: f32,
    pub recenter: f32,
    pub chip_slop: f32,
    pub menu_tap_ms: f32,
    pub flick_reads: i64,
}

impl Default for GestureConfig {
    fn default() -> GestureConfig {
        GestureConfig {
            tap_ms: 120.0,
            slop: 10.0,
            flick_min: 28.0,
            flick_window: 120.0,
            up_cone: 1.73,
            tap_split: 0.5,
            press_ms: 40.0,
            stick_r: 48.0,
            run_ring: 1.6,
            run_release: 1.3,
            recenter: 2.0,
            chip_slop: 8.0,
            menu_tap_ms: 350.0,
            flick_reads: 10,
        }
    }
}

/// port: the TOUCH struct. `phase` of the gesture contact: 0 none, 1 pending, 2 drag, 3 rest, 5 spent, 6 undecided.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch {
    pub cfg: GestureConfig,
    /// TOUCH-Q: the frame's events, 5 floats each (TOUCH-POLL's copy).
    pub q: [f32; 5 * EVENTS],
    pub dpx: f32,
    /// The flow pad x0 y0 x1 y1; the chips cx cy r.
    pub pad: [f32; 4],
    pub chips: [f32; 3 * CHIPS],
    pub nchips: usize,
    pub chip_hold: [f32; CHIPS],
    pub chip_slot: [i64; CHIPS],
    pub chip_t: [f32; CHIPS],
    pub chip_on: u32,
    pub chip_hit: u32,
    pub ctap_pend: u32,
    pub ctap_live: u32,
    /// The tap zones' line: rect x0 y0 x1 y1, its height at the rect's left / right edge (x1 <= x0: none).
    pub split: [f32; 6],
    pub now: f32,
    pub rest_up_ok: bool,
    pub up_hoho: bool,
    pub press_tap: bool,
    /// Like `press_tap`, but only for a contact that went down in the attack (lower) zone: Rukia's J hold from neutral (DUEL_RUKIA_CORE §18).
    pub press_tap_lo: bool,
    pub pressed: i64,
    pub gid: i64,
    pub phase: i64,
    pub t0: f32,
    pub x: f32,
    pub y: f32,
    pub ox: f32,
    pub oy: f32,
    pub ax: f32,
    pub ay: f32,
    pub tleave: f32,
    pub armed: i64,
    pub rested: i64,
    pub px: f32,
    pub py: f32,
    pub pt: f32,
    pub flick_hold: i64,
    pub run_hold: i64,
    pub fx: f32,
    pub fy: f32,
    pub flick_left: i64,
    pub pend: u32,
    pub live: u32,
    pub fx0: [f32; FINGERS],
    pub fy0: [f32; FINGERS],
    pub ft0: [f32; FINGERS],
    pub fmoved: [i64; FINGERS],
    /// The menus' drag: the slot of the finger held (-1 none) and how far it is from where it went down (px).
    pub drag_slot: i64,
    pub drag_x: f32,
    pub tapped: bool,
    pub tap_x: f32,
    pub tap_y: f32,
    /// The last recognised gesture (1 tap 2 flick 3 high tap 4 hoho 5 rest 6 up-flick; the duel's 7 burst), when (ms), where.
    pub glyph: i64,
    pub glyph_t: f32,
    pub glyph_x: f32,
    pub glyph_y: f32,
}

impl Default for Touch {
    fn default() -> Touch {
        Touch::new(GestureConfig::default())
    }
}

impl Touch {
    /// port: MAKE-TOUCH.
    pub fn new(cfg: GestureConfig) -> Touch {
        Touch {
            cfg,
            q: [0.0; 5 * EVENTS],
            dpx: 1.0,
            pad: [0.0; 4],
            chips: [0.0; 3 * CHIPS],
            nchips: 0,
            chip_hold: [0.0; CHIPS],
            chip_slot: [-1; CHIPS],
            chip_t: [0.0; CHIPS],
            chip_on: 0,
            chip_hit: 0,
            ctap_pend: 0,
            ctap_live: 0,
            split: [0.0; 6],
            now: 0.0,
            rest_up_ok: false,
            up_hoho: false,
            press_tap: false,
            press_tap_lo: false,
            pressed: 0,
            gid: -1,
            phase: 0,
            t0: 0.0,
            x: 0.0,
            y: 0.0,
            ox: 0.0,
            oy: 0.0,
            ax: 0.0,
            ay: 0.0,
            tleave: -1.0,
            armed: 1,
            rested: 0,
            px: 0.0,
            py: 0.0,
            pt: 0.0,
            flick_hold: 0,
            run_hold: 0,
            fx: 0.0,
            fy: 0.0,
            flick_left: 0,
            pend: 0,
            live: 0,
            fx0: [0.0; FINGERS],
            fy0: [0.0; FINGERS],
            ft0: [0.0; FINGERS],
            fmoved: [1; FINGERS],
            drag_slot: -1,
            drag_x: 0.0,
            tapped: false,
            tap_x: 0.0,
            tap_y: 0.0,
            glyph: 0,
            glyph_t: -1e4,
            glyph_x: 0.0,
            glyph_y: 0.0,
        }
    }

    /// port: TOUCH-LAYOUT! — the scale DPX (window px per CSS px), the flow PAD and the CHIPS (cx cy r, px; HOLDS ms each, default 0).
    /// Releases held chips.
    pub fn layout(&mut self, dpx: f32, pad: [f32; 4], chips: &[[f32; 3]], holds: &[f32]) {
        self.dpx = dpx;
        self.pad = pad;
        self.nchips = chips.len().min(CHIPS);
        for (i, c) in chips.iter().take(CHIPS).enumerate() {
            self.chips[3 * i..3 * i + 3].copy_from_slice(c);
            self.chip_hold[i] = holds.get(i).copied().unwrap_or(0.0);
        }
        self.chip_slot = [-1; CHIPS];
        self.chip_on = 0;
    }

    /// port: TOUCH-SPLIT! — slant the tap zones' line over the rect X0 Y0 X1 Y1 from FL of its height at its left edge to FR at its
    /// right (X1 <= X0: back to the pad's level TAP-SPLIT).
    pub fn set_split(&mut self, s: [f32; 6]) {
        self.split = s;
    }

    /// `%PX`: knob K in window px.
    #[inline]
    fn px_of(&self, k: f32) -> f32 {
        self.dpx * k
    }

    fn glyph_set(&mut self, kind: i64, x: f32, y: f32, ms: f32) {
        (self.glyph, self.glyph_t, self.glyph_x, self.glyph_y) = (kind, ms, x, y);
    }

    /// port: %RELEASE.
    fn release(&mut self) {
        (self.gid, self.phase, self.flick_hold, self.run_hold) = (-1, 0, 0, 0);
    }

    fn gesture_down(&mut self, slot: i64, x: f32, y: f32, ms: f32) {
        (self.gid, self.phase, self.t0, self.x, self.y) = (slot, 1, ms, x, y);
        (self.ox, self.oy, self.ax, self.ay, self.px, self.py, self.pt) = (x, y, x, y, x, y, ms);
        (self.tleave, self.armed, self.rested, self.flick_hold, self.run_hold, self.pressed) = (-1.0, 1, 0, 0, 0, 0);
    }

    /// port: %FLICK — a flick crossed FLICK-MIN with stroke (DX DY) (px, y down).
    fn flick(&mut self, dx: f32, dy: f32, ms: f32) {
        (self.armed, self.fx, self.fy) = (0, dx, dy);
        let (x, y, ax) = (self.x, self.y, if dx < 0.0 { -dx } else { dx });
        let up = dy < 0.0 && (-dy) * self.cfg.up_cone >= ax;
        if up && (self.up_hoho || (self.rested == 1 && self.rest_up_ok)) {
            self.pend |= TP_HOHO;
            self.phase = 5;
            self.glyph_set(4, x, y, ms);
        } else {
            self.pend |= TP_FLICK;
            (self.flick_hold, self.phase) = (1, 2);
            if up {
                self.fx = 0.0;
                self.glyph_set(6, x, y, ms);
            } else {
                self.glyph_set(2, x, y, ms);
            }
        }
        self.rested = 0;
    }

    fn gesture_move(&mut self, x: f32, y: f32, ms: f32) {
        (self.x, self.y) = (x, y);
        if self.phase == 5 {
            return;
        }
        let slop = self.px_of(self.cfg.slop);
        let hs = 0.5 * slop;
        let (dx, dy) = (x - self.px, y - self.py);
        if dx * dx + dy * dy > hs * hs {
            (self.px, self.py, self.pt) = (x, y, ms);
        }
        let (ax, ay) = (x - self.ax, y - self.ay);
        let d2 = ax * ax + ay * ay;
        let fm = self.px_of(self.cfg.flick_min);
        if self.tleave < 0.0 && d2 > slop * slop {
            self.tleave = ms;
        }
        if self.armed == 1 && self.tleave >= 0.0 {
            if ms - self.tleave > self.cfg.flick_window {
                (self.armed, self.rested) = (0, 0);
                if self.phase == 6 {
                    self.phase = 2;
                }
            } else if d2 >= fm * fm {
                self.flick(ax, ay, ms);
            }
        }
        if self.flick_hold == 1 && d2 < fm * fm {
            self.flick_hold = 0;
        }
        let r = self.px_of(self.cfg.stick_r);
        let (sx, sy) = (x - self.ox, y - self.oy);
        let mut m2 = sx * sx + sy * sy;
        let rc = r * self.cfg.recenter;
        if matches!(self.phase, 1 | 3) && m2 > slop * slop {
            self.phase = if self.armed == 1 { 6 } else { 2 };
        }
        if m2 > rc * rc {
            let k = rc / m2.sqrt();
            (self.ox, self.oy, m2) = (x - k * sx, y - k * sy, rc * rc);
        }
        let (run, rel) = (r * self.cfg.run_ring, r * self.cfg.run_release);
        if m2 >= run * run {
            self.run_hold = 1;
        } else if m2 < rel * rel {
            self.run_hold = 0;
        }
    }

    /// port: TOUCH-SPLIT-Y — the window y splitting the pad's taps.
    pub fn split_y(&self) -> f32 {
        let p = &self.pad;
        p[1] + self.cfg.tap_split * (p[3] - p[1])
    }

    /// port: TOUCH-HI-AT-P — is window point (X Y) in the high tap zone?
    pub fn hi_at_p(&self, x: f32, y: f32) -> bool {
        let s = &self.split;
        let (x0, x1) = (s[0], s[2]);
        if x1 > x0 {
            let (y0, h) = (s[1], s[3] - s[1]);
            let u = (x - x0) / (x1 - x0);
            #[allow(clippy::manual_clamp)] // (the Lisp's compares, in their order)
            let u = if u < 0.0 { 0.0 } else if u > 1.0 { 1.0 } else { u };
            y < y0 + h * (s[4] + u * (s[5] - s[4]))
        } else {
            y < self.split_y()
        }
    }

    /// port: %TAP! — the gesture contact is a tap: its zone's pulse (where it went down).
    fn tap(&mut self, ms: f32) {
        let hi = self.hi_at_p(self.ox, self.oy);
        self.pend |= if hi { TP_TAP_HI } else { TP_TAP };
        self.glyph_set(if hi { 3 } else { 1 }, self.x, self.y, ms);
    }

    fn gesture_lift(&mut self, ms: f32) {
        if self.phase == 1 && self.pressed == 0 && ms - self.t0 <= self.cfg.tap_ms {
            self.tap(ms);
        }
        self.release();
    }

    /// port: %TOUCH-CLOCK — the time-based transitions at NOW (ms).
    fn clock(&mut self, now: f32) {
        if self.gid >= 0 {
            if (self.press_tap || (self.press_tap_lo && !self.hi_at_p(self.ox, self.oy))) && self.phase == 1 && self.pressed == 0 && now - self.t0 >= self.cfg.press_ms {
                self.pressed = 1;
                self.tap(now);
            }
            if self.phase == 6 && now - self.tleave > self.cfg.flick_window {
                (self.phase, self.armed, self.rested) = (2, 0, 0);
            }
            if self.phase != 5 && now - self.pt >= self.cfg.tap_ms {
                let (sx, sy, slop) = (self.x - self.ox, self.y - self.oy, self.px_of(self.cfg.slop));
                let inside = sx * sx + sy * sy <= slop * slop;
                (self.ax, self.ay, self.tleave, self.armed, self.flick_hold) = (self.x, self.y, -1.0, 1, 0);
                if inside {
                    if self.phase != 3 {
                        self.glyph_set(5, self.x, self.y, now);
                    }
                    (self.phase, self.rested, self.ox, self.oy) = (3, 1, self.x, self.y);
                } else {
                    (self.rested, self.phase) = (0, 2);
                }
            }
        }
        let mut on = 0;
        for i in 0..self.nchips {
            if self.chip_slot[i] >= 0 && now - self.chip_t[i] >= self.chip_hold[i] {
                on |= 1 << i;
            }
        }
        self.chip_on = on;
    }

    /// port: %CHIP-AT — the chip whose hit circle holds (X Y).
    fn chip_at(&self, x: f32, y: f32) -> Option<usize> {
        let s = self.px_of(self.cfg.chip_slop);
        (0..self.nchips).find(|&i| {
            let (dx, dy, r) = (x - self.chips[3 * i], y - self.chips[3 * i + 1], s + self.chips[3 * i + 2]);
            dx * dx + dy * dy <= r * r
        })
    }

    /// port: %TOUCH-EVENT.
    fn event(&mut self, ty: i64, slot: i64, x: f32, y: f32, ms: f32) {
        let slop = self.px_of(self.cfg.slop);
        let fi = (0..FINGERS as i64).contains(&slot).then_some(slot as usize);
        match ty {
            0 => {
                if let Some(s) = fi {
                    (self.fx0[s], self.fy0[s], self.ft0[s], self.fmoved[s]) = (x, y, ms, 0);
                    if self.drag_slot < 0 {
                        (self.drag_slot, self.drag_x) = (slot, 0.0);
                    }
                }
                let p = self.pad;
                if let Some(c) = self.chip_at(x, y) {
                    (self.chip_slot[c], self.chip_t[c]) = (slot, ms);
                    self.chip_hit |= 1 << c;
                } else if p[0] <= x && x <= p[2] && p[1] <= y && y <= p[3] {
                    self.gesture_down(slot, x, y, ms);
                }
            }
            1 => {
                if let Some(s) = fi {
                    let (dx, dy) = (x - self.fx0[s], y - self.fy0[s]);
                    if slot == self.drag_slot {
                        self.drag_x = dx;
                    }
                    if dx * dx + dy * dy > slop * slop {
                        self.fmoved[s] = 1;
                    }
                }
                if slot == self.gid {
                    self.gesture_move(x, y, ms);
                }
            }
            2 | 3 => {
                if slot == self.drag_slot {
                    self.drag_slot = -1;
                }
                if let Some(s) = fi {
                    if ty == 2 && self.fmoved[s] == 0 && ms - self.ft0[s] <= self.cfg.menu_tap_ms {
                        (self.tapped, self.tap_x, self.tap_y) = (true, x, y);
                    }
                    self.fmoved[s] = 1;
                }
                for i in 0..self.nchips {
                    if slot == self.chip_slot[i] {
                        if ty == 2 && self.chip_hold[i] > 0.0 && ms - self.chip_t[i] < self.chip_hold[i] {
                            self.ctap_pend |= 1 << i;
                        }
                        self.chip_slot[i] = -1;
                    }
                }
                if slot == self.gid {
                    if ty == 2 { self.gesture_lift(ms) } else { self.release() }
                }
            }
            4 => {
                (self.fmoved, self.drag_slot) = ([1; FINGERS], -1);
                self.chip_slot = [-1; CHIPS];
                self.release();
            }
            _ => {}
        }
    }

    /// port: TOUCH-FEED! — the first N events of `q`, then the clock to `now`; last frame's menu tap and chip touches cleared first.
    pub fn feed(&mut self, n: usize) {
        (self.tapped, self.chip_hit) = (false, 0);
        for i in 0..n.min(EVENTS) {
            let e = &self.q[5 * i..5 * i + 5];
            let (ty, slot, x, y, ms) = (e[0] as i64, e[1] as i64, e[2], e[3], e[4]);
            self.event(ty, slot, x, y, ms);
        }
        self.clock(self.now);
    }

    /// port: TOUCH-TAKE! — at the start of each vpad read: the pending pulses live for exactly this read.
    pub fn take(&mut self) {
        (self.live, self.pend, self.ctap_live, self.ctap_pend) = (self.pend, 0, self.ctap_pend, 0);
        self.flick_left = if self.live & TP_FLICK != 0 { self.cfg.flick_reads } else { 0.max(self.flick_left - 1) };
    }
    pub fn pulse_p(&self, bit: u32) -> bool {
        self.live & bit != 0
    }
    /// port: TOUCH-CHIP-TAP-P — chip I (one with a hold) was let go before its hold (this read's pulse).
    pub fn chip_tap_p(&self, i: usize) -> bool {
        self.ctap_live & (1 << i) != 0
    }
    /// port: TOUCH-CHIP-HOLD! — chip I needs MS held from its next press (not while it is held).
    pub fn chip_hold_set(&mut self, i: usize, ms: f32) {
        if self.chip_slot[i] < 0 {
            self.chip_hold[i] = ms;
        }
    }
    /// port: TOUCH-SPEND! — the game took this read's flick (a burst): nothing more from the contact until it lifts.
    pub fn spend(&mut self) {
        (self.phase, self.flick_hold, self.run_hold, self.flick_left) = (5, 0, 0, 0);
        self.live &= !TP_FLICK;
    }
    pub fn active_p(&self) -> bool {
        self.gid >= 0
    }
    /// A finger down (pending or resting, not dragging) that went down in the attack (lower) zone: a J hold (`Thumb.atk`).
    pub fn atk_p(&self) -> bool {
        self.active_p() && matches!(self.phase, 1 | 3) && !self.hi_at_p(self.ox, self.oy)
    }
    pub fn resting_p(&self) -> bool {
        self.phase == 3
    }
    pub fn step_held_p(&self) -> bool {
        self.phase == 2 && (self.flick_hold == 1 || self.run_hold == 1)
    }
    /// port: TOUCH-FLICK-DOWN-P — the last flick went down (within 45 degrees).
    pub fn flick_down_p(&self) -> bool {
        self.fy > 0.0 && self.fy >= self.fx.abs()
    }
    /// port: TOUCH-SX — the stick, x right (unclamped).
    pub fn sx(&self) -> f32 {
        let r = self.px_of(self.cfg.stick_r);
        if self.live & TP_FLICK != 0 {
            self.fx / self.px_of(self.cfg.flick_min)
        } else if self.phase == 2 {
            (self.x - self.ox) / r
        } else if self.flick_left > 0 {
            self.fx / self.px_of(self.cfg.flick_min)
        } else {
            0.0
        }
    }
    /// port: TOUCH-SY — the stick, y up.
    pub fn sy(&self) -> f32 {
        let r = self.px_of(self.cfg.stick_r);
        if self.live & TP_FLICK != 0 {
            (-self.fy) / self.px_of(self.cfg.flick_min)
        } else if self.phase == 2 {
            (self.oy - self.y) / r
        } else if self.flick_left > 0 {
            (-self.fy) / self.px_of(self.cfg.flick_min)
        } else {
            0.0
        }
    }
    pub fn chip_down_p(&self, i: usize) -> bool {
        self.chip_on & (1 << i) != 0
    }
    /// port: TOUCH-CHIP-HIT-P — chip I was touched this frame.
    pub fn chip_hit_p(&self, i: usize) -> bool {
        self.chip_hit & (1 << i) != 0
    }
}
