//! port: render.c r_frame's copy pass: the driver's `FrameOut` into the GPU buffers, and the arrays the passes read on the CPU into
//! `Mirror` (render world, reserved once).
use super::gpu::Gpu;
use super::hud::{HB_VERTS, HK_VERTS, HUD_STRIDE};
use super::{FrameRes, MeshSrc, R_MAX_DRAWS};
use bevy::prelude::*;
use bevy::render::render_resource::*;
use bevy::render::renderer::RenderQueue;
use bevy::render::Extract;
use duel_look::draw::frame::{DQ_STRIDE, FU_FLOATS, P_FLOATS};
use duel_look::FrameOut;

/// render.c R_FX_VERTS (9 floats each), R_UI_VERTS (8 floats each): the streams' buffers (STREAM-ROOM-P keeps the fills inside).
pub(super) const FX_VERTS: u64 = 16384;
pub(super) const UI_VERTS: u64 = 32768;

/// The frame's arrays the passes read on the CPU (render world): the draw records (r_draw_queue reads each one's alpha, mesh, toon
/// mode and determinant), the post parameters, fu[159] and the stream fills (vertices; the paint stream's back layer 0 unless the
/// scene is transparent, as r_frame zeroes it).
#[derive(Resource)]
pub struct Mirror {
    pub(super) dq: Vec<[f32; DQ_STRIDE]>,
    pub(super) p: [f32; P_FLOATS],
    pub(super) fu159: f32,
    pub(super) nfa: u32,
    pub(super) nfb: u32,
    pub(super) nui: u32,
    pub(super) nft: u32,
    pub(super) nhb: u32,
    pub(super) nhk: u32,
    /// Some toon fx vertex is flame class (fx-toon-io.wgsl `soft_class`): only then the flame layer has anything to draw.
    pub(super) flame: bool,
    pub(super) live: bool,
    /// The material shading (mix.wgsl) on, and the meshes it treats apart: the ink shadow's disc (not drawn: the light casts a
    /// shadow) and the flake (casts none).
    pub(super) mix: bool,
    pub(super) blob: f32,
    pub(super) flake: f32,
}

/// The Frame's lanes past duel-look's (frame.wgsl `mx`, `slv`, `sdir`).
pub const MX_FLOATS: usize = 4 + 32 + 4;
/// The material look (mix.wgsl) on; `?mix=0` (main.rs) turns it off: the plain cel look, what the frozen page's stills are compared with.
pub static MIX: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
/// The render-scale ladder is off its top rung: the look leaves its fine grain and soft shadow edges out (`F.mx.y`).
pub static MIX_LOW: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Does record Q throw a shadow: a fighter's solid part (toon mode 2, opaque), not a flake.
pub(super) fn casts(q: &[f32; DQ_STRIDE], flake: f32) -> bool {
    q[28] == 2.0 && q[19] > 0.999 && q[23] != flake
}

/// The lanes for this frame: on, low detail, and the two maps' orthographic view-projections, both about the casters
/// (their joints' box in x and z, 1.6 m of margin, no wider than 12 m).
fn mix_lanes(mir: &Mirror, fu: &[f32; FU_FLOATS]) -> [f32; MX_FLOATS] {
    let mut o = [0.0f32; MX_FLOATS];
    (o[0], o[1]) = (mir.mix as u32 as f32, MIX_LOW.load(std::sync::atomic::Ordering::Relaxed) as u32 as f32);
    let (mut lo, mut hi) = ([1e9f32; 3], [-1e9f32; 3]);
    for q in mir.dq.iter().filter(|q| casts(q, mir.flake)) {
        for k in 0..3 {
            (lo[k], hi[k]) = (lo[k].min(q[12 + k]), hi[k].max(q[12 + k]));
        }
    }
    if hi[0] < lo[0] {
        (lo, hi) = ([-1.0; 3], [1.0; 3]);
    }
    let c = [0, 1, 2].map(|k| 0.5 * (lo[k] + hi[k]));
    let r = (0.5 * ((hi[0] - lo[0]).powi(2) + (hi[1] - lo[1]).powi(2) + (hi[2] - lo[2]).powi(2)).sqrt() + 1.6).min(12.0);
    let unit = |v: [f32; 3]| {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
        v.map(|x| x / l)
    };
    let cross = |a: [f32; 3], b: [f32; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    // (the moon hangs 9 degrees up: its shadows would run across the whole arena, so it casts from 34)
    let moon = unit([fu[52], 0.65, fu[54]]);
    for (k, d) in [unit([fu[136], fu[137], fu[138]]), moon].into_iter().enumerate() {
        let x = unit(cross([0.0, 1.0, 0.0], d));
        let y = cross(d, x);
        let depth = 2.0 * r + 4.0;
        for (row, (a, s, t)) in [(x, 1.0 / r, 0.0), (y, 1.0 / r, 0.0), (d, -1.0 / depth, 0.5)].into_iter().enumerate() {
            for i in 0..3 {
                o[4 + 16 * k + 4 * i + row] = a[i] * s;
            }
            o[4 + 16 * k + 12 + row] = t - dot(a, c) * s;
        }
        o[4 + 16 * k + 15] = 1.0;
    }
    o[36..39].copy_from_slice(&moon);
    o
}

impl Default for Mirror {
    fn default() -> Self {
        Mirror { dq: Vec::with_capacity(R_MAX_DRAWS), p: [0.0; P_FLOATS], fu159: 0.0, nfa: 0, nfb: 0, nui: 0, nft: 0, nhb: 0, nhk: 0, flame: false, live: false, mix: false, blob: -1.0, flake: -1.0 }
    }
}

/// render.c r_frame's copy pass: every array into its buffer (n clamped to R_MAX_DRAWS), and the CPU side into `Mirror`. Nothing
/// grows: the mirror's records are reserved for R_MAX_DRAWS and the streams' fills never pass their buffers (STREAM-ROOM-P).
pub(super) fn extract_frame(src: Extract<Res<FrameRes>>, meshes: Extract<Option<Res<MeshSrc>>>, gpu: Option<ResMut<Gpu>>, queue: Res<RenderQueue>, mut mir: ResMut<Mirror>) {
    let Some(mut gpu) = gpu else { return };
    #[cfg(feature = "pass-probe")]
    let t0 = crate::page::now_ms();
    if let Some(m) = meshes.as_ref() {
        for built in m.0.lock().unwrap().drain(..) {
            gpu.meshes.add_source(built);
        }
    }
    let f = &src.0;
    copy_frame(f, &mut mir);
    (mir.mix, mir.blob, mir.flake) = (MIX.load(std::sync::atomic::Ordering::Relaxed), gpu.meshes.blob as f32, gpu.meshes.flake as f32);
    queue.write_buffer(&gpu.fu, FU_FLOATS as u64 * 4, bytemuck::cast_slice(&mix_lanes(&mir, &f.fu)));
    let w = |b: &Buffer, v: &[f32]| {
        if !v.is_empty() {
            queue.write_buffer(b, 0, bytemuck::cast_slice(v));
        }
    };
    w(&gpu.fu, &f.fu);
    w(&gpu.draws, bytemuck::cast_slice(&mir.dq));
    w(&gpu.fx[0], &f.fxa[..mir.nfa as usize * 9]);
    w(&gpu.fx[1], &f.fxb[..mir.nfb as usize * 9]);
    w(&gpu.fx[2], &f.ft[..mir.nft as usize * 9]);
    w(&gpu.ui, &f.ui[..mir.nui as usize * 8]);
    w(&gpu.hud.hb, &f.hb[..mir.nhb as usize * HUD_STRIDE]);
    w(&gpu.hud.hk, &f.hk[..mir.nhk as usize * HUD_STRIDE]);
    #[cfg(feature = "pass-probe")]
    super::probe::copy(crate::page::now_ms() - t0);
}

/// The CPU half of the copy (no allocation once `Mirror` is made: tests/alloc.rs).
pub fn copy_frame(f: &FrameOut, mir: &mut Mirror) {
    let n = f.dq.len().min(R_MAX_DRAWS); // (ponytail: render.c's fixed capacity)
    mir.dq.clear();
    mir.dq.extend_from_slice(&f.dq[..n]);
    mir.p = f.p;
    mir.fu159 = f.fu[159];
    let verts = |v: &Vec<f32>, stride: usize, cap: u64| ((v.len() / stride) as u64).min(cap) as u32;
    (mir.nfa, mir.nfb, mir.nft, mir.nui) = (verts(&f.fxa, 9, FX_VERTS), verts(&f.fxb, 9, FX_VERTS), verts(&f.ft, 9, FX_VERTS), verts(&f.ui, 8, UI_VERTS));
    mir.nhb = verts(&f.hb, HUD_STRIDE, HB_VERTS);
    mir.nhk = if f.p[22] != 0.0 { verts(&f.hk, HUD_STRIDE, HK_VERTS) } else { 0 }; // (the back layer shows only through a transparent scene)
    mir.live = f.p[4] > 0.0; // (no frame drawn yet: no 1x1 targets first)
    mir.flame = f.ft[..mir.nft as usize * 9].as_chunks::<9>().0.iter().any(|v| soft_class(v[8], v[6]));
}

/// fx-toon-io.wgsl's `soft_class` (the flame class, STYLE_STORM_DESIGN §15.6 / §15.8) of a toon fx vertex's pk and seed lanes:
/// the flame flag, or palette 0 FIRE / 1 EMBER / 15 FLAME, or 2 REIATSU as an along shape (seed < 0). Kept equal to the shader's.
pub fn soft_class(pk: f32, seed: f32) -> bool {
    if pk >= 256.0 {
        return false;
    }
    let pk0 = pk - 32.0 * (pk / 32.0).floor();
    let p = (if pk0 >= 16.0 { pk0 - 16.0 } else { pk0 }) as u32;
    pk >= 128.0 || p == 0 || p == 1 || p == 15 || (p == 2 && seed < 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_frame_clamps_within_capacity() {
        // (the allocation count of the copy and the driver: tests/alloc.rs)
        let mut f = FrameOut::default();
        f.dq.resize(R_MAX_DRAWS + 10, [0.0; DQ_STRIDE]);
        let mut m = Mirror::default();
        let cap = m.dq.capacity();
        copy_frame(&f, &mut m);
        assert_eq!((m.dq.len(), m.dq.capacity()), (R_MAX_DRAWS, cap));
    }

    #[test]
    fn hud_back_layer_only_through_a_transparent_scene() {
        let mut f = FrameOut::default();
        f.hb.resize(3 * HUD_STRIDE, 0.0);
        f.hk.resize(6 * HUD_STRIDE, 0.0);
        let mut m = Mirror::default();
        copy_frame(&f, &mut m);
        assert_eq!((m.nhb, m.nhk), (3, 0));
        f.p[22] = 1.0;
        copy_frame(&f, &mut m);
        assert_eq!((m.nhb, m.nhk), (3, 6));
    }

    #[test]
    fn flame_layer_only_with_a_flame_class_shape() {
        // soft_class as fx-toon-io.wgsl's: the flag, FIRE / EMBER / FLAME, REIATSU only along; ink (+256) never
        assert!(soft_class(128.0 + 5.0, 1.0) && soft_class(0.5, 1.0) && soft_class(1.0 + 16.0, 1.0) && soft_class(15.0 + 32.0, 1.0));
        assert!(soft_class(2.0, -1.0) && !soft_class(2.0, 1.0) && !soft_class(3.0, -1.0) && !soft_class(256.0 + 128.0, 1.0));
        let mut f = FrameOut::default();
        let mut v = [0.0f32; 9];
        (v[6], v[8]) = (1.0, 3.0); // (a BLUE shape)
        f.ft.extend_from_slice(&v);
        let mut m = Mirror::default();
        copy_frame(&f, &mut m);
        assert!(m.nft == 1 && !m.flame, "no flame-class vertex: no layer");
        v[8] = 0.0; // (a FIRE shape)
        f.ft.extend_from_slice(&v);
        copy_frame(&f, &mut m);
        assert!(m.nft == 2 && m.flame);
    }
}
