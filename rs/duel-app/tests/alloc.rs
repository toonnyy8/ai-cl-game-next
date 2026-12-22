//! 0 allocations per drawn frame on the CPU half of the page's path (M3a Task 9): the driver's frame (`Game::frame`: the commands
//! due, the loop's three calls) and the render world's CPU copy (`render::copy_frame`: the draw records into the reserved mirror,
//! the streams' counts, the paint stream's since M3b Task 4),
//! counted by a global allocator over a CPU fight (debug 2005) after its command frame. Not counted (they need a GPU device):
//! `extract_frame`'s `write_buffer` calls (wgpu's staging), `duel_frame` (its pass objects and the swapchain view's `create_view`), and
//! `count_frames`' work-done callback box (M3A_NOTES §9).
use duel_app::game::Game;
use duel_app::render::{copy_frame, Mirror};
use duel_data::Data;
use duel_look::{FrameOut, SceneInputs};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! { static N: Cell<u64> = const { Cell::new(0) }; }
struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = N.try_with(|n| n.set(n.get() + 1));
        unsafe { System.alloc(l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, size: usize) -> *mut u8 {
        let _ = N.try_with(|n| n.set(n.get() + 1));
        unsafe { System.realloc(p, l, size) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Counting = Counting;
fn count() -> u64 {
    N.with(Cell::get)
}

#[test]
fn page_cpu_half_allocates_nothing() {
    let data: &'static Data = Box::leak(Box::new(Data::embedded()));
    let inputs = SceneInputs { width: 640, height: 360, density: 1.0, msaa: 4, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 };
    let mut g = Game::new(data, inputs);
    let mut out = FrameOut::default();
    let mut mir = Mirror::default();
    g.queue_cmd(2005);
    let (mut n, mut frames, mut hud) = (0u64, 0u64, 0u64);
    for f in 1..=3600 {
        let a0 = count();
        assert!(g.frame(&mut out, duel_sim::flow::raw_dt(f)), "stopped: {:?}", g.stopped);
        copy_frame(&out, &mut mir);
        if f > 1 {
            n += count() - a0;
            frames += 1;
            hud += !out.hb.is_empty() as u64;
        }
    }
    println!("page frames: {n} allocations in {frames} frames after the command frame ({hud} with the paint stream)");
    assert!(g.m.match_tick > 0, "the fight ran");
    assert!(hud > 0, "the copy counted the paint stream (M3b Task 4)");
    assert_eq!(n, 0);
}

/// M3b Task 6: the sound path. A CPU fight's frames (debug 2005, the title's music then the fight's) with the bank loaded: each frame's
/// requests played (`Game::play_sounds`: PLAY-SFX's jitter, the positional gain and pan, the steals, the music's switch) and the
/// page's audio callback (`bridge::audio_fill`, 2048 frames, au_cb's 256-frame chunks) on the page's mixer, allocate nothing; HF7's
/// music duck every 10 s included.
#[test]
fn sound_path_allocates_nothing() {
    use duel_app::bridge::{audio_fill, with_mixer, AUDIO_FRAMES};
    let data: &'static Data = Box::leak(Box::new(Data::embedded()));
    let inputs = SceneInputs { width: 640, height: 360, density: 1.0, msaa: 4, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 };
    let mut g = Game::new(data, inputs);
    while !with_mixer(|mx| g.audio_step(mx)) {} // (startup: the 53 sounds, one a step)
    let mut out = FrameOut::default();
    g.queue_cmd(2005);
    let (mut n, mut frames, mut owed) = (0u64, 0u64, 0usize);
    for f in 1..=3600 {
        assert!(g.frame(&mut out, duel_sim::flow::raw_dt(f)), "stopped: {:?}", g.stopped);
        let a0 = count();
        if f % 600 == 0 {
            // HF7: a hit duck through the player, mixed through the low-pass (the request is pushed in the reserved vector)
            g.sc.sounds.push(duel_look::SoundReq::Duck { gain: 0.5, lp_hz: 600.0, hold: 0.2, rel: 0.15 });
        }
        with_mixer(|mx| g.play_sounds(mx));
        owed += 800;
        while owed >= AUDIO_FRAMES {
            assert!(!audio_fill(AUDIO_FRAMES as u32).is_null());
            owed -= AUDIO_FRAMES;
        }
        if f > 1 {
            n += count() - a0;
            frames += 1;
        }
    }
    let mixed = duel_app::bridge::frames_mixed();
    println!("sound path: {n} allocations in {frames} frames; {mixed} frames mixed");
    assert!(g.m.match_tick > 0 && mixed as usize >= 3500 * 800 / AUDIO_FRAMES * AUDIO_FRAMES, "the fight ran, the callback pulled");
    assert_eq!(n, 0);
}

/// M3a Task 10: the same over the page's dev shortcut's game, a VS CPU match (human Kenpachi on the keyboard vs a NORMAL Ichigo, whose
/// MCTS jobs roll out with the human's held keys read again: `Keyboard::rollout_read`), with the keyboard read (scripted key events
/// through `Game::key`, as main.rs's update, from the battle on: J and Space are CONFIRM-P too and would skip the intro) and the HUD
/// drawn. Counted from the frame after the first rollouts (`*mc-full-stats*`' rollouts > 2: they make the stand-in brain for the human,
/// `mcts::rollout_start`, and grow the scratch match's CPU slots, kept and reused from then on; START-MATCH's buffers are made before,
/// outside the battle) to frame 4800, an Esc pause and its resume included.
#[test]
fn page_vs_cpu_keys_allocate_nothing() {
    vs_cpu_keys(duel_app::game::Start::default());
}

/// The same fight against the one brain (cpu/one.rs: Yamamoto, HARD, a question's rollouts in every step).
#[test]
fn page_vs_one_brain_allocates_nothing() {
    use duel_sim::components::{Character, Difficulty};
    vs_cpu_keys(duel_app::game::Start { p2: Character::Yamamoto, cpu: Difficulty::Hard, ..Default::default() });
}

fn vs_cpu_keys(start: duel_app::game::Start) {
    use duel_sim::screens::sc;
    let data: &'static Data = Box::leak(Box::new(Data::embedded()));
    let inputs = SceneInputs { width: 640, height: 360, density: 1.0, msaa: 4, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 };
    let mut g = Game::new(data, inputs);
    g.start = Some(start);
    let mut out = FrameOut::default();
    let mut mir = Mirror::default();
    let (mut n, mut frames, mut warm) = (0u64, 0u64, None);
    let mut was: &[u16] = &[];
    let mut hud = false;
    for f in 1..=4800i64 {
        // walk in, then J / Shift+J / Space presses every few frames; Esc twice (a pause of 20 frames) at 3000
        // (from the battle on: J and Space are CONFIRM-P too, and would skip the intro)
        let held: &[u16] = if f <= 330 { &[] } else { match f % 90 {
            0..30 => &[sc::D],
            30..40 => &[sc::J],
            50..60 => &[sc::J, 225],
            70..75 => &[sc::SPACE],
            _ => &[],
        } };
        let a0 = count();
        for &k in was {
            if !held.contains(&k) {
                g.key(k, false);
            }
        }
        for &k in held {
            if !was.contains(&k) {
                g.key(k, true);
            }
        }
        was = held;
        if f == 3000 || f == 3020 {
            g.key(sc::ESCAPE, true);
            g.key(sc::ESCAPE, false);
        }
        assert!(g.frame(&mut out, duel_sim::flow::raw_dt(f)), "stopped: {:?}", g.stopped);
        copy_frame(&out, &mut mir);
        hud |= !out.hb.is_empty();
        if warm.is_some() {
            let k = count() - a0;
            if k > 0 {
                println!("frame {f}: {k} allocations (flow {}, paused {})", g.m.flow, g.m.paused);
            }
            n += k;
            frames += 1;
        } else if g.s.mc_stats[1] > 2 || g.s.one_picks[1][0] > 2 {
            warm = Some(f); // (a rollout's scratch match grows its CPU slots once in its first jobs: core_brain_step's Vec<Slot>)
        }
    }
    println!("vs page frames: {n} allocations in {frames} frames after the first vs rollouts (frame {warm:?}); match tick {}", g.m.match_tick);
    assert!(frames >= 1500 && g.m.match_tick > 3000 && hud, "the fight ran, the HUD drawn");
    assert_eq!(n, 0);
}

/// M3b Task 7: a one-handed battle on a phone (390x844, a coarse pointer: debug 2505 one-handed) driven by the thumb through the page's
/// path (`Keyboard::touch`: SDL's finger events, platform.c's slots, the deck's poll and P1's reads): taps in both zones, flicks, a rest,
/// a drag past the run ring, 爆's chip, the pause chip and RESUME by Esc. From the frame after the command frame every frame (the deck,
/// the dial, the stance ring, the touch ink and the floating stick drawn) allocates nothing.
#[test]
fn touch_battle_frames_allocate_nothing() {
    use duel_look::touch::Phase::{End, Move, Start};
    let data: &'static Data = Box::leak(Box::new(Data::embedded()));
    let inputs = SceneInputs { width: 390, height: 844, density: 1.0, msaa: 4, render_scale: 1.0, pixel_lights: 8, coarse: true, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 };
    let mut g = Game::new(data, inputs);
    g.kb.deck.page.coarse = true;
    g.kb.deck.init(&mut g.m); // (ONEHAND-INIT on a phone)
    g.queue_cmd(2505);
    let mut out = FrameOut::default();
    let mut mir = Mirror::default();
    let css = (390.0, 844.0);
    let (mut n, mut frames, mut deck, mut moves, mut paused, mut glyphs) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    let mut glyph_t = g.m.thumb.glyph_t;
    for f in 1..=1800i64 {
        let now = f as f64 * 16.666667;
        let a0 = count();
        // a gesture every 60 frames, by its phase in the cycle (the pad spans y 384-794; its SP zone above the slanted line)
        let rv = (g.kb.deck.deck.deck[4 + 21], g.kb.deck.deck.deck[5 + 21]); // 爆 (chip 7)
        let mut t = |id: u64, ph, x: f32, y: f32| g.touch(id, ph, x, y, css, now - 16.666667);
        match (f % 360, f / 360 % 2) {
            (10, _) => t(0, Start, 150.0, 760.0),          // a tap low: the attack
            (13, _) => t(0, End, 150.0, 760.0),
            (70, _) => t(0, Start, 300.0, 450.0),          // a tap high: SP
            (73, _) => t(0, End, 300.0, 450.0),
            (130, _) => t(0, Start, 150.0, 700.0),         // a flick down / sideways
            (132, 0) => t(0, Move, 150.0, 760.0),
            (132, _) => t(0, Move, 220.0, 700.0),
            (134, _) => t(0, End, 220.0, 760.0),
            (190, _) => t(0, Start, 150.0, 700.0),         // a rest, then a drag past the run ring and back
            (220, _) => t(0, Move, 200.0, 700.0),
            (225, _) => t(0, Move, 260.0, 700.0),
            (250, _) => t(0, Move, 160.0, 700.0),
            (260, _) => t(0, End, 160.0, 700.0),
            (300, _) => t(1, Start, rv.0, rv.1),
            (305, _) => t(1, End, rv.0, rv.1),
            _ => {}
        }
        if f == 1000 {
            let (cx, cy) = (g.kb.deck.deck.deck[4 + 18], g.kb.deck.deck.deck[5 + 18]); // the pause chip (the clock tab)
            g.touch(2, Start, cx, cy, css, now - 16.666667);
        }
        if f == 1003 {
            let (cx, cy) = (g.kb.deck.deck.deck[4 + 18], g.kb.deck.deck.deck[5 + 18]);
            g.touch(2, End, cx, cy, css, now - 16.666667);
        }
        if f == 1040 {
            g.key(duel_sim::screens::sc::ESCAPE, true);
            g.key(duel_sim::screens::sc::ESCAPE, false);
        }
        let rdt = g.rdt_of(now, 1, 1);
        assert!(g.frame(&mut out, rdt), "stopped: {:?}", g.stopped);
        copy_frame(&out, &mut mir);
        if f > 1 {
            let k = count() - a0;
            if k > 0 {
                println!("frame {f}: {k} allocations (flow {}, paused {})", g.m.flow, g.m.paused);
            }
            n += k;
            frames += 1;
            deck += (g.sc.hud.model.deck_p() && !out.hb.is_empty()) as u64;
            moves += (duel_sim::fighter::state_of(&g.m, g.m.p1) == Some(duel_sim::components::State::Move)) as u64;
            paused += g.m.paused as u64;
            glyphs += (g.m.thumb.glyph_t != glyph_t) as u64;
            glyph_t = g.m.thumb.glyph_t;
        }
    }
    println!("touch battle frames: {n} allocations in {frames} frames ({deck} with the deck drawn, {glyphs} gestures, {moves} frames in a move, {paused} paused); match tick {}", g.m.match_tick);
    assert!(g.m.settings.one_hand && g.m.match_tick > 1000 && deck > 1000, "the one-handed fight ran, the deck drawn");
    assert!(glyphs >= 10 && moves > 0 && (30..45).contains(&paused), "the thumb played: gestures, moves, the pause chip's pause until Esc");
    assert_eq!(n, 0);
}

/// The paint engine (M3b Task 2, `duel_look::hud`): every emitter, the text runs, a wrapped paragraph and a vertical column, drawn a
/// second time with the same state, allocate nothing (the paragraph's line-break scratch reaches its size on the first pass).
#[test]
fn paint_engine_allocates_nothing() {
    use duel_look::hud::{rgba, Align, Ell, Paint, Xf};
    let data = Data::embedded();
    let mut p = Paint::new(&data);
    let mut out = FrameOut::default();
    let (c0, c1) = (rgba(0xE8D9B0, 0.9), rgba(0x203040, 0.5));
    let frame = |p: &mut Paint, o: &mut FrameOut| {
        o.begin();
        p.reset();
        p.rect(o, 10.0, 20.0, 100.0, 50.0, c0, Some(c1));
        p.push();
        p.transform(100.0, 100.0, Xf { rot: 0.3, skew: 0.2, ..Xf::default() });
        p.stripes(0.0, 0.0, 0.6, 0.8, 6.0, 2.0);
        p.clip(0.0, 0.0, 50.0, 50.0, 0.0, 50.0, 15);
        p.poly(o, &[-10.0, 10.0, 30.0, -5.0, 70.0, 20.0, 40.0, 70.0, 0.0, 60.0], c0, c1);
        p.pop();
        p.rbox(o, 200.0, 50.0, 40.0, 20.0, 6.0, 2.0, 3.0, c0);
        p.ellipse(o, 220.0, 60.0, 30.0, 18.0, c1, Ell { thick: 4.0, ..Ell::default() });
        p.stroke(o, &[10.0, 300.0, 60.0, 320.0, 90.0, 280.0], 3.0, c0, 0.8, true);
        p.radial(o, 300.0, 300.0, 50.0, 40.0, &[0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0]);
        p.pen(50.0, 400.0, 18.0).skew(0.2);
        p.text(o, "Hello 魂 SOUL", 0, c0);
        p.pen(10.0, 550.0, 14.0);
        p.int(o, 9087, 1, c0);
        p.int_tab(o, 42, 1, c0, 3);
        p.pen(10.0, 600.0, 16.0);
        p.paragraph(o, "在出招中，手指停下來的時候 the quick brown fox jumps", 3, c0, 120.0, 1.6, Align::Center);
        p.measure_paragraph("一二三四五六七八", 3, 64.0);
        p.pen(400.0, 100.0, 22.0);
        p.vertical(o, "魂の決闘 ab1", 2, c0);
        p.text_aligned(o, "END", 0, c0, Align::End);
    };
    frame(&mut p, &mut out);
    let n0 = count();
    frame(&mut p, &mut out);
    assert_eq!(count() - n0, 0, "a paint frame allocated");
    assert!(!out.hb.is_empty());
}

/// M3b Task 3: the battle HUD (webhud's model, the HUD's systems and views) allocates nothing a frame, on debug 2519's busiest frame
/// and more, forced into the model every frame after the sync (the model / view split): P1's combo with a new serial (the stamp
/// restarts: mid-stamp every frame), P1's move name with a new serial and a scaled-SP mark, the Kikon prompt with its ring and a key
/// cap, the intro card's name column restarted (phases 1 / 2 in turn), the finish, the pause with five rows (a new rows serial: split
/// again) and its cursor moving, the paused grade. A VS CPU fight (debug 2505, human P1), 1280 x 720, frames 2-300 counted (the
/// forcing starts at 60, its first frame not counted).
#[test]
fn hud_frames_allocate_nothing() {
    use duel_look::{draw_frame, Scene};
    use duel_sim::flow::{self, NoInput};
    let data: &'static Data = Box::leak(Box::new(Data::embedded()));
    let inputs = SceneInputs { width: 1280, height: 720, density: 1.0, msaa: 1, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 };
    let mut m = duel_sim::state::Match::new(data);
    flow::go_title(&mut m);
    let mut s = duel_sim::cpu::Search::new();
    let mut sc = Scene::new(data, inputs);
    let mut out = FrameOut::default();
    const ROWS: [&str; 5] = ["RESUME", "RESTART", "CHARACTER SELECT", "TITLE", "CAMERA  BEHIND"];
    m.cmds.push_back(2505);
    let (mut n, mut frames, mut grade) = (0u64, 0u64, 0.0f32);
    for f in 1..=300u64 {
        let a0 = count();
        let rdt = flow::raw_dt(m.frame_n + 1);
        assert!(flow::frame(&mut m, &mut s, &mut NoInput, &mut sc, rdt), "stopped: {:?}", m.fatal);
        if f >= 60 {
            let md = &mut sc.hud.model;
            let ser = (f % 1000) as i64 + 1;
            (md.v[60], md.v[61], md.v[62], md.v[63]) = (12, 345, 850, ser);
            md.put_str(2, "GETSUGA TENSHO");
            (md.v[64], md.v[78]) = (ser, 700);
            (md.v[2], md.v[3]) = (1, 30);
            md.put_str(8, "SHIFT + J");
            md.v[0] |= 4 | 32;
            md.v[14] = 1 + (f % 2) as i64;
            md.put_str(30, "KUROSAKI ICHIGO");
            md.put_str(31, "ZANGETSU");
            (md.v[15], md.v[16]) = (1, 0);
            (md.v[17], md.v[18], md.v[19]) = ((f % 5) as i64, 5, ser);
            for (i, r) in ROWS.iter().enumerate() {
                md.put_str(10 + i, r);
            }
        }
        draw_frame(&mut sc, &mut m, rdt, &mut out);
        flow::frame_end(&mut m, &mut s);
        if f == 1 {
            m.log_on = false;
            m.log.clear();
        }
        if f > 1 && f != 60 {
            n += count() - a0;
            frames += 1;
        }
        grade = out.p[8];
    }
    println!("hud frames: {n} allocations in {frames} frames, {} hb floats on the last, the paused grade {grade}", out.hb.len());
    assert!(out.hb.len() > 16 * 2000, "the busiest frame drew");
    assert!((grade - 0.9).abs() < 1e-6, "p[8]: the paused grade (grayscale .9 at the .5 s ease-out's end)");
    assert_eq!(n, 0);
}

/// M3b Task 5: the menus on the page's path (`Game::frame` with the keyboard, `copy_frame`): TITLE, MODE, SETTINGS (a row stepped),
/// CONTROLS, SELECT (cards cycled: the back layer under the transparent scene, the camera's spot), its last page, then the fight and
/// back to RESULTS-less TITLE through the pause. Every screen's view, SELECT's back layer and the cut run on frames with no key press;
/// those frames allocate nothing (a press's frame spawns the plaza or logs a line: not counted, as `duel-tools draw` counts).
#[test]
fn menu_frames_allocate_nothing() {
    use duel_sim::components::Flow;
    use duel_sim::screens::sc;
    let data: &'static Data = Box::leak(Box::new(Data::embedded()));
    let inputs = SceneInputs { width: 1280, height: 720, density: 1.0, msaa: 4, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 };
    let mut g = Game::new(data, inputs);
    let mut out = FrameOut::default();
    let mut mir = Mirror::default();
    // (frame, key) presses: title -> MODE -> SETTINGS (down x4, a row stepped right, back) -> CONTROLS (back) -> VS CPU -> SELECT (right x3,
    // left x3, P1, the CPU, the difficulty: the fight) -> the pause -> TITLE
    let script: &[(i64, u16)] = &[
        (60, sc::RETURN), (100, sc::DOWN), (110, sc::DOWN), (120, sc::DOWN), (130, sc::DOWN), (140, sc::RETURN), (180, sc::DOWN), (190, sc::RIGHT),
        (230, sc::ESCAPE), (270, sc::DOWN), (300, sc::RETURN), (340, sc::ESCAPE), (380, sc::UP), (390, sc::UP), (400, sc::UP), (410, sc::UP),
        (420, sc::UP), (430, sc::RETURN), (480, sc::RIGHT), (520, sc::RIGHT), (560, sc::RIGHT), (600, sc::LEFT), (640, sc::LEFT), (680, sc::LEFT),
        (720, sc::RETURN), (760, sc::RETURN), (800, sc::RETURN), (900, sc::RETURN), (1300, sc::ESCAPE), (1340, sc::DOWN), (1350, sc::DOWN),
        (1360, sc::DOWN), (1380, sc::RETURN),
    ];
    let (mut n, mut frames) = (0u64, 0u64);
    let mut seen = std::collections::BTreeSet::new();
    let (mut back, mut cut) = (false, false);
    for f in 1..=1500i64 {
        let press: Vec<u16> = script.iter().filter(|p| p.0 == f).map(|p| p.1).collect();
        for &k in &press {
            g.key(k, true);
            g.key(k, false);
        }
        let a0 = count();
        assert!(g.frame(&mut out, duel_sim::flow::raw_dt(f)), "stopped: {:?}", g.stopped);
        copy_frame(&out, &mut mir);
        let k = count() - a0;
        seen.insert(g.m.flow.name());
        back |= g.m.flow == Flow::Select && !out.hk.is_empty();
        cut |= g.sc.hud.ui.v[0] > 0 && g.sc.hud.p.ui_clock - g.sc.hud.mn_cut_start() < 0.4;
        if f > 1 && press.is_empty() {
            if k > 0 {
                println!("frame {f}: {k} allocations ({})", g.m.flow);
            }
            (n, frames) = (n + k, frames + 1);
        }
    }
    println!("menu frames: {n} allocations in {frames} frames; screens {seen:?}");
    for s in ["TITLE", "MODE", "SETTINGS", "CONTROLS", "SELECT", "INTRO", "BATTLE"] {
        assert!(seen.contains(s), "{s} never shown");
    }
    assert!(back && cut, "SELECT's back layer and the cut drawn");
    assert_eq!(g.m.flow, Flow::Title, "back at the title through the pause");
    assert_eq!(n, 0);
}

/// M3b Task 8: the page's bridge reads each frame run (gamePage's back gesture, insets and reduced motion: the native page here) and the
/// pads (`bridge::read_pads`: index.html's raw `navigator.getGamepads()` copy through SDL3's map into `Pads`, the slots, PAD-PRESSED),
/// on the page's game (`Game::on_page`: its boot reads the saved SETTINGS from the page) with a human Kenpachi (debug 2501) played by pad 0 alone: X (attack), LT + X (SP), A (Step), Y (Burst), the d-pad held, the left stick, Start
/// pausing and resuming. From the frame after the command frame every frame allocates nothing.
#[test]
fn page_bridge_and_pads_allocate_nothing() {
    use duel_app::bridge::{page_set, with_pads_in, PAD_REC};
    let data: &'static Data = Box::leak(Box::new(Data::embedded()));
    let inputs = SceneInputs { width: 640, height: 360, density: 1.0, msaa: 4, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 };
    page_set(11, 1); // (HAND LEFT saved: the native page answers the boot's reads)
    let mut g = Game::on_page(data, inputs);
    assert_eq!(g.m.settings.ix[1], 0, "the saved HAND read at boot");
    g.queue_cmd(2501);
    let mut out = FrameOut::default();
    let mut mir = Mirror::default();
    let (mut n, mut frames, mut moves, mut paused) = (0u64, 0u64, 0u64, 0u64);
    for f in 1..=1800i64 {
        // pad 0: a standard pad (17 buttons, 4 axes), its buttons by the frame's place in a 120-frame cycle
        let press: &[usize] = match f % 120 {
            10..14 => &[2],                    // X: the attack
            40..44 => &[6, 2],                 // LT + X: SP
            60..64 => &[0],                    // A: Step
            70..100 => &[15],                  // the d-pad right held
            110..114 => &[3],                  // Y: the Burst
            _ => &[],
        };
        let start = f == 900 || f == 940; // (Start: the pause, then the resume)
        with_pads_in(|b| {
            b[..PAD_REC].fill(0.0);
            (b[0], b[1], b[2], b[3]) = (1.0, 1.0, 17.0, 4.0);
            for &w in press.iter().chain(start.then_some(&9)) {
                (b[4 + w], b[28 + w]) = (1.0, 1.0);
            }
            b[52] = if (100..110).contains(&(f % 120)) { -0.8 } else { 0.0 }; // (the left stick, left)
        });
        let a0 = count();
        assert!(g.frame(&mut out, duel_sim::flow::raw_dt(f)), "stopped: {:?}", g.stopped);
        copy_frame(&out, &mut mir);
        if f > 1 {
            let k = count() - a0;
            if k > 0 {
                println!("frame {f}: {k} allocations (flow {}, paused {})", g.m.flow, g.m.paused);
            }
            n += k;
            frames += 1;
            moves += (duel_sim::fighter::state_of(&g.m, g.m.p1) == Some(duel_sim::components::State::Move)) as u64;
            paused += g.m.paused as u64;
        }
    }
    println!("pad frames: {n} allocations in {frames} frames ({moves} frames in a move, {paused} paused); match tick {}", g.m.match_tick);
    assert!(g.sc.pads == 1 && g.m.match_tick > 1000 && moves > 100 && (35..45).contains(&paused), "the pad played: moves, Start's pause");
    assert_eq!(n, 0);
}

/// M4a Task 7: Hisagi's looks on the page's path. A Hisagi mirror (debug 83015: CPU vs CPU, both awakened, the Bankai's ranged mode:
/// the orbs, the curtains on the carousel, the lashes, the neck bundles, a bind's noose when one lands) drawn through `Game::frame`
/// and `copy_frame` for 600 frames after a 300-frame warm-up allocates nothing.
#[test]
fn hisagi_frames_allocate_nothing() {
    let data: &'static Data = Box::leak(Box::new(Data::embedded()));
    let inputs = SceneInputs { width: 640, height: 360, density: 1.0, msaa: 4, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 };
    let mut g = Game::new(data, inputs);
    let mut out = FrameOut::default();
    let mut mir = Mirror::default();
    g.queue_cmd(83015);
    let (mut n, mut frames, mut fxa) = (0u64, 0u64, 0usize);
    for f in 1..=900 {
        let a0 = count();
        assert!(g.frame(&mut out, duel_sim::flow::raw_dt(f)), "stopped: {:?}", g.stopped);
        copy_frame(&out, &mut mir);
        if f == 1 {
            g.m.log_on = false;
            g.m.log.clear();
        }
        if f > 300 {
            n += count() - a0;
            frames += 1;
            fxa = fxa.max(out.fxa.len());
        }
    }
    println!("hisagi frames: {n} allocations in {frames} frames after the warm-up (the busiest fxa: {fxa} floats)");
    assert!(g.m.match_tick > 600, "the mirror ran");
    assert!(fxa > 40_000, "both Bankai curtains drew (one alone: about 32 000 fxa floats a frame, quiet-83010)");
    assert_eq!(n, 0);
}

/// M4b Task 6 Step 5: a Yamamoto mirror (CPU vs CPU, debug 2011: battle-2011's match), both put into the Bankai at frame 310 as
/// debug 87446 does for P1 (awakened, SET-FORM, idle), drawn through `Game::frame` and `copy_frame` for 600 frames after a 300-frame
/// warm-up from there (his garb, 南's dead, 東's tear, 天地灰尽's band when they come up), allocates nothing.
#[test]
fn yamamoto_frames_allocate_nothing() {
    use duel_sim::components::Form;
    let data: &'static Data = Box::leak(Box::new(Data::embedded()));
    let inputs = SceneInputs { width: 640, height: 360, density: 1.0, msaa: 4, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 };
    let mut g = Game::new(data, inputs);
    let mut out = FrameOut::default();
    let mut mir = Mirror::default();
    g.queue_cmd(2011);
    let (mut n, mut frames, mut bankai, mut ft) = (0u64, 0u64, 0u64, 0usize);
    for f in 1..=1210 {
        if f == 310 {
            for e in [g.m.p1, g.m.p2] {
                g.m.gauges.get_mut(e).expect("gauges").awakened = true;
                duel_sim::gauges::set_form(&mut g.m, e, Form::Bankai);
                duel_sim::fighter::to_idle(&mut g.m, e, 0.0);
            }
        }
        let a0 = count();
        assert!(g.frame(&mut out, duel_sim::flow::raw_dt(f)), "stopped: {:?}", g.stopped);
        copy_frame(&out, &mut mir);
        if f == 1 {
            g.m.log_on = false;
            g.m.log.clear();
        }
        if f > 610 {
            n += count() - a0;
            frames += 1;
            bankai += [g.m.p1, g.m.p2].iter().all(|&e| g.m.fighter.get(e).is_some_and(|x| x.form == Form::Bankai)) as u64;
            ft = ft.max(out.ft.len());
        }
    }
    println!("yamamoto frames: {n} allocations in {frames} frames after the warm-up ({bankai} with both in the Bankai; the busiest ft: {ft} floats, match tick {})", g.m.match_tick);
    assert!(g.m.match_tick > 600, "the mirror ran");
    assert!(bankai > 0, "both in the Bankai");
    assert!(ft > 10_000, "his looks drew (the toon batch: 15 174 floats at its busiest)");
    assert_eq!(n, 0);
}

/// DEVLOG §909: Rukia vs Ichigo (debug 85000, her Shikai with Sode no Shirayuki's ribbon, RU-DRAW) drawn through `Game::frame` and
/// `copy_frame` for 300 frames after a 300-frame warm-up allocates nothing.
#[test]
fn rukia_frames_allocate_nothing() {
    let data: &'static Data = Box::leak(Box::new(Data::embedded()));
    let inputs = SceneInputs { width: 640, height: 360, density: 1.0, msaa: 4, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 };
    let mut g = Game::new(data, inputs);
    let mut out = FrameOut::default();
    let mut mir = Mirror::default();
    g.queue_cmd(85000);
    let (mut n, mut frames) = (0u64, 0u64);
    for f in 1..=600 {
        let a0 = count();
        assert!(g.frame(&mut out, duel_sim::flow::raw_dt(f)), "stopped: {:?}", g.stopped);
        copy_frame(&out, &mut mir);
        if f == 1 {
            g.m.log_on = false;
            g.m.log.clear();
        }
        if f > 300 {
            n += count() - a0;
            frames += 1;
        }
    }
    let ru = g.m.fighter.get(g.m.p1).is_some_and(|x| x.character == Some(duel_sim::components::Character::Rukia));
    let rib = g.sc.fl.kits.ru.iter().any(|r| r.live);
    println!("rukia frames: {n} allocations in {frames} frames after the warm-up (the ribbon drawn: {rib})");
    assert!(ru, "P1 is Rukia");
    assert!(rib, "RU-DRAW stepped her ribbon");
    assert_eq!(n, 0);
}

/// DEVLOG §925: Rukia in the Bankai (debug 85000 then 85008: the gores, sleeves and three ribbons of `bk_cloth`) drawn through
/// `Game::frame` and `copy_frame` for 300 frames after a 300-frame warm-up allocates nothing.
#[test]
fn rukia_bankai_cloth_allocates_nothing() {
    let data: &'static Data = Box::leak(Box::new(Data::embedded()));
    let inputs = SceneInputs { width: 640, height: 360, density: 1.0, msaa: 4, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 };
    let mut g = Game::new(data, inputs);
    let mut out = FrameOut::default();
    let mut mir = Mirror::default();
    g.queue_cmd(85000);
    let (mut n, mut frames) = (0u64, 0u64);
    for f in 1..=600 {
        if f == 10 {
            g.queue_cmd(85008);
        }
        let a0 = count();
        assert!(g.frame(&mut out, duel_sim::flow::raw_dt(f)), "stopped: {:?}", g.stopped);
        copy_frame(&out, &mut mir);
        if f > 300 {
            n += count() - a0;
            frames += 1;
        }
    }
    let cloth = g.sc.fl.kits.ru_cloth.iter().any(|c| c.rib[0].live);
    println!("rukia bankai cloth: {n} allocations in {frames} frames after the warm-up (cloth stepped: {cloth})");
    assert!(cloth, "bk_cloth stepped her ribbons");
    assert_eq!(n, 0);
}

/// R21: Rukia's Bankai release cinematic (debug 85009 after 85000: the bloom, the pillar, the snow, the caption, the flashes) drawn
/// through `Game::frame` and `copy_frame` for its whole 192 frames allocates nothing (the cinematic's first frames included).
#[test]
fn rukia_hakka_cine_allocates_nothing() {
    let data: &'static Data = Box::leak(Box::new(Data::embedded()));
    let inputs = SceneInputs { width: 640, height: 360, density: 1.0, msaa: 4, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 };
    let mut g = Game::new(data, inputs);
    let mut out = FrameOut::default();
    let mut mir = Mirror::default();
    g.queue_cmd(85000);
    let (mut n, mut cine_frames) = (0u64, 0u64);
    for f in 1..=700 {
        if f == 200 {
            g.queue_cmd(85009);
        }
        let a0 = count();
        assert!(g.frame(&mut out, duel_sim::flow::raw_dt(f)), "stopped: {:?}", g.stopped);
        copy_frame(&out, &mut mir);
        if f == 1 {
            g.m.log_on = false;
            g.m.log.clear();
        }
        if f > 202 && g.m.cine.is_some() {
            n += count() - a0;
            cine_frames += 1;
        }
    }
    println!("rukia hakka cine: {n} allocations in {cine_frames} cinematic frames");
    assert!(cine_frames > 150, "the cinematic ran");
    assert_eq!(n, 0);
}
