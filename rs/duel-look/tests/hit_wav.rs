//! DUEL_HITFEEL HF5 / HF6 for the ear: the hit sounds rendered through the page's mixer into WAVs (build/hf-audio/, git-ignored).
//! `cargo test -p duel-look --release --test hit_wav -- --ignored`.
use duel_look::audio::bank::slot;
use duel_look::audio::hit::{blade, ladder_pitch, thud};
use duel_look::audio::{AuRng, Bank, Mixer, Player};

const RATE: usize = 48000;

/// The page's mixer and player after the bank (the player's PLAY-SFX jitters each pitch by up to ±5%, as the page does).
fn mixer() -> (Mixer, Player) {
    let (mut bank, mut r, mut mx) = (Bank::default(), AuRng::default(), Mixer::default());
    while let Some((i, b)) = bank.step(&mut r) {
        mx.load(i, b);
    }
    let mut pl = Player::new(r);
    pl.boot(&mut mx, 1.0);
    (mx, pl)
}

/// (time s, key, gain, pitch) plays, rendered for SECS; JITTER: through PLAY-SFX (the page's play), else the exact pitch.
fn render_with(plays: &[(f32, &str, f32, f32)], secs: f32, jitter: bool) -> Vec<f32> {
    let (mut mx, mut pl) = mixer();
    let n = (secs * RATE as f32) as usize;
    let mut out = vec![0.0f32; 2 * n];
    let mut done = 0;
    while done < n {
        for &(t, key, gain, pitch) in plays {
            if (t * RATE as f32) as usize / 256 == done / 256 {
                if jitter {
                    // (the page's play: SHOW-HIT's blade on the ladder exact from the 2nd hit, everything else jittered)
                    let exact = key == "cut" && pitch != 1.0;
                    pl.play_sfx_at(&mut mx, key, [0.0; 3], [0.0; 3], gain, pitch, !exact);
                } else {
                    mx.play(slot(key).unwrap() as i32, gain, 0.0, pitch, false, 0);
                }
            }
        }
        let f = (n - done).min(256);
        mx.fill(&mut out[2 * done..2 * (done + f)], f);
        done += f;
    }
    out
}

fn render(plays: &[(f32, &str, f32, f32)], secs: f32) -> Vec<f32> {
    render_with(plays, secs, false)
}

fn wav(name: &str, s: &[f32]) {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../build/hf-audio");
    std::fs::create_dir_all(dir).unwrap();
    let data: Vec<u8> = s.iter().flat_map(|&x| ((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()).collect();
    let mut b = Vec::with_capacity(44 + data.len());
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    for v in [16u32, 1 | (2 << 16), RATE as u32, RATE as u32 * 4, 4 | (16 << 16)] {
        b.extend_from_slice(&v.to_le_bytes());
    }
    b.extend_from_slice(b"data");
    b.extend_from_slice(&(data.len() as u32).to_le_bytes());
    b.extend_from_slice(&data);
    std::fs::write(format!("{dir}/{name}.wav"), b).unwrap();
}

/// Before (the blade alone) and after (the blade + its thud) for a light and a heavy hit, then a 6-hit combo on the ladder, exact and
/// with the page's PLAY-SFX pitch jitter.
#[test]
#[ignore]
fn hit_wavs() {
    for (name, kind) in [("light", "quick"), ("heavy", "heavy")] {
        let (b, g) = blade(kind);
        let (t, tg) = thud(kind, false);
        wav(&format!("{name}-before"), &render(&[(0.0, b, g, 1.0)], 0.8));
        wav(&format!("{name}-after"), &render(&[(0.0, b, g, 1.0), (0.0, t, tg, 1.0)], 0.8));
    }
    let mut plays = Vec::new();
    for h in 1..=6 {
        let at = 0.2 * (h - 1) as f32;
        plays.push((at, "cut", 0.8, ladder_pitch(h)));
        plays.push((at, "thud-l", 0.7, 1.0));
    }
    wav("combo6-ladder", &render(&plays, 1.8));
    wav("combo6-ladder-page-jitter", &render_with(&plays, 1.8, true));
}
