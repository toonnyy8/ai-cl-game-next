//! port: engine/lisp/hot.lisp — pointer targets of the paint stream's screens: a per-frame registry of hot boxes (an id and a quad
//! in device px, in drawing order), hit tests against LAST frame's boxes (what the player saw), and the focus order for keys / pads
//! (the registration order). A box registered under a transform is stored as its transformed quad. Fixed pools: 0 B a frame.

/// port: hot.lisp +HOT-MAX+ — boxes a frame (more are ignored).
pub const HOT_MAX: usize = 96;

/// port: hot.lisp `*hot-q*` (two frames' quads, 4 corners x y), `*hot-id*`, `*hot-n*` ([0] boxes this frame, [1] last frame's,
/// [2] this frame's half).
pub struct Hot {
    q: [f32; 2 * HOT_MAX * 8],
    id: [i32; 2 * HOT_MAX],
    n: [usize; 3],
}

impl Default for Hot {
    fn default() -> Self {
        Hot { q: [0.0; 2 * HOT_MAX * 8], id: [-1; 2 * HOT_MAX], n: [0; 3] }
    }
}

impl Hot {
    /// port: hot.lisp HOT-BEGIN-FRAME — this frame's boxes become last frame's (once a frame, before drawing).
    pub fn begin_frame(&mut self) {
        self.n = [0, self.n[0], 1 - self.n[2]];
    }

    /// port: hot.lisp %HOT-ADD / HOT-ADD — box ID: the rectangle X0 Y0 .. X1 Y1 in local coordinates through the transform M
    /// (paint.lisp `*paint-xf*`: a b c d e f, X = a x + c y + e, Y = b x + d y + f).
    pub fn add(&mut self, id: i32, x0: f32, y0: f32, x1: f32, y1: f32, m: &[f32; 7]) {
        let k = self.n[0];
        if k < HOT_MAX {
            let slot = k + HOT_MAX * self.n[2];
            let o = 8 * slot;
            for (i, (x, y)) in [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].into_iter().enumerate() {
                self.q[o + 2 * i] = m[0] * x + m[2] * y + m[4];
                self.q[o + 2 * i + 1] = m[1] * x + m[3] * y + m[5];
            }
            self.id[slot] = id;
            self.n[0] = k + 1;
        }
    }

    /// port: hot.lisp %HOT-HIT / HOT-HIT — the id of last frame's topmost (latest drawn) box under the point X Y, or -1.
    pub fn hit(&self, px: f32, py: f32) -> i32 {
        let base = HOT_MAX * (1 - self.n[2]);
        let q = &self.q;
        for k in (0..self.n[1]).rev() {
            let o = 8 * (base + k);
            let (mut pos, mut neg) = (0, 0);
            for i in 0..4 {
                // inside a convex quad: on the same side of all four edges
                let (a, b) = (o + 2 * i, o + 2 * ((i + 1) % 4));
                let cr = (q[b] - q[a]) * (py - q[a + 1]) - (q[b + 1] - q[a + 1]) * (px - q[a]);
                if cr > 0.0 {
                    pos += 1;
                } else if cr < 0.0 {
                    neg += 1;
                }
            }
            if pos == 0 || neg == 0 {
                return self.id[base + k];
            }
        }
        -1
    }

    /// port: hot.lisp HOT-FOCUS-STEP — the id after ID (DIR 1) or before it (DIR -1) among last frame's boxes, wrapping; the first
    /// (or last) when ID is not there; -1 when there are none.
    pub fn focus_step(&self, id: i32, dir: i32) -> i32 {
        let (cnt, base) = (self.n[1] as i64, HOT_MAX * (1 - self.n[2]));
        if cnt == 0 {
            return -1;
        }
        let at = (0..cnt).find(|&k| self.id[base + k as usize] == id);
        let k = match at {
            None if dir > 0 => 0,
            None => cnt - 1,
            Some(at) => duel_sim::cl::modulo(at + dir as i64 + cnt, cnt),
        };
        self.id[base + k as usize]
    }
}
