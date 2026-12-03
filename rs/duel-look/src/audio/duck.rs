//! HF7 (DUEL_HITFEEL §3): the music gives way. A hit of 60 or more on a human-controlled fighter ducks the music through a one-pole
//! low-pass; the 0.25 s before each Kikon cinematic's finishing strike ducks it further, without the filter. The envelope is a pure
//! function of the samples since the trigger (`Duck::at`); the mixer (`mix.rs`) applies it to the music voices only. The looks ask
//! for it with `SoundReq::Duck` (`Scene::duck_hit` here, `Scene::pre_duck` in `cine/finish.rs`), carrying the knobs, so the mixer
//! reads no data.
use super::mix::AU_RATE;
use crate::scene::{push_sound, Scene, SoundReq};
use duel_data::tuning::knob;
use duel_sim::cl::{expf, round_f32};
use duel_sim::ecs::Entity;
use duel_sim::state::Match;

/// The duck knobs (tuning.json `*HF-DUCK-…*`, `*HF-PREDUCK-…*`; seconds, Hz, gains).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DuckKnobs {
    /// The least damage that ducks (a hit on a human).
    pub dmg: f32,
    pub gain: f32,
    pub lp_hz: f32,
    pub hold: f32,
    pub rel: f32,
    pub pre_gain: f32,
    pub pre_secs: f32,
}

impl DuckKnobs {
    pub fn new(d: &duel_data::Data) -> DuckKnobs {
        let k = |n: &str| knob::<f32>(&d.tuning, n).unwrap_or_else(|e| panic!("{e}"));
        DuckKnobs {
            dmg: k("*HF-DUCK-DMG*"),
            gain: k("*HF-DUCK-GAIN*"),
            lp_hz: k("*HF-DUCK-LP-HZ*"),
            hold: k("*HF-DUCK-HOLD*"),
            rel: k("*HF-DUCK-REL*"),
            pre_gain: k("*HF-PREDUCK-GAIN*"),
            pre_secs: k("*HF-PREDUCK-SECS*"),
        }
    }
    /// The pre-duck's length in cinematic frames (60 a second).
    pub fn pre_frames(&self) -> i64 {
        round_f32(self.pre_secs * 60.0) as i64
    }
}

/// The one-pole low-pass's coefficient at HZ (`y += a (x - y)`): 1 - e^(-2π hz / rate); 0 (no filter) at 0 Hz.
pub fn one_pole_a(hz: f32) -> f32 {
    if hz <= 0.0 { 0.0 } else { 1.0 - expf(-2.0 * std::f32::consts::PI * hz / AU_RATE as f32) }
}

/// Seconds as mixer frames.
fn frames(s: f32) -> u32 {
    round_f32(s.max(0.0) * AU_RATE as f32) as u32
}

/// The attack: 5 ms (frames), a linear ramp from the music's gain and wet share at the trigger to the duck's, inside the hold.
pub const ATTACK: u32 = AU_RATE / 200;

/// A running duck: the music's gain at the bottom, the low-pass coefficient (0: none) and its full wet share (1 filtered, 0 not),
/// the (gain, wet share) it ramps from over the attack, hold and release (frames), and the frames since it started. The default is
/// idle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Duck {
    pub gain: f32,
    pub a: f32,
    pub wet: f32,
    pub from: (f32, f32),
    pub hold: u32,
    pub rel: u32,
    pub t: u32,
}

impl Duck {
    pub fn new(gain: f32, lp_hz: f32, hold: f32, rel: f32) -> Duck {
        let a = one_pole_a(lp_hz);
        Duck { gain, a, wet: if a > 0.0 { 1.0 } else { 0.0 }, from: (1.0, 0.0), hold: frames(hold), rel: frames(rel), t: 0 }
    }
    /// Still shaping the music at its own clock.
    pub fn active(&self) -> bool {
        self.t < self.hold.saturating_add(self.rel)
    }
    /// The depth at frame T since the start: 1 through the hold, then linear to 0 over the release.
    pub fn depth(&self, t: u32) -> f32 {
        if t < self.hold {
            1.0
        } else if t < self.hold.saturating_add(self.rel) {
            1.0 - (t - self.hold) as f32 / self.rel as f32
        } else {
            0.0
        }
    }
    /// (gain, wet share) at frame T without the attack: the gain falls to `gain` and the filtered signal replaces the dry one as deep.
    fn level(&self, t: u32) -> (f32, f32) {
        let d = self.depth(t);
        (1.0 - d * (1.0 - self.gain), d * self.wet)
    }
    /// (gain, the low-pass's wet share) at frame T: the level, reached from `from` over the attack.
    pub fn at(&self, t: u32) -> (f32, f32) {
        let to = self.level(t);
        if t >= ATTACK {
            return to;
        }
        let k = t as f32 / ATTACK as f32;
        (self.from.0 + (to.0 - self.from.0) * k, self.from.1 + (to.1 - self.from.1) * k)
    }
    /// The music's (gain, wet share) now ((1, 0) when idle).
    pub fn now(&self) -> (f32, f32) {
        if self.active() { self.at(self.t) } else { (1.0, 0.0) }
    }
    /// The gain this duck holds the music at now, the attack aside (1 when idle): what a new duck must reach to take over.
    pub fn gain_now(&self) -> f32 {
        if self.active() { self.level(self.t).0 } else { 1.0 }
    }
    /// D taking over from this duck: D ramps from where the music is now, and a filter fading out keeps running until its wet share
    /// is gone. Whether the voices' filter states carry on (this duck filters) or start afresh.
    pub fn handover(&self, mut d: Duck) -> (Duck, bool) {
        let filtering = self.active() && self.a > 0.0;
        d.from = self.now();
        if d.a == 0.0 && filtering {
            d.a = self.a;
        }
        (d, filtering)
    }
}

impl Scene<'_> {
    /// HF7 (a): a hit of `*HF-DUCK-DMG*` (60) or more on DEF, a human-controlled fighter: the music ducks through the low-pass.
    pub(crate) fn duck_hit(&mut self, m: &Match, def: Entity, dmg: i64) {
        let human = m.fighter.get(def).is_some_and(|f| duel_sim::keys::human(m, f.side as usize));
        let k = self.duck_kn;
        if dmg as f32 >= k.dmg && human {
            push_sound(&mut self.sounds, SoundReq::Duck { gain: k.gain, lp_hz: k.lp_hz, hold: k.hold, rel: k.rel });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_holds_then_releases() {
        // 0.5 for 0.2 s, back over 0.15 s
        let d = Duck::new(0.5, 600.0, 0.2, 0.15);
        assert_eq!((d.hold, d.rel), (9600, 7200));
        assert_eq!(d.at(0), (1.0, 0.0), "the attack starts from the dry music");
        assert_eq!(d.at(ATTACK), (0.5, 1.0));
        assert_eq!(d.at(9599), (0.5, 1.0));
        assert_eq!(d.at(9600 + 3600), (0.75, 0.5));
        assert_eq!(d.at(9600 + 7200), (1.0, 0.0));
        let mut g = 0.0;
        for t in (9600..16800).step_by(480) {
            assert!(d.at(t).0 >= g, "monotone back up");
            g = d.at(t).0;
        }
        assert!(!Duck { t: 16800, ..d }.active() && Duck { t: 16799, ..d }.active());
        assert!(!Duck::default().active(), "idle by default");
        assert_eq!(Duck::default().gain_now(), 1.0);
        // no filter: the wet share stays 0
        assert_eq!(Duck::new(0.3, 0.0, 0.25, 0.15).at(ATTACK), (0.3, 0.0));
    }

    /// The mixer: a duck shapes the music bus and leaves the sfx bus bit for bit; idle, the music is the port's bit for bit too.
    #[test]
    fn mixer_ducks_music_only() {
        use crate::audio::mix::Mixer;
        let tone: Vec<f32> = (0..4800).map(|i| (i as f32 * 0.37).sin() * 0.5).collect();
        let run = |bus: usize, duck: bool| {
            let mut mx = Mixer::default();
            mx.set_volume(0, 0.5); // (master low: the limiter stays out of it)
            mx.load(0, tone.clone());
            mx.play(0, 1.0, 0.0, 1.0, true, bus);
            if duck {
                mx.duck(Duck::new(0.5, 600.0, 0.2, 0.15));
            }
            let mut out = vec![0.0f32; 2 * 48000];
            mx.fill(&mut out, 24000);
            (out, mx.duck)
        };
        let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        let rms = |v: &[f32]| (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt();
        assert_eq!(bits(&run(0, true).0), bits(&run(0, false).0), "the sfx bus untouched");
        let ((dry, idle), (wet, d)) = (run(1, false), run(1, true));
        assert_eq!(idle, Duck::default());
        assert!(!d.active() && (16800..16800 + 256).contains(&d.t), "the duck's clock ran with the mix to the release's chunk: {}", d.t);
        // 0.0-0.2 s: the hold (gain 0.5 and the low-pass: well under half the dry level); 0.4-0.5 s: back, bit for bit
        let (h0, h1) = (2 * 480, 2 * 9600);
        assert!(rms(&wet[h0..h1]) < 0.5 * rms(&dry[h0..h1]), "{} vs {}", rms(&wet[h0..h1]), rms(&dry[h0..h1]));
        assert_eq!(bits(&wet[2 * 19200..2 * 24000]), bits(&dry[2 * 19200..2 * 24000]), "recovered");
        // a weaker duck does not cut a deeper one short; a deeper one takes over
        let mut mx = Mixer::default();
        mx.duck(Duck::new(0.3, 0.0, 0.25, 0.15));
        mx.duck(Duck::new(0.5, 600.0, 0.2, 0.15));
        assert_eq!(mx.duck.gain, 0.3);
        mx.duck(Duck::new(0.2, 0.0, 0.25, 0.15));
        assert_eq!(mx.duck.gain, 0.2);
    }

    /// M4: the attack ramps the gain (and the wet share) linearly over 5 ms, no step bigger than one 240th of the fall.
    #[test]
    fn attack_ramps_over_5_ms() {
        assert_eq!(ATTACK, 240);
        for (d, wet) in [(Duck::new(0.5, 600.0, 0.2, 0.15), 1.0), (Duck::new(0.3, 0.0, 0.25, 0.15), 0.0)] {
            assert_eq!(d.at(0), (1.0, 0.0));
            assert_eq!(d.at(ATTACK), (d.gain, wet));
            let (g, w) = d.at(ATTACK / 2);
            assert!((g - (1.0 + d.gain) / 2.0).abs() < 1e-6 && (w - wet / 2.0).abs() < 1e-6, "{g} {w}");
            for t in 1..=ATTACK {
                let (p, q) = (d.at(t - 1), d.at(t));
                assert!(q.0 <= p.0 && p.0 - q.0 <= (1.0 - d.gain) / 240.0 + 1e-6, "gain step at {t}: {p:?} -> {q:?}");
                assert!(q.1 >= p.1 && q.1 - p.1 <= 1.0 / 240.0 + 1e-6, "wet step at {t}");
            }
        }
        // a deeper duck taking over a running one starts from where the music is
        let run = Duck { t: 1000, ..Duck::new(0.5, 600.0, 0.2, 0.15) };
        let (d, keep) = run.handover(Duck::new(0.3, 0.0, 0.25, 0.15));
        assert!(keep && d.from == (0.5, 1.0) && d.a == run.a, "{d:?}");
        assert_eq!(d.at(0), (0.5, 1.0));
        assert_eq!(d.at(ATTACK), (0.3, 0.0));
        assert!(!Duck::default().handover(run).1, "from idle the filters start afresh");
    }

    /// M4: a second hit duck inside the first one's hold changes nothing up to the first one's hold end (same gain, same filter
    /// state): no jump from the filtered music to the dry one.
    #[test]
    fn retrigger_keeps_the_filter() {
        use crate::audio::mix::Mixer;
        let tone: Vec<f32> = (0..4800).map(|i| (i as f32 * 0.37).sin() * 0.5).collect();
        let run = |again: bool| {
            let mut mx = Mixer::default();
            mx.set_volume(0, 0.5);
            mx.load(0, tone.clone());
            mx.play(0, 1.0, 0.0, 1.0, true, 1);
            mx.duck(Duck::new(0.5, 600.0, 0.2, 0.15));
            let mut out = vec![0.0f32; 2 * 9600];
            mx.fill(&mut out[..2 * 2560], 2560);
            if again {
                mx.duck(Duck::new(0.5, 600.0, 0.2, 0.15));
            }
            mx.fill(&mut out[2 * 2560..], 9600 - 2560);
            out
        };
        let (a, b) = (run(false), run(true));
        let worst = a[2 * 2560..].iter().zip(&b[2 * 2560..]).map(|(x, y)| (x - y).abs()).fold(0.0f32, f32::max);
        assert!(worst < 1e-6, "the retrigger moved the music by {worst}");
    }

    #[test]
    fn one_pole_coefficient() {
        assert_eq!(one_pole_a(0.0), 0.0);
        // 600 Hz at 48 kHz: 1 - e^(-2π/80) ≈ 0.0755
        assert!((one_pole_a(600.0) - 0.075_53).abs() < 1e-4, "{}", one_pole_a(600.0));
        // the filter's -3 dB point sits near HZ: a sine at 600 Hz through it comes out at about 0.7
        let a = one_pole_a(600.0);
        let (mut y, mut pk) = (0.0f32, 0.0f32);
        for i in 0..48000 {
            let x = (2.0 * std::f32::consts::PI * 600.0 * i as f32 / 48000.0).sin();
            y += a * (x - y);
            if i > 24000 {
                pk = pk.max(y.abs());
            }
        }
        assert!((0.64..0.76).contains(&pk), "{pk}");
    }
}
