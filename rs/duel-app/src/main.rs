//! The page boots to the title (ruling M3b-R5; `?stills` too, with the harness's title catch-up: page.rs `Params`) and the menus lead to every mode, played on the keyboard and drawn
//! by `render::RenderPlugin` from the game loop's `FrameOut` (game.rs); the URL's `?p1=..&p2=..&cpu=..` (page.rs `Params`) is a dev
//! shortcut that starts a VS CPU match from the title on frame 1.
use bevy::prelude::*;
use duel_app::camera_bundle;
use duel_app::game::Game;
use duel_app::input::{key_event, key_events};
use duel_app::page::{mark_started, now_ms, quality, query, raf_frames, say, take_debug, PagePlugin, Params, RenderLadder};
use duel_app::render::{self, FrameRes, MeshSrc, RenderPlugin, SCENE_MSAA};
use duel_data::Data;
use duel_look::mesh::Meshes;
use duel_look::SceneInputs;

fn main() {
    let mut raw_data = duel_app::page::page_data(&query()); // (the embedded copy, or the data/ files the page served: page.rs)
    if let Some(n) = query().trim_start_matches('?').split('&').find_map(|kv| kv.strip_prefix("mix=")?.parse::<u32>().ok()) {
        render::MIX.store(n.min(3), std::sync::atomic::Ordering::Relaxed); // (`?mix=N`: the NPR + PBR look N; mix.wgsl)
    }
    let font = render::ui::atlas_bytes(&render::ui::font_5x7(&raw_data));
    // Build all meshes once, save Ids for Scene/View, then release Body.spec / Weapon.sections / mesh_ids
    // before leaking Data and constructing Game/Bevy so the WASM allocator reuses that memory.
    let meshes = Meshes::build(&raw_data);
    let mut ids = meshes.ids.clone();
    raw_data.drop_mesh_sources();
    let data: &'static Data = Box::leak(Box::new(raw_data));
    let src = MeshSrc::new(meshes);
    if duel_app::view::wanted(&query()) {
        // (`?view&art=barro`: that kit's art pack loaded for the viewer, as a match with him loads it: R6, docs/duel/DUEL_LILLE_CORE.md)
        if query().trim_start_matches('?').split('&').any(|kv| kv == "art=barro") {
            let t0 = duel_app::page::now_ms();
            let mut pack = data.parse_art();
            let built = Meshes::build_art(data, &pack, ids.next_id);
            ids.merge(built.ids.clone());
            pack.drop_mesh_sources();
            data.install_art(pack);
            say(&format!("art: barro loaded in {:.1} ms ({} meshes, ids to {})", duel_app::page::now_ms() - t0, built.filled().count(), ids.next_id));
            src.push(built);
        }
        return duel_app::view::run(data, font, src, ids); // (`?view`: the art viewer, M6-R10)
    }
    let params = Params::parse(&query(), data);
    let sink = src.clone();
    duel_app::bridge::set_stall(&query()); // (test-only `?stall=N`, run.mjs's stall guard's proof: M6-R12)
    for b in &params.bad {
        say(&format!("duel: unknown page parameter {b} (the default kept)"));
    }
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "SOUL DUEL".into(),
                canvas: Some("#bevy".into()),
                fit_canvas_to_parent: true,
                prevent_default_event_handling: true,
                ..default()
            }),
            ..default()
        }))
        .add_plugins((PagePlugin, RenderPlugin { font }))
        // game()'s focused pacing (an update per refresh) unfocused too: its 1/60 s timer would fold a 120 / 144 Hz screen's refreshes
        // into one frame (the frozen page's emscripten loop runs a RUN-FRAME per refresh, focused or not; M3A_NOTES §11)
        .insert_resource(bevy::winit::WinitSettings { focused_mode: bevy::winit::UpdateMode::Continuous, unfocused_mode: bevy::winit::UpdateMode::Continuous })
        .insert_resource(src)
        .insert_non_send({
            let mut g = Game::on_page_with_ids(data, inputs(640, 360, 1.0), Some(ids));
            g.art_sink = Some(sink); // (a kit's art meshes, built when it first plays: R6)
            (g.log, g.start) = (params.log, params.start);
            // the user's rulings (DIVERGENCES §1) play on the page; `?lisp` keeps the frozen page's play (page-log-check)
            g.m.rulings = if params.lisp { Default::default() } else { duel_sim::state::Rulings::ALL };
            // the title catch-up only under ?stills (run.mjs's frames; the lead's ruling, Task 9b fix round 1): the default page's first
            // ready frame starts the clock, no backlog of the load (R32); the dev shortcut's match starts at once
            g.title_catch_up = params.stills && params.start.is_none();
            g.kb.hash_log = params.log;
            g
        })
        .add_systems(Startup, |mut c: Commands| {
            c.spawn(camera_bundle());
        })
        .add_systems(Update, drive)
        .add_systems(Update, (duel_app::bridge::stall, duel_app::bridge::page_events)) // (M6-R12: the forced stall, the hunt's log)
        .run();
}

/// The page's fixed inputs from the real surface: the window's size in pixels and its density, the renderer's MSAA; the rest are
/// the desktop window's (the game's frame sets the phone's, `drive` the ladder's render scale and lights).
fn inputs(w: u32, h: u32, density: f32) -> SceneInputs {
    SceneInputs { width: w.max(1), height: h.max(1), density, msaa: SCENE_MSAA, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 }
}

/// The game's update: the debug commands that arrived, the window's size, the keys, then one frame if a browser frame went by since
/// the last one (ruling R32: `Game::refresh`, game.rs's header).
#[allow(clippy::too_many_arguments)] // (a Bevy system: its parameters are the resources and messages it reads)
fn drive(
    mut g: NonSendMut<Game>,
    mut out: ResMut<FrameRes>,
    win: Single<&Window>,
    mut keys: MessageReader<bevy::input::keyboard::KeyboardInput>,
    mouse: Res<ButtonInput<MouseButton>>,
    wheel: Res<bevy::input::mouse::AccumulatedMouseScroll>,
    mut focus: MessageReader<bevy::window::WindowFocused>,
    mut occluded: MessageReader<bevy::window::WindowOccluded>,
    mut touches: MessageReader<bevy::input::touch::TouchInput>,
    mut ladder: ResMut<RenderLadder>,
) {
    let g = &mut *g;
    take_debug(|n, t| g.queue_cmd_at(n as i64, t)); // (`?stills`' catch-up applies each at its arrival frame: Game::rdt_of)
    // the render scale and per-pixel lights the ladder left in force (render.lisp END-FRAME's, for the next frame: ruling M5-R7)
    let (render_scale, pixel_lights) = quality(ladder.level());
    g.sc.inputs = SceneInputs { render_scale, pixel_lights, ..inputs(win.physical_width(), win.physical_height(), win.scale_factor()) };
    // the menus' pointer (window px, as the hot boxes) and platform.c's FOCUS_LOST (every key released, FOCUS-LOST-P for the frame)
    if let Some(c) = win.cursor_position() {
        let p = [c.x * win.scale_factor(), c.y * win.scale_factor()];
        g.pointer.moved |= p != g.pointer.mouse;
        g.pointer.mouse = p;
    }
    g.pointer.click |= mouse.just_pressed(MouseButton::Left);
    g.pointer.wheel += if wheel.delta.y != 0.0 { -wheel.delta.y.signum() as i64 } else { wheel.delta.x.signum() as i64 * (wheel.delta.x != 0.0) as i64 };
    // platform.c's FOCUS_LOST / WINDOW_HIDDEN (the touch slots cleared too): a blur, or a page hidden without one (the final review's I2;
    // latched while hidden: Task 10 fix round 1), never a canvas scrolled out of view in a visible page (M4a-R11)
    let went = duel_app::bridge::take_went_hidden();
    g.window_events(focus.read().map(|f| f.focused), occluded.read().map(|o| o.occluded), went, duel_app::bridge::page_hidden, now_ms());
    // the fingers (SDL3 emscripten's touch events: CSS px over the window's client size), each stamped when the browser dispatched it
    // (index.html's listener, bridge.rs touch_stamp; else at this update)
    let css = (win.width() as f64, win.height() as f64);
    for t in touches.read() {
        use bevy::input::touch::TouchPhase as P;
        let ph = match t.phase {
            P::Started => duel_look::touch::Phase::Start,
            P::Moved => duel_look::touch::Phase::Move,
            P::Ended => duel_look::touch::Phase::End,
            P::Canceled => duel_look::touch::Phase::Cancel,
        };
        g.page_touch(t.id, ph, t.position.x, t.position.y, css, now_ms());
    }
    duel_app::bridge::clear_touch_stamps(); // (the update's stamps are taken: pf_pump empties its queue each frame)
    // the keys in the order they came (platform.c's SDL queue; input.rs key_events)
    key_events(keys.read().map(key_event), |sc, down| g.key(sc, down));
    // the bank before the first frame: sounds while they fit in main.c's STARTUP_FRAME_MS of this update (at least one)
    let t0 = now_ms();
    let sound = loop {
        let done = duel_app::bridge::with_mixer(|mx| g.audio_step(mx));
        if done || now_ms() - t0 >= STARTUP_FRAME_MS {
            break done;
        }
    };
    let ready = render::ready() && sound;
    if !ready || g.stopped.is_some() {
        g.drop_presses();
        return; // (halted: the fatal overlay is up; the page keeps showing the last frame drawn)
    }
    let (now, raf) = (now_ms(), raf_frames());
    let first = g.frames == 0;
    let n = g.refresh(raf as u64, now);
    if first && n > 0 {
        say(&format!("page: first frame at browser frame {raf}: {n} frame(s)")); // (once: the catch-up's size, page-smoke row 10)
    }
    g.kb.deck.keys.now_ms = now;
    for i in 1..=n {
        let rdt = g.rdt_of(now, i, n);
        #[cfg(feature = "pass-probe")]
        let t0 = now_ms();
        let ok = g.frame(&mut out.0, rdt);
        #[cfg(feature = "pass-probe")]
        render::probe::game(now_ms() - t0);
        #[cfg(feature = "pass-probe")]
        render::probe::set_tick(g.m.match_tick);
        duel_app::bridge::with_mixer(|mx| g.play_sounds(mx));
        for msg in g.sc.msgs.iter() {
            say(&msg.text(&g.m)); // (GATE-UPDATE's rows: their text is the match's)
            if *msg == duel_sim::screens::Msg::Manual {
                duel_app::bridge::page_set(duel_sim::settings::PS_MANUAL, 1); // (OPEN-MANUAL: pwa.js opens manual.html in this window)
            }
        }
        for l in g.sc.lines.iter() {
            say(l); // (a kit probe's look-side lines)
        }
        for l in g.m.log.drain(..) {
            say(&l);
        }
        if !ok {
            // port: %FRAME's HANDLER-CASE: SHOW-FATAL after the lines the frame printed (DEBUG-COMMAND's `debug cmd N` first)
            duel_app::bridge::engine_fatal(&duel_app::game::fatal_text(g.stopped.unwrap_or("?")));
            break;
        }
    }
    if n > 0 {
        mark_started(); // (startup done: the `startup:` line follows)
        // port: END-FRAME's r_timing, once per rendered frame (this update draws its last frame): on for a coarse pointer, as
        // onehand.lisp ONEHAND-INIT sets `*auto-render-scale*`; off, the level stays 0 (r_timing returns 0)
        ladder.frame(g.kb.deck.page.coarse, now_ms());
    }
}

/// main.c STARTUP_FRAME_MS: the startup steps one update runs while they fit (the sound bank's, here).
const STARTUP_FRAME_MS: f64 = 25.0;
