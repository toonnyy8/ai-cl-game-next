//! port: render.c r_init and r_targets: the GPU state the passes draw with (the samplers, the per-frame buffers, the post uniforms,
//! the font atlas, the paint stream's (hud.rs), the pipelines, the offscreen targets and their bind groups), and `prepare`, which
//! makes it ready (the meshes' load, the pipelines once the swapchain's format is known, the targets at the frame's size, READY).
use super::copy::{Mirror, FX_VERTS, UI_VERTS};
use super::hud::HudGpu;
use super::meshes::MeshGpu;
use super::pipes::*;
use super::{FontBytes, Shaders, R_MAX_DRAWS, READY, SCENE_MSAA};
use bevy::prelude::*;
use bevy::render::render_resource::*;
use bevy::render::renderer::{RenderDevice, RenderQueue};
use bevy::render::view::ExtractedWindow;
use duel_look::draw::frame::{DQ_STRIDE, FU_FLOATS};
use std::sync::atomic::Ordering::Relaxed;

/// The offscreen targets (render.c r_targets) and the post passes' texture bind groups.
pub(super) struct Targets {
    pub(super) w: u32,
    pub(super) h: u32,
    pub(super) scene: TextureView,
    pub(super) msaa: Option<TextureView>,
    pub(super) flame: TextureView,
    pub(super) flame_msaa: Option<TextureView>,
    pub(super) depth: TextureView,
    pub(super) half: [TextureView; 2],
    pub(super) q: [TextureView; 2],
    /// group 2 of: RP_BRIGHT (scene), RP_BRIGHT_FL (scene, flame), the four blurs (half0, half1, half0, q0), the composites (scene,
    /// half0, q1), RP_COMP_FL (flame, nearest)
    pub(super) g_bright: BindGroup,
    pub(super) g_bright_fl: BindGroup,
    pub(super) g_blur: [BindGroup; 4],
    pub(super) g_comp: BindGroup,
    pub(super) g_fl: BindGroup,
    /// the textures behind the views (a dropped texture is destroyed: the web backend frees it at once)
    _keep: Vec<Texture>,
}

#[derive(Resource)]
pub(super) struct Gpu {
    pub(super) layouts: Layouts,
    pub(super) draws: Buffer,
    pub(super) fu: Buffer,
    pub(super) fx: [Buffer; 3],
    pub(super) ui: Buffer,
    /// the post uniforms P: bright, the four blurs, the composite (5 vec4: RP_COMP_FX's, the first 2 RP_COMP's), the flame comp, ui's S
    pub(super) u_bright: Buffer,
    pub(super) u_blur: [Buffer; 4],
    pub(super) u_comp: Buffer,
    pub(super) u_fl: Buffer,
    pub(super) u_s: Buffer,
    pub(super) g_empty: BindGroup,
    pub(super) g_draws: BindGroup,
    pub(super) g_frame: BindGroup,
    /// The shadow maps, side by side (mix.wgsl), and their group.
    pub(super) shadow: TextureView,
    pub(super) g_shadow: BindGroup,
    pub(super) g_u_bright: BindGroup,
    pub(super) g_u_blur: [BindGroup; 4],
    pub(super) g_u_comp: BindGroup,
    pub(super) g_u_fl: BindGroup,
    pub(super) g_u_s: BindGroup,
    pub(super) g_font: BindGroup,
    _font: Texture,
    pub(super) hud: HudGpu,
    pub(super) linear: Sampler,
    pub(super) nearest: Sampler,
    pub(super) pipes: [Option<CachedRenderPipelineId>; RP_N],
    pub(super) swap: Option<TextureFormat>,
    pub(super) targets: Option<Targets>,
    pub(super) meshes: MeshGpu,
    pub(super) failed: bool,
}

/// One shadow map's side in texels.
pub(super) const SHADOW_PX: u32 = 1536;

pub(super) fn buffer(dev: &RenderDevice, label: &'static str, size: u64, usage: BufferUsages) -> Buffer {
    dev.create_buffer(&BufferDescriptor { label: Some(label), size, usage: usage | BufferUsages::COPY_DST, mapped_at_creation: false })
}

/// port: render.c r_init (+ ui.lisp's r_font_new, the game's r_hud_atlas_new): the samplers, the per-frame buffers, the atlases.
pub(super) fn init_gpu(mut commands: Commands, dev: Res<RenderDevice>, queue: Res<RenderQueue>, cache: Res<PipelineCache>, font: Res<FontBytes>) {
    let layouts = Layouts::new();
    let sampler = |f: FilterMode| {
        dev.create_sampler(&SamplerDescriptor {
            address_mode_u: AddressMode::ClampToEdge,
            address_mode_v: AddressMode::ClampToEdge,
            address_mode_w: AddressMode::ClampToEdge,
            mag_filter: f,
            min_filter: f,
            ..Default::default()
        })
    };
    let (linear, nearest) = (sampler(FilterMode::Linear), sampler(FilterMode::Nearest));
    let draws = buffer(&dev, "duel draws", (R_MAX_DRAWS * DQ_STRIDE * 4) as u64, BufferUsages::STORAGE);
    let fu = buffer(&dev, "duel frame", ((FU_FLOATS + super::copy::MX_FLOATS) * 4) as u64, BufferUsages::UNIFORM);
    let fx = [0, 1, 2].map(|_| buffer(&dev, "duel fx", FX_VERTS * 36, BufferUsages::VERTEX));
    let ui = buffer(&dev, "duel ui", UI_VERTS * 32, BufferUsages::VERTEX);
    let u16b = |l| buffer(&dev, l, 16, BufferUsages::UNIFORM);
    let (u_bright, u_comp, u_fl, u_s) = (u16b("duel P bright"), buffer(&dev, "duel P comp", 80, BufferUsages::UNIFORM), u16b("duel P flame"), u16b("duel S"));
    let u_blur = [0, 1, 2, 3].map(|_| u16b("duel P blur"));
    let bgl = |d: &BindGroupLayoutDescriptor| cache.get_bind_group_layout(d);
    let uni = bgl(&layouts.uni);
    let ug = |b: &Buffer| dev.create_bind_group("duel uni", &uni, &BindGroupEntries::single(b.as_entire_binding()));
    let tex = dev.create_texture_with_data(
        &queue,
        &TextureDescriptor {
            label: Some("duel font"),
            size: Extent3d { width: super::ui::ATLAS_W, height: super::ui::ATLAS_H, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::R8Unorm,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
        },
        bevy::render::render_resource::TextureDataOrder::LayerMajor,
        &font.0,
    );
    let font_view = tex.create_view(&TextureViewDescriptor::default());
    let compare = dev.create_sampler(&SamplerDescriptor { compare: Some(CompareFunction::LessEqual), mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..Default::default() });
    let shadow = dev
        .create_texture(&TextureDescriptor {
            label: Some("duel shadow maps"),
            size: Extent3d { width: 2 * SHADOW_PX, height: SHADOW_PX, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: DEPTH_FORMAT,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&TextureViewDescriptor::default());
    let g = Gpu {
        g_empty: dev.create_bind_group("duel empty", &bgl(&layouts.empty), &[]),
        g_draws: dev.create_bind_group("duel draws", &bgl(&layouts.draws), &BindGroupEntries::single(draws.as_entire_binding())),
        g_frame: ug(&fu),
        g_shadow: dev.create_bind_group("duel shadow", &bgl(&layouts.shadow), &BindGroupEntries::sequential((&shadow, &compare))),
        shadow,
        g_u_bright: ug(&u_bright),
        g_u_blur: [0, 1, 2, 3].map(|i| ug(&u_blur[i])),
        g_u_comp: ug(&u_comp),
        g_u_fl: ug(&u_fl),
        g_u_s: ug(&u_s),
        g_font: dev.create_bind_group("duel font", &bgl(&layouts.tex[1]), &BindGroupEntries::sequential((&font_view, &nearest))),
        _font: tex,
        hud: HudGpu::new(&dev, &queue, &bgl(&layouts.tex[1]), &linear),
        layouts,
        draws,
        fu,
        fx,
        ui,
        u_bright,
        u_blur,
        u_comp,
        u_fl,
        u_s,
        linear,
        nearest,
        pipes: [None; RP_N],
        swap: None,
        targets: None,
        meshes: MeshGpu::default(),
        failed: false,
    };
    commands.insert_resource(g);
}

/// The load (the meshes, a few per frame), the pipelines (once the swapchain's format is known), the targets (render.c r_targets),
/// and READY.
pub(super) fn prepare(mut gpu: Option<ResMut<Gpu>>, dev: Res<RenderDevice>, queue: Res<RenderQueue>, cache: Res<PipelineCache>, shaders: Res<Shaders>, mir: Res<Mirror>, windows: Query<&ExtractedWindow>) {
    let Some(g) = gpu.as_deref_mut() else { return };
    g.meshes.step(&dev, &queue);
    if g.swap.is_none()
        && let Some(f) = windows.iter().next().and_then(|w| w.swap_chain_texture_format)
    {
        g.swap = Some(f);
        let sh = |n: &str| shaders.0.iter().find(|s| s.0 == n).expect("program").1.clone();
        for d in &DEFS {
            g.pipes[d.slot] = Some(cache.queue_render_pipeline(descriptor(d, &sh, &g.layouts, SCENE_MSAA, f)));
        }
    }
    if mir.live {
        let (w, h) = (mir.p[4] as u32, mir.p[5] as u32);
        if g.targets.as_ref().is_none_or(|t| (t.w, t.h) != (w, h)) {
            g.targets = Some(targets(g, &dev, &cache, w, h));
        }
    }
    let mut ok = g.swap.is_some();
    for (slot, id) in g.pipes.iter().enumerate() {
        let Some(id) = id else { continue };
        match cache.get_render_pipeline_state(*id) {
            CachedPipelineState::Ok(_) => {}
            CachedPipelineState::Err(e) if !g.failed => {
                crate::page::say(&format!("render: pipeline {slot} failed: {e}"));
                g.failed = true;
                ok = false;
            }
            _ => ok = false,
        }
    }
    READY.store(ok && g.meshes.done(), Relaxed); // (the targets follow the first drawn frame's size: `mir.live`)
}

/// port: render.c r_targets (+ the bind groups that read them).
fn targets(g: &Gpu, dev: &RenderDevice, cache: &PipelineCache, w: u32, h: u32) -> Targets {
    let keep = std::cell::RefCell::new(Vec::new());
    let tex = |w: u32, h: u32, f: TextureFormat, samples: u32, usage: TextureUsages| {
        let t = dev.create_texture(&TextureDescriptor {
            label: Some("duel target"),
            size: Extent3d { width: w.max(1), height: h.max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: if samples > 1 { 4 } else { 1 },
            dimension: TextureDimension::D2,
            format: f,
            usage,
            view_formats: &[],
        });
        let v = t.create_view(&TextureViewDescriptor::default());
        keep.borrow_mut().push(t);
        v
    };
    let rt = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
    let ms = SCENE_MSAA > 1;
    let scene = tex(w, h, SCENE_FORMAT, 1, rt);
    let msaa = ms.then(|| tex(w, h, SCENE_FORMAT, SCENE_MSAA, TextureUsages::RENDER_ATTACHMENT));
    let flame = tex(w, h, SCENE_FORMAT, 1, rt);
    let flame_msaa = ms.then(|| tex(w, h, SCENE_FORMAT, SCENE_MSAA, TextureUsages::RENDER_ATTACHMENT));
    let depth = tex(w, h, DEPTH_FORMAT, SCENE_MSAA, TextureUsages::RENDER_ATTACHMENT);
    let half = [0, 1].map(|_| tex(w / 2, h / 2, SCENE_FORMAT, 1, rt));
    let q = [0, 1].map(|_| tex(w / 4, h / 4, SCENE_FORMAT, 1, rt));
    let l = |n: usize| cache.get_bind_group_layout(&g.layouts.tex[n]);
    let (l1, l2, l3) = (l(1), l(2), l(3));
    let lin = &g.linear;
    let g1 = |a: &TextureView| dev.create_bind_group("duel tex1", &l1, &BindGroupEntries::sequential((a, lin)));
    Targets {
        g_bright: g1(&scene),
        g_bright_fl: dev.create_bind_group("duel tex2", &l2, &BindGroupEntries::sequential((&scene, lin, &flame, lin))),
        g_blur: [g1(&half[0]), g1(&half[1]), g1(&half[0]), g1(&q[0])],
        g_comp: dev.create_bind_group("duel tex3", &l3, &BindGroupEntries::sequential((&scene, lin, &half[0], lin, &q[1], lin))),
        g_fl: dev.create_bind_group("duel tex1", &l1, &BindGroupEntries::sequential((&flame, &g.nearest))),
        w,
        h,
        scene,
        msaa,
        flame,
        flame_msaa,
        depth,
        half,
        q,
        _keep: keep.into_inner(),
    }
}
