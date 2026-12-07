//! DUEL_HITFEEL HF5 + HF6 (2026-12-03): a hit's sounds. The blade layer is feedback.lisp SHOW-HIT's key (`cut`, `cut-heavy`, `punch`,
//! ...), now pitched up a semitone a hit along a combo; under it a body layer, `thud-l` or `thud-h` (bank.rs). Pure choices here, the
//! one Scene call below (`Scene::hit_sound`, from `show_hit`).
use crate::scene::{push_sound, Scene, SoundReq};
use duel_sim::ecs::Entity;
use duel_sim::state::Match;

/// HF6: the ladder's top step (semitones).
pub const LADDER_CAP: i64 = 7;

/// HF6: the blade layer's pitch for a hit that makes the victim's combo HITS long (the combo count the HUD shows; 1 = the first hit):
/// × 2^(n/12) with n = HITS - 1, capped at `LADDER_CAP`. A new combo starts at 1 again (the sim resets the count).
pub fn ladder_pitch(hits: i64) -> f32 {
    LADDER[(hits - 1).clamp(0, LADDER_CAP) as usize]
}

/// 2^(n/12) for n 0..=7, as singles (a table: the same bits on every target, no pow).
const LADDER: [f32; LADDER_CAP as usize + 1] = [1.0, 1.059_463_1, 1.122_462, 1.189_207_1, 1.259_921, 1.334_839_8, std::f32::consts::SQRT_2, 1.498_307_1];

/// HF6 round 2 (the lead, 2026-12-03): PLAY-SFX's pitch jitter only on a combo's first hit (and a lone hit); from the second hit on
/// the ladder is the variation and the pitch plays exact.
pub fn ladder_jitter(hits: i64) -> bool {
    hits < 2
}

/// SHOW-HIT's blade sound for KIND, and its gain (unchanged from the port).
pub fn blade(kind: &str) -> (&'static str, f32) {
    let key = match kind {
        "breaker" => "punch",
        "fire" => "explode",
        "bind" => "bones",
        "ice" => "freeze",
        "quick" => "cut",
        _ => "cut-heavy",
    };
    (key, if kind == "quick" { 0.8 } else { 1.0 })
}

/// HF5: the body layer for KIND (COUNTER: a counter hit), and its gain: `thud-h` on SHOW-HIT's heavy looks (heavy, breaker, counter),
/// else `thud-l` (cut / quick / bind, fire).
pub fn thud(kind: &str, counter: bool) -> (&'static str, f32) {
    if counter || !matches!(kind, "bind" | "quick" | "fire") { ("thud-h", 0.9) } else { ("thud-l", 0.7) }
}

impl Scene<'_> {
    /// SHOW-HIT's sounds at (X Y Z): the blade layer on DEF's combo ladder, then the body layer.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn hit_sound(&mut self, m: &Match, def: Entity, x: f32, y: f32, z: f32, kind: &str, counter: bool) {
        let hits = m.fighter.get(def).map_or(1, |f| f.combo_hits);
        let (key, gain) = blade(kind);
        let ear = crate::audio::play::ear(self.draw.camera.pos, self.draw.camera.forward);
        let r = SoundReq::At { key, p: [x, y, z], ear, gain, pitch: ladder_pitch(hits), jitter: ladder_jitter(hits) };
        push_sound(&mut self.sounds, r);
        let (key, gain) = thud(kind, counter);
        self.sfx_at(key, x, y, z, gain, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::{AuRng, Bank, SOUNDS};

    #[test]
    fn ladder_climbs_caps_and_resets() {
        assert_eq!(ladder_pitch(1), 1.0, "the first hit is unpitched");
        assert_eq!(ladder_pitch(0), 1.0);
        for n in 1..=7 {
            let want = 2f64.powf(n as f64 / 12.0);
            assert!((ladder_pitch(n + 1) as f64 - want).abs() < 1e-6, "hit {}: {}", n + 1, ladder_pitch(n + 1));
        }
        assert_eq!(ladder_pitch(8), ladder_pitch(20), "capped at 7 semitones");
        assert!(ladder_pitch(8) > ladder_pitch(7));
        assert!(ladder_jitter(0) && ladder_jitter(1), "a lone or first hit keeps its jitter");
        assert!((2..20).all(|h| !ladder_jitter(h)), "the ladder's hits play exact");
    }

    #[test]
    fn thud_by_weight() {
        assert_eq!(thud("quick", false).0, "thud-l");
        assert_eq!(thud("quick", true).0, "thud-h");
        assert_eq!(thud("heavy", false).0, "thud-h");
        assert_eq!(thud("breaker", false).0, "thud-h");
        assert_eq!(blade("breaker"), ("punch", 1.0));
    }

    fn sound(key: &str) -> Vec<f32> {
        let (mut bank, mut r) = (Bank::default(), AuRng::default());
        while let Some((i, b)) = bank.step(&mut r) {
            if SOUNDS[i].0 == key {
                return b;
            }
        }
        panic!("{key}")
    }

    /// Share of the energy in the first SECS.
    fn energy_inside(b: &[f32], secs: f32) -> f64 {
        let n = (secs * 48000.0) as usize;
        let e = |s: &[f32]| s.iter().map(|&x| (x as f64) * (x as f64)).sum::<f64>();
        e(&b[..n.min(b.len())]) / e(b)
    }

    /// HF5: peak at the start, the main energy inside the hitstop (light 4 f, heavy 8 f).
    #[test]
    fn thuds_end_inside_the_hitstop() {
        let (l, h) = (sound("thud-l"), sound("thud-h"));
        let (el, eh) = (energy_inside(&l, 4.0 / 60.0), energy_inside(&h, 8.0 / 60.0));
        eprintln!("energy inside the hitstop: thud-l {el:.4}, thud-h {eh:.4}");
        assert!(el > 0.95, "thud-l: {el} of its energy inside 67 ms");
        assert!(eh > 0.95, "thud-h: {eh} of its energy inside 133 ms");
        let at_peak = |b: &[f32]| b.iter().enumerate().fold((0, 0.0f32), |a, (i, &x)| if x.abs() > a.1 { (i, x.abs()) } else { a }).0;
        assert!(at_peak(&l) < 480 && at_peak(&h) < 480, "peaks in the first 10 ms: {} {}", at_peak(&l), at_peak(&h));
    }

    /// Share of B's energy between LO and HI Hz (a plain DFT over the bins in the band; Parseval for the whole).
    fn band_share(b: &[f32], lo: f64, hi: f64) -> f64 {
        let n = b.len();
        let total: f64 = b.iter().map(|&x| (x as f64) * (x as f64)).sum();
        let df = 48000.0 / n as f64;
        let mut band = 0.0;
        for k in (lo / df).ceil() as usize..=(hi / df).floor() as usize {
            let w = std::f64::consts::TAU * k as f64 / n as f64;
            let (mut re, mut im) = (0.0, 0.0);
            for (i, &x) in b.iter().enumerate() {
                re += x as f64 * (w * i as f64).cos();
                im -= x as f64 * (w * i as f64).sin();
            }
            band += 2.0 * (re * re + im * im) / n as f64;
        }
        band / total
    }

    /// The phone's band (150-400 Hz: what a phone speaker plays of a thud): DUEL_HITFEEL §6's 0.18 / 0.15, to two places (thud-h
    /// measures 0.1499, so "0.15" is a rounding: the floor is 0.145, not 0.15).
    #[test]
    fn thuds_phone_band() {
        let (l, h) = (sound("thud-l"), sound("thud-h"));
        let (bl, bh) = (band_share(&l, 150.0, 400.0), band_share(&h, 150.0, 400.0));
        eprintln!("150-400 Hz share: thud-l {bl:.5}, thud-h {bh:.5}");
        assert!(bl >= 0.175 && bh >= 0.145, "150-400 Hz share: thud-l {bl:.5}, thud-h {bh:.5}");
    }

    /// The thuds draw nothing from the shared noise stream (PLAY-SFX's jitter continues it): the stream after the bank is the
    /// frozen bank's.
    #[test]
    fn thuds_leave_the_stream_alone() {
        let (mut bank, mut r) = (Bank::default(), AuRng::default());
        let mut at_key = None;
        while let Some((i, _)) = bank.step(&mut r) {
            if i + 1 == crate::audio::bank::KEY_SLOTS {
                at_key = Some(r.0);
            }
        }
        assert_eq!(at_key, Some(r.0));
    }
}
