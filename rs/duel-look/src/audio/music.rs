//! port: duel/lisp/sounds.lisp's two music loops (the bank's slots 43 and 44: `bank::SOUNDS`), apart from the SFX for their size.
use super::bank::{fzd, fzq};
use super::synth::{buf, env_ar, fold, frac, gong, midi, mix, normalize, osc_saw, ph_add, ping1, render, reverb, saws, shaku, svf, svf1, taiko, thump, AuRng, Svf, DT, RATE};
use duel_sim::cl::{expf, round_f32};
use Svf::{Bp, Hp, Lp};
pub fn music(r: &mut AuRng) -> Vec<f32> {
    // 100 BPM, 8 bars of 16ths = 128 steps x 0.15 s = 19.2 s, D phrygian (D Eb F G A Bb C)
    let step = 0.15f32;
    let n = round_f32(128.0 * step * RATE as f32) as usize;
    let len = 21.7;
    let (mut b, mut bass, mut kick) = (buf(len), buf(len), buf(0.5));
    let hat = fzd(r, 0.06, Hp, 7000.0, 0.012);
    let mut rim = fzq(r, 0.05, Bp, 2500.0, 2.0, 0.008);
    let roots = [38, 39, 38, 36]; // D2 Eb2 D2 C2, two bars each
    thump(&mut kick, 0.0, 150.0, 45.0, 0.05, 0.18, 1.0);
    ping1(&mut rim, 0.0, 1600.0, 0.02, 0.8);
    // drums: taiko on the downbeats, driving kick, rims, hats
    for s in 0..128i64 {
        let (bar, p, at) = (s / 16, s % 16, s as f32 * step);
        if [0, 3, 8, 11].contains(&p) {
            mix(&mut b, &kick, at, if p == 0 || p == 8 { 0.9 } else { 0.6 });
        }
        if p == 0 {
            taiko(r, &mut b, at, 1.0, if bar % 2 == 0 { 68.0 } else { 76.0 });
        }
        if p == 10 && bar % 2 == 1 {
            taiko(r, &mut b, at, 0.6, 90.0);
        }
        if bar == 7 && (12..=15).contains(&p) {
            taiko(r, &mut b, at, 0.5 + 0.1 * (p - 12) as f32, 100.0);
        }
        if p == 4 || p == 12 {
            mix(&mut b, &rim, at, 0.55);
        }
        if p % 2 == 0 {
            mix(&mut b, &hat, at, if [2, 6, 10, 14].contains(&p) { 0.3 } else { 0.15 });
        }
    }
    // low saws: the root and a fifth, swelling per bar pair
    for (i, &root) in roots.iter().enumerate() {
        let f = midi(root);
        saws(r, &mut bass, (i as i64 * 32) as f32 * step, 4.6, &[f, 1.5 * f, 2.0 * f], 1.0, 0.3, 0.5);
    }
    svf1(&mut bass, Lp, 380.0, 1.2);
    for (i, x) in bass.iter_mut().enumerate() {
        // pump after every beat
        let sb = 0.6 * frac(i as i32 as f32 * DT * (1.0 / 0.6));
        *x *= 1.0 - 0.5 * expf(-(sb / 0.12));
    }
    normalize(&mut bass, 1.0);
    mix(&mut b, &bass, 0.0, 0.6);
    // (each scratch buffer made at its first use and freed after its last: the bank's peak memory; no draw in between, the same bits)
    drop((bass, kick, hat, rim));
    let mut lead = buf(len);
    // shakuhachi lead: (step length-in-steps midi)
    let notes = [
        (0, 6, 62), (6, 2, 63), (8, 8, 65), (20, 4, 67), (24, 8, 65), (32, 4, 63), (36, 4, 62), (40, 14, 62),
        (64, 3, 69), (67, 3, 70), (70, 10, 69), (84, 4, 67), (88, 8, 65), (96, 6, 63), (102, 2, 65), (104, 16, 62),
    ];
    for (s, l, m) in notes {
        shaku(r, &mut lead, s as f32 * step, l as f32 * step, midi(m), 0.5, 0.012);
    }
    super::synth::delay(&mut lead, 3.0 * step, 0.3, 0.25);
    reverb(&mut lead, 0.5, 1.3, 0.3, 0.82);
    normalize(&mut lead, 1.0);
    mix(&mut b, &lead, 0.0, 0.45);
    drop(lead);
    fold(b, n, false)
}
pub fn music_title(r: &mut AuRng) -> Vec<f32> {
    // 60 BPM, 4 bars = 16 s: gong swells, koto-ish plucks over a soft pad, a slow shakuhachi line
    let beat = 1.0f32;
    let n = (16 * RATE) as usize;
    let len = 18.5;
    let (mut b, mut pad) = (buf(len), buf(len)); // (pluck and lead made after the buffer before them is freed: the peak memory)
    gong(r, &mut b, 0.0, 73.0, 0.6, 1.3);
    gong(r, &mut b, 8.0, 82.0, 0.45, 1.2);
    taiko(r, &mut b, 0.0, 0.5, 60.0);
    taiko(r, &mut b, 8.0, 0.4, 60.0);
    saws(r, &mut pad, 0.0, 8.4, &[50, 57, 62, 65].map(midi), 1.0, 1.5, 1.5);
    saws(r, &mut pad, 8.0, 8.4, &[48, 55, 60, 64].map(midi), 1.0, 1.5, 1.5);
    svf1(&mut pad, Lp, 900.0, 0.9);
    normalize(&mut pad, 1.0);
    mix(&mut b, &pad, 0.0, 0.35);
    drop(pad);
    let mut pluck = buf(len);
    // koto-ish: a bright decaying saw pluck, (beat midi) in D minor pentatonic
    let plucks = [
        (0.0, 62), (0.5, 69), (1.0, 74), (2.0, 72), (2.5, 69), (3.0, 67), (4.0, 62), (4.5, 65), (5.0, 69), (6.0, 67), (7.0, 65),
        (8.0, 60), (8.5, 67), (9.0, 72), (10.0, 70), (10.5, 67), (11.0, 65), (12.0, 62), (12.5, 65), (13.0, 69), (14.0, 74), (15.0, 72),
    ];
    for (bt, m) in plucks {
        let (mut note, f) = (buf(1.2), midi(m));
        let mut ph = 0.0f32;
        render(&mut note, 0.0, None, |tt| {
            ph_add(&mut ph, f);
            env_ar(tt, 0.002, 0.35) * osc_saw(ph)
        });
        svf(&mut note, Lp, 4000.0, 600.0, 1.5, 0.6);
        mix(&mut pluck, &note, bt * beat, 0.35);
    }
    super::synth::delay(&mut pluck, 0.75, 0.3, 0.3);
    mix(&mut b, &pluck, 0.0, 0.6);
    drop(pluck);
    let mut lead = buf(len);
    for (bt, l, m) in [(1.0, 3.0, 74), (4.0, 2.0, 72), (6.0, 2.0, 69), (8.5, 3.0, 67), (12.0, 1.5, 69), (13.5, 2.0, 62)] {
        shaku(r, &mut lead, bt * beat, l * beat, midi(m), 0.5, 0.018);
    }
    reverb(&mut lead, 0.55, 1.4, 0.3, 0.84);
    normalize(&mut lead, 1.0);
    mix(&mut b, &lead, 0.0, 0.4);
    drop(lead);
    fold(b, n, false)
}
