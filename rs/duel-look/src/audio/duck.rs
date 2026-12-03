//! HF7 (DUEL_HITFEEL §3): the music gives way. A hit of 60 or more on a human-controlled fighter ducks the music through a one-pole
//! low-pass; the 0.25 s before each Kikon cinematic's finishing strike ducks it further, without the filter. The envelope is a pure
//! function of the samples since the trigger (`Duck::at`); the mixer (`mix.rs`) applies it to the music voices only. The looks ask
//! for it with `SoundReq::Duck` (`Scene::duck_hit`, `Scene::pre_duck`), carrying the knobs, so the mixer reads no data.
use super::mix::AU_RATE;
use crate::scene::{push_sound, Scene, SoundReq};
use duel_data::tuning::knob;
use duel_sim::cine::CineName;
use duel_sim::cl::{expf, round_f32};
use duel_sim::ecs::Entity;
use duel_sim::state::Match;

/// The duck knobs (tuning.json `*HF-DUCK-…*`, `*HF-PREDUCK-…*`; seconds, Hz, gains).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DuckKnobs {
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

/// A running duck: the music's gain at the bottom, the low-pass coefficient (0: none), hold and release (frames), and the frames
/// since it started. The default is idle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Duck {
    pub gain: f32,
    pub a: f32,
    pub hold: u32,
    pub rel: u32,
    pub t: u32,
}

impl Duck {
    pub fn new(gain: f32, lp_hz: f32, hold: f32, rel: f32) -> Duck {
        Duck { gain, a: one_pole_a(lp_hz), hold: frames(hold), rel: frames(rel), t: 0 }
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
    /// (gain, the low-pass's wet share) at frame T: the gain falls to `gain` and the filtered signal replaces the dry one as deep.
    pub fn at(&self, t: u32) -> (f32, f32) {
        let d = self.depth(t);
        (1.0 - d * (1.0 - self.gain), if self.a > 0.0 { d } else { 0.0 })
    }
    /// The music's gain now (1 when idle).
    pub fn gain_now(&self) -> f32 {
        if self.active() { self.at(self.t).0 } else { 1.0 }
    }
}

/// Each Kikon cinematic's finishing strike: the first frame whose look forms play `konpaku-shatter` (the Konpaku shattering), for
/// the cinematics whose silence beat does not already cover the pre-duck's window. `tests/duck.rs` plays every cinematic and checks
/// this table against the scripts.
pub fn finish_frame(c: CineName) -> Option<i64> {
    use duel_sim::hisagi::cine::HsCine as H;
    use duel_sim::ichigo::cine::IcCine as I;
    use duel_sim::ken::cine::KenCine as K;
    use duel_sim::yama::cine::YaCine as Y;
    Some(match c {
        CineName::SoulBreak => 40,
        CineName::Ken(K::KrKikon) => 100,
        CineName::Ken(K::ZhKikon) => 96,
        CineName::Ken(K::ZKikon1) => 144,
        CineName::Ken(K::ZKikon2) => 156,
        CineName::Ken(K::ZKikon3) => 122,
        CineName::Ken(K::SKikon1) => 112,
        CineName::Ken(K::SKikon2) => 228,
        CineName::Ichigo(I::Kikon) => 160,
        CineName::Ichigo(I::KessaKikon | I::HeavyKikon | I::RushKikon | I::ChainKikon) => 124,
        CineName::Ichigo(I::KessaGetsuga) => 140,
        CineName::Ichigo(I::Haste) => 110,
        CineName::Hisagi(H::Kare) => 142,
        CineName::Hisagi(H::Kosa) => 106,
        CineName::Hisagi(H::Koshu) => 150,
        CineName::Hisagi(H::Kubikake) => 81,
        CineName::Hisagi(H::Raiden) => 100,
        CineName::Hisagi(H::Kari) => 90,
        CineName::Hisagi(H::KagiGari) => 104,
        CineName::Hisagi(H::KusariAme) => 110,
        CineName::Yama(Y::Shiranui) => 122,
        CineName::Yama(Y::Ennetsu) => 132,
        CineName::Yama(Y::Nadegiri | Y::Tenchi) => 86,
        CineName::Yama(Y::Higashi) => 104,
        CineName::Yama(Y::Nishi) => 226,
        CineName::Yama(Y::Minami) => 260,
        _ => return None,
    })
}

impl Scene<'_> {
    /// HF7 (a): a hit of 60 or more on DEF, a human-controlled fighter: the music ducks through the low-pass.
    pub(crate) fn duck_hit(&mut self, m: &Match, def: Entity, dmg: i64) {
        let human = m.fighter.get(def).is_some_and(|f| duel_sim::keys::human(m, f.side as usize));
        if dmg >= 60 && human {
            let k = self.duck_kn;
            push_sound(&mut self.sounds, SoundReq::Duck { gain: k.gain, lp_hz: k.lp_hz, hold: k.hold, rel: k.rel });
        }
    }
    /// HF7 (b): the music ducks for the pre-duck's window before cinematic C's finishing strike (no filter), at frame CF.
    pub(crate) fn pre_duck(&mut self, c: CineName, cf: i64) {
        let k = self.duck_kn;
        if finish_frame(c).is_some_and(|f| cf == f - k.pre_frames()) {
            push_sound(&mut self.sounds, SoundReq::Duck { gain: k.pre_gain, lp_hz: 0.0, hold: k.pre_secs, rel: k.rel });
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
        assert_eq!(d.at(0), (0.5, 1.0));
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
        assert_eq!(Duck::new(0.3, 0.0, 0.25, 0.15).at(0), (0.3, 0.0));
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
