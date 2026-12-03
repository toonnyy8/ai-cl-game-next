//! The art viewer's look half (M6 Task 5, ruling M6-R10, Review Focus 5): its clip numbering against the frozen viewer's own logs
//! (tests/fixtures/view-clips.txt: VIEW-START's clip lines; view-strips.txt: STRIP's line for every clip and k 0 / 1 / 2), its
//! command ranges, and 0 allocations per frame.
use duel_data::Data;
use duel_look::view::{clip_index, strip_frames, View};
use duel_look::{FrameOut, SceneInputs};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::OnceLock;

thread_local! { static N: Cell<u64> = const { Cell::new(0) }; }
struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = N.try_with(|n| n.set(n.get() + 1));
        unsafe { System.alloc(l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, size: usize) -> *mut u8 {
        let _ = N.try_with(|n| n.set(n.get() + 1));
        unsafe { System.realloc(p, l, size) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Counting = Counting;

fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(Data::embedded)
}

fn inputs() -> SceneInputs {
    SceneInputs { width: 1280, height: 720, density: 1.0, msaa: 4, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 }
}

fn fixture(s: &'static str) -> Vec<&'static str> {
    s.lines().filter(|l| !l.starts_with('#')).collect()
}

/// The index equals the frozen image's sorted clip names, and the log line the page prints per clip is VIEW-START's, byte for byte
/// (the duration's ~,3F and the S/A/R the strips use).
#[test]
fn clip_index_matches_lisp() {
    let want = fixture(include_str!("fixtures/view-clips.txt"));
    let names: Vec<String> = want.iter().map(|l| l.split(' ').nth(2).unwrap().to_ascii_lowercase()).collect();
    assert_eq!(clip_index(data()), names, "the strip numbering");
    let v = View::new(data(), inputs());
    let got: Vec<String> = v.clip_lines().collect();
    assert_eq!(got, want);
}

/// Each strip command's line (the clip it names, its duration, frames and S/A/R) equals the frozen viewer's, for every clip whose
/// LIST is the KIND (DEFSTRIKE or not) and k 0 / 1 / 2.
fn strips_match(strike: bool) -> usize {
    let want = fixture(include_str!("fixtures/view-strips.txt"));
    let mut v = View::new(data(), inputs());
    let mut n = 0;
    for (j, w) in want.iter().enumerate() {
        let (i, k) = ((j / 3) as i64, [0u8, 1, 2][j % 3]);
        if w.contains("S/A/R") != strike {
            continue;
        }
        assert_eq!(v.strip(i, k), *w, "debug {}", 1_000_000 + 1000 * i + k as i64);
        n += 1;
    }
    n
}

#[test]
fn strip_frames_defstrike() {
    // ic-cross: S/A/R 14/3/17 (the frozen clip log); (round 17 2) = 8, half to even
    let c = &data().clips["ic-cross"];
    assert_eq!(&*strip_frames(c, 0), &[0, 14, 17, 34]);
    assert_eq!(&*strip_frames(c, 1), &[0, 5, 9, 12, 14, 17, 25, 34]);
    assert_eq!(strip_frames(c, 1), strip_frames(c, 2));
    let n = strips_match(true);
    assert!(n > 100, "{n} DEFSTRIKE strips");
}

#[test]
fn strip_frames_plain() {
    // ic-awaken: 2.8 s = 168 frames, no :s mark
    let c = &data().clips["ic-awaken"];
    assert_eq!(&*strip_frames(c, 0), &[0, 56, 112, 168]);
    assert_eq!(&*strip_frames(c, 2), &[0, 24, 48, 72, 96, 120, 144, 168]);
    let n = strips_match(false);
    assert!(n > 100, "{n} plain strips");
}

/// The commands M6-R10 leaves on lisp-archive change nothing (the Lisp's COND order would have sent 6200 / 6300 to the close-up and
/// 4002-4005 / 4100+ to the turntable), and say where they are.
#[test]
fn unported_commands_are_bounded() {
    let mut v = View::new(data(), inputs());
    v.cmd(6000);
    let cam = v.cam;
    for c in [2002, 2005, 2009, 4001, 4002, 4004, 4005, 4100, 4110, 5000, 6200, 6210, 6300, 7000, 1999] {
        let line = v.cmd(c).unwrap_or_default();
        assert!(line.contains("lisp-archive"), "{c}: {line}");
        assert_eq!(v.cam, cam, "{c} moved the camera");
    }
    assert_eq!(v.cmd(3090), None);
    assert_eq!(v.cam, cam, "the turntable turns the actors, not the camera");
    assert!(v.cmd(1_000_000 + 1000 * 196).unwrap().starts_with("view: strip 0 IC-AWAKEN"), "the index wraps (MOD)");
}

/// Ruling M6-R10's "allocates nothing per frame": a strip, a shared clip's two rows, a live loop, the mirror scene and the stage
/// (its ash), after each command's frame.
#[test]
fn view_frame_allocates_nothing() {
    let a0 = N.with(Cell::get);
    let mut v = View::new(data(), inputs());
    assert!(N.with(Cell::get) > a0, "the counter counts");
    let mut out = FrameOut::default();
    let mut n = 0;
    for c in [1_005_001, 1_190_002, 2003, 900_010, 2004, 4000, 6101] {
        v.cmd(c);
        v.frame(&mut out, 1.0 / 60.0);
        let a0 = N.with(Cell::get);
        for _ in 0..120 {
            v.frame(&mut out, 1.0 / 60.0);
        }
        n += N.with(Cell::get) - a0;
        assert!(!out.dq.is_empty() && !out.ui.is_empty(), "{c}: the bodies and the label drawn");
    }
    assert_eq!(n, 0);
}
