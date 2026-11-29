//! port: engine/lisp/audio.lisp's synthesis toolkit (the math helpers, the buffer toolkit, the sound elements) and engine.h's
//! `au_rand`. Every function is the Lisp's float order: multi-argument `*` / `+` fold left, CL evaluates arguments left to right
//! (so the noise draws keep their order), and the C math is musl's (`duel_sim::cl::expf` / `musl_powf`: the `libm` crate's differ;
//! `sinf` / `tanf` / `tanhf` / `floorf` are the crate's, equal to musl's). Buffers are `Vec<f32>` (AU-BUF's f32vec).
#![allow(clippy::approx_constant)] // (the Lisp's literals: 6.2831855, 3.1415927)
use duel_sim::cl::{expf, musl_powf, round_f32};
use duel_sim::math::{f_abs, f_max, f_min};

/// `+au-rate+`.
pub const RATE: i64 = 48000;
/// `+au-dt+` (`(/ 1f0 48000)`).
pub const DT: f32 = 1.0 / 48000.0;

/// engine.h `au_rand`'s state `au_rng` (audio.c / stubs.c: seeded 0x9E3779B9): the synthesis noise (AU-RND), then PLAY-SFX's pitch
/// jitter, one stream.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AuRng(pub u32);

impl Default for AuRng {
    fn default() -> AuRng {
        AuRng(0x9E37_79B9)
    }
}

impl AuRng {
    #[allow(clippy::excessive_precision)] // (the C's literal: 2^-31)
    /// port: engine.h `au_rand` — xorshift32, uniform [-1, 1): `(float)(int)au_rng * 4.656612873e-10f`.
    pub fn rnd(&mut self) -> f32 {
        let mut s = self.0;
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        self.0 = s;
        (s as i32) as f32 * 4.656_612_873e-10
    }
    /// port: AU-RRANGE — `(+ lo (* (- hi lo) (+ 0.5 (* 0.5 (au-rnd)))))` (an integer LO / HI is exact as a single here).
    pub fn rrange(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * (0.5 + 0.5 * self.rnd())
    }
}

/// C powf (musl): `cl::musl_powf` plus musl's `zeroinfnan(y)` branch for y = 0 (1 for every x), which AU-SWEEP, a glide and a swept
/// AU-SVF! reach on their first sample. ECL's EXPT of two positive singles is powf too (expt.d ecl_expt_float; y 0: expt_zero's 1).
pub fn powf(x: f32, y: f32) -> f32 {
    if y == 0.0 { 1.0 } else { musl_powf(x, y) }
}
/// AU-FRAC: `x - floorf(x)`.
#[inline]
pub fn frac(x: f32) -> f32 {
    x - libm::floorf(x)
}
/// AU-SIN of a phase in cycles: `sinf(6.2831855 * ph)`.
#[inline]
pub fn osc_sin(ph: f32) -> f32 {
    libm::sinf(6.283_185_5 * ph)
}
/// AU-SAW.
#[inline]
pub fn osc_saw(ph: f32) -> f32 {
    2.0 * frac(ph) - 1.0
}
/// AU-PH+: the phase advanced by FREQ Hz for one sample.
#[inline]
pub fn ph_add(ph: &mut f32, freq: f32) {
    *ph = frac(*ph + freq * DT);
}
/// AU-AR: linear attack A, then exponential decay with time constant D.
#[inline]
pub fn env_ar(u: f32, a: f32, d: f32) -> f32 {
    if u < a { u / a } else { expf((a - u) / d) }
}
/// AU-ADSR: linear ADSR, the note held until LEN, released over R.
#[inline]
pub fn env_adsr(u: f32, a: f32, d: f32, s: f32, r: f32, len: f32) -> f32 {
    if u < a {
        u / a
    } else if u < a + d {
        1.0 - (1.0 - s) * ((u - a) / d)
    } else if u < len {
        s
    } else {
        s * f_max(0.0, 1.0 - (u - len) / r)
    }
}
/// AU-SWEEP: an exponential glide F0 -> F1 over TIME, then held.
#[inline]
pub fn sweep(tt: f32, f0: f32, f1: f32, time: f32) -> f32 {
    f0 * powf(f1 / f0, f_min(1.0, tt / time))
}
/// AU-MIDI: `(* 440.0 (expt 2.0 (/ (- m 69) 12.0)))`.
pub fn midi(m: i64) -> f32 {
    440.0 * powf(2.0, (m - 69) as f32 / 12.0)
}

/// `(round (* x +au-rate+))` of a single.
fn samples(x: f32) -> i64 {
    round_f32(x * RATE as f32)
}

/// AU-BUF: SECS of silence (at least one sample).
pub fn buf(secs: f32) -> Vec<f32> {
    vec![0.0; samples(secs).max(1) as usize]
}

/// AU-RENDER: add F(tt) (tt = seconds since AT) into B from AT for DUR seconds (None: to the end). F keeps its state in captures.
pub fn render(b: &mut [f32], at: f32, dur: Option<f32>, mut f: impl FnMut(f32) -> f32) {
    let n = b.len() as i64;
    let s0 = n.min(samples(at).max(0));
    let s1 = dur.map_or(n, |d| n.min(s0 + samples(d)));
    for i in s0..s1 {
        let tt = (i - s0) as f32 * DT;
        b[i as usize] += f(tt);
    }
}

/// AU-PEAK.
pub fn peak(b: &[f32]) -> f32 {
    b.iter().fold(0.0, |p, &x| f_max(p, f_abs(x)))
}
/// AU-SCALE!.
pub fn scale(b: &mut [f32], g: f32) {
    for x in b.iter_mut() {
        *x *= g;
    }
}
/// AU-NORMALIZE! to PEAK.
pub fn normalize(b: &mut [f32], pk: f32) {
    let p = peak(b);
    if p > 0.0 {
        scale(b, pk / p);
    }
}
/// AU-MIX!: SRC x GAIN added into DST at AT seconds (a negative AT drops SRC's head).
pub fn mix(dst: &mut [f32], src: &[f32], at: f32, gain: f32) {
    let off = samples(at);
    let (nd, ns) = (dst.len() as i64, src.len() as i64);
    for j in (-off).max(0)..ns.min(nd - off) {
        let k = (j + off) as usize;
        dst[k] += gain * src[j as usize];
    }
}

/// AU-SVF!'s MODE.
#[derive(Clone, Copy, PartialEq)]
pub enum Svf {
    Lp,
    Bp,
    Hp,
}

/// AU-SVF!: the in-place TPT state-variable filter, its cutoff sweeping FROM -> TO over TIME seconds (0: the whole buffer).
pub fn svf(b: &mut [f32], mode: Svf, from: f32, to: f32, q: f32, time: f32) {
    let n = b.len();
    let (f0, f1, k) = (from, to, 1.0 / q);
    let ratio = f1 / f0;
    let sweep_n = (if time > 0.0 { samples(time).max(1) } else { n as i64 }) as f32;
    let (mut s1, mut s2) = (0.0f32, 0.0f32);
    for (i, x) in b.iter_mut().enumerate() {
        let fc = if f0 == f1 { f0 } else { f0 * powf(ratio, f_min(1.0, i as f32 / sweep_n)) };
        let g = libm::tanf(3.141_592_7 * DT * f_min(fc, 20000.0));
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;
        let v0 = *x;
        let v3 = v0 - s2;
        let v1 = a1 * s1 + a2 * v3;
        let v2 = s2 + a2 * s1 + a3 * v3;
        s1 = 2.0 * v1 - s1;
        s2 = 2.0 * v2 - s2;
        *x = match mode {
            Svf::Lp => v2,
            Svf::Bp => k * v1,
            Svf::Hp => v0 - k * v1 - v2,
        };
    }
}
/// AU-SVF! with TO = FROM and no sweep time.
pub fn svf1(b: &mut [f32], mode: Svf, from: f32, q: f32) {
    svf(b, mode, from, from, q, 0.0);
}

/// AU-ONEPOLE!: an in-place 6 dB/oct low pass (HP false) or high pass.
pub fn onepole(b: &mut [f32], hp: bool, freq: f32) {
    let a = expf(-6.283_185_5 * freq * DT);
    let bb = 1.0 - a;
    let mut y = 0.0f32;
    for x in b.iter_mut() {
        let v = *x;
        y = bb * v + a * y;
        *x = if hp { v - y } else { y };
    }
}

/// AU-DRIVE!: normalized, then a tanh waveshape.
pub fn drive(b: &mut [f32], amount: f32) {
    normalize(b, 1.0);
    let a = amount;
    let k = 1.0 / libm::tanhf(a);
    for x in b.iter_mut() {
        *x = k * libm::tanhf(a * *x);
    }
}

/// AU-DELAY!: an in-place feedback delay.
pub fn delay(b: &mut [f32], secs: f32, fb: f32, wet: f32) {
    let d = samples(secs).max(1) as usize;
    let mut line = vec![0.0f32; d];
    let mut j = 0;
    for x in b.iter_mut() {
        let (y, v) = (line[j], *x);
        line[j] = v + fb * y;
        *x = v + wet * y;
        j += 1;
        if j >= d {
            j = 0;
        }
    }
}

/// AU-REVERB!: four damped combs into two allpasses, added at MIX (SIZE 1.0, DAMP 0.3, FB 0.8 by default). The Lisp runs each comb
/// over the whole buffer into a WET copy, then each allpass over WET, then AU-MIX!es WET in. Every one of them is causal and reads
/// the buffer only at the sample it writes, so here they run in one pass, per sample in the same order (the combs summed into a wet
/// sample from 0.0, 1214 / 1293 / 1389 / 1475, then the 605 and 480 allpasses, then `b + mix * wet`): the same bits, no second
/// buffer of the sound's length (the bank's peak memory).
pub fn reverb(b: &mut [f32], wet_mix: f32, size: f32, damp: f32, fb: f32) {
    let line = |len: i32| vec![0.0f32; round_f32(len as f32 * size).max(1) as usize];
    let mut combs = [line(1214), line(1293), line(1389), line(1475)];
    let mut aps = [line(605), line(480)];
    let (mut cj, mut store, mut aj) = ([0usize; 4], [0.0f32; 4], [0usize; 2]);
    for x in b.iter_mut() {
        let mut wet = 0.0f32;
        for k in 0..4 {
            let l = &mut combs[k];
            let y = l[cj[k]];
            store[k] = y * (1.0 - damp) + store[k] * damp;
            l[cj[k]] = *x + store[k] * fb;
            wet += 0.25 * y;
            cj[k] += 1;
            if cj[k] >= l.len() {
                cj[k] = 0;
            }
        }
        for k in 0..2 {
            let l = &mut aps[k];
            let y = l[aj[k]];
            l[aj[k]] = wet + 0.5 * y;
            wet = y - wet;
            aj[k] += 1;
            if aj[k] >= l.len() {
                aj[k] = 0;
            }
        }
        *x += wet_mix * wet;
    }
}
/// AU-REVERB! with its defaults but MIX.
pub fn reverb1(b: &mut [f32], wet_mix: f32) {
    reverb(b, wet_mix, 1.0, 0.3, 0.8);
}

/// AU-FOLD: a seamless loop of N samples (the tail added onto the head, or with XFADE equal-power crossfaded). In place: the head's
/// samples are read before they are written, as AU-FOLD's SUBSEQ copy reads them (the same bits, no second buffer at its peak).
pub fn fold(mut b: Vec<f32>, n: usize, xfade: bool) -> Vec<f32> {
    let tl = b.len() - n;
    for i in 0..tl.min(n) {
        let x = b[n + i];
        b[i] = if xfade {
            let u = i as f32 / tl as f32;
            libm::sqrtf(u) * b[i] + libm::sqrtf(1.0 - u) * x
        } else {
            b[i] + x
        };
    }
    b.truncate(n);
    b
}

// ---------------------------------------------------------------- sound elements

/// AU-NOISE: a fresh buffer of white noise under attack / hold / exponential decay.
pub fn noise(r: &mut AuRng, secs: f32, attack: f32, hold: f32, decay: f32) -> Vec<f32> {
    let (a, h, d) = (attack, hold, decay);
    let mut b = buf(secs);
    render(&mut b, 0.0, None, |tt| {
        let n = r.rnd();
        n * if tt < a {
            tt / a
        } else if tt < a + h {
            1.0
        } else {
            expf((a + h - tt) / d)
        }
    });
    b
}
/// AU-NOISE with its defaults but DECAY.
pub fn noise_d(r: &mut AuRng, secs: f32, decay: f32) -> Vec<f32> {
    noise(r, secs, 0.002, 0.0, decay)
}

/// AU-FNOISE's keywords (`:to` None: FROM).
#[derive(Clone, Copy)]
pub struct Nz {
    pub to: Option<f32>,
    pub q: f32,
    pub attack: f32,
    pub hold: f32,
    pub decay: f32,
}
/// AU-FNOISE's defaults.
pub const NZ: Nz = Nz { to: None, q: 0.707, attack: 0.002, hold: 0.0, decay: 0.1 };

/// AU-FNOISE: a filtered noise burst, normalized to peak 1.
pub fn fnoise(r: &mut AuRng, secs: f32, mode: Svf, from: f32, k: Nz) -> Vec<f32> {
    let mut b = noise(r, secs, k.attack, k.hold, k.decay);
    svf(&mut b, mode, from, k.to.unwrap_or(from), k.q, 0.0);
    normalize(&mut b, 1.0);
    b
}

/// AU-WHOOSH: band-passed noise sweeping F0 -> F1, swelling until PEAK secs.
pub fn whoosh(r: &mut AuRng, secs: f32, f0: f32, f1: f32, q: f32, pk: f32) -> Vec<f32> {
    let (p, s) = (pk, secs);
    let mut b = buf(secs);
    render(&mut b, 0.0, None, |tt| {
        let n = r.rnd();
        n * if tt < p {
            let u = tt / p;
            u * u
        } else {
            let u = f_max(0.0, (s - tt) / (s - p));
            u * u * u
        }
    });
    svf(&mut b, Svf::Bp, f0, f1, q, 0.0);
    normalize(&mut b, 1.0);
    b
}

/// AU-PING!: a sine partial with exponential decay; GLIDE = the pitch ratio reached after DECAY.
pub fn ping(b: &mut [f32], at: f32, freq: f32, decay: f32, gain: f32, attack: f32, glide: f32) {
    let (f, d, g, a, gl) = (freq, decay, gain, attack, glide);
    let mut ph = 0.0f32;
    render(b, at, Some(a + 7.0 * d), |tt| {
        ph_add(&mut ph, if gl == 1.0 { f } else { f * powf(gl, f_min(1.0, tt / d)) });
        g * env_ar(tt, a, d) * osc_sin(ph)
    });
}
/// AU-PING! with its default attack (0.001) and no glide.
pub fn ping1(b: &mut [f32], at: f32, freq: f32, decay: f32, gain: f32) {
    ping(b, at, freq, decay, gain, 0.001, 1.0);
}

/// AU-PARTIALS!: PARTIALS = (freq amp decay) pings.
pub fn partials(b: &mut [f32], at: f32, ps: &[(f32, f32, f32)], glide: f32) {
    for &(f, a, d) in ps {
        ping(b, at, f, d, a, 0.001, glide);
    }
}

/// AU-THUMP!: a pitch-dropping sine.
pub fn thump(b: &mut [f32], at: f32, f0: f32, f1: f32, sw: f32, d: f32, g: f32) {
    let mut ph = 0.0f32;
    render(b, at, Some(7.0 * d), |tt| {
        ph_add(&mut ph, sweep(tt, f0, f1, sw));
        g * env_ar(tt, 0.002, d) * osc_sin(ph)
    });
}

/// AU-TAIKO! (F 80 by default).
pub fn taiko(r: &mut AuRng, b: &mut [f32], at: f32, gain: f32, f: f32) {
    thump(b, at, f * 1.5, f, 0.03, 0.35, gain);
    ping1(b, at, f * 2.31, 0.1, 0.3 * gain);
    let mut n = noise_d(r, 0.1, 0.012);
    onepole(&mut n, false, 1800.0);
    mix(b, &n, at, 0.5 * gain);
}

/// AU-GONG! (LEN 1.0 by default).
pub fn gong(r: &mut AuRng, b: &mut [f32], at: f32, f0: f32, gain: f32, len: f32) {
    const RS: [f32; 7] = [1.0, 1.51, 2.07, 2.62, 3.2, 4.1, 5.3];
    const AS: [f32; 7] = [1.0, 0.8, 0.65, 0.5, 0.4, 0.3, 0.2];
    const DS: [f32; 7] = [2.0, 1.5, 1.1, 0.8, 0.6, 0.45, 0.3];
    let ps: [(f32, f32, f32); 7] = std::array::from_fn(|i| (f0 * RS[i], AS[i] * gain, DS[i] * len));
    partials(b, at, &ps, 0.985);
    let n = fnoise(r, 0.1, Svf::Lp, 900.0, Nz { decay: 0.02, ..NZ });
    mix(b, &n, at, 0.3 * gain);
}

/// AU-SHAKU!: a breathy shakuhachi-ish note (VIB 0.012 by default).
pub fn shaku(r: &mut AuRng, b: &mut [f32], at: f32, dur: f32, freq: f32, gain: f32, vib: f32) {
    let (f, d, v) = (freq, dur, vib);
    let len = d + 0.25;
    let mut tone = buf(len);
    let mut ph = 0.0f32;
    render(&mut tone, 0.0, None, |tt| {
        let bend = if tt < 0.08 { 0.944 + 0.056 * (tt / 0.08) } else { 1.0 };
        let vd = v * f_min(1.0, tt / 0.6);
        let fr = f * bend * (1.0 + vd * osc_sin(5.2 * tt));
        ph_add(&mut ph, fr);
        env_adsr(tt, 0.07, 0.15, 0.8, 0.2, d) * (osc_sin(ph) + 0.22 * osc_sin(2.0 * ph) + 0.07 * osc_sin(3.0 * ph))
    });
    let mut br = buf(len);
    render(&mut br, 0.0, None, |tt| {
        let n = r.rnd();
        n * env_adsr(tt, 0.03, 0.15, 0.3, 0.2, d)
    });
    svf1(&mut br, Svf::Bp, 2.0 * f, 1.5);
    mix(&mut tone, &br, 0.0, 0.45);
    mix(b, &tone, at, gain);
}

#[allow(clippy::too_many_arguments)] // (AU-SAWS!'s own)
/// AU-SAWS!: a detuned saw pad over FREQS (A 0.3, R 0.6 by default).
pub fn saws(r: &mut AuRng, b: &mut [f32], at: f32, dur: f32, freqs: &[f32], gain: f32, a: f32, rel: f32) {
    let (d, g) = (dur, gain / freqs.len() as f32);
    for &f0 in freqs {
        for det in [0.996f32, 1.004] {
            let f = f0 * det;
            let mut ph = 0.5 + 0.5 * r.rnd();
            render(b, at, Some(d + rel), |tt| {
                ph_add(&mut ph, f);
                g * env_adsr(tt, a, 0.1, 1.0, rel, d) * osc_saw(ph)
            });
        }
    }
}

/// AU-SANITIZE!: NaN / Inf samples zeroed; how many there were.
pub fn sanitize(b: &mut [f32]) -> usize {
    let mut bad = 0;
    for x in b.iter_mut().filter(|x| !x.is_finite()) {
        *x = 0.0;
        bad += 1;
    }
    bad
}

/// AU-FINISH!: a one-shot's DC removed (15 Hz high pass) and its last 5 ms faded.
pub fn finish(b: &mut [f32]) {
    onepole(b, true, 15.0);
    let n = b.len();
    let f = n.min(240);
    for i in 0..f {
        b[n - 1 - i] *= i as f32 / f as f32;
    }
}
