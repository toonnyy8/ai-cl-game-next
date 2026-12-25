//! HF7 (DUEL_HITFEEL §3): the music's pre-duck before each Kikon cinematic's finishing strike. The strike frame is the first frame
//! whose look forms play `konpaku-shatter` (every finisher's Konpaku shatter); `duel_look::cine::finish::finish_frame` keeps those
//! frames as a table (the looks run frame by frame, so the 0.25 s before cannot be seen coming); this test plays every kit cinematic
//! and checks the table against what the scripts do.
use duel_look::SoundReq;
use duel_look::{draw_frame, FrameOut, Scene, SceneInputs};
use duel_sim::cine::CineName;
use duel_sim::components::{Character, Flow};
use duel_sim::cpu::Search;
use duel_sim::flow::{self, NoInput};
use duel_sim::state::{Match, Mode};

fn data() -> &'static duel_data::Data {
    static D: std::sync::OnceLock<&'static duel_data::Data> = std::sync::OnceLock::new();
    D.get_or_init(|| Box::leak(Box::new(duel_data::Data::embedded())))
}

fn inputs() -> SceneInputs {
    SceneInputs { width: 640, height: 360, density: 1.0, msaa: 1, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 }
}

fn frame(sc: &mut Scene, m: &mut Match, s: &mut Search, out: &mut FrameOut) {
    assert!(flow::frame(m, s, &mut NoInput, sc, 1.0 / 60.0), "{:?}", m.fatal);
    draw_frame(sc, m, 1.0 / 60.0, out);
    flow::frame_end(m, s);
}

/// CINE played by ATT's kit against Kenpachi: (the first frame playing `konpaku-shatter`, the frames whose silence beat runs after
/// their look forms, the frames whose look forms asked for the pre-duck).
fn play(att: Character, cine: CineName) -> (Option<i64>, Vec<i64>, Vec<i64>) {
    let (mut sc, mut m, mut s, mut out) = (Scene::new(data(), inputs()), Match::new(data()), Search::new(), FrameOut::default());
    m.rulings.slow_getsuga = true; // (the page's lengths of Ichigo's two Getsuga Kikons)
    flow::go_title(&mut m);
    (m.picks, m.mode, m.match_seed, m.skip_cines) = ([att, Character::Kenpachi], Mode::VsCpu, 1, true);
    flow::start_match(&mut m, &mut s);
    for _ in 0..10 {
        frame(&mut sc, &mut m, &mut s, &mut out);
    }
    assert_eq!(m.flow, Flow::Battle);
    m.skip_cines = false;
    let (a, v) = (m.p1, m.p2);
    duel_sim::cine::start_cine(&mut m, cine, a, v, None);
    let (mut strike, mut silent, mut ducks) = (None, vec![], vec![]);
    while let Some(cf) = m.cine.as_ref().map(|c| c.cf) {
        frame(&mut sc, &mut m, &mut s, &mut out);
        let cf = m.cine.as_ref().map_or(cf + 1, |c| c.cf);
        if strike.is_none() && sc.sounds.iter().any(|r| matches!(r, SoundReq::At { key: "konpaku-shatter", .. } | SoundReq::Play { key: "konpaku-shatter", .. })) {
            strike = Some(cf);
        }
        if sc.draw.screen_fx[2] > 0.0 {
            silent.push(cf);
        }
        if sc.sounds.iter().any(|r| matches!(r, SoundReq::Duck { lp_hz, .. } if *lp_hz == 0.0)) {
            ducks.push(cf);
        }
    }
    (strike, silent, ducks)
}

#[test]
fn finish_frames_match_the_scripts() {
    use duel_sim::hisagi::cine::HsCine;
    use duel_sim::ichigo::cine::IcCine;
    use duel_sim::ken::cine::KenCine;
    use duel_sim::yama::cine::YaCine;
    let pre = duel_look::audio::duck::DuckKnobs::new(data()).pre_frames();
    // every kit cinematic but the debug previews (Ichigo's flame / clip / pose) and Hisagi's held stills
    let mut cines: Vec<(Character, CineName)> = vec![(Character::Kenpachi, CineName::SoulBreak)];
    use KenCine as K;
    for k in [K::Nozarashi, K::Bankai, K::KrKikon, K::ZhKikon, K::ZKikon1, K::ZKikon2, K::ZKikon3, K::SKikon1, K::SKikon2] {
        cines.push((Character::Kenpachi, CineName::Ken(k)));
    }
    use IcCine as I;
    for k in [I::Kikon, I::KessaKikon, I::KessaGetsuga, I::HeavyKikon, I::RushKikon, I::ChainKikon, I::Kessa, I::Haste] {
        cines.push((Character::Ichigo, CineName::Ichigo(k)));
    }
    use HsCine as H;
    for k in [H::Awaken, H::Kare, H::Kosa, H::Koshu, H::Kubikake, H::Raiden, H::Kari, H::KagiGari, H::KusariAme] {
        cines.push((Character::Hisagi, CineName::Hisagi(k)));
    }
    use YaCine as Y;
    for k in [Y::Shiranui, Y::Ennetsu, Y::Nadegiri, Y::Tenchi, Y::Bankai, Y::Higashi, Y::Nishi, Y::Minami] {
        cines.push((Character::Yamamoto, CineName::Yama(k)));
    }
    for k in [duel_sim::rukia::cine::RuCine::Hakka, duel_sim::rukia::cine::RuCine::Zero] {
        cines.push((Character::Rukia, CineName::Rukia(k)));
    }
    cines.push((Character::Barro, CineName::Barro(duel_sim::barro::cine::LbCine::Jilliel)));
    let (mut report, mut bad) = (String::new(), false);
    for (att, c) in cines {
        let (strike, silent, ducks) = play(att, c);
        // the pre-duck is skipped where the cinematic's silence already covers the window before the strike
        let want = strike.filter(|&f| !(f - pre..f).all(|cf| silent.contains(&cf)));
        // every Kikon cinematic has its strike (the awakenings and the form changes have none)
        let form = matches!(c, CineName::Ken(K::Nozarashi | K::Bankai) | CineName::Ichigo(I::Kessa) | CineName::Hisagi(H::Awaken) | CineName::Yama(Y::Bankai) | CineName::Rukia(_) | CineName::Barro(_));
        assert_eq!(strike.is_none(), form, "{c:?}: strike {strike:?}");
        let ok = duel_look::cine::finish::finish_frame(c) == want && ducks == want.map(|f| vec![f - pre]).unwrap_or_default();
        report += &format!("{c:?}: strike {strike:?}, want {want:?}, table {:?}, ducks {ducks:?}{}\n", duel_look::cine::finish::finish_frame(c), if ok { "" } else { "  <- WRONG" });
        bad |= !ok;
    }
    eprintln!("{report}");
    assert!(!bad, "the table disagrees with the scripts");
}

/// The Scene as the sink, with each step's hits noted first (side hit, damage) before the Scene reads them.
struct Spy<'a, 'd> {
    sc: &'a mut Scene<'d>,
    hits: Vec<(usize, i64)>,
}
impl duel_sim::look::CineLook for Spy<'_, '_> {
    fn forms(&mut self, m: &mut Match, name: CineName, cf: i64, a: duel_sim::ecs::Entity, v: duel_sim::ecs::Entity, step: bool) {
        self.sc.forms(m, name, cf, a, v, step);
    }
}
impl duel_sim::look::LookSink for Spy<'_, '_> {
    fn step(&mut self, m: &mut Match) {
        for ev in m.looks.events() {
            if let duel_sim::look::Event::Hit { def, dmg, .. } = *ev {
                self.hits.push((m.fighter.get(def).unwrap().side as usize, dmg));
            }
        }
        self.sc.step(m);
    }
    fn frame_begin(&mut self, m: &mut Match, rdt: f32) {
        self.sc.frame_begin(m, rdt);
    }
    fn flow_sync(&mut self, m: &Match) {
        self.sc.flow_sync(m);
    }
    fn ui_commands(&mut self, m: &Match, out: &mut duel_sim::screens::UiCmds) {
        self.sc.ui_commands(m, out);
    }
    fn frame(&mut self, m: &mut Match) {
        self.sc.frame(m);
    }
}

/// A match of MODE (Ichigo vs Kenpachi, HARD), P1 idle (NoInput: a human in VS CPU who presses nothing; a CPU in CPU vs CPU), the
/// CPUs playing, for FRAMES frames; at each SCRIPT frame a hit (victim side, damage) is emitted as the sim's `Hit` event (the scripted
/// hits: a CPU's 60+ hits on the idle human are rare). Each frame's hits and its hit ducks (the `Duck` requests with the low-pass)
/// are logged; returns the log and (hits of 60+ on a human, on a CPU, frames whose ducks equal their 60+ human hits).
fn hit_scene(mode: Mode, frames: usize, script: &[(usize, usize, i64)]) -> (Vec<String>, [usize; 3]) {
    let (mut sc, mut m, mut s, mut out) = (Scene::new(data(), inputs()), Match::new(data()), Search::new(), FrameOut::default());
    flow::go_title(&mut m);
    (m.picks, m.mode, m.match_seed, m.skip_cines) = ([Character::Ichigo, Character::Kenpachi], mode, 7, true);
    m.difficulty = duel_sim::components::Difficulty::Hard;
    flow::start_match(&mut m, &mut s);
    let (mut log, mut n) = (vec![], [0; 3]);
    for f in 0..frames {
        for &(_, side, dmg) in script.iter().filter(|x| x.0 == f) {
            let (att, def) = if side == 0 { (m.p2, m.p1) } else { (m.p1, m.p2) };
            let p = duel_sim::fighter::pos_of(&m, def);
            m.emit(duel_sim::look::Event::Hit { att, def, x: p[0], y: 1.0, z: p[2], hs: 8, counter: false, dmg, kind: "heavy" });
        }
        let mut spy = Spy { sc: &mut sc, hits: vec![] };
        assert!(flow::frame(&mut m, &mut s, &mut NoInput, &mut spy, 1.0 / 60.0), "{:?}", m.fatal);
        let hits = std::mem::take(&mut spy.hits);
        draw_frame(&mut sc, &mut m, 1.0 / 60.0, &mut out);
        flow::frame_end(&mut m, &mut s);
        let ducks = sc.sounds.iter().filter(|r| matches!(r, SoundReq::Duck { lp_hz, .. } if *lp_hz > 0.0)).count();
        let mut heavy_on_human = 0;
        for &(side, dmg) in &hits {
            let human = duel_sim::keys::human(&m, side);
            if dmg >= 60 {
                n[if human { 0 } else { 1 }] += 1;
                heavy_on_human += human as usize;
            }
            let scripted = if script.iter().any(|x| x.0 == f) { " (scripted)" } else { "" };
            log.push(format!("frame {f} hit P{} ({}) dmg {dmg}{scripted}", side + 1, if human { "human" } else { "cpu" }));
        }
        if ducks > 0 {
            log.push(format!("frame {f} duck x{ducks}"));
        }
        n[2] += (ducks == heavy_on_human) as usize;
    }
    (log, n)
}

/// HF7 (a): a playing CPU against an idle human, with scripted hits mixed in, ducks the music once per hit of 60 or more on the
/// human and never for a CPU victim or a lighter hit; CPU against CPU (no human) never ducks.
#[test]
fn hit_duck_fires_for_a_human_victim_only() {
    assert_eq!(duel_look::audio::duck::DuckKnobs::new(data()).dmg, 60.0, "*HF-DUCK-DMG*: the 60 the script's 60 / 59 hits straddle");
    let script = [(1300, 0, 80), (1400, 1, 80), (1500, 0, 40), (1600, 0, 60), (1700, 1, 150), (1800, 0, 59)];
    let (log, [h, c, ok]) = hit_scene(Mode::VsCpu, 1900, &script);
    eprintln!("VS CPU (P1 human, idle):\n{}", log.join("\n"));
    let ducks = log.iter().filter(|l| l.contains("duck")).count();
    assert!(h >= 2 && c >= 2, "{log:?}");
    assert_eq!((ok, ducks), (1900, h), "a duck on exactly the frames of the human's 60+ hits");
    let (log, [h, c, ok]) = hit_scene(Mode::CpuCpu, 3600, &[(1300, 0, 80), (1400, 1, 80)]);
    eprintln!("CPU vs CPU:\n{}", log.join("\n"));
    assert!(c >= 2, "{log:?}");
    assert_eq!((h, ok), (0, 3600), "no duck for a CPU victim");
    assert!(!log.iter().any(|l| l.contains("duck")));
}

/// The evidence render (run by hand: `cargo test --release -p duel-look --test duck render_wav -- --ignored --nocapture`): the
/// battle music through the page's player and mixer for 4.5 s, the page's way (each 1/60 s frame's requests drained, then 800 frames
/// mixed in AU_CHUNK chunks), with HF7's hit duck at 1.0 s and the pre-duck at 3.0 s (a strike at 3.25 s); written as `build/hf-duck/duck.wav` and
/// `build/hf-duck/base.wav` (no duck), with the RMS of each 20 ms window printed side by side.
#[test]
#[ignore]
fn render_wav() {
    use duel_look::audio::{AuRng, Bank, Mixer, Player};
    let k = duel_look::audio::duck::DuckKnobs::new(data());
    let render = |ducks: bool| {
        let (mut bank, mut r, mut mx) = (Bank::default(), AuRng::default(), Mixer::default());
        while let Some((i, b)) = bank.step(&mut r) {
            mx.load(i, b);
        }
        let mut pl = Player::new(r);
        pl.boot(&mut mx, 1.0);
        let mut pcm = vec![0.0f32; 2 * 48000 * 9 / 2];
        let mut buf = vec![0.0f32; 2 * 800];
        for f in 0..270 {
            let mut req = vec![];
            if f == 0 {
                req.push(SoundReq::Music { key: "music", fade: 0.2 });
            }
            if ducks && f == 60 {
                req.push(SoundReq::Duck { gain: k.gain, lp_hz: k.lp_hz, hold: k.hold, rel: k.rel });
            }
            if ducks && f == 180 {
                req.push(SoundReq::Duck { gain: k.pre_gain, lp_hz: 0.0, hold: k.pre_secs, rel: k.rel });
            }
            pl.drain(&mut mx, &req);
            mx.fill(&mut buf, 800);
            pcm[2 * 800 * f..2 * 800 * (f + 1)].copy_from_slice(&buf);
        }
        pcm
    };
    let (base, duck) = (render(false), render(true));
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../build/hf-duck");
    std::fs::create_dir_all(&dir).unwrap();
    for (name, pcm) in [("base.wav", &base), ("duck.wav", &duck)] {
        // a 16-bit stereo PCM WAV header
        let mut w: Vec<u8> = Vec::new();
        let n = pcm.len() as u32 * 2;
        w.extend_from_slice(b"RIFF");
        w.extend_from_slice(&(36 + n).to_le_bytes());
        w.extend_from_slice(b"WAVEfmt ");
        w.extend_from_slice(&16u32.to_le_bytes());
        w.extend_from_slice(&[1, 0, 2, 0]); // PCM, 2 channels
        w.extend_from_slice(&48000u32.to_le_bytes());
        w.extend_from_slice(&(48000u32 * 4).to_le_bytes());
        w.extend_from_slice(&[4, 0, 16, 0]); // block align 4, 16 bits
        w.extend_from_slice(b"data");
        w.extend_from_slice(&n.to_le_bytes());
        for x in pcm.iter() {
            w.extend_from_slice(&((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
        }
        std::fs::write(dir.join(name), w).unwrap();
    }
    let rms = |v: &[f32]| (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt();
    let mut table = String::from("t (s)   base RMS  duck RMS  ratio\n");
    for wi in 0..225 {
        let r = 2 * 960 * wi..2 * 960 * (wi + 1);
        let (b, d) = (rms(&base[r.clone()]), rms(&duck[r]));
        let t = wi as f32 * 0.02;
        table += &format!("{t:5.2}  {b:8.4}  {d:8.4}  {:5.2} {}\n", d / b.max(1e-9), "#".repeat((40.0 * d / b.max(1e-9)) as usize));
    }
    std::fs::write(dir.join("rms.txt"), &table).unwrap();
    eprintln!("{table}");
    // the dips: 1.0-1.2 s and 3.0-3.25 s; back by 1.4 s (the release's 0.15 s and a window)
    let ratio = |t0: f32, t1: f32| {
        let r = 2 * (t0 * 48000.0) as usize..2 * (t1 * 48000.0) as usize;
        rms(&duck[r.clone()]) / rms(&base[r])
    };
    assert!(ratio(1.0, 1.2) < 0.5 && ratio(3.0, 3.25) < 0.35, "{} {}", ratio(1.0, 1.2), ratio(3.0, 3.25));
    assert!(ratio(0.0, 0.95) == 1.0 && (ratio(1.4, 2.7) - 1.0).abs() < 1e-3, "{} {}", ratio(0.0, 0.95), ratio(1.4, 2.7));
}
