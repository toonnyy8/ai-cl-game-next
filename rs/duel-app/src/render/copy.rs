//! port: render.c r_frame's copy pass: the driver's `FrameOut` into the GPU buffers, and the arrays the passes read on the CPU into
//! `Mirror` (render world, reserved once).
use super::gpu::Gpu;
use super::hud::{HB_VERTS, HK_VERTS, HUD_STRIDE};
use super::{FrameRes, MeshSrc, R_MAX_DRAWS};
use bevy::prelude::*;
use bevy::render::render_resource::*;
use bevy::render::renderer::RenderQueue;
use bevy::render::Extract;
use duel_look::draw::frame::{DQ_STRIDE, P_FLOATS};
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
    pub(super) live: bool,
}

impl Default for Mirror {
    fn default() -> Self {
        Mirror { dq: Vec::with_capacity(R_MAX_DRAWS), p: [0.0; P_FLOATS], fu159: 0.0, nfa: 0, nfb: 0, nui: 0, nft: 0, nhb: 0, nhk: 0, live: false }
    }
}

/// render.c r_frame's copy pass: every array into its buffer (n clamped to R_MAX_DRAWS), and the CPU side into `Mirror`. Nothing
/// grows: the mirror's records are reserved for R_MAX_DRAWS and the streams' fills never pass their buffers (STREAM-ROOM-P).
pub(super) fn extract_frame(src: Extract<Res<FrameRes>>, meshes: Extract<Option<Res<MeshSrc>>>, gpu: Option<ResMut<Gpu>>, queue: Res<RenderQueue>, mut mir: ResMut<Mirror>) {
    let Some(mut gpu) = gpu else { return };
    #[cfg(feature = "pass-probe")]
    let t0 = crate::page::now_ms();
    if let Some(m) = meshes.as_ref()
        && let Some(built) = m.0.lock().unwrap().take()
    {
        gpu.meshes.set_source(built);
    }
    let f = &src.0;
    copy_frame(f, &mut mir);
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
}
