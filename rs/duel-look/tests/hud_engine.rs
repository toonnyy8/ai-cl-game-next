//! The paint engine's host checks, ported from tests/hud-engine-test.lisp (121 checks run: layout, line breaking, easing, keyframe
//! animations, transitions, hot boxes) and tests/paint-shapes-test.lisp (9: PATH-POINTS, GLYPH-FIND's display tier), with the
//! same expected values and tolerances (1e-3 unless the Lisp names one). Each section counts its checks against the Lisp's.
use duel_look::draw::frame::FrameOut;
use duel_look::hud::layout::{self, css_clamp, lay_anchor, lay_mirror, lay_split, lay_stack, wrap_lines, Kinsoku, Lay};
use duel_look::hud::paint::{HB_FLOATS, HK_FLOATS};
use duel_look::hud::tween::{self as tw, ease, make_tween, tween_progress, tween_value, Transitions, TweenOpts, TweenSlots};
use duel_look::hud::{path_points, Font, Hot, Paint};

/// The Lisp CHECK: a number within EPS, or a boolean equal.
#[derive(Default)]
struct Ck(usize);
impl Ck {
    #[track_caller]
    fn f(&mut self, got: f32, want: f64, eps: f64) {
        self.0 += 1;
        assert!((got as f64 - want).abs() < eps, "check {}: got {got}, want {want} (eps {eps})", self.0);
    }
    #[track_caller]
    fn n(&mut self, got: f32, want: f64) {
        self.f(got, want, 1e-3);
    }
    #[track_caller]
    fn b(&mut self, got: bool, want: bool) {
        self.0 += 1;
        assert_eq!(got, want, "check {}", self.0);
    }
    #[track_caller]
    fn i(&mut self, got: i32, want: i32) {
        self.0 += 1;
        assert_eq!(got, want, "check {}", self.0);
    }
}

// ---------------------------------------------------------------- units, anchors, mirror, splits, stacks (30 checks)
#[test]
fn layout_units_anchors_splits() {
    let mut c = Ck::default();
    let l = Lay::frame(1280.0, 720.0, 1.0, 0.0, 0.0, 0.0, 0.0);
    c.n(l.u(1.0), 12.8); // min(1vw, 1.7778vh) at 1280 x 720
    c.b(l.portrait(), false);
    c.i(l.menu_form(), layout::FORM_DESK);
    c.n(css_clamp(84.0, l.vw(17.0), 268.0), 217.6); // the wordmark's clamp(84px, 17vw, 268px)
    c.n(css_clamp(180.0, l.vh(46.0), 520.0), 331.2); // 魂's clamp(180px, 46vh, 520px)
    c.n(css_clamp(10.0, 5.0, 8.0), 10.0); // CSS: MIN wins over MAX
    c.n(Lay::frame(1920.0, 1080.0, 1.0, 0.0, 0.0, 0.0, 0.0).u(1.0), 19.2);
    c.n(Lay::frame(2560.0, 1080.0, 1.0, 0.0, 0.0, 0.0, 0.0).u(1.0), 19.2); // ultrawide: the height bounds u
    let l = Lay::frame(1170.0, 2532.0, 3.0, 47.0, 34.0, 0.0, 0.0); // 390 x 844 CSS at dpr 3, a notch of 47 / 34
    c.n(l.u(1.0), 27.612); // portrait: 2.36vw = 9.2 CSS px
    c.b(l.portrait(), true);
    c.i(l.menu_form(), layout::FORM_NARROW);
    c.n(css_clamp(l.css(84.0), l.vw(17.0), l.css(268.0)), 252.0); // 17vw = 66.3 CSS px < 84: the minimum (252 device px)
    c.n(l.safe(0, l.u(2.4), l.u(1.0)), 168.612); // top: max(2.4u, st + 1u) = 141 + 27.612
    c.n(l.safe(2, l.u(2.6), l.u(1.0)), 71.791); // left without an inset: 2.6u
    c.i(Lay::frame(1280.0, 500.0, 1.0, 0.0, 0.0, 0.0, 0.0).menu_form(), layout::FORM_SHORT);
    let l = Lay::frame(1280.0, 720.0, 1.0, 0.0, 0.0, 44.0, 30.0);
    c.n(l.inset(2), 44.0);
    c.n(l.safe(3, l.u(2.6), l.u(1.0)), 42.8); // right: max(2.6u, sr + 1u) = 30 + 12.8

    c.n(lay_anchor(0.0, 10.0, 100.0, 1280.0), 10.0);
    c.n(lay_anchor(1.0, 10.0, 100.0, 1280.0), 1170.0);
    c.n(lay_anchor(0.5, 0.0, 100.0, 1280.0), 590.0);
    c.n(lay_mirror(40.0, 100.0, 0.0, 1280.0), 1140.0); // P2's plate: a box at 40 from the left lands 40 from the right
    let mut out = [0.0f32; 4];
    lay_split(&mut out, 0.0, 1280.0, 51.2, &[1.05, 1.0]); // MODE's grid-template-columns: 1.05fr 1fr, gap 4vw
    c.n(out[0], 0.0);
    c.n(out[1], 629.3854);
    c.n(out[2], 680.5854);
    c.n(out[3], 599.4146);
    let (mut out, sz) = ([0.0f32; 3], [10.0f32, 20.0, 30.0]);
    c.n(lay_stack(&mut out, &sz, 100.0, 5.0, 0.5, 100.0), 70.0); // length 60 + 2 gaps
    c.n(out[0], 115.0);
    c.n(out[1], 130.0);
    c.n(out[2], 155.0);
    lay_stack(&mut out, &sz, 100.0, 5.0, 1.0, 100.0);
    c.n(out[2], 170.0);
    assert_eq!(c.0, 30);
}

// ---------------------------------------------------------------- line breaking (zh-TW kinsoku) (11 checks)
/// The Lisp test's WRAP: lines of S wrapped at WIDTH em, CJK 1 em, other characters LATIN em.
fn wrap(k: &Kinsoku, s: &str, width: f32, latin: f32) -> Vec<String> {
    let codes: Vec<u32> = s.chars().map(|c| c as u32).collect();
    let adv: Vec<f32> = codes.iter().map(|&c| if layout::wide_char_p(c) { 1.0 } else { latin }).collect();
    let mut br = Vec::new();
    wrap_lines(&codes, &adv, width, k, &mut br);
    let ch: Vec<char> = s.chars().collect();
    br.chunks(2).map(|p| ch[p[0] as usize..p[1] as usize].iter().collect()).collect()
}

#[test]
fn line_breaking() {
    let k = Kinsoku::new(&duel_data::Data::embedded());
    let mut n = 0;
    let mut w = |s: &str, width: f32, latin: f32, want: &[&str]| {
        n += 1;
        assert_eq!(wrap(&k, s, width, latin), want, "wrap {s:?} at {width}");
    };
    w("一二三四五六", 4.0, 0.5, &["一二三四", "五六"]);
    w("一二三。四五", 3.0, 0.5, &["一二", "三。四", "五"]); // 。 never starts a line: 三 goes down with it
    w("一二「三四", 3.0, 0.5, &["一二", "「三四"]); // 「 never ends a line
    w("在出招中，手指停", 4.0, 0.5, &["在出招", "中，手指", "停"]); // ， carries 中 down
    w("the quick brown fox", 5.0, 0.5, &["the quick", "brown fox"]); // Latin at spaces; the space before a break hangs
    w("abcdefghij", 3.0, 1.0, &["abc", "def", "ghi", "j"]); // no break opportunity: cut where it overflows
    w("一\n二三", 9.0, 0.5, &["一", "二三"]); // a newline always breaks
    w("按 J 確認", 2.5, 0.5, &["按 J", "確認"]); // Latin next to CJK breaks either side
    w("40 ms 就算", 3.0, 0.5, &["40 ms", "就算"]);
    w("一二三", 0.5, 0.5, &["一", "二", "三"]); // narrower than a glyph: one a line, never an empty line
    w("", 4.0, 0.5, &[]);
    assert_eq!(n, 11);
}

// ---------------------------------------------------------------- easing (CSS reference values, x -> y) (33 checks)
#[test]
fn easing_curves() {
    let mut c = Ck::default();
    let mut curve = |k: i32, pairs: &[(f32, f64)]| {
        for &(u, y) in pairs {
            c.f(ease(k, u), y, 2e-3);
        }
    };
    curve(tw::EASE_LINEAR, &[(0.3, 0.3)]);
    curve(tw::EASE, &[(0.1, 0.0948), (0.25, 0.40851), (0.5, 0.8024), (0.75, 0.96046), (0.9, 0.99432)]);
    curve(tw::EASE_IN, &[(0.25, 0.09346), (0.5, 0.31536), (0.75, 0.62186)]);
    curve(tw::EASE_IN_OUT, &[(0.25, 0.12916), (0.5, 0.5), (0.75, 0.87084)]);
    curve(tw::EASE_OUT_CSS, &[(0.25, 0.37814), (0.5, 0.68464), (0.75, 0.90654)]);
    curve(tw::EASE_OUT, &[(0.1, 0.49439), (0.25, 0.82562), (0.5, 0.97178)]); // the page's --ease-out (.16,1,.3,1)
    curve(tw::EASE_CUT, &[(0.1, 0.00786), (0.25, 0.06577), (0.5, 0.63577), (0.75, 0.9544)]); // --ease-cut (.7,0,.2,1)
    curve(tw::EASE_SNAP, &[(0.1, 0.62129), (0.25, 1.02467), (0.5, 1.10042), (0.75, 1.03241)]); // --ease-snap overshoots
    curve(tw::EASE_STEPS + 1, &[(0.0, 0.0), (0.99, 0.0), (1.0, 1.0)]); // steps(1): hd-tick's blink
    curve(tw::EASE_STEPS + 4, &[(0.3, 0.25), (0.74, 0.5)]);
    curve(tw::EASE, &[(-1.0, 0.0), (2.0, 1.0)]); // clamped
    assert_eq!(c.0, 33);
}

// ---------------------------------------------------------------- keyframe animations, slots (25 checks)
#[test]
fn keyframe_animations() {
    let mut c = Ck::default();
    let o = TweenOpts::default();
    // hd-stamp: .24 s ease-snap, from { scale 1.5; rotate -6deg } to the element's own (1, 0)
    let a = make_tween(&[(0.0, None, &[1.5, -6.0]), (1.0, None, &[1.0, 0.0])], TweenOpts { dur: 0.24, curve: tw::EASE_SNAP, base: Some(&[1.0, 0.0]), ..o });
    c.n(tween_value(&a, 10.0, 9.0, 0, false), 1.0); // before it (fill none): the base
    c.n(tween_value(&a, 10.0, 10.0, 0, false), 1.5);
    c.n(tween_value(&a, 10.0, 10.12, 0, false), 0.94979); // 1.5 - 0.5 x snap(0.5)
    c.n(tween_value(&a, 10.0, 10.12, 1, false), 0.60251); // -6 + 6 x snap(0.5): past 0
    c.n(tween_value(&a, 10.0, 11.0, 0, false), 1.0); // after: the base
    c.n(tween_progress(&a, 10.0, 11.0, false), -1.0);
    // hd-brush .7 s with a .15 s delay, fill both: the keyframe's start during the delay, its end after
    let a = make_tween(&[(0.0, None, &[0.0]), (1.0, None, &[1.0])], TweenOpts { dur: 0.7, delay: 0.15, fill: 3, curve: tw::EASE_LINEAR, base: Some(&[0.5]), ..o });
    c.n(tween_value(&a, 0.0, 0.1, 0, false), 0.0);
    c.n(tween_value(&a, 0.0, 0.5, 0, false), 0.5);
    c.n(tween_value(&a, 0.0, 5.0, 0, false), 1.0);
    // a flame: 1.6 s infinite alternate with a negative delay (-.7 s), three keyframes with a middle one
    let a = make_tween(&[(0.0, None, &[1.0]), (0.5, None, &[1.2]), (1.0, None, &[1.0])], TweenOpts { dur: 1.6, delay: -0.7, iter: -1, dir: 2, curve: tw::EASE_LINEAR, ..o });
    c.n(tween_value(&a, 0.0, 0.0, 0, false), 1.175); // 0.7 s in: p 0.4375 of the first leg: 1 + 0.2 x 0.875
    c.n(tween_value(&a, 0.0, 0.9, 0, false), 1.0); // 1.6 s in: iteration 1 starts, reversed: p 1
    c.n(tween_value(&a, 0.0, 1.7, 0, false), 1.2); // 2.4 s: the reversed iteration's middle
    c.f(tween_value(&a, 0.0, 1000.1, 0, false), 1.0, 0.3); // still running (any value in range)
    // per-keyframe curves: steps(1) from 0 to 50 %, linear after
    let a = make_tween(&[(0.0, Some(tw::EASE_STEPS + 1), &[0.0]), (0.5, Some(0), &[1.0]), (1.0, None, &[2.0])], TweenOpts { curve: tw::EASE_LINEAR, ..o });
    c.n(tween_value(&a, 0.0, 0.25, 0, false), 0.0);
    c.n(tween_value(&a, 0.0, 0.75, 0, false), 1.5);
    // two iterations of an alternate animation with fill forwards end at progress 0
    let a = make_tween(&[(0.0, None, &[0.0]), (1.0, None, &[1.0])], TweenOpts { iter: 2, dir: 2, fill: 1, curve: tw::EASE_LINEAR, ..o });
    c.n(tween_value(&a, 0.0, 9.0, 0, false), 0.0);
    c.n(tween_value(&a, 0.0, 1.25, 0, false), 0.75);
    // reduced motion: an animation at its end state (fill forwards / both) or its base; a transition at its target
    let a = make_tween(&[(0.0, None, &[0.0]), (1.0, None, &[1.0])], TweenOpts { fill: 1, curve: tw::EASE_LINEAR, base: Some(&[0.3]), ..o });
    let b = make_tween(&[(0.0, None, &[0.0]), (1.0, None, &[1.0])], TweenOpts { iter: -1, curve: tw::EASE_LINEAR, base: Some(&[0.3]), ..o });
    c.n(tween_value(&a, 0.0, 0.0, 0, true), 1.0);
    c.n(tween_value(&b, 0.0, 0.5, 0, true), 0.3);
    // restart on a serial: the first value seen only records it
    let mut s = TweenSlots::new(2);
    c.b(s.watch(0, 5, 1.0), false);
    c.b(s.starts[0] < -1e29, true);
    c.b(s.watch(0, 5, 2.0), false);
    c.b(s.watch(0, 6, 3.0), true);
    c.n(s.starts[0], 3.0);
    s.restart(1, 4.0);
    c.n(s.starts[1], 4.0);
    assert_eq!(c.0, 25);
}

// ---------------------------------------------------------------- transitions (the Reishi ghost: a drop waits .38 s, drains .55 s ease-cut; a refill snaps) (9)
#[test]
fn transitions() {
    let mut c = Ck::default();
    let mut tr = Transitions::new(1, 1.0);
    c.n(tr.value(0, 0.0, false), 1.0);
    c.n(tr.to(0, 0.6, 10.0, 0.55, tw::EASE_CUT, 0.38, false), 1.0);
    c.n(tr.value(0, 10.3, false), 1.0); // still in the delay
    c.n(tr.value(0, 10.655, false), 0.74569); // half way: 1 - 0.4 x cut(0.5)
    c.n(tr.value(0, 11.0, false), 0.6);
    c.n(tr.to(0, 0.8, 12.0, 0.0, 0, 0.0, false), 0.8); // a refill snaps
    tr.to(0, 0.2, 13.0, 1.0, tw::EASE_LINEAR, 0.0, false);
    c.n(tr.to(0, 0.4, 13.5, 1.0, tw::EASE_LINEAR, 0.0, false), 0.5); // retargeted mid-way: starts from where it is
    c.n(tr.value(0, 14.0, false), 0.45);
    c.n(tr.to(0, 0.9, 15.0, 1.0, tw::EASE_LINEAR, 0.5, true), 0.9);
    assert_eq!(c.0, 9);
}

// ---------------------------------------------------------------- hot boxes (13 checks)
#[test]
fn hot_boxes() {
    let mut c = Ck::default();
    let id = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0];
    let mut h = Hot::default();
    h.begin_frame();
    h.add(7, 10.0, 10.0, 110.0, 40.0, &id);
    h.add(8, 50.0, 20.0, 150.0, 60.0, &id); // drawn later: on top where they overlap
    c.i(h.hit(20.0, 20.0), -1); // this frame's boxes count from the next frame
    h.begin_frame();
    c.i(h.hit(20.0, 20.0), 7);
    c.i(h.hit(60.0, 30.0), 8);
    c.i(h.hit(140.0, 55.0), 8);
    c.i(h.hit(200.0, 55.0), -1);
    c.i(h.focus_step(7, 1), 8);
    c.i(h.focus_step(8, 1), 7);
    c.i(h.focus_step(7, -1), 8);
    c.i(h.focus_step(99, 1), 7);
    // a box drawn rotated 90 degrees about the origin then moved to (100, 0): (x, y) -> (100 - y, x)
    h.add(3, 0.0, 0.0, 40.0, 10.0, &[0.0, 1.0, -1.0, 0.0, 100.0, 0.0, 1.0]); // lands on x 90..100, y 0..40
    h.begin_frame();
    c.i(h.hit(95.0, 30.0), 3);
    c.i(h.hit(95.0, 45.0), -1);
    c.i(h.hit(20.0, 5.0), -1);
    h.begin_frame();
    c.i(h.focus_step(3, 1), -1); // an empty frame
    assert_eq!(c.0, 13);
}

// ---------------------------------------------------------------- paint-shapes-test.lisp: PATH-POINTS, GLYPH-FIND (9 checks)
#[track_caller]
fn pts(got: &[f32], want: &[f32]) {
    assert!(got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-3), "got {got:?}\n want {want:?}");
}

#[test]
fn path_points_and_glyph_find() {
    pts(&path_points("M0 0L10 0 10 10z", 6), &[0.0, 0.0, 10.0, 0.0, 10.0, 10.0]); // implicit L, the closing point dropped
    pts(&path_points("m1 1h4v2l-1 1z", 6), &[1.0, 1.0, 5.0, 1.0, 5.0, 3.0, 4.0, 4.0]); // relative m h v l
    pts(&path_points("M0 0C0 10 10 10 10 0", 2), &[0.0, 0.0, 5.0, 7.5, 10.0, 0.0]); // a cubic's midpoint
    pts(&path_points("M1-2.5.5.5", 6), &[1.0, -2.5, 0.5, 0.5]); // numbers run together: "-2.5" ".5" ".5"
    pts(&path_points("M9.2 8.6A4.2 4.2 0 0 1 .8 8.6", 2), &[9.2, 8.6, 5.0, 12.8, 0.8, 8.6]); // SVG sweep 1: through the bottom (y down)
    pts(&path_points("M9.2 8.6A4.2 4.2 0 0 0 .8 8.6", 2), &[9.2, 8.6, 5.0, 4.4, 0.8, 8.6]); // sweep 0: through the top
    pts(&path_points("M0 0L4 0 4 4ZM9 9L10 10", 6), &[0.0, 0.0, 4.0, 0.0, 4.0, 4.0]); // only the first subpath
    let v = path_points("M5 .6C6.4 3 9.2 5.4 9.2 8.6A4.2 4.2 0 0 1 .8 8.6C.8 6.6 2.2 5.2 3 3.6 3.4 5 4 5.6 4.8 5.8 4.4 4 4.6 2.2 5 .6z", 5);
    pts(&[v.len() as f32, v[0], v[1]], &[50.0, 5.0, 0.6]); // hud.js SOUL: 25 points (1 + 5 x 5 - 1) from its tip
    // GLYPH-FIND: the display face's display tier is upper case only, so a-z above +BIG-PX+ draw as A-Z; the body tier keeps its
    // lower case; another face's display tier is not touched (a table of three glyphs, sorted keys)
    let f = Font { keys: vec![97, 4 * 65536 + 65, 6 * 65536 + 97], ..Font::default() };
    assert_eq!([f.find(0, 97, true), f.find(0, 97, false), f.find(0, 65, true), f.find(2, 97, true)], [1, 0, 1, 2]);
}

// ---------------------------------------------------------------- beyond the Lisp: the real font, the drop rule, the vertex counts
#[test]
fn font_and_stream_rule() {
    let d = duel_data::Data::embedded();
    let mut p = Paint::new(&d);
    assert_eq!((p.font.keys.len(), p.font.aw, p.font.ah), (963, 1024, 2048)); // metrics.bin's header (927 the Lisp's bake; + Lille's, tools/port/font-add.py)
    p.pen(0.0, 20.0, 16.0);
    p.measure("SOUL 123", 0);
    assert!(p.pen.width > 0.0);
    let w = p.pen.width;
    p.measure_int(123, 0);
    let wi = p.pen.width;
    p.measure("123", 0);
    assert_eq!(wi, p.pen.width, "PAINT-MEASURE-INT = the digits' run");
    assert!(w > wi);

    let mut out = FrameOut::default();
    let white = [1.0; 4];
    p.rect(&mut out, 0.0, 0.0, 10.0, 10.0, white, None);
    assert_eq!(out.hb.len(), 4 * 3 * 16, "a rect: 4 fan triangles");
    p.with_back(|p| p.rbox(&mut out, 5.0, 5.0, 4.0, 4.0, 1.0, 1.0, 0.0, white));
    assert_eq!(out.hk.len(), 6 * 16, "WITH-PAINT-BACK: the back layer");
    p.rect(&mut out, 0.0, 0.0, 10.0, 10.0, white, None);
    assert_eq!((out.hk.len(), out.hb.len()), (6 * 16, 2 * 4 * 3 * 16), "after WITH-PAINT-BACK: the front stream again");
    out.hb.truncate(4 * 3 * 16);
    // STREAM-ROOM-P: a shape that does not fit whole is skipped; one that fits exactly fills the stream
    out.hb.resize(HB_FLOATS - 5 * 16, 0.0);
    p.rbox(&mut out, 5.0, 5.0, 4.0, 4.0, 1.0, 1.0, 0.0, white);
    assert_eq!(out.hb.len(), HB_FLOATS - 5 * 16);
    out.hb.truncate(HB_FLOATS - 6 * 16);
    p.rbox(&mut out, 5.0, 5.0, 4.0, 4.0, 1.0, 1.0, 0.0, white);
    assert_eq!(out.hb.len(), HB_FLOATS);
    assert_eq!((out.hb.capacity(), out.hk.capacity() >= HK_FLOATS), (HB_FLOATS, true), "no stream grew");
    // the scissor: a box wholly outside is not drawn; a paragraph wraps into lines
    out.begin();
    p.scissor(100.0, 100.0, 200.0, 200.0);
    p.rbox(&mut out, 5.0, 5.0, 4.0, 4.0, 1.0, 1.0, 0.0, white);
    assert!(out.hb.is_empty());
    p.reset();
    p.pen(0.0, 0.0, 16.0);
    let lines = p.measure_paragraph("一二三四五六七八", 3, 16.0 * 4.0);
    assert_eq!(lines, 2);
}
