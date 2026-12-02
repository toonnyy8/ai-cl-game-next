//! Yamamoto's heat strip (lhud-plate.lisp LHUD-HEAT, `Hud::heat` through `Hud::kit`) against the draw key's `hud-ya` scene
//! ($ORACLE/draw/hud-ya.bin: P1 Yamamoto on the desktop plate, his heat 0 / 30 / 60 / 99 / 100 a second apart, then 爆炎 decaying): on
//! each chosen keyed frame the strip's paint records, drawn alone at the plate's lane, are a contiguous run of the frame's `hb`, within
//! the key's tolerance. The frame's heat, the drain's floor and the UI clock are not in the key: they are searched (each candidate a
//! whole strip), and the heats the scene sets are asserted. Then the strip draws with 0 heap allocations. One test in its own binary:
//! the counting allocator sees no other test's thread. Fails without the key (duel_sim::oracle_dir: `ORACLE`, else build/oracle); skips only under `ORACLE=none` (M6-R7).
use duel_data::Data;
use duel_look::hud::layout::Lay;
use duel_look::hud::model::{side_o, F_DISPLAY, F_KANJI, F_MONO};
use duel_look::hud::Hud;
use duel_look::FrameOut;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering};

static N: AtomicU64 = AtomicU64::new(0);
struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        N.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, size: usize) -> *mut u8 {
        N.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(p, l, size) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Counting = Counting;

/// The key's keyed frames' `hb` (tools/port/oracle/stubs-draw.c's format; arrays in the order fu p dq fxa fxb ui ft hb hk).
fn key_hb(path: &std::path::Path) -> Vec<(u32, Vec<f32>)> {
    let b = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut o = 8;
    let mut u = || {
        o += 4;
        u32::from_le_bytes(b[o - 4..o].try_into().unwrap())
    };
    assert_eq!(&b[..8], b"SDDRW1\0\0");
    let (_w, _h, nm, nf) = (u(), u(), u(), u());
    let mut at = 24;
    for _ in 0..nm {
        let n = u32::from_le_bytes(b[at + 4..at + 8].try_into().unwrap()) as usize;
        at += 8 + 4 * n;
    }
    let rd = |at: &mut usize| {
        *at += 4;
        u32::from_le_bytes(b[*at - 4..*at].try_into().unwrap())
    };
    let mut out = vec![];
    for _ in 0..nf {
        let frame = rd(&mut at);
        at += 8; // (tick, rng)
        let mut hb = vec![];
        for a in 0..9 {
            let n = rd(&mut at) as usize;
            if a == 7 {
                hb = b[at..at + 4 * n].as_chunks::<4>().0.iter().map(|c| f32::from_le_bytes(*c)).collect();
            }
            at += 4 * n;
        }
        out.push((frame, hb));
    }
    out
}

/// RUN is a contiguous run of whole vertices of HB, every float within |a - b| <= 1e-5 max(1, |b|).
fn contains(hb: &[f32], run: &[f32]) -> bool {
    !run.is_empty() && hb.chunks(16).enumerate().any(|(i, _)| {
        let w = &hb[16 * i..];
        w.len() >= run.len() && run.iter().zip(w).all(|(a, b)| (a - b).abs() <= 1e-5 * b.abs().max(1.0))
    })
}

#[test]
fn heat_strip_matches_key() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    let oracle = duel_sim::oracle_dir().expect("ORACLE=none: the test returned before this");
    let frames = key_hb(&std::path::Path::new(&oracle).join("draw/hud-ya.bin"));
    let d: &'static Data = Box::leak(Box::new(Data::embedded()));
    let mut h = Hud::new(d);
    h.lay = Lay::frame(1280.0, 720.0, 1.0, 0.0, 0.0, 0.0, 0.0); // (the scene's viewport [1280 720 1], no insets)
    let o = side_o(0);
    // the strip's lane on P1's desktop plate (lhud-plate.lisp LHUD-PLATE: top, the name row, the bar, the souls' row of 1.5u)
    let u = h.lay.u(1.0);
    let (top, left) = ((2.4 * u).max(h.lay.inset(0) + u), (2.6 * u).max(h.lay.inset(2) + u));
    let whoh = h.p.row_h(&[(F_DISPLAY, 2.3 * u, 0.9), (F_KANJI, 1.25 * u, 1.0), (F_MONO, 0.72 * u, 1.0)]).0;
    let bar_y = (top + whoh) + 0.55 * u;
    let y = (bar_y + 1.55 * u) + 0.55 * u;
    let (x, cy) = (left + ((9.0 * 1.05 * u + 8.0 * 0.38 * u) + u), y + 0.5 * (1.5 * u));
    // the UI clock's candidates: the stub's fixed dt summed in single floats (PAINT's `ui_clock += dt`), F - 3 .. F + 3 frames
    let dt = duel_sim::flow::raw_dt(1) as f32;
    let clock = |n: u32| (0..n).fold(0f32, |t, _| t + dt);
    let mut out = FrameOut::default();
    let draw = |h: &mut Hud, out: &mut FrameOut, kind: i64, v: i64, held: bool, now: f32| {
        h.sides[0].kind = kind;
        (h.model.v[o + 15], h.model.v[o + 16], h.model.v[o + 21]) = (v, 100, if kind == 5 { 1 + held as i64 } else { 0 });
        h.p.ui_clock = now;
        // the paint state the plate leaves before its kit strip: PAINT-RESET, then LHUD-BAR's grid stripes switched off
        // (PAINT-PATTERN-OFF! keeps their width and origin, which every later vertex carries in its unused pattern lanes)
        h.p.reset();
        h.p.stripes(left + 9.0, bar_y, 1.0, 0.0, 23.0, 1.0);
        h.p.pattern_off();
        out.hb.clear();
        h.kit(out, 0, false, x, cy, u);
    };
    // (frame, kind, the heat the scene set or None: searched); 爆炎 decays from 305 (87600 at 300, entered at his next neutral)
    let want: [(u32, i64, Option<i64>); 9] =
        [(115, 4, Some(0)), (175, 4, Some(30)), (235, 4, Some(60)), (295, 4, Some(99)), (300, 4, Some(100)), (305, 5, None), (325, 5, None), (330, 5, None), (355, 5, None)];
    let mut found = vec![];
    for (f, kind, heat) in want {
        let hb = &frames.iter().find(|x| x.0 == f).unwrap_or_else(|| panic!("frame {f} not keyed")).1;
        let mut hit = None;
        'search: for v in heat.map_or(0..=100, |v| v..=v) {
            for held in [false, true] {
                for n in f.saturating_sub(3)..=f + 3 {
                    draw(&mut h, &mut out, kind, v, held, clock(n));
                    if contains(hb, &out.hb) {
                        hit = Some((v, held, n));
                        break 'search;
                    }
                }
            }
        }
        let (v, held, n) = hit.unwrap_or_else(|| panic!("frame {f}: no heat / drain / clock draws a strip found in the key's hb"));
        println!("hud-ya frame {f}: kind {kind} heat {v} held {held} clock {n} frames: {} floats equal", out.hb.len());
        found.push((kind, v, held, clock(n)));
    }
    // the tiers LHUD-HEAT tells apart all came up: the Shikai's empty bar, a partial bar with its ticks, the full one pulsing, and
    // 爆炎's white-hot bar full and draining
    assert!(found.iter().any(|r| r.0 == 5 && r.1 == 100) && found.iter().any(|r| r.0 == 5 && r.1 < 100), "爆炎 full and draining: {found:?}");
    // 0 B a draw after the warm-up (each strip drawn once above)
    for &(kind, v, held, now) in &found {
        let n0 = N.load(Ordering::Relaxed);
        draw(&mut h, &mut out, kind, v, held, now);
        assert_eq!(N.load(Ordering::Relaxed) - n0, 0, "kind {kind} heat {v}: the strip allocated");
    }
}
