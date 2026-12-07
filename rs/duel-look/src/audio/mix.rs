//! port: engine/c/audio.c — the mixer: up to 32 voices over 128 sample slots, mixed by the page's audio callback (`au_mix` in
//! `AU_CHUNK` chunks). The C's float / double order is kept: positions and steps are doubles, everything else single. No allocation
//! once the slots are loaded (`load` moves a sound in; `mix` writes into the caller's buffer).

/// `AU_RATE`.
pub const AU_RATE: u32 = 48000;
/// `AU_NV`: voices.
pub const AU_NV: usize = 32;
/// `AU_NS`: sample slots (`+au-slots+`).
pub const AU_NS: usize = 128;
/// `AU_CHUNK`: au_cb's mix chunk (frames).
pub const AU_CHUNK: usize = 256;

/// `au_voice`. `slot` stands for the C's `d` pointer (None: free).
#[derive(Clone, Copy, Default)]
struct Voice {
    slot: Option<usize>,
    n: i32,
    looped: bool,
    bus: usize,
    id: i32,
    pos: f64,
    step: f64,
    g: f32,
    gl: f32,
    gr: f32,
    amp: f32,
    rel: f32,
    /// HF7: a music voice's one-pole low-pass state (NaN: start from the next sample).
    lp: f32,
}

/// A playing voice, read-only (`Mixer::voices`): its id, play position and step (samples), its sound's length, looped, fading out.
#[derive(Clone, Copy, Debug)]
pub struct VoiceView {
    pub id: i32,
    pub pos: f64,
    pub step: f64,
    pub n: i32,
    pub looped: bool,
    pub fading: bool,
}

/// One recorded mixer call, as the shell key's `.au` stream (stubs-draw.c: op 1-5; `play`'s returned id included).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Call {
    Play { slot: i32, gain: f32, pan: f32, pitch: f32, looped: i32, bus: i32, id: i32 },
    Stop { id: i32, fade: i32 },
    Gain { id: i32, g: f32 },
    Volume { bus: i32, v: f32 },
    Load { slot: i32, n: i32 },
}

/// audio.c's state.
pub struct Mixer {
    snd: Vec<Vec<f32>>,
    v: [Voice; AU_NV],
    /// `au_vol`: master, sfx bus, music bus.
    vol: [f32; 3],
    lim: f32,
    peak: f32,
    serial: u32,
    /// `au_frames`: frames mixed so far (the page's `perf:` line).
    pub frames: u32,
    /// HF7: the music's duck (`duck.rs`; idle by default, and then the mix is the port's bit for bit). Not a recorded call: the key's
    /// streams never had it.
    pub duck: super::duck::Duck,
    /// The calls made, when recording (the key comparison's; None on the page: nothing is kept).
    pub calls: Option<Vec<Call>>,
}

impl Default for Mixer {
    fn default() -> Mixer {
        Mixer {
            snd: vec![Vec::new(); AU_NS],
            v: [Voice::default(); AU_NV],
            vol: [1.0, 1.0, 0.55],
            lim: 1.0,
            peak: 0.0,
            serial: 0,
            frames: 0,
            duck: Default::default(),
            calls: None,
        }
    }
}

impl Mixer {
    fn rec(&mut self, c: Call) {
        if let Some(v) = self.calls.as_mut() {
            v.push(c);
        }
    }

    /// port: au_load — SAMPLES into slot S (moved, not copied).
    pub fn load(&mut self, s: usize, samples: Vec<f32>) {
        self.rec(Call::Load { slot: s as i32, n: samples.len() as i32 });
        if s < AU_NS {
            self.snd[s] = samples;
        }
    }

    /// port: au_mix — FRAMES stereo frames (interleaved L R) into OUT, then the master gain and the peak limiter.
    pub fn mix(&mut self, out: &mut [f32], frames: usize) {
        let out = &mut out[..2 * frames];
        out.fill(0.0);
        let duck = self.duck;
        for v in self.v.iter_mut() {
            let Some(s) = v.slot else { continue };
            let d = &self.snd[s];
            let (mut pos, step, n) = (v.pos, v.step, v.n);
            let mut live = true;
            let gl = v.gl * self.vol[1 + v.bus];
            let gr = v.gr * self.vol[1 + v.bus];
            let ducked = v.bus == 1 && duck.active();
            for (i, o) in out.as_chunks_mut::<2>().0.iter_mut().enumerate() {
                if pos >= n as f64 {
                    if !v.looped {
                        live = false;
                        break;
                    }
                    pos -= n as f64;
                    if pos >= n as f64 {
                        pos = 0.0;
                    }
                }
                let p = pos as i32;
                let fr = (pos - p as f64) as f32;
                let a = d[p as usize];
                let b = if p + 1 < n { d[p as usize + 1] } else if v.looped { d[0] } else { 0.0 };
                let mut x = a + (b - a) * fr;
                if v.rel > 0.0 {
                    v.amp -= v.rel;
                    if v.amp <= 0.0 {
                        live = false;
                        break;
                    }
                    x *= v.amp;
                }
                if ducked {
                    let (g, wet) = duck.at(duck.t.saturating_add(i as u32));
                    if v.lp.is_nan() {
                        v.lp = x;
                    }
                    v.lp += duck.a * (x - v.lp);
                    x = (x + wet * (v.lp - x)) * g;
                }
                o[0] += x * gl;
                o[1] += x * gr;
                pos += step;
            }
            v.pos = pos;
            if !live {
                v.slot = None;
            }
        }
        if duck.active() {
            self.duck.t = duck.t.saturating_add(frames as u32);
        }
        // master gain + peak limiter: instant attack to 0.9, ~100 ms release
        for o in out.as_chunks_mut::<2>().0 {
            let (l, r) = (o[0] * self.vol[0], o[1] * self.vol[0]);
            let pk = l.abs().max(r.abs()) * self.lim;
            if pk > 0.9 {
                self.lim *= 0.9 / pk;
            } else {
                self.lim += (1.0 - self.lim) * 0.0002;
            }
            o[0] = l * self.lim;
            o[1] = r * self.lim;
            self.peak = self.peak.max(pk.min(0.9));
        }
        self.frames = self.frames.wrapping_add(frames as u32);
    }

    /// port: au_cb — FRAMES into OUT in `AU_CHUNK` chunks (the page's callback, and the key's audio rule).
    pub fn fill(&mut self, out: &mut [f32], frames: usize) {
        let mut done = 0;
        while done < frames {
            let f = (frames - done).min(AU_CHUNK);
            self.mix(&mut out[2 * done..2 * (done + f)], f);
            done += f;
        }
    }

    /// port: au_play — sound slot S once (or looped) on BUS: a free voice, else the quietest / most finished one-shot. The voice id,
    /// or -1.
    pub fn play(&mut self, s: i32, gain: f32, pan: f32, pitch: f32, looped: bool, bus: usize) -> i32 {
        let id = self.play_voice(s, gain, pan, pitch, looped, bus);
        self.rec(Call::Play { slot: s, gain, pan, pitch, looped: looped as i32, bus: bus as i32, id });
        id
    }
    fn play_voice(&mut self, s: i32, gain: f32, pan: f32, pitch: f32, looped: bool, bus: usize) -> i32 {
        if s < 0 || s as usize >= AU_NS || self.snd[s as usize].is_empty() || gain <= 0.0 {
            return -1;
        }
        let (mut best, mut bs) = (None, 1e30f32);
        for (k, v) in self.v.iter().enumerate() {
            if v.slot.is_none() {
                best = Some(k);
                break;
            }
            if v.looped {
                continue;
            }
            let sc = v.g * v.amp * (1.0 - v.pos / v.n as f64) as f32;
            if sc < bs {
                (bs, best) = (sc, Some(k));
            }
        }
        let Some(k) = best else { return -1 };
        let pan = pan.clamp(-1.0, 1.0);
        self.serial = self.serial.wrapping_add(1);
        let v = &mut self.v[k];
        *v = Voice {
            slot: Some(s as usize),
            n: self.snd[s as usize].len() as i32,
            looped,
            bus,
            id: (((self.serial & 0xFFFFF) << 5) | k as u32) as i32,
            pos: 0.0,
            step: pitch.clamp(0.05, 8.0) as f64,
            g: gain,
            gl: gain * if pan > 0.0 { 1.0 - pan } else { 1.0 },
            gr: gain * if pan < 0.0 { 1.0 + pan } else { 1.0 },
            amp: 1.0,
            rel: 0.0,
            lp: f32::NAN,
        };
        v.id
    }

    /// port: au_stop — voice ID faded out over FADE frames.
    pub fn stop(&mut self, id: i32, fade: i32) {
        self.rec(Call::Stop { id, fade });
        if self.alive(id) {
            self.v[(id & 31) as usize].rel = 1.0 / fade.max(1) as f32;
        }
    }

    /// port: au_alive.
    pub fn alive(&self, id: i32) -> bool {
        id >= 0 && {
            let v = &self.v[(id & 31) as usize];
            v.slot.is_some() && v.id == id
        }
    }

    /// port: au_gain — a running (centre-panned) voice re-gained.
    pub fn gain(&mut self, id: i32, g: f32) {
        self.rec(Call::Gain { id, g });
        if self.alive(id) {
            let v = &mut self.v[(id & 31) as usize];
            (v.g, v.gl, v.gr) = (g, g, g);
        }
    }

    /// HF7: duck the music (`duck.rs`), unless the running duck holds it lower now. The new duck ramps from where the music is; the
    /// music voices' filters carry on when the running duck filters, else start afresh.
    pub fn duck(&mut self, d: super::duck::Duck) {
        if d.gain <= self.duck.gain_now() {
            let keep;
            (self.duck, keep) = self.duck.handover(d);
            if !keep {
                for v in self.v.iter_mut() {
                    v.lp = f32::NAN;
                }
            }
        }
    }

    /// port: au_active — voices playing.
    pub fn active(&self) -> usize {
        self.v.iter().filter(|v| v.slot.is_some()).count()
    }

    /// port: au_set_volume — BUS 0 master, 1 sfx, 2 music.
    pub fn set_volume(&mut self, bus: usize, v: f32) {
        self.rec(Call::Volume { bus: bus as i32, v });
        if bus < 3 {
            self.vol[bus] = v;
        }
    }

    /// port: au_take_peak — the output's peak since the last call.
    pub fn take_peak(&mut self) -> f32 {
        std::mem::take(&mut self.peak)
    }

    /// Each playing voice as the tests read it (a voice that should have ended is gone; one still playing is where its age puts it).
    pub fn voices(&self) -> impl Iterator<Item = VoiceView> + '_ {
        self.v.iter().filter(|v| v.slot.is_some()).map(|v| VoiceView { id: v.id, pos: v.pos, step: v.step, n: v.n, looped: v.looped, fading: v.rel > 0.0 })
    }
}
