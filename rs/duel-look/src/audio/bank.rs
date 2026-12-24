//! port: duel/lisp/sounds.lisp's DEFSOUND bank and ichigo-look.lisp's six (the build unit's order: duel/MANIFEST, so Ichigo's come
//! last), synthesized as engine/lisp/audio.lisp AUDIO-INIT-SOUND does: the body, AU-SANITIZE!, AU-FINISH! unless it loops,
//! AU-NORMALIZE! to its peak. One sound per startup step (`Bank::step`), as app.lisp's `:load` steps. Slot = index in `SOUNDS`.
use super::synth::{
    buf, drive, env_ar, finish, fnoise, fold, gong, mix, normalize, noise, osc_saw, osc_sin, partials, ph_add, ping, ping1, render,
    reverb, reverb1, sanitize, svf, svf1, sweep, taiko, thump, whoosh, AuRng, Nz, Svf, NZ, RATE,
};
use duel_sim::cl::round_f32;
use Svf::{Bp, Hp, Lp};

type Synth = fn(&mut AuRng) -> Vec<f32>;

/// `*au-defs*` in definition order: (key, peak, loop, body).
pub const SOUNDS: [(&str, f32, bool, Synth); 55] = [
    ("whoosh-light", 0.6, false, whoosh_light),
    ("whoosh-heavy", 0.8, false, whoosh_heavy),
    ("whoosh-cleaver", 0.9, false, whoosh_cleaver),
    ("cut", 0.85, false, cut),
    ("cut-heavy", 0.95, false, cut_heavy),
    ("punch", 0.95, false, punch),
    ("clang", 0.8, false, clang),
    ("hs-tip", 0.7, false, hs_tip),
    ("guard-break", 0.95, false, guard_break),
    ("breaker-hum", 0.5, true, breaker_hum),
    ("clash", 0.95, false, clash),
    ("step", 0.5, false, step),
    ("hoho-out", 0.6, false, hoho_out),
    ("hoho-in", 0.7, false, hoho_in),
    ("perfect", 0.8, false, perfect),
    ("launch", 0.8, false, launch),
    ("land", 0.75, false, land),
    ("explode", 0.95, false, explode),
    ("sizzle", 0.7, false, sizzle),
    ("ground-crack", 0.95, false, ground_crack),
    ("bones", 0.75, false, bones),
    ("kikon-slash", 0.95, false, kikon_slash),
    ("konpaku-shatter", 0.85, false, konpaku_shatter),
    ("awaken-boom", 0.95, false, awaken_boom),
    ("awaken-rise", 0.85, false, awaken_rise),
    ("evolution", 0.7, false, evolution),
    ("laugh", 0.8, false, laugh),
    ("oni-roar", 0.85, false, oni_roar),
    ("gulp", 0.75, false, gulp),
    ("arm-crack", 0.8, false, arm_crack),
    ("arm-burst", 0.95, false, arm_burst),
    ("yachiru-call", 0.7, false, yachiru_call),
    ("freeze", 0.85, false, freeze),
    ("rift-open", 0.6, false, rift_open),
    ("rift-cut", 0.9, false, rift_cut),
    ("tier-up", 0.85, false, tier_up),
    ("bell", 0.8, false, bell),
    ("ken-bells", 0.7, false, ken_bells),
    ("fight", 0.95, false, fight),
    ("ko", 0.95, false, ko),
    ("select", 0.35, false, select),
    ("confirm", 0.5, false, confirm),
    ("back", 0.45, false, back),
    ("music", 0.8, true, super::music::music),
    ("music-title", 0.7, true, super::music::music_title),
    ("chain-rattle", 0.7, false, chain_rattle),
    ("chain-snap", 0.85, false, chain_snap),
    ("getsuga", 0.9, false, getsuga),
    ("clone", 0.6, false, clone),
    ("parry-ting", 0.9, false, parry_ting),
    ("parry-open", 0.4, false, parry_open),
    // DUEL_HITFEEL HF5 (2026-12-03): the body layer under a hit's blade sound. Appended: the key's 51 slots keep their places.
    ("thud-l", 0.9, false, thud_l),
    ("thud-h", 0.95, false, thud_h),
    ("lb-crack", 0.95, false, lb_crack),
    ("lb-lock", 0.6, false, lb_lock),
];

/// The frozen bank's slot count (the shell key's load table and sound files: slots past it are DUEL_HITFEEL's, unkeyed).
pub const KEY_SLOTS: usize = 51;

/// `*au-index*`: a sound key's slot.
pub fn slot(key: &str) -> Option<usize> {
    SOUNDS.iter().position(|s| s.0 == key)
}

/// The bank's builder: AUDIO-INIT-SOUND for each slot in order, one per `step`.
#[derive(Default)]
pub struct Bank {
    next: usize,
}

impl Bank {
    /// Every sound synthesized (`*au-ok*` follows).
    pub fn done(&self) -> bool {
        self.next == SOUNDS.len()
    }
    /// port: AUDIO-INIT-SOUND of the next slot: (slot, its samples), None once done. R is the one noise stream (`au_rng`).
    pub fn step(&mut self, r: &mut AuRng) -> Option<(usize, Vec<f32>)> {
        let i = self.next;
        let &(_, pk, lp, f) = SOUNDS.get(i)?;
        self.next += 1;
        let mut b = f(r);
        sanitize(&mut b);
        if !lp {
            finish(&mut b);
        }
        normalize(&mut b, pk);
        Some((i, b))
    }
}

/// AU-FNOISE.
fn fz(r: &mut AuRng, secs: f32, mode: Svf, from: f32, k: Nz) -> Vec<f32> {
    fnoise(r, secs, mode, from, k)
}
/// AU-FNOISE with its defaults but DECAY.
pub(super) fn fzd(r: &mut AuRng, secs: f32, mode: Svf, from: f32, decay: f32) -> Vec<f32> {
    fnoise(r, secs, mode, from, Nz { decay, ..NZ })
}
/// AU-FNOISE with Q and DECAY.
pub(super) fn fzq(r: &mut AuRng, secs: f32, mode: Svf, from: f32, q: f32, decay: f32) -> Vec<f32> {
    fnoise(r, secs, mode, from, Nz { q, decay, ..NZ })
}
/// `(au-drive! (au-fnoise secs mode from :decay decay) amount)`.
fn driven(r: &mut AuRng, secs: f32, mode: Svf, from: f32, decay: f32, amount: f32) -> Vec<f32> {
    let mut x = fzd(r, secs, mode, from, decay);
    drive(&mut x, amount);
    x
}
fn rev(mut b: Vec<f32>) -> Vec<f32> {
    b.reverse();
    b
}

// ---------------------------------------------------------------- blades and bodies
fn whoosh_light(r: &mut AuRng) -> Vec<f32> {
    let mut b = whoosh(r, 0.26, 1000.0, 6500.0, 1.3, 0.07);
    partials(&mut b, 0.04, &[(3300.0, 0.12, 0.08), (5100.0, 0.08, 0.06)], 1.0);
    b
}
fn whoosh_heavy(r: &mut AuRng) -> Vec<f32> {
    let mut b = whoosh(r, 0.45, 350.0, 4200.0, 1.0, 0.12);
    mix(&mut b, &whoosh(r, 0.42, 110.0, 480.0, 1.4, 0.12), 0.0, 0.7);
    b
}
fn whoosh_cleaver(r: &mut AuRng) -> Vec<f32> {
    let mut b = whoosh(r, 0.75, 70.0, 900.0, 0.9, 0.3);
    mix(&mut b, &whoosh(r, 0.7, 40.0, 200.0, 1.6, 0.3), 0.0, 0.9);
    thump(&mut b, 0.3, 70.0, 40.0, 0.1, 0.15, 0.35);
    drive(&mut b, 1.6);
    b
}
fn cut(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(0.35);
    thump(&mut b, 0.0, 150.0, 55.0, 0.05, 0.07, 1.0);
    mix(&mut b, &driven(r, 0.15, Hp, 1800.0, 0.03, 3.0), 0.0, 0.7);
    mix(&mut b, &fz(r, 0.3, Bp, 900.0, Nz { to: Some(350.0), q: 3.0, decay: 0.06, ..NZ }), 0.004, 0.5);
    partials(&mut b, 0.0, &[(4200.0, 0.15, 0.05), (6100.0, 0.1, 0.04)], 1.0);
    b
}
fn cut_heavy(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(0.7);
    thump(&mut b, 0.0, 110.0, 36.0, 0.08, 0.16, 1.0);
    thump(&mut b, 0.01, 60.0, 30.0, 0.1, 0.25, 0.6);
    mix(&mut b, &driven(r, 0.3, Lp, 2600.0, 0.06, 5.0), 0.0, 0.8);
    mix(&mut b, &fzd(r, 0.06, Hp, 3000.0, 0.01), 0.0, 0.6);
    mix(&mut b, &fz(r, 0.45, Bp, 600.0, Nz { to: Some(200.0), q: 3.0, decay: 0.1, ..NZ }), 0.01, 0.5);
    drive(&mut b, 1.5);
    b
}
fn punch(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(0.6);
    thump(&mut b, 0.0, 95.0, 32.0, 0.07, 0.2, 1.0);
    mix(&mut b, &driven(r, 0.12, Lp, 1500.0, 0.03, 4.0), 0.0, 0.9);
    mix(&mut b, &fzd(r, 0.5, Lp, 300.0, 0.15), 0.0, 0.5);
    drive(&mut b, 1.8);
    b
}
fn clang(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(0.9);
    let ps = [(710.0, 1.0, 0.28), (722.0, 0.5, 0.25), (1930.0, 0.7, 0.2), (3510.0, 0.5, 0.13), (5800.0, 0.35, 0.09), (8400.0, 0.2, 0.05)];
    partials(&mut b, 0.0, &ps, 1.0);
    mix(&mut b, &fzd(r, 0.03, Hp, 3000.0, 0.004), 0.0, 1.2);
    drive(&mut b, 1.3);
    b
}
fn hs_tip(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(0.7);
    let ps = [(1480.0, 1.0, 0.32), (1496.0, 0.45, 0.28), (2960.0, 0.55, 0.2), (4420.0, 0.4, 0.12), (6300.0, 0.25, 0.07)];
    partials(&mut b, 0.0, &ps, 1.0);
    mix(&mut b, &fzd(r, 0.05, Hp, 4500.0, 0.012), 0.02, 0.6);
    mix(&mut b, &fzd(r, 0.04, Hp, 5000.0, 0.01), 0.07, 0.4);
    b
}
fn guard_break(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(1.2);
    thump(&mut b, 0.0, 120.0, 40.0, 0.06, 0.2, 0.9);
    partials(&mut b, 0.0, &[(560.0, 0.8, 0.3), (1490.0, 0.6, 0.22), (2870.0, 0.5, 0.15)], 1.0);
    for i in 0..30 {
        // glassy shards
        let (at, f, d) = (r.rrange(0.0, 0.5), r.rrange(2500.0, 9000.0), r.rrange(0.01, 0.05));
        ping1(&mut b, at, f, d, 0.3 * (1.0 - i as f32 / 34.0));
    }
    mix(&mut b, &fzd(r, 0.4, Hp, 2000.0, 0.08), 0.0, 0.6);
    reverb1(&mut b, 0.25);
    b
}
fn breaker_hum(r: &mut AuRng) -> Vec<f32> {
    // 1 s loop (+0.4 s for the crossfade): a pink, beating electric hum
    let mut b = buf(1.4);
    let (mut p1, mut p2, mut p3) = (0.0f32, 0.0f32, 0.0f32);
    render(&mut b, 0.0, None, |tt| {
        ph_add(&mut p1, 110.0);
        ph_add(&mut p2, 111.5);
        ph_add(&mut p3, 330.0);
        (0.8 + 0.2 * osc_sin(6.0 * tt)) * (0.4 * osc_saw(p1) + 0.4 * osc_saw(p2) + 0.2 * osc_sin(p3))
    });
    svf1(&mut b, Lp, 1400.0, 2.0);
    let mut n = noise(r, 1.4, 0.002, 1.4, 1.0);
    svf1(&mut n, Bp, 3000.0, 2.0);
    mix(&mut b, &n, 0.0, 0.05);
    fold(b, round_f32(RATE as f32) as usize, true)
}
fn clash(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(1.4);
    let ps = [(880.0, 1.0, 0.5), (893.0, 0.6, 0.45), (2430.0, 0.7, 0.35), (4750.0, 0.4, 0.22), (7860.0, 0.25, 0.12)];
    partials(&mut b, 0.0, &ps, 1.0);
    thump(&mut b, 0.0, 80.0, 30.0, 0.1, 0.35, 1.0);
    mix(&mut b, &fzd(r, 0.6, Lp, 400.0, 0.2), 0.0, 0.7);
    for _ in 0..20 {
        let (at, f, d) = (r.rrange(0.02, 0.6), r.rrange(3000.0, 9000.0), r.rrange(0.02, 0.06));
        ping1(&mut b, at, f, d, 0.3);
    }
    drive(&mut b, 1.4);
    reverb(&mut b, 0.3, 1.1, 0.3, 0.8);
    b
}

// ---------------------------------------------------------------- movement
fn step(r: &mut AuRng) -> Vec<f32> {
    let mut b = whoosh(r, 0.22, 500.0, 2200.0, 1.3, 0.06);
    thump(&mut b, 0.16, 110.0, 70.0, 0.02, 0.03, 0.4);
    b
}
fn hoho_out(r: &mut AuRng) -> Vec<f32> {
    let mut b = whoosh(r, 0.28, 1500.0, 8000.0, 2.0, 0.05);
    ping(&mut b, 0.0, 1800.0, 0.08, 0.4, 0.001, 2.0);
    b
}
fn hoho_in(r: &mut AuRng) -> Vec<f32> {
    let mut b = rev(whoosh(r, 0.25, 1500.0, 7000.0, 2.0, 0.05));
    thump(&mut b, 0.22, 160.0, 80.0, 0.02, 0.05, 0.8);
    mix(&mut b, &fzd(r, 0.05, Hp, 4000.0, 0.01), 0.22, 0.5);
    b
}
fn perfect(_: &mut AuRng) -> Vec<f32> {
    let mut b = buf(1.4);
    partials(&mut b, 0.0, &[(1318.0, 1.0, 0.5), (2637.0, 0.5, 0.4), (3951.0, 0.3, 0.3)], 1.0);
    partials(&mut b, 0.08, &[(1976.0, 0.9, 0.6), (3951.0, 0.4, 0.45), (5927.0, 0.2, 0.3)], 1.0);
    reverb(&mut b, 0.4, 1.2, 0.3, 0.8);
    b
}
fn launch(r: &mut AuRng) -> Vec<f32> {
    let mut b = whoosh(r, 0.4, 300.0, 2400.0, 1.2, 0.08);
    thump(&mut b, 0.0, 130.0, 60.0, 0.05, 0.08, 1.0);
    b
}
fn land(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(0.35);
    thump(&mut b, 0.0, 85.0, 40.0, 0.05, 0.08, 1.0);
    mix(&mut b, &fzd(r, 0.25, Lp, 900.0, 0.05), 0.0, 0.7);
    mix(&mut b, &fzd(r, 0.2, Hp, 2500.0, 0.05), 0.005, 0.25);
    b
}

// ---------------------------------------------------------------- fire
/// port: sounds.lisp SND-FIRE-NOISE — noise band-limited to LO..HI with a slow random flutter (HOLD 0).
fn fire_noise(r: &mut AuRng, secs: f32, lo: f32, hi: f32, decay: f32, attack: f32) -> Vec<f32> {
    let mut b = noise(r, secs, attack, 0.0, decay);
    let (mut m, mut target) = (0.5f32, 0.5f32);
    svf1(&mut b, Lp, hi, 0.707);
    svf1(&mut b, Hp, lo, 0.707);
    for (i, x) in b.iter_mut().enumerate() {
        if i % 1200 == 0 {
            target = 0.55 + 0.45 * r.rnd();
        }
        m += 0.002 * (target - m);
        *x *= m;
    }
    b
}
fn explode(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(1.5);
    thump(&mut b, 0.0, 70.0, 22.0, 0.25, 0.45, 1.0);
    mix(&mut b, &driven(r, 0.25, Lp, 3000.0, 0.05, 5.0), 0.0, 0.8);
    mix(&mut b, &fire_noise(r, 1.5, 30.0, 800.0, 0.4, 0.01), 0.0, 0.9);
    for _ in 0..16 {
        let f = r.rrange(1500.0, 5000.0);
        let n = fzq(r, 0.05, Bp, f, 2.0, 0.01);
        mix(&mut b, &n, r.rrange(0.05, 0.9), 0.2);
    }
    drive(&mut b, 1.6);
    reverb(&mut b, 0.2, 1.2, 0.3, 0.8);
    b
}
fn sizzle(r: &mut AuRng) -> Vec<f32> {
    let mut b = fz(r, 0.8, Hp, 3500.0, Nz { to: Some(6000.0), attack: 0.005, hold: 0.1, decay: 0.2, ..NZ });
    thump(&mut b, 0.0, 200.0, 90.0, 0.03, 0.05, 0.5);
    mix(&mut b, &fzq(r, 0.6, Bp, 1200.0, 4.0, 0.1), 0.0, 0.3);
    b
}
fn ground_crack(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(1.3);
    thump(&mut b, 0.0, 60.0, 25.0, 0.15, 0.4, 1.0);
    for i in 0..24 {
        // splitting stone: dry clicks + crunches
        let (f, d) = (r.rrange(400.0, 2500.0), r.rrange(0.005, 0.02));
        let n = fzq(r, 0.06, Bp, f, 2.0, d);
        let at = i as f32 / 24.0 * r.rrange(0.6, 0.9);
        mix(&mut b, &n, at, r.rrange(0.3, 0.7));
    }
    mix(&mut b, &fzd(r, 1.2, Lp, 250.0, 0.4), 0.0, 0.6);
    drive(&mut b, 1.5);
    b
}
fn bones(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(0.8);
    for _ in 0..22 {
        // hollow wooden knocks
        let (at, f) = (r.rrange(0.0, 0.6), r.rrange(700.0, 1600.0));
        ping1(&mut b, at, f, 0.02, 0.6);
        ping1(&mut b, at, f * 2.7, 0.012, 0.3);
    }
    mix(&mut b, &fzq(r, 0.7, Bp, 900.0, 1.2, 0.2), 0.0, 0.2);
    b
}

// ---------------------------------------------------------------- Kikon, Konpaku, awakening
fn kikon_slash(r: &mut AuRng) -> Vec<f32> {
    // reverse swell leads in; the cut lands at 0.35 s
    let mut b = buf(1.5);
    let hit = 0.35f32;
    let mut sw = fzq(r, 0.9, Bp, 1500.0, 0.8, 0.03);
    reverb(&mut sw, 1.0, 1.3, 0.3, 0.85);
    let mut sw = rev(sw);
    normalize(&mut sw, 0.6);
    mix(&mut b, &sw, hit - sw.len() as f32 / RATE as f32, 1.0);
    mix(&mut b, &whoosh(r, 0.3, 600.0, 7000.0, 1.2, 0.05), hit - 0.05, 0.8);
    partials(&mut b, hit, &[(2600.0, 0.5, 0.3), (4100.0, 0.4, 0.25), (6300.0, 0.3, 0.15)], 1.0);
    thump(&mut b, hit, 80.0, 28.0, 0.2, 0.35, 1.0);
    mix(&mut b, &driven(r, 0.2, Lp, 2500.0, 0.04, 4.0), hit, 0.6);
    reverb(&mut b, 0.25, 1.3, 0.3, 0.8);
    b
}
fn konpaku_shatter(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(1.0);
    partials(&mut b, 0.0, &[(1780.0, 0.6, 0.25), (2950.0, 0.5, 0.2), (4600.0, 0.4, 0.15)], 1.0);
    for i in 0..36 {
        let (at, f, d) = (r.rrange(0.0, 0.35), r.rrange(3000.0, 11000.0), r.rrange(0.008, 0.04));
        ping1(&mut b, at, f, d, 0.35 * (1.0 - i as f32 / 40.0));
    }
    mix(&mut b, &fzd(r, 0.3, Hp, 5000.0, 0.05), 0.0, 0.7);
    reverb1(&mut b, 0.3);
    b
}
fn awaken_boom(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(1.5);
    thump(&mut b, 0.0, 55.0, 20.0, 0.3, 0.6, 1.0);
    taiko(r, &mut b, 0.0, 0.8, 60.0);
    gong(r, &mut b, 0.02, 98.0, 0.45, 0.8);
    mix(&mut b, &fzd(r, 1.2, Lp, 200.0, 0.5), 0.0, 0.6);
    drive(&mut b, 1.4);
    b
}
fn awaken_rise(r: &mut AuRng) -> Vec<f32> {
    let (mut b, mut pad) = (buf(1.5), buf(1.5));
    let (mut p1, mut p2) = (0.0f32, 0.0f32);
    render(&mut pad, 0.0, None, |tt| {
        let f = sweep(tt, 55.0, 220.0, 1.4);
        ph_add(&mut p1, f);
        ph_add(&mut p2, 1.502 * f);
        tt * tt * 0.45 * (osc_saw(p1) + 0.6 * osc_saw(p2))
    });
    svf(&mut pad, Lp, 300.0, 5000.0, 1.5, 1.4);
    mix(&mut b, &pad, 0.0, 0.8);
    mix(&mut b, &whoosh(r, 1.5, 300.0, 6000.0, 1.0, 1.4), 0.0, 0.5);
    b
}
fn evolution(_: &mut AuRng) -> Vec<f32> {
    let mut b = buf(0.9);
    for (i, f) in [880.0, 1318.0, 1760.0, 2637.0].into_iter().enumerate() {
        ping(&mut b, i as f32 * 0.06, f, 0.2, 0.6, 0.003, 1.0);
    }
    reverb1(&mut b, 0.35);
    b
}
fn laugh(r: &mut AuRng) -> Vec<f32> {
    // "ha-ha-ha": four formant-filtered saw bursts, falling in pitch (no recorded voice)
    let mut b = buf(1.3);
    for (at, f) in [(0.0, 150.0f32), (0.22, 142.0), (0.44, 136.0), (0.68, 124.0)] {
        let mut g = buf(0.26);
        let mut ph = 0.0f32;
        render(&mut g, 0.0, None, |tt| {
            ph_add(&mut ph, f * (1.0 + 0.05 * osc_sin(18.0 * tt)));
            env_ar(tt, 0.02, 0.07) * (osc_saw(ph) + 0.3 * r.rnd())
        });
        let (mut f1, mut f2) = (g.clone(), g);
        svf1(&mut f1, Bp, 750.0, 5.0);
        svf1(&mut f2, Bp, 1200.0, 6.0);
        mix(&mut b, &f1, at, 1.0);
        mix(&mut b, &f2, at, 0.6);
    }
    drive(&mut b, 1.5);
    reverb1(&mut b, 0.15);
    b
}
fn oni_roar(r: &mut AuRng) -> Vec<f32> {
    // a low rough growl: a saw near 80 Hz swelling up a fifth and falling, jittered, through two vowel formants, driven
    let (mut b, mut g) = (buf(0.75), buf(0.75));
    let mut ph = 0.0f32;
    render(&mut g, 0.0, None, |tt| {
        ph_add(&mut ph, (78.0 + 36.0 * osc_sin(0.66 * tt)) * (1.0 + 0.04 * osc_sin(31.0 * tt)));
        env_ar(tt, 0.05, 0.22) * (osc_saw(ph) + 0.45 * r.rnd())
    });
    let (mut f1, mut f2) = (g.clone(), g);
    svf1(&mut f1, Bp, 520.0, 4.0);
    svf1(&mut f2, Bp, 950.0, 5.0);
    mix(&mut b, &f1, 0.0, 1.0);
    mix(&mut b, &f2, 0.0, 0.7);
    drive(&mut b, 2.4);
    reverb1(&mut b, 0.2);
    b
}
fn gulp(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(0.45);
    thump(&mut b, 0.0, 120.0, 55.0, 0.05, 0.14, 1.0);
    mix(&mut b, &fzq(r, 0.18, Bp, 420.0, 3.0, 0.06), 0.03, 0.6);
    mix(&mut b, &fzq(r, 0.12, Bp, 900.0, 5.0, 0.03), 0.12, 0.35);
    b
}
fn arm_crack(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(0.5);
    for i in 0..8 {
        // the creak: low dry clicks
        let (f, d) = (r.rrange(180.0, 500.0), r.rrange(0.01, 0.03));
        let n = fzq(r, 0.05, Bp, f, 4.0, d);
        mix(&mut b, &n, i as f32 * 0.03, r.rrange(0.4, 0.7));
    }
    mix(&mut b, &fzq(r, 0.08, Bp, 2200.0, 1.5, 0.02), 0.26, 1.0); // the crack
    thump(&mut b, 0.26, 140.0, 60.0, 0.04, 0.1, 0.8);
    b
}
fn arm_burst(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(1.0);
    thump(&mut b, 0.0, 90.0, 35.0, 0.1, 0.3, 1.0);
    mix(&mut b, &fzq(r, 0.15, Bp, 1800.0, 1.2, 0.04), 0.0, 0.9);
    for _ in 0..14 {
        // the spray
        let f = r.rrange(600.0, 3000.0);
        let n = fzq(r, 0.04, Bp, f, 2.0, 0.015);
        let at = r.rrange(0.02, 0.4);
        mix(&mut b, &n, at, r.rrange(0.2, 0.5));
    }
    mix(&mut b, &fzd(r, 0.6, Lp, 700.0, 0.25), 0.03, 0.5);
    drive(&mut b, 1.6);
    b
}
fn yachiru_call(_: &mut AuRng) -> Vec<f32> {
    // two voices a few cents apart, each note doubled: the multiplicity
    let mut b = buf(1.2);
    for (at, f) in [(0.0, 1318.0), (0.0, 1396.0), (0.18, 1760.0), (0.18, 1864.0), (0.36, 1318.0), (0.36, 1245.0)] {
        ping(&mut b, at, f, 0.18, 0.5, 0.02, 1.0);
    }
    reverb(&mut b, 0.45, 1.4, 0.3, 0.8);
    b
}
fn freeze(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(0.8);
    for i in 0..26 {
        // the crackle, tightening
        let (f, d) = (r.rrange(2500.0, 9000.0), r.rrange(0.004, 0.012));
        let n = fzq(r, 0.03, Bp, f, 3.0, d);
        mix(&mut b, &n, 0.3 * libm::sqrtf(i as f32 / 26.0), r.rrange(0.3, 0.7));
    }
    partials(&mut b, 0.3, &[(2093.0, 0.5, 0.3), (3136.0, 0.4, 0.25), (4186.0, 0.3, 0.2)], 1.0); // the lock: a hard glassy chord
    thump(&mut b, 0.3, 180.0, 90.0, 0.02, 0.08, 0.5);
    reverb1(&mut b, 0.25);
    b
}
fn rift_open(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(0.7);
    mix(&mut b, &whoosh(r, 0.5, 1800.0, 9000.0, 2.0, 0.35), 0.0, 0.7);
    partials(&mut b, 0.05, &[(3100.0, 0.3, 0.4), (4700.0, 0.2, 0.3)], 1.0);
    reverb1(&mut b, 0.2);
    b
}
fn rift_cut(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(0.8);
    mix(&mut b, &whoosh(r, 0.2, 800.0, 8000.0, 1.2, 0.03), 0.0, 0.8);
    partials(&mut b, 0.03, &[(2400.0, 0.5, 0.25), (5200.0, 0.35, 0.15)], 1.0);
    thump(&mut b, 0.03, 90.0, 30.0, 0.1, 0.2, 0.8);
    reverb1(&mut b, 0.2);
    b
}
fn tier_up(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(1.0);
    taiko(r, &mut b, 0.0, 0.8, 70.0);
    mix(&mut b, &whoosh(r, 0.6, 300.0, 5000.0, 1.0, 0.5), 0.0, 0.5);
    drive(&mut b, 1.3);
    b
}

// ---------------------------------------------------------------- stingers and menus
fn bell(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(1.5);
    let ps = [(196.0, 1.0, 1.2), (392.0, 0.5, 0.9), (466.0, 0.35, 0.7), (587.0, 0.4, 0.6), (784.0, 0.3, 0.45), (1046.0, 0.2, 0.3)];
    partials(&mut b, 0.0, &ps, 0.998);
    mix(&mut b, &fzd(r, 0.05, Lp, 1200.0, 0.01), 0.0, 0.4);
    b
}
fn ken_bells(_: &mut AuRng) -> Vec<f32> {
    let mut b = buf(1.0);
    for at in [0.0, 0.06, 0.15, 0.29] {
        // four shakes
        partials(&mut b, at, &[(2637.0, 0.5, 0.3), (3951.0, 0.35, 0.22), (5274.0, 0.25, 0.16), (6646.0, 0.15, 0.1)], 1.0);
    }
    reverb1(&mut b, 0.25);
    b
}
fn fight(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(1.5);
    taiko(r, &mut b, 0.0, 1.0, 72.0);
    taiko(r, &mut b, 0.16, 0.9, 90.0);
    gong(r, &mut b, 0.16, 110.0, 0.5, 0.7);
    reverb(&mut b, 0.25, 1.1, 0.3, 0.8);
    b
}
fn ko(r: &mut AuRng) -> Vec<f32> {
    let mut b = buf(1.5);
    taiko(r, &mut b, 0.0, 1.0, 60.0);
    thump(&mut b, 0.0, 50.0, 22.0, 0.3, 0.5, 0.8);
    gong(r, &mut b, 0.0, 73.0, 0.7, 1.0);
    reverb(&mut b, 0.35, 1.3, 0.3, 0.8);
    b
}
fn select(_: &mut AuRng) -> Vec<f32> {
    let mut b = buf(0.08);
    ping1(&mut b, 0.0, 2200.0, 0.012, 1.0);
    ping1(&mut b, 0.0, 3300.0, 0.008, 0.3);
    b
}
fn confirm(_: &mut AuRng) -> Vec<f32> {
    let mut b = buf(0.35);
    ping(&mut b, 0.0, 880.0, 0.05, 1.0, 0.002, 1.0);
    ping(&mut b, 0.06, 1318.0, 0.09, 1.0, 0.002, 1.0);
    ping1(&mut b, 0.06, 2637.0, 0.05, 0.3);
    b
}
fn back(_: &mut AuRng) -> Vec<f32> {
    let mut b = buf(0.25);
    ping(&mut b, 0.0, 1318.0, 0.04, 1.0, 0.002, 1.0);
    ping(&mut b, 0.05, 880.0, 0.07, 1.0, 0.002, 1.0);
    b
}

// ---------------------------------------------------------------- ichigo-look.lisp (docs/duel/DUEL_ICHIGO.md §10)
fn chain_rattle(r: &mut AuRng) -> Vec<f32> {
    // link clatter: the parry, the wall, a chain shot
    let mut b = buf(0.6);
    for _ in 0..18 {
        let at = r.rrange(0.0, 0.35);
        let (f, d, g) = (r.rrange(1800.0, 4200.0), r.rrange(0.02, 0.05), r.rrange(0.2, 0.45));
        ping(&mut b, at, f, d, g, 0.001, 1.0);
        let bf = r.rrange(2500.0, 6000.0);
        mix(&mut b, &fzq(r, 0.02, Bp, bf, 3.0, 0.008), at, 0.3);
    }
    reverb1(&mut b, 0.2);
    b
}
fn chain_snap(r: &mut AuRng) -> Vec<f32> {
    // a taut snap: a catch, the yank, the pull's hit
    let mut b = buf(0.5);
    mix(&mut b, &fzq(r, 0.03, Bp, 3000.0, 2.0, 0.01), 0.0, 1.0);
    ping1(&mut b, 0.0, 2600.0, 0.06, 0.5);
    ping1(&mut b, 0.01, 3900.0, 0.04, 0.35);
    thump(&mut b, 0.0, 140.0, 60.0, 0.02, 0.08, 0.5);
    reverb1(&mut b, 0.15);
    b
}
fn getsuga(r: &mut AuRng) -> Vec<f32> {
    // a deep tearing whoosh with a low resonance (every crescent)
    let mut b = buf(1.1);
    mix(&mut b, &whoosh(r, 0.6, 200.0, 5000.0, 1.1, 0.25), 0.0, 0.9);
    mix(&mut b, &fzq(r, 0.4, Bp, 900.0, 1.5, 0.2), 0.1, 0.5);
    thump(&mut b, 0.12, 70.0, 40.0, 0.1, 0.35, 0.7);
    partials(&mut b, 0.1, &[(110.0, 0.4, 0.6), (165.0, 0.25, 0.5)], 1.0);
    reverb(&mut b, 0.3, 1.2, 0.3, 0.8);
    b
}
fn clone(r: &mut AuRng) -> Vec<f32> {
    // a glassy shimmer: a clone appears / slashes
    let mut b = buf(0.7);
    mix(&mut b, &whoosh(r, 0.4, 2000.0, 9000.0, 2.0, 0.3), 0.0, 0.5);
    for (i, f) in [1568.0, 2093.0, 2637.0].into_iter().enumerate() {
        ping(&mut b, 0.05 * i as f32, f, 0.3, 0.3, 0.02, 1.0);
    }
    reverb(&mut b, 0.35, 1.3, 0.3, 0.8);
    b
}
fn parry_ting(r: &mut AuRng) -> Vec<f32> {
    // the catch: a bright high kiin (3.2 kHz + a 6.4 kHz partial)
    let mut b = buf(0.8);
    ping1(&mut b, 0.0, 3200.0, 0.6, 0.9);
    ping1(&mut b, 0.0, 6400.0, 0.35, 0.4);
    ping1(&mut b, 0.005, 4800.0, 0.2, 0.25);
    mix(&mut b, &fzq(r, 0.02, Bp, 7000.0, 2.0, 0.006), 0.0, 0.5);
    reverb(&mut b, 0.35, 1.4, 0.3, 0.8);
    b
}
fn parry_open(r: &mut AuRng) -> Vec<f32> {
    // the window opens: a soft rising shimmer, 0.3 s
    let mut b = buf(0.4);
    mix(&mut b, &whoosh(r, 0.3, 1500.0, 6000.0, 2.5, 0.2), 0.0, 0.5);
    for (i, f) in [2093.0, 2637.0, 3136.0].into_iter().enumerate() {
        ping(&mut b, 0.06 * i as f32, f, 0.18, 0.2, 0.02, 1.0);
    }
    reverb1(&mut b, 0.25);
    b
}

// ---------------------------------------------------------------- DUEL_HITFEEL HF5: the body layer
// Their own noise seed, never the shared stream: drawing from it would shift PLAY-SFX's jitter (it continues the stream after the
// bank) and so every later sound of every scene.
const THUD_SEED: u32 = 0x7448_5501;

/// `thud-l`: a sine dropping 120 -> 60 Hz over 70 ms, peak at the start, decay 20 ms (a light hitstop is 4 f = 67 ms); over its start a
/// 280 -> 200 Hz knock of about 20 ms, so a phone speaker plays the body too (round 2, the lead 2026-12-03).
fn thud_l(_: &mut AuRng) -> Vec<f32> {
    let mut b = buf(0.15);
    thump(&mut b, 0.0, 120.0, 60.0, 0.07, 0.02, 1.0);
    thump(&mut b, 0.0, 280.0, 200.0, 0.02, 0.007, 0.8);
    b
}
/// `thud-h`: 100 -> 45 Hz over 110 ms, decay 40 ms, a 240 -> 180 Hz knock at its start, plus a short low-passed noise burst
/// (heavy, breaker, counter: the main energy ends inside the 8 f = 133 ms hitstop).
fn thud_h(_: &mut AuRng) -> Vec<f32> {
    let mut r = AuRng(THUD_SEED);
    let mut b = buf(0.25);
    thump(&mut b, 0.0, 100.0, 45.0, 0.11, 0.04, 1.0);
    thump(&mut b, 0.0, 240.0, 180.0, 0.025, 0.009, 0.8); // (the knock: ~25 ms of 240 -> 180 Hz, for a phone speaker)
    mix(&mut b, &fzd(&mut r, 0.03, Lp, 1500.0, 0.008), 0.0, 0.5);
    b
}

// ---------------------------------------------------------------- Lille (the old lille-cine.lisp's two; their own seed, as the thuds)
/// `lb-crack`, the X-axis shot: a dry crack through everything, a low thump, a tail.
fn lb_crack(_: &mut AuRng) -> Vec<f32> {
    let mut r = AuRng(0x4C42_5801);
    let mut b = buf(1.0);
    mix(&mut b, &fzd(&mut r, 0.025, Hp, 2500.0, 0.012), 0.0, 1.0);
    thump(&mut b, 0.0, 180.0, 45.0, 0.05, 0.18, 0.9);
    ping(&mut b, 0.0, 1250.0, 0.06, 0.35, 0.001, 0.6);
    mix(&mut b, &whoosh(&mut r, 0.5, 4000.0, 600.0, 1.5, 0.12), 0.02, 0.5);
    reverb(&mut b, 0.3, 1.3, 0.3, 0.8);
    b
}
/// `lb-lock`, a charge level reached: a small dial click and a high glint.
fn lb_lock(_: &mut AuRng) -> Vec<f32> {
    let mut r = AuRng(0x4C42_5802);
    let mut b = buf(0.35);
    mix(&mut b, &fzq(&mut r, 0.01, Bp, 3000.0, 3.0, 0.004), 0.0, 0.8);
    ping1(&mut b, 0.005, 2637.0, 0.08, 0.5);
    ping1(&mut b, 0.05, 3951.0, 0.1, 0.3);
    b
}
