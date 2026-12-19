//! tests/touch-test.lisp ported: the one-thumb recogniser (engine/lisp/touch.lisp -> duel_look::touch::Touch), the same rows, values
//! and order (95 check forms; the six string routes are one form run six times, so 100 checks run, as the Lisp prints). Also (M5 Task
//! 10) tests/duel-control-test.lisp's checks that run the recogniser into a vpad (226, 228, 252-256, 264): `control_lisp_touch`.
use duel_look::touch::touch::{GestureConfig, Touch, TP_FLICK, TP_HOHO, TP_TAP, TP_TAP_HI};

struct T {
    checks: usize,
    fails: Vec<String>,
}
impl T {
    fn check(&mut self, ok: bool, what: &str) {
        self.checks += 1;
        if !ok {
            self.fails.push(what.to_string());
        }
    }
}
macro_rules! check {
    ($t:expr, $e:expr) => {
        $t.check($e, stringify!($e))
    };
}

/// A recogniser at DPR 1: pad 16..276 x 600..794, chips O (220 548 r36) and AWAKEN (120 548, hold 300 ms).
fn new() -> Touch {
    let mut tr = Touch::default();
    tr.layout(1.0, [16.0, 600.0, 276.0, 794.0], &[[220.0, 548.0, 36.0], [120.0, 548.0, 26.0]], &[0.0, 300.0]);
    tr
}
/// Feed EVENTS (type slot x y ms), then the clock at NOW.
fn feed(tr: &mut Touch, now: f32, evs: &[[f32; 5]]) {
    for (i, e) in evs.iter().enumerate() {
        tr.q[5 * i..5 * i + 5].copy_from_slice(e);
    }
    tr.now = now;
    tr.feed(evs.len());
}
fn take(tr: &mut Touch) -> &mut Touch {
    tr.take();
    tr
}
fn pulse(tr: &mut Touch, bit: u32) -> bool {
    take(tr).pulse_p(bit)
}

/// DUEL_RUKIA_CORE §18 (R19): a J hold on the phone. `press_tap_lo` fires the tap in the attack zone after press_ms with the finger
/// still down (`atk_p`), never in the upper zone; a drag is no hold.
#[test]
fn j_hold_pad() {
    let mut tr = new();
    tr.press_tap_lo = true;
    feed(&mut tr, 16.0, &[[0., 0., 100., 760., 0.]]);
    assert!(!pulse(&mut tr, TP_TAP) && tr.atk_p());
    feed(&mut tr, 45.0, &[]);
    assert!(pulse(&mut tr, TP_TAP) && tr.atk_p());
    feed(&mut tr, 500.0, &[]);
    assert!(tr.atk_p(), "a resting finger still holds");
    feed(&mut tr, 520.0, &[[2., 0., 100., 760., 520.]]);
    assert!(!tr.atk_p());
    let mut tr = new(); // the upper zone: no early tap, no hold
    tr.press_tap_lo = true;
    feed(&mut tr, 16.0, &[[0., 0., 100., 650., 0.]]);
    feed(&mut tr, 45.0, &[]);
    assert!(!pulse(&mut tr, TP_TAP) && !pulse(&mut tr, TP_TAP_HI) && !tr.atk_p());
    let mut tr = new(); // a drag (stick) is no hold
    feed(&mut tr, 16.0, &[[0., 0., 100., 760., 0.], [1., 0., 112., 760., 20.], [1., 0., 125., 760., 200.], [1., 0., 140., 760., 260.]]);
    assert!(!tr.atk_p());
}

#[test]
fn touch_test() {
    let mut t = T { checks: 0, fails: Vec::new() };
    // TAP: a short lift inside the slop = one Quick pulse, live for exactly one read
    let mut tr = new();
    feed(&mut tr, 16.0, &[[0., 0., 100., 700., 0.], [1., 0., 104., 702., 30.], [2., 0., 104., 702., 90.]]);
    check!(t, pulse(&mut tr, TP_TAP));
    check!(t, !pulse(&mut tr, TP_TAP));
    check!(t, tr.tapped);
    // pulse latch: a frame with no fixed step keeps the pulse pending
    let mut tr = new();
    feed(&mut tr, 16.0, &[[0., 0., 100., 700., 0.], [2., 0., 100., 700., 50.]]);
    feed(&mut tr, 33.0, &[]);
    check!(t, pulse(&mut tr, TP_TAP));
    // a long press is no tap; REST: still for tap-ms = guard, and the lift does nothing
    let mut tr = new();
    feed(&mut tr, 16.0, &[[0., 0., 100., 700., 0.]]);
    check!(t, !tr.resting_p());
    feed(&mut tr, 125.0, &[]);
    check!(t, tr.resting_p());
    feed(&mut tr, 140.0, &[[2., 0., 100., 700., 140.]]);
    check!(t, !tr.resting_p() && tr.pend == 0);
    // PRESS-TAP
    let mut tr = new();
    tr.press_tap = true;
    feed(&mut tr, 16.0, &[[0., 0., 100., 700., 0.]]);
    check!(t, !pulse(&mut tr, TP_TAP));
    feed(&mut tr, 45.0, &[]);
    check!(t, pulse(&mut tr, TP_TAP));
    check!(t, tr.active_p());
    feed(&mut tr, 300.0, &[[2., 0., 100., 700., 300.]]);
    check!(t, tr.pend == 0);
    let mut tr = new();
    tr.press_tap = true;
    feed(&mut tr, 16.0, &[[0., 0., 100., 640., 0.], [1., 0., 100., 612., 10.], [1., 0., 100., 590., 25.]]);
    take(&mut tr);
    check!(t, tr.live & (TP_TAP | TP_TAP_HI) == 0);
    feed(&mut tr, 60.0, &[]);
    check!(t, !pulse(&mut tr, TP_TAP_HI));
    let mut tr = new();
    tr.press_tap = true;
    feed(&mut tr, 16.0, &[[0., 0., 100., 640., 0.], [2., 0., 100., 640., 20.]]);
    check!(t, pulse(&mut tr, TP_TAP_HI));
    // FLICK (down / side)
    let mut tr = new();
    feed(&mut tr, 16.0, &[[0., 0., 100., 700., 0.], [1., 0., 100., 712., 10.], [1., 0., 100., 732., 30.]]);
    take(&mut tr);
    check!(t, tr.pulse_p(TP_FLICK));
    check!(t, tr.flick_down_p() && tr.sy() < -0.99 && tr.sx().abs() < 0.01);
    check!(t, tr.step_held_p());
    let mut tr = new(); // a slow stroke is a drag, not a flick
    feed(&mut tr, 16.0, &[[0., 0., 100., 700., 0.], [1., 0., 112., 700., 20.], [1., 0., 125., 700., 200.], [1., 0., 140., 700., 260.]]);
    check!(t, !pulse(&mut tr, TP_FLICK));
    check!(t, tr.sx() > 0.8 && !tr.step_held_p());
    // TAP ZONES
    let mut tr = new();
    check!(t, tr.split_y() == 697.0);
    feed(&mut tr, 16.0, &[[0., 0., 100., 650., 0.], [2., 0., 100., 650., 50.]]);
    let l = take(&mut tr).live;
    check!(t, l & TP_TAP_HI != 0 && l & TP_TAP == 0);
    feed(&mut tr, 116.0, &[[0., 0., 100., 760., 100.], [2., 0., 100., 760., 150.]]);
    let l = take(&mut tr).live;
    check!(t, l & TP_TAP != 0 && l & TP_TAP_HI == 0);
    feed(&mut tr, 216.0, &[[0., 0., 100., 696.5, 200.], [2., 0., 100., 696.5, 250.]]);
    check!(t, pulse(&mut tr, TP_TAP_HI));
    feed(&mut tr, 316.0, &[[0., 0., 100., 697., 300.], [2., 0., 100., 697., 350.]]);
    check!(t, pulse(&mut tr, TP_TAP));
    feed(&mut tr, 416.0, &[[0., 0., 100., 601., 400.], [2., 0., 100., 601., 450.]]);
    check!(t, pulse(&mut tr, TP_TAP_HI));
    feed(&mut tr, 516.0, &[[0., 0., 100., 794., 500.], [2., 0., 100., 794., 550.]]);
    check!(t, pulse(&mut tr, TP_TAP));
    feed(&mut tr, 616.0, &[[0., 0., 100., 692., 600.], [1., 0., 106., 700., 620.], [2., 0., 106., 700., 650.]]);
    check!(t, pulse(&mut tr, TP_TAP_HI));
    let mut tr = Touch::new(GestureConfig { tap_split: 0.25, ..GestureConfig::default() });
    tr.layout(1.0, [16.0, 600.0, 276.0, 794.0], &[], &[]);
    feed(&mut tr, 16.0, &[[0., 0., 100., 660., 0.], [2., 0., 100., 660., 50.]]);
    check!(t, pulse(&mut tr, TP_TAP));
    // the SLANTED line
    let mut tr = new();
    tr.set_split([0.0, 532.0, 390.0, 844.0, 0.2, 0.82]);
    check!(t, tr.hi_at_p(1.0, 590.0));
    check!(t, !tr.hi_at_p(1.0, 600.0));
    check!(t, tr.hi_at_p(389.0, 780.0));
    check!(t, !tr.hi_at_p(389.0, 795.0));
    check!(t, tr.hi_at_p(195.0, 690.0));
    check!(t, !tr.hi_at_p(195.0, 692.0));
    check!(t, tr.hi_at_p(-50.0, 590.0) && !tr.hi_at_p(500.0, 795.0));
    check!(t, tr.hi_at_p(100.0, 400.0));
    feed(&mut tr, 16.0, &[[0., 0., 250., 710., 0.], [2., 0., 250., 710., 50.]]);
    check!(t, pulse(&mut tr, TP_TAP_HI));
    feed(&mut tr, 116.0, &[[0., 0., 40., 640., 100.], [2., 0., 40., 640., 150.]]);
    check!(t, pulse(&mut tr, TP_TAP));
    tr.set_split([0.0, 532.0, 390.0, 844.0, 0.82, 0.2]);
    check!(t, tr.hi_at_p(1.0, 780.0) && !tr.hi_at_p(389.0, 600.0));
    tr.set_split([0.0; 6]);
    check!(t, tr.hi_at_p(100.0, 696.0) && !tr.hi_at_p(100.0, 697.0));
    // a HOLD CHIP's early lift
    let mut tr = new();
    feed(&mut tr, 16.0, &[[0., 0., 120., 548., 0.], [2., 0., 120., 548., 120.]]);
    check!(t, !tr.chip_down_p(1));
    take(&mut tr);
    check!(t, tr.chip_tap_p(1));
    take(&mut tr);
    check!(t, !tr.chip_tap_p(1));
    feed(&mut tr, 400.0, &[[0., 1., 120., 548., 200.]]);
    feed(&mut tr, 520.0, &[]);
    check!(t, tr.chip_down_p(1));
    feed(&mut tr, 540.0, &[[2., 1., 120., 548., 530.]]);
    check!(t, !take(&mut tr).chip_tap_p(1));
    feed(&mut tr, 600.0, &[[0., 2., 120., 548., 560.], [3., 2., 120., 548., 600.]]);
    check!(t, !take(&mut tr).chip_tap_p(1));
    feed(&mut tr, 700.0, &[[0., 3., 220., 548., 650.], [2., 3., 220., 548., 680.]]);
    check!(t, !take(&mut tr).chip_tap_p(0));
    feed(&mut tr, 720.0, &[[0., 4., 120., 548., 710.]]);
    tr.chip_hold_set(1, 0.0);
    feed(&mut tr, 760.0, &[]);
    check!(t, !tr.chip_down_p(1));
    feed(&mut tr, 780.0, &[[2., 4., 120., 548., 770.]]);
    check!(t, take(&mut tr).chip_tap_p(1));
    tr.chip_hold_set(1, 0.0);
    feed(&mut tr, 800.0, &[[0., 5., 120., 548., 790.]]);
    check!(t, tr.chip_down_p(1));
    feed(&mut tr, 820.0, &[[2., 5., 120., 548., 810.]]);
    check!(t, !take(&mut tr).chip_tap_p(1));
    // the six J / K string routes by taps alone
    for route in ["JJJ", "JJK", "JKK", "KKK", "KKJ", "KJJ"] {
        let mut tr = new();
        let got: String = route
            .chars()
            .enumerate()
            .map(|(i, c)| {
                let ms = 200.0 * i as f32;
                let y = if c == 'K' { 640.0 } else { 750.0 };
                feed(&mut tr, ms + 60.0, &[[0., 0., 120., y, ms], [2., 0., 120., y, ms + 50.0]]);
                let l = take(&mut tr).live;
                if l == TP_TAP { 'J' } else if l == TP_TAP_HI { 'K' } else { '?' }
            })
            .collect();
        check!(t, got == route);
    }
    // FLICK UP = the forward dash
    let mut tr = new();
    feed(&mut tr, 16.0, &[[0., 0., 100., 700., 0.], [1., 0., 100., 688., 10.], [1., 0., 100., 668., 30.]]);
    let l = take(&mut tr).live;
    check!(t, l & TP_FLICK != 0 && l & (TP_TAP | TP_TAP_HI) == 0);
    check!(t, tr.sy() > 0.99 && tr.sx() == 0.0 && tr.step_held_p() && !tr.flick_down_p());
    feed(&mut tr, 90.0, &[[2., 0., 100., 668., 80.]]);
    check!(t, take(&mut tr).live == 0 && !tr.step_held_p());
    // a long neutral up-stroke
    let mut tr = new();
    feed(&mut tr, 16.0, &[[0., 0., 100., 780., 0.], [1., 0., 100., 768., 8.], [1., 0., 99., 758., 16.]]);
    check!(t, tr.sy() == 0.0 && !tr.step_held_p());
    feed(&mut tr, 33.0, &[[1., 0., 98., 750., 20.], [1., 0., 94., 700., 32.], [1., 0., 92., 670., 40.], [1., 0., 90., 640., 48.]]);
    check!(t, pulse(&mut tr, TP_FLICK));
    check!(t, tr.step_held_p() && tr.sy() > 0.9);
    feed(&mut tr, 150.0, &[[2., 0., 90., 640., 140.]]);
    check!(t, !tr.step_held_p() && take(&mut tr).live == 0);
    let mut tr = new(); // a right thumb's slanted up-flick (50 deg): straight ahead
    feed(&mut tr, 16.0, &[[0., 0., 200., 750., 0.], [1., 0., 190., 742., 8.], [1., 0., 175., 732., 16.], [1., 0., 170., 725., 24.], [2., 0., 170., 725., 60.]]);
    check!(t, pulse(&mut tr, TP_FLICK) && tr.sx() == 0.0 && tr.sy() > 0.5);
    let mut tr = new(); // past the up cone: a side flick keeps its direction
    feed(&mut tr, 16.0, &[[0., 0., 200., 750., 0.], [1., 0., 188., 746., 8.], [1., 0., 170., 740., 16.]]);
    check!(t, pulse(&mut tr, TP_FLICK) && tr.sx() < -0.9);
    let mut tr = new(); // a slow drag up still walks, once the window closes
    feed(&mut tr, 16.0, &[[0., 0., 100., 700., 0.], [1., 0., 100., 694., 40.], [1., 0., 100., 688., 80.]]);
    check!(t, tr.sy() == 0.0);
    feed(&mut tr, 250.0, &[[1., 0., 100., 682., 120.], [1., 0., 100., 676., 160.], [1., 0., 100., 668., 240.]]);
    check!(t, tr.sy() > 0.6 && !tr.step_held_p() && !pulse(&mut tr, TP_FLICK));
    feed(&mut tr, 300.0, &[]);
    check!(t, tr.sy() > 0.6);
    let mut tr = new(); // the clock alone ends the undecided phase
    feed(&mut tr, 16.0, &[[0., 0., 100., 700., 0.], [1., 0., 100., 686., 10.]]);
    feed(&mut tr, 200.0, &[]);
    check!(t, tr.sy() > 0.2);
    // HOHO: rest, then an up-stroke when the game allows it
    let mut tr = new();
    tr.rest_up_ok = true;
    feed(&mut tr, 16.0, &[[0., 0., 100., 700., 0.]]);
    feed(&mut tr, 150.0, &[]);
    feed(&mut tr, 166.0, &[[1., 0., 100., 688., 155.], [1., 0., 100., 668., 165.]]);
    check!(t, pulse(&mut tr, TP_HOHO));
    let mut tr = new(); // ... and the dash otherwise
    feed(&mut tr, 16.0, &[[0., 0., 100., 700., 0.]]);
    feed(&mut tr, 150.0, &[]);
    feed(&mut tr, 166.0, &[[1., 0., 100., 688., 155.], [1., 0., 100., 668., 165.], [2., 0., 100., 668., 180.]]);
    let l = take(&mut tr).live;
    check!(t, l & TP_FLICK != 0 && l & TP_HOHO == 0);
    let mut tr = new();
    tr.rest_up_ok = true;
    feed(&mut tr, 16.0, &[[0., 0., 100., 700., 0.], [1., 0., 100., 688., 10.], [1., 0., 100., 668., 30.]]);
    let l = take(&mut tr).live;
    check!(t, l & TP_FLICK != 0 && l & TP_HOHO == 0);
    // ... any up-flick is a Hoho while the game says so (UP-HOHO)
    let mut tr = new();
    tr.up_hoho = true;
    feed(&mut tr, 16.0, &[[0., 0., 100., 700., 0.], [1., 0., 100., 688., 10.], [1., 0., 100., 668., 30.]]);
    let l = take(&mut tr).live;
    check!(t, l & TP_HOHO != 0 && l & TP_FLICK == 0);
    // a flick the game spent (a burst)
    let mut tr = new();
    feed(&mut tr, 16.0, &[[0., 0., 100., 600., 0.], [1., 0., 100., 612., 10.], [1., 0., 100., 632., 30.]]);
    take(&mut tr);
    check!(t, tr.pulse_p(TP_FLICK));
    tr.spend();
    check!(t, !tr.pulse_p(TP_FLICK) && tr.sy() == 0.0);
    feed(&mut tr, 200.0, &[[1., 0., 100., 700., 60.], [1., 0., 100., 760., 90.], [1., 0., 100., 800., 120.]]);
    check!(t, !pulse(&mut tr, TP_FLICK) && !tr.step_held_p() && tr.sy() == 0.0);
    // DRAG far
    let mut tr = new();
    feed(&mut tr, 16.0, &[[0., 0., 100., 700., 0.], [1., 0., 110., 700., 40.], [1., 0., 125., 700., 200.], [1., 0., 140., 700., 330.], [1., 0., 190., 700., 360.]]);
    check!(t, tr.step_held_p() && !pulse(&mut tr, TP_FLICK));
    feed(&mut tr, 380.0, &[[1., 0., 150., 700., 370.]]);
    check!(t, !tr.step_held_p());
    feed(&mut tr, 400.0, &[[1., 0., 103., 700., 390.]]);
    feed(&mut tr, 520.0, &[]);
    check!(t, tr.resting_p());
    // CANCELED
    let mut tr = new();
    feed(&mut tr, 16.0, &[[0., 0., 100., 700., 0.], [3., 0., 100., 700., 40.], [3., 0., 100., 700., 41.], [3., 5., 0., 0., 42.]]);
    check!(t, !pulse(&mut tr, TP_TAP) && !tr.tapped && tr.gid == -1);
    // focus lost
    let mut tr = new();
    feed(&mut tr, 16.0, &[[0., 0., 100., 700., 0.], [0., 1., 220., 548., 0.]]);
    feed(&mut tr, 200.0, &[]);
    check!(t, tr.resting_p() && tr.chip_down_p(0));
    feed(&mut tr, 216.0, &[[4., -1., 0., 0., 210.]]);
    check!(t, !tr.resting_p() && !tr.chip_down_p(0));
    // the latest contact in the pad wins
    let mut tr = new();
    feed(&mut tr, 16.0, &[[0., 0., 100., 700., 0.], [0., 1., 200., 700., 5.], [2., 0., 100., 700., 40.]]);
    check!(t, !pulse(&mut tr, TP_TAP));
    feed(&mut tr, 60.0, &[[2., 1., 200., 700., 60.]]);
    check!(t, pulse(&mut tr, TP_TAP));
    // chips
    let mut tr = new();
    feed(&mut tr, 16.0, &[[0., 0., 220., 548., 0.], [1., 0., 300., 450., 10.]]);
    check!(t, tr.chip_down_p(0) && tr.chip_hit_p(0) && tr.gid == -1);
    feed(&mut tr, 40.0, &[[2., 0., 300., 450., 30.]]);
    check!(t, !tr.chip_down_p(0));
    feed(&mut tr, 60.0, &[[0., 2., 120., 548., 50.]]);
    check!(t, !tr.chip_down_p(1));
    feed(&mut tr, 360.0, &[]);
    check!(t, tr.chip_down_p(1));
    // chips inside the pad
    let mut tr = Touch::default();
    tr.layout(1.0, [16.0, 364.0, 358.0, 794.0], &[[318.0, 564.0, 26.0]], &[]);
    feed(&mut tr, 16.0, &[[0., 0., 318., 597., 0.]]);
    check!(t, tr.chip_down_p(0) && tr.gid == -1);
    feed(&mut tr, 40.0, &[[2., 0., 318., 597., 30.]]);
    check!(t, take(&mut tr).live == 0);
    feed(&mut tr, 60.0, &[[0., 1., 318., 600., 50.], [1., 1., 318., 588., 58.], [1., 1., 318., 568., 66.], [1., 1., 318., 540., 74.], [2., 1., 318., 540., 100.]]);
    let l = take(&mut tr).live;
    check!(t, l & TP_FLICK != 0 && tr.sx() == 0.0 && !tr.chip_down_p(0));
    feed(&mut tr, 200.0, &[[0., 2., 280., 564., 190.], [1., 2., 268., 564., 198.], [1., 2., 250., 564., 206.]]);
    check!(t, pulse(&mut tr, TP_FLICK) && tr.step_held_p());
    // a touch outside the pad and the chips starts no gesture (still a menu tap)
    let mut tr = new();
    feed(&mut tr, 16.0, &[[0., 0., 50., 100., 0.], [2., 0., 50., 100., 40.]]);
    check!(t, !pulse(&mut tr, TP_TAP) && tr.tapped);
    // a flick's direction outlives its pulse for FLICK-READS reads
    let mut tr = new();
    feed(&mut tr, 16.0, &[[0., 0., 100., 700., 0.], [1., 0., 100., 688., 10.], [1., 0., 100., 668., 30.], [2., 0., 100., 668., 40.]]);
    take(&mut tr);
    check!(t, tr.pulse_p(TP_FLICK) && tr.sy() > 0.99);
    for _ in 0..9 {
        take(&mut tr);
    }
    check!(t, !tr.pulse_p(TP_FLICK) && tr.sy() > 0.99 && tr.sx() == 0.0);
    take(&mut tr);
    check!(t, tr.sy() == 0.0 && tr.sx() == 0.0);
    let mut tr = new(); // a side flick keeps its side the same way
    feed(&mut tr, 16.0, &[[0., 0., 100., 700., 0.], [1., 0., 88., 700., 10.], [1., 0., 66., 700., 30.], [2., 0., 66., 700., 40.]]);
    take(&mut tr);
    take(&mut tr);
    check!(t, tr.sx() < -0.9 && tr.sy() == 0.0);
    let mut tr = new(); // a drag after it reads the drag, not the old flick
    feed(&mut tr, 16.0, &[[0., 0., 100., 700., 0.], [1., 0., 100., 688., 10.], [1., 0., 100., 668., 30.], [2., 0., 100., 668., 40.]]);
    take(&mut tr);
    feed(&mut tr, 600.0, &[[0., 0., 100., 700., 400.], [1., 0., 110., 700., 440.], [1., 0., 125., 700., 580.], [1., 0., 140., 700., 590.]]);
    take(&mut tr);
    check!(t, tr.sx() > 0.5 && tr.sy().abs() < 0.01);
    let mut tr = new(); // a flick the game spent leaves no direction behind
    feed(&mut tr, 16.0, &[[0., 0., 100., 600., 0.], [1., 0., 100., 612., 10.], [1., 0., 100., 632., 30.], [2., 0., 100., 632., 40.]]);
    take(&mut tr);
    tr.spend();
    take(&mut tr);
    check!(t, tr.sy() == 0.0);

    assert!(t.fails.is_empty(), "touch-test failures: {:#?}", t.fails);
    assert_eq!(t.checks, 100, "touch-test runs 100 checks (95 forms, the routes' form six times)");
}

/// tests/duel-control-test.lisp 222-264 (M5 Task 10): an up-flick in a stance whose Step is a follow-up is the unmodified Step
/// (UP-FLICK-HOHO-P into the recogniser's UP-HOHO, read as onehand.lisp TOUCH-BUTTON does), and 爆's chip as RV-BUTTONS reads it (the
/// Burst on the press when not ready, on the lift of a tap when ready, the awakening on a hold; readiness lost mid-press kept).
#[test]
fn control_lisp_touch() {
    use duel_sim::components::State;
    use duel_sim::control::{rv_buttons, up_flick_hoho_p};
    use duel_sim::fighter::{Cmd, COMMANDS};
    use duel_sim::vpad::{Mod, Vpad};
    let d = duel_data::Data::embedded();
    let k = duel_sim::knobs::Knobs::from(&d).expect("knobs");
    let table = COMMANDS.map(|(c, b, m)| (c, b as usize, m));
    let up_flick = |state: State, branch: bool| {
        let mut tr = Touch::default();
        tr.layout(1.0, [16.0, 600.0, 276.0, 794.0], &[], &[]);
        (tr.up_hoho, tr.rest_up_ok) = (up_flick_hoho_p(state, branch, false), false);
        feed(&mut tr, 16.0, &[[0., 0., 100., 700., 0.]]);
        feed(&mut tr, 150.0, &[]); // (rested)
        feed(&mut tr, 166.0, &[[1., 0., 100., 688., 155.], [1., 0., 100., 668., 165.]]);
        tr.take();
        let (hoho, flick) = (tr.pulse_p(TP_HOHO), tr.pulse_p(TP_FLICK));
        let mut vp = Vpad::duel(&d, &k).unwrap();
        let (step, md) = (vp.index("step").unwrap(), vp.index("mod").unwrap());
        vp.begin_step();
        vp.set(step, flick || hoho);
        vp.set(md, hoho);
        let c = vp.command(&table, &[]).map(|x| *x.0);
        (c, flick, tr.sy(), tr.sx(), vp.command_pressed_p(step, Mod::No), vp.command_pressed_p(step, Mod::Yes))
    };
    let (c, flick, sy, sx, plain, modded) = up_flick(State::Move, true);
    assert!(c == Some(Cmd::Step) && flick && sy > 0.9 && sx == 0.0 && plain && !modded, "226: the stance's Step, forward");
    assert_eq!(up_flick(State::Move, false).0, Some(Cmd::Hoho), "228: any other move, the Hoho");

    // RV-RUN: STEPS (ms, events) per vpad read -> the command each read takes (consumed, as the fighter takes it)
    let rv_run = |ready: bool, steps: &[(f32, &[[f32; 5]])]| -> Vec<Option<Cmd>> {
        let mut tr = Touch::default();
        tr.layout(1.0, [16.0, 600.0, 276.0, 794.0], &[[300.0, 500.0, 30.0]], &[0.0]);
        tr.chip_hold_set(0, if ready { 300.0 } else { 0.0 });
        let mut vp = Vpad::duel(&d, &k).unwrap();
        let (md, aw) = (vp.index("mod").unwrap(), vp.index("awaken").unwrap());
        steps
            .iter()
            .map(|&(now, evs)| {
                feed(&mut tr, now, evs);
                tr.take();
                vp.begin_step();
                let (m, a) = rv_buttons(tr.chip_down_p(0), tr.chip_hold[0] > 0.0, tr.chip_tap_p(0));
                vp.set(md, m);
                vp.set(aw, a);
                let c = vp.command(&table, &[]).map(|(c, b)| (*c, b));
                if let Some((_, b)) = c {
                    vp.consume(b);
                }
                c.map(|x| x.0)
            })
            .collect()
    };
    let dn = |t: f32| [0., 0., 300., 500., t];
    let lift = |t: f32| [2., 0., 300., 500., t];
    let (b, a) = (Some(Cmd::Burst), Some(Cmd::Awaken));
    assert_eq!(rv_run(false, &[(16.0, &[dn(0.0)]), (33.0, &[]), (50.0, &[lift(40.0)])]), [b, None, None], "252: not ready, on the press");
    assert_eq!(rv_run(true, &[(16.0, &[dn(0.0)]), (133.0, &[lift(120.0)]), (150.0, &[])]), [None, b, None], "253: ready, a tap on the lift");
    assert_eq!(rv_run(true, &[(16.0, &[dn(0.0)]), (316.0, &[]), (333.0, &[]), (400.0, &[lift(390.0)])]), [None, a, None, None], "254: held");
    assert_eq!(rv_run(true, &[(16.0, &[dn(0.0)]), (320.0, &[]), (400.0, &[lift(390.0)])]), [None, a, None], "255");
    assert_eq!(rv_buttons(false, false, false), (false, false), "256");
    // 258-264: readiness flips during a press: CHIP-HOLD! leaves the running press's hold alone
    let mut tr = Touch::default();
    tr.layout(1.0, [16.0, 600.0, 276.0, 794.0], &[[300.0, 500.0, 30.0]], &[0.0]);
    tr.chip_hold_set(0, 300.0);
    feed(&mut tr, 16.0, &[dn(0.0)]);
    tr.chip_hold_set(0, 0.0); // (no longer ready: ignored while held)
    feed(&mut tr, 150.0, &[]);
    assert!(!tr.chip_down_p(0) && tr.chip_hold[0] == 300.0, "264");
}
