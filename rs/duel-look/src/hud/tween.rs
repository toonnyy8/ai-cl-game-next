//! port: engine/lisp/tween.lisp — CSS-style animation for the paint stream's screens: easing (cubic-bézier, steps), keyframe
//! animations (properties, delay, iterations, direction, fill), restart on a watched serial, transitions retargeted from where
//! they are. Every function reads the time NOW its caller passes (the UI clock), and RM, prefers-reduced-motion (`*reduced-motion*`:
//! every animation at its end state, every transition at its target), as an argument. Animations and pools are made once.
//! (The explicit clamps keep the Lisp's comparisons: `f32::clamp` is not what the Lisp wrote.)
#![allow(clippy::manual_clamp)]
use super::layout::{fl_floor, fl_round};

/// port: tween.lisp's curve indices.
pub const EASE_LINEAR: i32 = 0;
pub const EASE: i32 = 1;
pub const EASE_OUT: i32 = 2;
pub const EASE_CUT: i32 = 3;
pub const EASE_SNAP: i32 = 4;
pub const EASE_IN: i32 = 5;
pub const EASE_IN_OUT: i32 = 6;
pub const EASE_OUT_CSS: i32 = 7;
/// +EASE-STEPS+: curve 100 + n = steps(n) (jump-end).
pub const EASE_STEPS: i32 = 100;

/// port: tween.lisp `*curves*` — curve k's x1 y1 x2 y2.
const CURVES: [f32; 32] = [
    0.0, 0.0, 1.0, 1.0, 0.25, 0.1, 0.25, 1.0, 0.16, 1.0, 0.3, 1.0, 0.7, 0.0, 0.2, 1.0, 0.2, 1.6, 0.4, 1.0, 0.42, 0.0, 1.0, 1.0, 0.42, 0.0,
    0.58, 1.0, 0.0, 0.0, 0.58, 1.0,
];

/// port: tween.lisp %EASE / EASE — curve K at progress U (clamped to 0..1).
pub fn ease(k: i32, u: f32) -> f32 {
    let u = if u < 0.0 { 0.0 } else if u > 1.0 { 1.0 } else { u };
    if k >= EASE_STEPS {
        let n = (k - EASE_STEPS) as i64;
        return if u >= 1.0 { 1.0 } else { fl_floor(u * n as f32) as f32 / n.max(1) as f32 };
    }
    if k == 0 {
        return u;
    }
    let o = 4 * k as usize;
    let (x1, y1, x2, y2) = (CURVES[o], CURVES[o + 1], CURVES[o + 2], CURVES[o + 3]);
    let bx = |s: f32| {
        let m = 1.0 - s;
        3.0 * m * m * s * x1 + 3.0 * m * s * s * x2 + s * s * s
    };
    let mut tt = u;
    for _ in 0..8 {
        // Newton on x(t) = u
        let m = 1.0 - tt;
        let dx = 3.0 * m * m * x1 + 6.0 * m * tt * (x2 - x1) + 3.0 * tt * tt * (1.0 - x2);
        if (dx).abs() > 1e-5 {
            tt -= (bx(tt) - u) / dx;
            tt = if tt < 0.0 { 0.0 } else if tt > 1.0 { 1.0 } else { tt };
        }
    }
    if (bx(tt) - u).abs() > 1e-4 {
        // (Newton stalled: bisect, x(t) is monotone)
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        for _ in 0..24 {
            tt = 0.5 * (lo + hi);
            if bx(tt) < u { lo = tt } else { hi = tt }
        }
    }
    let m = 1.0 - tt;
    3.0 * m * m * tt * y1 + 3.0 * m * tt * tt * y2 + tt * tt * tt
}

// ---------------------------------------------------------------- keyframe animations

/// MAKE-TWEEN's keywords: `dur` 1, `delay` 0, `iter` 1 (< 0 infinite), `dir` 0 normal / 1 reverse / 2 alternate / 3
/// alternate-reverse, `fill` 0 none / 1 forwards / 2 backwards / 3 both, `curve` EASE, `base` the first keyframe's values.
#[derive(Clone, Copy, Debug)]
pub struct TweenOpts<'a> {
    pub dur: f32,
    pub delay: f32,
    pub iter: i32,
    pub dir: i32,
    pub fill: i32,
    pub curve: i32,
    pub base: Option<&'a [f32]>,
}

impl Default for TweenOpts<'_> {
    fn default() -> Self {
        TweenOpts { dur: 1.0, delay: 0.0, iter: 1, dir: 0, fill: 0, curve: EASE, base: None }
    }
}

/// port: tween.lisp MAKE-TWEEN — an animation from KEYS, keyframes (offset, curve (None: the animation's), values) sorted by
/// offset. The layout: [0] duration [1] delay [2] iterations [3] direction [4] fill [5] the default curve [6] P [7] K, then P base
/// values, then per keyframe its offset, its curve (< 0 = the default) and P values. Made once (load time).
pub fn make_tween(keys: &[(f32, Option<i32>, &[f32])], o: TweenOpts) -> Vec<f32> {
    let (np, nk) = (keys[0].2.len(), keys.len());
    let mut v = vec![o.dur, o.delay, o.iter as f32, o.dir as f32, o.fill as f32, o.curve as f32, np as f32, nk as f32];
    v.extend((0..np).map(|i| o.base.map_or(keys[0].2[i], |b| b[i])));
    for k in keys {
        v.push(k.0);
        v.push(k.1.unwrap_or(-1) as f32);
        v.extend_from_slice(&k.2[..np]);
    }
    v
}

/// port: tween.lisp %TWEEN-PROGRESS / TWEEN-PROGRESS — the animation A started at START, at NOW: its iteration's progress 0..1
/// (direction applied), or -1 where it does not apply (the fill leaves the base values showing).
pub fn tween_progress(a: &[f32], start: f32, now: f32, rm: bool) -> f32 {
    let dur = a[0];
    let iter = if rm { 1.0 } else { a[2] };
    let (dir, fill) = (fl_round(a[3]), fl_round(a[4]));
    let el = if rm { 1e30 } else { now - start - a[1] };
    let (mut p, it): (f32, i64);
    if el < 0.0 {
        if fill & 2 != 0 {
            (p, it) = (0.0, 0);
        } else {
            return -1.0;
        }
    } else if dur <= 0.0 || (iter >= 0.0 && el >= dur * iter) {
        if fill & 1 == 0 {
            return -1.0;
        }
        let n = if iter <= 0.0 { 0.0 } else { iter }; // the end: progress 1 of the last iteration (a fraction stops mid-way)
        it = 0.max(-fl_floor(-n) - 1);
        p = if n == fl_floor(n) as f32 { 1.0 } else { n - fl_floor(n) as f32 };
    } else {
        it = fl_floor(el / dur);
        p = (el - dur * it as f32) / dur;
    }
    if dir == 1 || (dir == 2 && it % 2 != 0) || (dir == 3 && it % 2 == 0) {
        p = 1.0 - p;
    }
    p
}

/// port: tween.lisp %TWEEN-VALUE / TWEEN-VALUE — property PROP of the animation A started at START, at NOW: the keyframes
/// interpolated (each segment eased by its curve), or the base value where it does not apply.
pub fn tween_value(a: &[f32], start: f32, now: f32, prop: usize, rm: bool) -> f32 {
    let p = tween_progress(a, start, now, rm);
    let (np, nk) = (fl_round(a[6]) as usize, fl_round(a[7]) as usize);
    let (o0, st) = (8 + np, 2 + np);
    if p < 0.0 {
        return a[8 + prop];
    }
    let mut k = 0;
    while k + 2 < nk && p >= a[o0 + (k + 1) * st] {
        k += 1;
    }
    let (ok, o1) = (o0 + k * st, o0 + k * st + st);
    let f0 = a[ok];
    if nk < 2 || p <= f0 {
        return a[ok + 2 + prop];
    }
    let (f1, c) = (a[o1], a[ok + 1]);
    let span = f1 - f0;
    let (v0, v1) = (a[ok + 2 + prop], a[o1 + 2 + prop]);
    let e = ease(if c < 0.0 { fl_round(a[5]) as i32 } else { fl_round(c) as i32 }, if span > 0.0 { (p - f0) / span } else { 1.0 });
    v0 + e * (v1 - v0)
}

/// port: tween.lisp MAKE-TWEEN-SLOTS — N slots: start times (far in the past) and the serials TWEEN-WATCH saw (none yet).
pub struct TweenSlots {
    pub starts: Vec<f32>,
    pub serials: Vec<i64>,
}

impl TweenSlots {
    pub fn new(n: usize) -> TweenSlots {
        TweenSlots { starts: vec![-1e30; n], serials: vec![i64::MIN; n] }
    }
    /// port: tween.lisp TWEEN-RESTART.
    pub fn restart(&mut self, i: usize, now: f32) {
        self.starts[i] = now;
    }
    /// port: tween.lisp %TWEEN-WATCH / TWEEN-WATCH — restart slot I at NOW when SERIAL changed; the first serial seen only records
    /// it. True when it restarted.
    pub fn watch(&mut self, i: usize, serial: i64, now: f32) -> bool {
        let old = self.serials[i];
        if old == serial {
            return false;
        }
        self.serials[i] = serial;
        if old == i64::MIN {
            return false;
        }
        self.starts[i] = now;
        true
    }
}

// ---------------------------------------------------------------- transitions

/// port: tween.lisp's transition pool: 6 floats a slot (from, to, start, duration, curve, delay).
pub struct Transitions(pub Vec<f32>);

impl Transitions {
    /// port: tween.lisp MAKE-TRANSITIONS — N slots resting at V.
    pub fn new(n: usize, v: f32) -> Transitions {
        Transitions((0..n).flat_map(|_| [v, v, -1e30, 0.0, 0.0, 0.0]).collect())
    }
    /// port: tween.lisp %TRANS-VALUE / TRANS-VALUE — slot I at NOW: FROM until start + delay, then eased toward TO.
    pub fn value(&self, i: usize, now: f32, rm: bool) -> f32 {
        let tr = &self.0[6 * i..6 * i + 6];
        let (from, to, dur) = (tr[0], tr[1], tr[3]);
        let u = if rm || dur <= 0.0 { 2.0 } else { (now - tr[2] - tr[5]) / dur };
        if u <= 0.0 {
            from
        } else if u >= 1.0 {
            to
        } else {
            from + (to - from) * ease(fl_round(tr[4]) as i32, u)
        }
    }
    /// port: tween.lisp %TRANS-TO / TRANS-TO — retarget slot I to TARGET when it changed (from its value at NOW, over DUR s after
    /// DELAY s along CURVE; DUR 0 snaps). The value at NOW.
    #[allow(clippy::too_many_arguments)]
    pub fn to(&mut self, i: usize, target: f32, now: f32, dur: f32, curve: i32, delay: f32, rm: bool) -> f32 {
        if target != self.0[6 * i + 1] {
            let from = self.value(i, now, rm);
            self.0[6 * i..6 * i + 6].copy_from_slice(&[from, target, now, dur, curve as f32, delay]);
        }
        self.value(i, now, rm)
    }
}
