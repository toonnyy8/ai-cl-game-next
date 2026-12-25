//! port: engine/c/render.c r_frame on Bevy's renderer (the user: 「全部用 Bevy 繪圖」): a `FrameOut` (what the frozen build hands the C
//! renderer) drawn pass for pass in render.c's order by one system of the camera's own render-graph schedule (`DuelGraph`), with
//! every RP_* slot a pipeline of Bevy's `PipelineCache` (pipes.rs) and the meshes in vertex-buffer chunks (meshes.rs). See
//! docs/bevy/M3A_NOTES.md §9 for each pass and the choices made where Bevy differs from SDL_GPU.
//!
//! Data flow per frame: the driver (main world) fills `FrameRes`; `extract_frame` copies the draw records into `Mirror` (render
//! world, reserved once) and writes every array into its GPU buffer (render.c's copy pass); `duel_frame` encodes the passes;
//! `count_frames` counts the submitted frames and, through the queue's work-done callback, the finished ones (the page's
//! `Module._frames_done()`, which run.mjs's settle waits on: index.html).
//!
//! Files: copy.rs (the copy pass, `Mirror`), gpu.rs (r_init, r_targets, `prepare`), frame.rs (r_frame's passes), hud.rs (the paint
//! stream's atlas, buffers and draw), pipes.rs (the RP_* table, r_make_pipe), meshes.rs (the mesh chunks), ui.rs (ui.lisp's font
//! atlas), camera.rs (the camera's render graph).
pub mod camera;
mod copy;
mod frame;
mod gpu;
mod hud;
pub mod meshes;
pub mod pipes;
#[cfg(feature = "pass-probe")]
pub mod probe;
pub mod ui;

use bevy::ecs::schedule::ScheduleLabel;
use bevy::prelude::*;
use bevy::render::renderer::RenderQueue;
use bevy::render::{ExtractSchedule, Render, RenderApp, RenderStartup, RenderSystems};
use bevy::shader::Shader;
pub use copy::{copy_frame, Mirror, MIX, MIX_LOW};
use copy::extract_frame;
use duel_look::mesh::Meshes;
use duel_look::FrameOut;
use frame::duel_frame;
pub use frame::pipe_of;
use gpu::{init_gpu, prepare};
use pipes::*;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

/// render.c R_MAX_DRAWS (records past it are dropped, as r_frame drops them). 4096 → 8192 for PAINT FLAKES (2026-12-20,
/// docs/style/STYLE_OIL.md §5: up to 5120 flake records a frame; the draws buffer 512 KB → 1 MB).
pub const R_MAX_DRAWS: usize = 10240; // 8192 → 10240 (2026-12-22: ENNETSU JIGOKU's Kikon draws 8717)
/// The scene's MSAA samples (render.c r_init: 4 when the device supports it, which WebGPU guarantees for RGBA8 and D32): the one
/// source of both the renderer's targets and `SceneInputs.msaa` (the toon fx cut, fu[157]).
pub const SCENE_MSAA: u32 = 4;

/// The camera's render-graph schedule: `duel_frame` only (camera.rs).
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct DuelGraph;

/// The frame the driver drew (main world).
#[derive(Resource, Default)]
pub struct FrameRes(pub FrameOut);

/// The meshes to upload (main world; drained by the render world at each extract so CPU floats free as they upload): the startup
/// set, then a kit's art pack when it first plays (`Game::upload_art`, R6; uploaded at once, not a few per frame).
#[derive(Resource, Clone)]
pub struct MeshSrc(pub Arc<Mutex<Vec<Meshes>>>);

impl MeshSrc {
    pub fn new(m: Meshes) -> Self {
        MeshSrc(Arc::new(Mutex::new(vec![m])))
    }
    pub fn push(&self, m: Meshes) {
        self.0.lock().unwrap().push(m);
    }
}

/// The pass groups the dev probe switches off (`off`; render/probe.rs).
pub mod pass {
    pub const SKY: u32 = 1;
    pub const OPAQUE: u32 = 2;
    pub const TRANSPARENT: u32 = 4;
    /// The fx batches (toon fx, alpha, additive) in the scene pass and pass C.
    pub const FX: u32 = 8;
    /// The flame layer's passes B and C (when the frame takes the layer path).
    pub const FLAME: u32 = 16;
    /// The bright pass and the four blurs.
    pub const BLOOM: u32 = 32;
    /// The UI batch and the paint stream (front and back) in the composite.
    pub const UI_HUD: u32 = 64;
    pub const ALL: u32 = 127;
}

/// Is pass group BIT switched off (the dev probe, feature `pass-probe`)? Never without the feature.
#[cfg(feature = "pass-probe")]
fn off(bit: u32) -> bool {
    probe::off(bit)
}
#[cfg(not(feature = "pass-probe"))]
#[inline(always)]
fn off(_: u32) -> bool {
    false
}

static READY: AtomicBool = AtomicBool::new(false);
static DREW: AtomicBool = AtomicBool::new(false);
static SUBMITTED: AtomicU32 = AtomicU32::new(0);
static DONE: AtomicU32 = AtomicU32::new(0);
/// The last drawn frame's draw records and triangles (render.c r_frame's return and r_tris: the `perf:` line's draws / tris).
static DRAWS: AtomicU32 = AtomicU32::new(0);
static TRIS: AtomicU32 = AtomicU32::new(0);

/// The last drawn frame's (draws, triangles), as render.lisp END-FRAME keeps `*draw-count*` / `*tri-count*` (page.rs `perf`).
pub fn draw_counts() -> (u32, u32) {
    (DRAWS.load(Relaxed), TRIS.load(Relaxed))
}

/// Every mesh uploaded and every pipeline compiled: the driver starts (no frame draws half its passes). Also index.html's ready
/// watchdog (`wasm.ready()`).
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn ready() -> bool {
    READY.load(Relaxed)
}

/// `Module._frames_done()`: the frames whose GPU work finished (submitted and presented before).
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn frames_done() -> u32 {
    DONE.load(Relaxed)
}

/// The frames submitted (the settle waits until `frames_done` reaches it).
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn frames_submitted() -> u32 {
    SUBMITTED.load(Relaxed)
}

pub struct RenderPlugin {
    /// ui.lisp's font atlas bytes (ui::atlas_bytes).
    pub font: Vec<u8>,
}

#[derive(Resource, Clone)]
struct Shaders(Vec<(&'static str, Handle<Shader>)>);

#[derive(Resource)]
struct FontBytes(Vec<u8>);

impl Plugin for RenderPlugin {
    fn build(&self, app: &mut App) {
        let mut assets = app.world_mut().resource_mut::<Assets<Shader>>();
        let sh = Shaders(programs().into_iter().map(|p| (p, assets.add(Shader::from_wgsl(expand(p), format!("duel/{p}.wgsl"))))).collect());
        app.init_resource::<FrameRes>();
        let Some(ra) = app.get_sub_app_mut(RenderApp) else { return };
        ra.insert_resource(sh)
            .insert_resource(FontBytes(self.font.clone()))
            .insert_resource(Mirror::default())
            .add_schedule(Schedule::new(DuelGraph))
            .add_systems(DuelGraph, duel_frame)
            .add_systems(RenderStartup, init_gpu)
            .add_systems(ExtractSchedule, extract_frame)
            .add_systems(Render, prepare.in_set(RenderSystems::PrepareResources))
            .add_systems(Render, count_frames.in_set(RenderSystems::Cleanup));
    }
}

/// After the submit: a drawn frame is counted, and counted again as done when the GPU finished it (the page's frame-done counter).
fn count_frames(queue: Res<RenderQueue>) {
    if DREW.swap(false, Relaxed) {
        SUBMITTED.fetch_add(1, Relaxed);
        queue.on_submitted_work_done(|| {
            DONE.fetch_add(1, Relaxed);
        });
    }
}
