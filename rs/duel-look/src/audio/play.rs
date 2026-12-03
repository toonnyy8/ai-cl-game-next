//! port: engine/lisp/audio.lisp's play API (PLAY-SFX, PLAY-SFX-AT, START-LOOP / STOP-LOOP, the volumes, MUSIC-PLAY / -STOP /
//! -PLAYING-P), with the game's callers that keep state between calls: flow.lisp PLAY-MUSIC (`*music*`), feedback.lisp's Breaker hum
//! (`*hums*`), cinema.lisp SILENCE / SILENCE-END and onehand.lisp APPLY-SETTINGS' volume. `Player::drain` plays a frame's
//! `Scene.sounds` in the order the looks asked for them, as the Lisp called the mixer then.
use super::bank::slot;
use super::mix::{Mixer, AU_RATE};
use super::synth::AuRng;
use crate::scene::SoundReq;
use duel_sim::cl::round_f32;
use duel_sim::math::{atan2_d, clamp, f_cos, f_sin, hypot};
use duel_sim::state::Match;

/// The play API's state: the noise stream after the bank (PLAY-SFX's pitch jitter continues it), `*au-ok*`, the music voice and
/// key, the Breaker hums' voices.
pub struct Player {
    pub rng: AuRng,
    /// `*au-ok*`: the bank is loaded (before it, nothing plays and nothing draws from the stream).
    pub ok: bool,
    /// `*au-music*`: the music's voice id.
    music: i32,
    /// flow.lisp `*music*`: the key PLAY-MUSIC started last.
    music_key: Option<&'static str>,
    /// feedback.lisp `*hums*`: each side's Breaker hum voice.
    hums: [i32; 2],
}


/// The listener of a positional sound (SFX-AT's `*camera*` when the sound was asked for): its x, z and yaw.
pub type Ear = [f32; 3];

/// SFX-AT's listener from the camera's position and forward vector: `(atan (- fx) (- fz))` (CL ATAN of two singles: a double atan2
/// rounded to single, as ECL's).
pub fn ear(pos: [f32; 3], fwd: [f32; 3]) -> Ear {
    [pos[0], pos[2], atan2_d(-fwd[0] as f64, -fwd[2] as f64) as f32]
}

/// APPLY-SETTINGS' `(setting-value :volume)`: the VOLUME row's value for its chosen option (tuning.json `*SETTINGS*`' fifth
/// column). Task 8's saved settings land in `m.settings`, so this reads them too.
pub fn settings_volume(m: &Match) -> f32 {
    let rows = m.data.tuning["*SETTINGS*"].as_array().expect("tuning: *SETTINGS*");
    let (pos, row) = rows.iter().enumerate().find(|(_, r)| r[0] == "volume").expect("the VOLUME row");
    row[4][m.settings.ix[pos] as usize].as_f64().expect("a volume") as f32
}

/// `(max 1 (round (* fade +au-rate+)))`: STOP-LOOP's fade in frames.
fn fade_frames(fade: f32) -> i32 {
    round_f32(fade * AU_RATE as f32).max(1) as i32
}

impl Player {
    /// The play API over the noise stream RNG as the bank left it, before the boot.
    pub fn new(rng: AuRng) -> Player {
        Player { rng, ok: false, music: -1, music_key: None, hums: [-1; 2] }
    }

    /// port: app.lisp's startup after the last sound (AUDIO-INIT-END: `*au-ok*`), then START-GAME's ONEHAND-INIT APPLY-SETTINGS:
    /// the master volume MASTER (`settings_volume`).
    pub fn boot(&mut self, mx: &mut Mixer, master: f32) {
        self.ok = true;
        self.set_master_volume(mx, master);
    }

    /// port: PLAY-SFX — KEY once: the voice id, or -1 (an unknown key / no bank, and then no call and no draw).
    pub fn play_sfx(&mut self, mx: &mut Mixer, key: &str, gain: f32, pitch: f32, pan: f32) -> i32 {
        self.sfx(mx, key, gain, pitch, pan, true)
    }
    /// PLAY-SFX with its pitch jitter (±5%, a draw from the stream) only when JITTER: a combo hit on the ladder plays its pitch exact
    /// and draws nothing (DUEL_HITFEEL HF6 round 2: the ladder is the variation).
    fn sfx(&mut self, mx: &mut Mixer, key: &str, gain: f32, pitch: f32, pan: f32, jitter: bool) -> i32 {
        match slot(key).filter(|_| self.ok) {
            Some(i) => {
                let p = if jitter { pitch * (1.0 + 0.05 * self.rng.rnd()) } else { pitch };
                mx.play(i as i32, gain, pan, p, false, 0)
            }
            None => -1,
        }
    }

    /// port: PLAY-SFX-AT — KEY at (X _ Z) heard from EAR: gain falls off as 1/(1+d/8), pan follows the listener's right vector.
    /// JITTER: PLAY-SFX's pitch jitter (false: a laddered combo hit's exact pitch).
    #[allow(clippy::too_many_arguments)]
    pub fn play_sfx_at(&mut self, mx: &mut Mixer, key: &str, p: [f32; 3], e: Ear, gain: f32, pitch: f32, jitter: bool) -> i32 {
        let (dx, dz) = (p[0] - e[0], p[2] - e[1]);
        let d = hypot(dx, dz);
        let pan = if d < 0.01 { 0.0 } else { 0.8 * ((dx * f_cos(e[2]) - dz * f_sin(e[2])) / d) };
        self.sfx(mx, key, gain / (1.0 + d / 8.0), pitch, pan, jitter)
    }

    /// port: START-LOOP — KEY looped on the sfx bus: its id for STOP-LOOP.
    pub fn start_loop(&mut self, mx: &mut Mixer, key: &str, gain: f32) -> i32 {
        match slot(key).filter(|_| self.ok) {
            Some(i) => mx.play(i as i32, gain, 0.0, 1.0, true, 0),
            None => -1,
        }
    }

    /// port: STOP-LOOP — voice ID faded out over FADE seconds.
    pub fn stop_loop(&mut self, mx: &mut Mixer, id: i32, fade: f32) {
        mx.stop(id, fade_frames(fade));
    }

    /// port: SET-MASTER-VOLUME / SET-SFX-VOLUME / SET-MUSIC-VOLUME (0..2).
    pub fn set_master_volume(&mut self, mx: &mut Mixer, v: f32) {
        mx.set_volume(0, clamp(v, 0.0, 2.0));
    }
    pub fn set_sfx_volume(&mut self, mx: &mut Mixer, v: f32) {
        mx.set_volume(1, clamp(v, 0.0, 2.0));
    }
    pub fn set_music_volume(&mut self, mx: &mut Mixer, v: f32) {
        mx.set_volume(2, clamp(v, 0.0, 2.0));
    }

    /// port: MUSIC-PLAYING-P.
    pub fn music_playing_p(&self, mx: &Mixer) -> bool {
        mx.alive(self.music)
    }

    /// port: MUSIC-PLAY — loop KEY on the music bus; nothing while music plays.
    pub fn music_play(&mut self, mx: &mut Mixer, key: &str) -> i32 {
        if let Some(i) = slot(key).filter(|_| self.ok)
            && !self.music_playing_p(mx)
        {
            self.music = mx.play(i as i32, 1.0, 0.0, 1.0, true, 1);
        }
        self.music
    }

    /// port: MUSIC-STOP over FADE seconds.
    pub fn music_stop(&mut self, mx: &mut Mixer, fade: f32) {
        self.stop_loop(mx, self.music, fade);
        self.music = -1;
    }

    /// The frame's sound requests, in order (the page's player, once a frame after the draw; `duel-tools draw`'s too).
    pub fn drain(&mut self, mx: &mut Mixer, sounds: &[SoundReq]) {
        for r in sounds {
            match *r {
                SoundReq::At { key, p, ear, gain, pitch, jitter } => {
                    self.play_sfx_at(mx, key, p, ear, gain, pitch, jitter);
                }
                SoundReq::Play { key, gain, pitch } => {
                    self.play_sfx(mx, key, gain, pitch, 0.0);
                }
                SoundReq::HumStart { side, gain } => self.hums[side] = self.start_loop(mx, "breaker-hum", gain),
                SoundReq::HumStop { side } => {
                    // port: feedback.lisp STOP-HUM
                    if self.hums[side] >= 0 {
                        self.stop_loop(mx, self.hums[side], 0.1);
                        self.hums[side] = -1;
                    }
                }
                SoundReq::Silence => {
                    // port: cinema.lisp SILENCE's volumes
                    self.set_music_volume(mx, 0.055);
                    self.set_sfx_volume(mx, 0.0);
                }
                SoundReq::SilenceEnd => {
                    self.set_music_volume(mx, 0.55);
                    self.set_sfx_volume(mx, 1.0);
                }
                SoundReq::Music { key, fade } => {
                    // port: flow.lisp PLAY-MUSIC
                    if !(self.music_key == Some(key) && self.music_playing_p(mx)) {
                        self.music_stop(mx, fade);
                        self.music_play(mx, key);
                        self.music_key = Some(key);
                    }
                }
                SoundReq::MusicStop { fade } => {
                    // port: flow.lisp GO-RESULTS' (music-stop 1.0) (setf *music* nil)
                    self.music_stop(mx, fade);
                    self.music_key = None;
                }
                SoundReq::Volume(v) => self.set_master_volume(mx, v),
                SoundReq::Duck { gain, lp_hz, hold, rel } => mx.duck(super::duck::Duck::new(gain, lp_hz, hold, rel)),
            }
        }
    }
}
