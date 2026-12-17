//! The page's art viewer, `?view` (M6 Task 5, ruling M6-R10): the frozen `dist/duelview` (tests/duel-view.lisp) as a mode of the
//! Rust page. The page boots the viewer instead of the game: no match, no HUD, no sound; `Module._debug_cmd(n)` drives it with the
//! ported commands (`duel_look::view`'s header), so the motion-style skill's strips and the `tests/scripts/duel-view-*.json` scripts
//! run unchanged:
//!   RUN_QUERY=?view node tools/run.mjs dist/rs-release --fixed-dt 16.666667 --secs 280 --script tests/scripts/duel-view-strips.json
//! (shots land at the script's relative paths: run it from a scratch directory). It prints VIEW-START's clip list (`clip I NAME ...`,
//! the strip index) and each strip's `view: strip ...` line, as the frozen viewer does.
use crate::page::{mark_started, now_ms, raf_frames, say, take_debug, PagePlugin};
use crate::render::{self, FrameRes, MeshSrc, RenderPlugin, SCENE_MSAA};
use bevy::prelude::*;
use duel_data::Data;
use duel_look::mesh::{Ids, Meshes};
use duel_look::view::View;
use duel_look::SceneInputs;

/// The page URL asks for the viewer (`?view`, alone or among other parameters).
pub fn wanted(query: &str) -> bool {
    query.trim_start_matches('?').split('&').any(|kv| kv.split('=').next() == Some("view"))
}

/// The viewer's page: the game's window, page and render plugins, the viewer driven by `drive`.
pub fn run(data: &'static Data, font: Vec<u8>, meshes: Meshes, ids: Ids) {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "SOUL DUEL VIEW".into(),
                canvas: Some("#bevy".into()),
                fit_canvas_to_parent: true,
                prevent_default_event_handling: true,
                ..default()
            }),
            ..default()
        }))
        .add_plugins((PagePlugin, RenderPlugin { font }))
        .insert_resource(bevy::winit::WinitSettings { focused_mode: bevy::winit::UpdateMode::Continuous, unfocused_mode: bevy::winit::UpdateMode::Continuous })
        .insert_resource(MeshSrc::new(meshes))
        .insert_non_send(View::new_with_ids(data, inputs(640, 360, 1.0), ids))
        .add_systems(Startup, |mut c: Commands| {
            c.spawn(crate::camera_bundle());
        })
        .add_systems(Update, drive)
        .run();
}

fn inputs(w: u32, h: u32, density: f32) -> SceneInputs {
    SceneInputs { width: w.max(1), height: h.max(1), density, msaa: SCENE_MSAA, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 }
}

/// The browser frame and page time of the last frame run (none before the first).
#[derive(Default)]
struct Last(Option<(u32, f64)>);

/// One viewer frame per browser frame once the renderer is ready (the game's pacing, R32): the commands that arrived (engine
/// RUN-FRAME: after BEGIN-FRAME, before the frame), then the frame at RUN-FRAME's dt (the page time since the last, clamped to 0.1 s;
/// the first 0). The first prints the clip list and starts the `startup:` line.
fn drive(mut v: NonSendMut<View<'static>>, mut out: ResMut<FrameRes>, win: Single<&Window>, mut last: Local<Last>) {
    if !render::ready() {
        return; // (the commands wait in the page's queue)
    }
    let (raf, now) = (raf_frames(), now_ms());
    let rdt = match last.0 {
        Some((r, _)) if r == raf => return,
        Some((_, t)) => ((now - t) / 1000.0).clamp(0.0, 0.1) as f32,
        None => {
            v.clip_lines().for_each(|l| say(&l));
            0.0
        }
    };
    let first = last.0.is_none();
    last.0 = Some((raf, now));
    take_debug(|n, _| {
        if let Some(l) = v.cmd(n as i64) {
            say(&l);
        }
    });
    v.inputs = inputs(win.physical_width(), win.physical_height(), win.scale_factor());
    v.frame(&mut out.0, rdt);
    if first {
        mark_started();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn wanted_reads_the_view_parameter() {
        assert!(super::wanted("?view") && super::wanted("?log&view") && super::wanted("?view=1"));
        assert!(!super::wanted("") && !super::wanted("?stills") && !super::wanted("?viewer"));
    }
}
