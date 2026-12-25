//! port: the paint stream on the GPU (paint.lisp, docs/duel/DUEL_LISP_HUD.md §4.1): render.c r_hud_atlas_new (the baked SDF atlas,
//! uploaded once and sampled linear), the stream's two vertex buffers (render.c `r_hudb`: hb, drawn after the UI; `r_hudbb`: hk,
//! the back layer, drawn into the cleared swapchain under a transparent scene's composite) and their RP_HUD draw.
use super::gpu::buffer;
use bevy::render::render_resource::*;
use bevy::render::renderer::{RenderDevice, RenderQueue};
use duel_look::hud::paint::{Font, HB_FLOATS, HK_FLOATS};

/// paint.lisp's vertex: 16 floats (position xy + uv, colour, p, q).
pub(super) const HUD_STRIDE: usize = 16;
/// render.c R_HUD_VERTS / R_HUDB_VERTS (the streams' MAKE-STREAM-BUFFER caps).
pub(super) const HB_VERTS: u64 = (HB_FLOATS / HUD_STRIDE) as u64;
pub(super) const HK_VERTS: u64 = (HK_FLOATS / HUD_STRIDE) as u64;

pub(super) struct HudGpu {
    pub(super) hb: Buffer,
    pub(super) hk: Buffer,
    /// group 2 of RP_HUD: the atlas and the linear sampler
    g_atlas: BindGroup,
    _atlas: Texture,
}

impl HudGpu {
    /// The buffers and the atlas (`duel_data::hud_atlas`, metrics.bin's width x height), with LAYOUT (`Layouts.tex[1]`) and LINEAR.
    pub(super) fn new(dev: &RenderDevice, queue: &RenderQueue, layout: &BindGroupLayout, linear: &Sampler) -> HudGpu {
        let (f, atlas) = (Font::new(duel_data::HUD_METRICS), duel_data::hud_atlas());
        assert_eq!((f.aw * f.ah) as usize, atlas.len(), "hud-font/atlas.r8 is metrics.bin's width x height");
        let tex = dev.create_texture_with_data(
            queue,
            &TextureDescriptor {
                label: Some("duel hud atlas"),
                size: Extent3d { width: f.aw, height: f.ah, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::R8Unorm,
                usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
                view_formats: &[],
            },
            TextureDataOrder::LayerMajor,
            &atlas,
        );
        let view = tex.create_view(&TextureViewDescriptor::default());
        HudGpu {
            hb: buffer(dev, "duel hud", HB_VERTS * HUD_STRIDE as u64 * 4, BufferUsages::VERTEX),
            hk: buffer(dev, "duel hud back", HK_VERTS * HUD_STRIDE as u64 * 4, BufferUsages::VERTEX),
            g_atlas: dev.create_bind_group("duel hud atlas", layout, &BindGroupEntries::sequential((&view, linear))),
            _atlas: tex,
        }
    }

    /// port: r_frame's RP_HUD draw: NVERTS vertices of the back layer (BACK) or of hb, with the window size S (`g_s`) at group 1.
    pub(super) fn draw(&self, rp: &mut wgpu::RenderPass, pipe: &RenderPipeline, g_empty: &BindGroup, g_s: &BindGroup, back: bool, nverts: u32) {
        rp.set_pipeline(pipe);
        rp.set_bind_group(0, &**g_empty, &[]);
        rp.set_bind_group(1, &**g_s, &[]);
        rp.set_bind_group(2, &*self.g_atlas, &[]);
        rp.set_bind_group(3, &**g_empty, &[]);
        rp.set_vertex_buffer(0, (**if back { &self.hk } else { &self.hb }).slice(..));
        rp.draw(0..nverts, 0..1);
    }
}
