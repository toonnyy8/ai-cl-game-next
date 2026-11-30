//! port: duel/lisp/hem-spring.lisp — the lag spring that swings a pelvis-hung cloth about the obi (Ichigo's cloak, Yamamoto's haori and
//! 爆炎's folded sleeves). ST is the caller's state vector, per side 16 floats at offset O (the layout in hem-spring.lisp's comment:
//! [0..2] the obi's world point at the last step, [3] the pelvis heading then, [4 5] the back swing and its rate, [6 7] the side swing,
//! [8 9] the yaw lag, [10] 1 once primed, [11..13] the obi's point this frame, [14] the heading this frame). A look: no random number.
use crate::fx::shapes::f_clamp;
use crate::fx::stamps::f_atan2;
use crate::fx::f_hypot3;
use crate::rig::{Mat4, NJ};
use duel_sim::math::{f_cos, f_sin};

/// `*ya-hem-k*`, `*ya-hem-c*`, `*ya-hem-drag*`, `*ya-hem-turn*`, `*ya-hem-max*` (tuning.json).
pub type HemKnobs = [f32; 5];

/// The five knobs from tuning.json.
pub fn knobs(d: &duel_data::Data) -> HemKnobs {
    ["*YA-HEM-K*", "*YA-HEM-C*", "*YA-HEM-DRAG*", "*YA-HEM-TURN*", "*YA-HEM-MAX*"].map(|k| duel_data::tuning::knob::<f32>(&d.tuning, k).unwrap())
}

/// port: hem-spring.lisp %YA-HEM-POSE — record the obi's world point and the pelvis heading in ST (offset O); ON: swing the pelvis
/// matrix about the obi by ST's angles plus a slow breath (CLOCK the fx clock).
pub fn hem_pose(jm: &mut [Mat4; NJ], st: &mut [f32], o: usize, on: bool, clock: f32) {
    let p = jm[0];
    st[o + 11] = 0.06 * p[4] + p[12];
    st[o + 12] = 0.06 * p[5] + p[13];
    st[o + 13] = 0.06 * p[6] + p[14];
    st[o + 14] = f_atan2(p[8], p[10]);
    if on {
        let yl = st[o + 8];
        let back = st[o + 4] + 0.02 * f_sin(1.3 * clock);
        let side = st[o + 6] + 0.012 * f_sin(0.9 * clock);
        let mut r = [0.0f32; 16];
        crate::rig::euler(&mut r, 0.0, 0.0, 0.0, yl, -back, side, 1.0);
        (r[12], r[13], r[14]) = (-0.06 * r[4], 0.06 - 0.06 * r[5], -0.06 * r[6]);
        jm[0] = crate::draw::camera::m4_mul(&jm[0], &r);
    }
}

/// port: hem-spring.lisp %YA-SPRING — the angle ST[I] (rate ST[I+1]) toward TGT over DT s, capped at `*ya-hem-max*`.
fn spring(st: &mut [f32], i: usize, tgt: f32, dt: f32, h: &HemKnobs) {
    let a = st[i];
    let r = st[i + 1] + dt * (h[0] * (tgt - a) - h[1] * st[i + 1]);
    st[i + 1] = r;
    st[i] = f_clamp(a + dt * r, -h[4], h[4]);
}

/// port: hem-spring.lisp %YA-HEM-STEP — step the hem spring at O by DT effect seconds (substeps of <= 1/60 s): it trails the obi's
/// travel and lags the pelvis's turn; a jump over 1.5 m re-primes it.
#[allow(clippy::approx_constant)] // the Lisp's literals as written (6.2832, 3.1416, ...), not the f32 consts: CL float rules
pub fn hem_step(st: &mut [f32], o: usize, dt: f32, h: &HemKnobs) {
    if dt <= 0.0 {
        return;
    }
    let (x, y, z, hd) = (st[o + 11], st[o + 12], st[o + 13], st[o + 14]);
    let (dx, dy, dz) = (x - st[o], y - st[o + 1], z - st[o + 2]);
    let mut dh = hd - st[o + 3];
    if dh > 3.1415927 {
        dh -= 6.2831855;
    }
    if dh < -3.1415927 {
        dh += 6.2831855;
    }
    if st[o + 10] < 0.5 || f_hypot3(dx, dy, dz) > 1.5 {
        st[o + 10] = 1.0;
        st[o + 4..o + 10].fill(0.0);
    } else {
        let (bx, bz) = (f_sin(hd), f_cos(hd));
        let vf = -(dx * bx + dz * bz) / dt;
        let vr = (dx * bz - dz * bx) / dt;
        let w = dh / dt;
        let (drag, mx) = (h[2], h[4]);
        let tb = f_clamp(drag * vf, -mx, mx);
        let ts = f_clamp(-drag * vr, -mx, mx);
        let ty = f_clamp(-h[3] * w, -0.3, 0.3);
        let n = duel_sim::cl::floor_f32(0.999 + 60.0 * dt).clamp(1, 4);
        let sdt = dt / n as f32;
        for _ in 0..n {
            spring(st, o + 4, tb, sdt, h);
            spring(st, o + 6, ts, sdt, h);
            spring(st, o + 8, ty, sdt, h);
        }
    }
    (st[o], st[o + 1], st[o + 2], st[o + 3]) = (x, y, z, hd);
}
