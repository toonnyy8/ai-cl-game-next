//! Dev-only (feature `frame-timing`, M5 Task 8 Step 1): `draw` with `DRAW_TIME=name:A-B[,name:C-D…]` times each frame's loop calls
//! (`flow::frame`, the deck, `draw_frame` by its parts: duel_look::timing, `flow::frame_end`) over the frame windows given, and prints
//! per window the mean ms per part, `draw_frame`'s median / p95 / max, and what the frame handed the renderer (records, fx vertices,
//! the flame-layer path). Without the feature `Clock` and `Windows` are no-ops (the gate builds).
//! With `DRAW_TIME` set the run stops after the last window's frame, so the whole-run checks (the sound frames reached, the vpad
//! reads) may report failures in a timing run: read only its timing lines.
use duel_look::FrameOut;

#[cfg(feature = "frame-timing")]
pub struct Clock {
    t: std::time::Instant,
    laps: [u64; 4],
}

#[cfg(feature = "frame-timing")]
impl Clock {
    pub fn start() -> Clock {
        Clock { t: std::time::Instant::now(), laps: [0; 4] }
    }
    /// The time since the last lap into slot I (0 sim, 1 deck, 2 draw_frame, 3 frame_end).
    pub fn lap(&mut self, i: usize) {
        let now = std::time::Instant::now();
        self.laps[i] += (now - self.t).as_nanos() as u64;
        self.t = now;
    }
}

#[cfg(feature = "frame-timing")]
struct Win {
    name: String,
    a: u32,
    b: u32,
    n: u64,
    laps: [u64; 4],
    parts: [u64; 8],
    draw: Vec<u64>,
    recs: u64,
    vfxa: u64,
    vfxb: u64,
    vft: u64,
    vhb: u64,
    layer: u64,
}

#[cfg(feature = "frame-timing")]
pub struct Windows(Vec<Win>);

#[cfg(feature = "frame-timing")]
impl Windows {
    pub fn from_env() -> Windows {
        let spec = std::env::var("DRAW_TIME").unwrap_or_default();
        Windows(
            spec.split(',')
                .filter(|w| !w.is_empty())
                .map(|w| {
                    let (name, r) = w.split_once(':').expect("DRAW_TIME: name:A-B");
                    let (a, b) = r.split_once('-').expect("DRAW_TIME: name:A-B");
                    let (a, b): (u32, u32) = (a.parse().unwrap(), b.parse().unwrap());
                    Win { name: name.into(), a, b, n: 0, laps: [0; 4], parts: [0; 8], draw: Vec::with_capacity((b - a + 1) as usize), recs: 0, vfxa: 0, vfxb: 0, vft: 0, vhb: 0, layer: 0 }
                })
                .collect(),
        )
    }
    /// The last frame any window needs (the run can stop there).
    pub fn last(&self) -> Option<u32> {
        self.0.iter().map(|w| w.b).max()
    }
    pub fn record(&mut self, f: u32, c: &Clock, out: &FrameOut) {
        let parts = duel_look::timing::take();
        for w in self.0.iter_mut().filter(|w| w.a <= f && f <= w.b) {
            w.n += 1;
            w.laps.iter_mut().zip(c.laps).for_each(|(a, b)| *a += b);
            w.parts.iter_mut().zip(parts).for_each(|(a, b)| *a += b);
            w.draw.push(c.laps[2]);
            w.recs += out.dq.len() as u64;
            (w.vfxa, w.vfxb, w.vft, w.vhb) = (w.vfxa + out.fxa.len() as u64 / 9, w.vfxb + out.fxb.len() as u64 / 9, w.vft + out.ft.len() as u64 / 9, w.vhb + out.hb.len() as u64 / 16);
            w.layer += (out.p[24] < 1.0 && !out.ft.is_empty()) as u64;
        }
    }
    pub fn print(&mut self) {
        for w in &mut self.0 {
            if w.n == 0 {
                continue;
            }
            let n = w.n as f64;
            let ms = |ns: u64| ns as f64 / n / 1e6;
            w.draw.sort_unstable();
            let q = |p: f64| w.draw[((w.draw.len() - 1) as f64 * p) as usize] as f64 / 1e6;
            let parts: Vec<String> = duel_look::timing::PARTS.iter().zip(w.parts).map(|(p, ns)| format!("{p} {:.4}", ms(ns))).collect();
            println!(
                "time {} frames {}-{} ({}): sim {:.4} deck {:.4} draw_frame {:.4} (median {:.4} p95 {:.4} max {:.4}; {}) frame_end {:.4} ms/frame; records {:.0} fx verts a {:.0} b {:.0} toon {:.0} hud {:.0}; flame layer {} of {}",
                w.name, w.a, w.b, w.n, ms(w.laps[0]), ms(w.laps[1]), ms(w.laps[2]), q(0.5), q(0.95), q(1.0), parts.join(" "), ms(w.laps[3]),
                w.recs as f64 / n, w.vfxa as f64 / n, w.vfxb as f64 / n, w.vft as f64 / n, w.vhb as f64 / n, w.layer, w.n
            );
        }
    }
}

#[cfg(not(feature = "frame-timing"))]
pub struct Clock;

#[cfg(not(feature = "frame-timing"))]
impl Clock {
    #[inline(always)]
    pub fn start() -> Clock {
        Clock
    }
    #[inline(always)]
    pub fn lap(&mut self, _: usize) {}
}

#[cfg(not(feature = "frame-timing"))]
pub struct Windows;

#[cfg(not(feature = "frame-timing"))]
impl Windows {
    #[inline(always)]
    pub fn from_env() -> Windows {
        Windows
    }
    #[inline(always)]
    pub fn last(&self) -> Option<u32> {
        None
    }
    #[inline(always)]
    pub fn record(&mut self, _: u32, _: &Clock, _: &FrameOut) {}
    #[inline(always)]
    pub fn print(&mut self) {}
}
