//! port: render.c r_frame's passes (the copy pass is copy.rs's): the scene, the flame layer, the bloom, the composite (over the paint
//! stream's back layer), the UI and the paint stream, encoded in render.c's order by `duel_frame`, the one system of the camera's
//! render-graph schedule (`DuelGraph`).
use super::copy::Mirror;
use super::gpu::Gpu;
use super::pipes::*;
use super::pass::*;
use super::{off, ready, DREW, SCENE_MSAA};
use bevy::prelude::*;
use bevy::render::render_resource::*;
use bevy::render::renderer::{RenderContext, RenderQueue, ViewQuery};
use bevy::render::view::{ExtractedWindow, ViewTarget};
use duel_look::draw::frame::DQ_STRIDE;
use std::sync::atomic::Ordering::Relaxed;

/// port: r_draw_queue's choice for one record: drawn in this half (opaque or alpha < 1), and its pipeline: the lit pipes for a
/// transparent record or toon mode 0, RP_HULL for mode 3, RP_TOON for 1 / 2; the clockwise twin when the model's 3x3 determinant
/// is negative (a mirrored transform flips the winding).
pub fn pipe_of(q: &[f32; DQ_STRIDE], transparent: bool) -> Option<usize> {
    if (q[19] < 0.999) != transparent {
        return None;
    }
    let det = q[0] * (q[5] * q[10] - q[9] * q[6]) - q[4] * (q[1] * q[10] - q[9] * q[2]) + q[8] * (q[1] * q[6] - q[5] * q[2]);
    let base = if transparent || q[28] < 0.5 { RP_LIT + 2 * transparent as usize } else if q[28] > 2.5 { RP_HULL } else { RP_TOON };
    Some(base + (det < 0.0) as usize)
}

type Pipes<'a> = [Option<&'a RenderPipeline>; RP_N];

/// The scene pipelines' bind groups (the draw records, the Frame at groups 1 and 3).
fn scene_groups(rp: &mut wgpu::RenderPass, g: &Gpu) {
    rp.set_bind_group(0, &*g.g_draws, &[]);
    rp.set_bind_group(1, &*g.g_frame, &[]);
    rp.set_bind_group(2, &*g.g_shadow, &[]);
    rp.set_bind_group(3, &*g.g_frame, &[]);
}

/// port: r_draw_queue. Returns the records drawn and their triangles (r_tris' share).
fn draw_queue(rp: &mut wgpu::RenderPass, g: &Gpu, pipes: &Pipes, dq: &[[f32; DQ_STRIDE]], transparent: bool, skip: f32) -> (u32, u32) {
    let (mut cur_pipe, mut cur_buf, mut drawn, mut tris) = (usize::MAX, u32::MAX, 0, 0);
    let mut i = 0;
    while i < dq.len() {
        let q = &dq[i];
        let id = q[23] as i32;
        let (Some(pipe), Some(m)) = (pipe_of(q, transparent), (id >= 0 && q[23] != skip).then(|| g.meshes.table.get(id as usize)).flatten().filter(|m| m.count > 0)) else {
            i += 1;
            continue;
        };
        // A run of records with the same mesh and pipeline is one instanced draw (each instance reads draws[instance_index], so the
        // pixels are the same as one draw per record): PAINT FLAKES queue hundreds of flake records in a row, and a draw call per
        // record stalled the phone's main thread (the user, 2026-12-21: 「在散發動多鏈攻擊時會有微妙的卡頓與破音感」).
        let mut j = i + 1;
        while j < dq.len() && dq[j][23] == q[23] && pipe_of(&dq[j], transparent) == Some(pipe) {
            j += 1;
        }
        if pipe != cur_pipe {
            rp.set_pipeline(pipes[pipe].unwrap());
            cur_pipe = pipe;
        }
        if m.buf != cur_buf {
            rp.set_vertex_buffer(0, (*g.meshes.chunks[m.buf as usize]).slice(..));
            cur_buf = m.buf;
        }
        rp.draw(m.first..m.first + m.count, i as u32..j as u32);
        drawn += (j - i) as u32;
        tris += m.count / 3 * (j - i) as u32;
        i = j;
    }
    (drawn, tris)
}

/// The shadow maps (mix.wgsl): the casters' depth from the key light and from the moon, side by side in one texture.
fn shadow_pass(enc: &mut CommandEncoder, g: &Gpu, pipes: &Pipes, mir: &Mirror) {
    let mut rp = enc.begin_render_pass(&RenderPassDescriptor {
        label: Some("duel shadow maps"),
        color_attachments: &[],
        depth_stencil_attachment: Some(RenderPassDepthStencilAttachment { view: &g.shadow, depth_ops: Some(Operations { load: LoadOp::Clear(1.0), store: StoreOp::Store }), stencil_ops: None }),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    rp.set_bind_group(0, &*g.g_draws, &[]);
    rp.set_bind_group(1, &*g.g_frame, &[]);
    rp.set_bind_group(2, &*g.g_empty, &[]);
    rp.set_bind_group(3, &*g.g_frame, &[]);
    let px = super::gpu::SHADOW_PX as f32;
    for k in 0..2 {
        rp.set_pipeline(pipes[RP_SHADOW + k].unwrap());
        rp.set_viewport(k as f32 * px, 0.0, px, px, 0.0, 1.0);
        for (i, q) in mir.dq.iter().enumerate().filter(|(_, q)| super::copy::casts(q, mir.flake)) {
            let Some(m) = g.meshes.table.get(q[23] as usize).filter(|m| m.count > 0) else { continue };
            rp.set_vertex_buffer(0, (*g.meshes.chunks[m.buf as usize]).slice(..));
            rp.draw(m.first..m.first + m.count, i as u32..i as u32 + 1);
        }
    }
}

/// port: r_draw_batch.
fn draw_batch(rp: &mut wgpu::RenderPass, pipes: &Pipes, pipe: usize, buf: &Buffer, nverts: u32) {
    if nverts == 0 {
        return;
    }
    rp.set_pipeline(pipes[pipe].unwrap());
    rp.set_vertex_buffer(0, (**buf).slice(..));
    rp.draw(0..nverts, 0..1);
}

fn color<'a>(view: &'a WgpuTextureView, resolve: Option<&'a WgpuTextureView>, load: LoadOp<wgpu::Color>, store: StoreOp) -> Option<RenderPassColorAttachment<'a>> {
    Some(RenderPassColorAttachment { view, depth_slice: None, resolve_target: resolve, ops: Operations { load, store } })
}

const CLEAR0: LoadOp<wgpu::Color> = LoadOp::Clear(wgpu::Color::TRANSPARENT);

/// port: r_fs_pass (keep_open 0): a full-screen pass into DST (DONT_CARE load: cleared, every pixel is written).
fn fs_pass(enc: &mut CommandEncoder, dst: &TextureView, pipe: &RenderPipeline, g: &Gpu, tex: &BindGroup, u: &BindGroup) {
    let mut rp = enc.begin_render_pass(&RenderPassDescriptor {
        label: Some("duel post"),
        color_attachments: &[color(dst, None, CLEAR0, StoreOp::Store)],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    rp.set_pipeline(pipe);
    rp.set_bind_group(0, &*g.g_empty, &[]);
    rp.set_bind_group(1, &*g.g_empty, &[]);
    rp.set_bind_group(2, &**tex, &[]);
    rp.set_bind_group(3, &**u, &[]);
    rp.draw(0..3, 0..1);
}

/// port: render.c r_frame (the copy pass is `extract_frame`'s). The swapchain is written through a view in its own (non-sRGB)
/// format, as SDL's swapchain (the shaders encode sRGB themselves; Bevy's sRGB view would encode a second time).
pub(super) fn duel_frame(view: ViewQuery<&ViewTarget>, gpu: Option<Res<Gpu>>, mir: Res<Mirror>, cache: Res<PipelineCache>, queue: Res<RenderQueue>, windows: Query<&ExtractedWindow>, mut ctx: RenderContext) {
    #[cfg(feature = "pass-probe")]
    let probe_t0 = crate::page::now_ms();
    let Some(win) = windows.iter().next() else { return };
    let (Some(st), Some(fmt)) = (win.swap_chain_texture.as_ref(), win.swap_chain_texture_format) else { return };
    // the swapchain in its own format (Chrome: bgra8unorm or rgba8unorm); a surface that is sRGB itself (native) is written as it is
    // (M3A_NOTES §9)
    let swap_view = st.texture.create_view(&TextureViewDescriptor { format: Some(fmt), ..Default::default() });
    // Bevy presents a window only when its view target's output was used this frame, and keeps an unpresented swapchain texture for
    // the next update, where the web canvas has already expired it: mark it every frame (the passes below, or the clear, write it)
    let _ = view.into_inner().out_texture_color_attachment(None);
    let ready_frame = gpu.as_deref().filter(|g| ready() && mir.live && g.targets.is_some());
    let Some(g) = ready_frame else {
        // still loading: a cleared canvas (render.c never draws before its pipelines exist either)
        ctx.command_encoder().begin_render_pass(&RenderPassDescriptor {
            label: Some("duel loading"),
            color_attachments: &[color(&swap_view, None, LoadOp::Clear(wgpu::Color::BLACK), StoreOp::Store)],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        return;
    };
    let t = g.targets.as_ref().unwrap();
    let mut pipes: Pipes = [None; RP_N];
    for (i, id) in g.pipes.iter().enumerate() {
        pipes[i] = id.and_then(|id| cache.get_render_pipeline(id));
    }
    let p = &mir.p;
    let (nfa, nfb, nui, nft) = (mir.nfa, mir.nfb, mir.nui, mir.nft);
    let ms = SCENE_MSAA > 1;
    let enc = ctx.command_encoder();

    let skip = if mir.mix > 0 { mir.blob } else { -1.0 };
    if mir.mix > 0 {
        shadow_pass(enc, g, &pipes, &mir);
    }
    // scene: sky, opaque (+ ink hulls), transparent, toon fx, fx; MSAA resolves into the scene target
    // the flame layer only when a flame-class shape is there to fill it (PAINT FLAMES draws the flames as flakes, so most frames have
    // none): an empty layer composites to nothing and RP_BRIGHT_FL equals RP_BRIGHT where it is empty, so skipping it moves no pixel
    let layer = p[24] < 1.0 && nft > 0 && mir.flame;
    let (sv, sr): (&WgpuTextureView, Option<&WgpuTextureView>) = if ms { (t.msaa.as_ref().unwrap(), Some(&t.scene)) } else { (&t.scene, None) };
    let resolve_store = if ms { StoreOp::Discard } else { StoreOp::Store };
    let depth = |load: LoadOp<f32>, store: StoreOp| {
        Some(RenderPassDepthStencilAttachment { view: &t.depth, depth_ops: Some(Operations { load, store }), stencil_ops: None })
    };
    {
        let mut rp = enc.begin_render_pass(&RenderPassDescriptor {
            label: Some("duel scene"),
            color_attachments: &[color(sv, sr, CLEAR0, if layer { StoreOp::Store } else { resolve_store })],
            depth_stencil_attachment: depth(LoadOp::Clear(1.0), if layer { StoreOp::Store } else { StoreOp::Discard }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        scene_groups(&mut rp, g);
        if p[22] == 0.0 && !off(SKY) {
            rp.set_pipeline(pipes[if p[10] != 0.0 { RP_SKY_TOON } else { RP_SKY }].unwrap());
            rp.draw(0..3, 0..1); // (transparent: the clear (0,0,0,0) stays)
        }
        let (d0, t0) = if off(OPAQUE) { (0, 0) } else { draw_queue(&mut rp, g, &pipes, &mir.dq, false, skip) };
        let (d1, t1) = if off(TRANSPARENT) { (0, 0) } else { draw_queue(&mut rp, g, &pipes, &mir.dq, true, skip) };
        super::DRAWS.store(d0 + d1, std::sync::atomic::Ordering::Relaxed);
        super::TRIS.store(t0 + t1, std::sync::atomic::Ordering::Relaxed);
        if !off(FX) {
            draw_batch(&mut rp, &pipes, RP_FXT_M, &g.fx[2], nft); // the multiplied washes (T8: the floor stains), over the floor
        }
        if off(FX) {
        } else if !layer {
            draw_batch(&mut rp, &pipes, RP_FXT, &g.fx[2], nft);
            draw_batch(&mut rp, &pipes, RP_FXT_G, &g.fx[2], nft); // ink at a glass level, blended over the opaque toon fx
            if mir.fu159 > 0.0 {
                draw_batch(&mut rp, &pipes, RP_FXT_F, &g.fx[2], nft); // the soft flame's fringe: FU[159] = feather px
            }
            draw_batch(&mut rp, &pipes, RP_FXA, &g.fx[0], nfa);
            draw_batch(&mut rp, &pipes, RP_FXB, &g.fx[1], nfb);
        } else {
            draw_batch(&mut rp, &pipes, RP_FXT_N, &g.fx[2], nft); // every toon fx but the flames
            draw_batch(&mut rp, &pipes, RP_FXT_G, &g.fx[2], nft); // ink at a glass level, blended
        }
    }
    if layer && !off(FLAME) {
        {
            // pass B: the flame layer, cleared to 0, sharing the scene's depth
            let (lv, lr): (&WgpuTextureView, Option<&WgpuTextureView>) = if ms { (t.flame_msaa.as_ref().unwrap(), Some(&t.flame)) } else { (&t.flame, None) };
            let mut rp = enc.begin_render_pass(&RenderPassDescriptor {
                label: Some("duel flame layer"),
                color_attachments: &[color(lv, lr, CLEAR0, resolve_store)],
                depth_stencil_attachment: depth(LoadOp::Load, StoreOp::Store),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            scene_groups(&mut rp, g);
            if !off(FX) {
                draw_batch(&mut rp, &pipes, RP_FXT_L, &g.fx[2], nft);
            }
            if mir.fu159 > 0.0 && !off(FX) {
                draw_batch(&mut rp, &pipes, RP_FXT_FL, &g.fx[2], nft);
            }
        }
        // pass C: the layer over the scene at one opacity (P.x = rp[24]), then the other fx
        queue.write_buffer(&g.u_fl, 0, bytemuck::cast_slice(&[p[24], 0.0, 0.0, 0.0]));
        let mut rp = enc.begin_render_pass(&RenderPassDescriptor {
            label: Some("duel scene C"),
            color_attachments: &[color(sv, sr, LoadOp::Load, resolve_store)],
            depth_stencil_attachment: depth(LoadOp::Load, StoreOp::Discard),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        rp.set_pipeline(pipes[RP_COMP_FL].unwrap());
        rp.set_bind_group(0, &*g.g_empty, &[]);
        rp.set_bind_group(1, &*g.g_empty, &[]);
        rp.set_bind_group(2, &*t.g_fl, &[]);
        rp.set_bind_group(3, &*g.g_u_fl, &[]);
        rp.draw(0..3, 0..1);
        scene_groups(&mut rp, g); // (the Frame back for the fx below)
        if !off(FX) {
            draw_batch(&mut rp, &pipes, RP_FXA, &g.fx[0], nfa);
            draw_batch(&mut rp, &pipes, RP_FXB, &g.fx[1], nfb);
        }
    }

    // bloom: bright pass at 1/2, separable blur at 1/2 and 1/4
    let bloom = p[0] != 0.0;
    let bloom_on = bloom && !off(BLOOM);
    let (hw, hh, qw, qh) = ((t.w / 2).max(1) as f32, (t.h / 2).max(1) as f32, (t.w / 4).max(1) as f32, (t.h / 4).max(1) as f32);
    if bloom_on {
        let wq = |b: &Buffer, u: [f32; 4]| queue.write_buffer(b, 0, bytemuck::cast_slice(&u));
        if layer {
            wq(&g.u_bright, [p[1], p[23], p[24], 0.0]);
            fs_pass(enc, &t.half[0], pipes[RP_BRIGHT_FL].unwrap(), g, &t.g_bright_fl, &g.g_u_bright);
        } else {
            wq(&g.u_bright, [p[1], p[23], 0.0, 0.0]);
            fs_pass(enc, &t.half[0], pipes[RP_BRIGHT].unwrap(), g, &t.g_bright, &g.g_u_bright);
        }
        let steps = [([1.0 / hw, 0.0, 0.0, 0.0], &t.half[1]), ([0.0, 1.0 / hh, 0.0, 0.0], &t.half[0]), ([1.0 / qw, 0.0, 0.0, 0.0], &t.q[0]), ([0.0, 1.0 / qh, 0.0, 0.0], &t.q[1])];
        for (i, (u, dst)) in steps.into_iter().enumerate() {
            wq(&g.u_blur[i], u);
            fs_pass(enc, dst, pipes[RP_BLUR].unwrap(), g, &t.g_blur[i], &g.g_u_blur[i]);
        }
    }

    // the split (split.wgsl), in window heights: *GRADE-SPLIT*'s shear, or the cut's while it is on (its open >= 0)
    let wh = if p[7] > 0.0 { p[7] } else { 1.0 };
    let cut_on = p[28] != 0.0 || p[29] != 0.0;
    let shear = if cut_on { p[28] / wh } else if p[7] > 0.0 { p[9] / p[7] } else { 0.0 };
    let cut = if cut_on { [(p[25] - 0.5 * p[6]) / wh, (p[26] - 0.5 * wh) / wh, p[27], p[29] / wh] } else { [0.0, 0.0, 0.0, -1.0] };
    let strength = if bloom { p[2] } else { 0.0 };

    // composite to the swapchain, then the UI and the paint stream on top in the same pass; with a back layer (hk: a transparent
    // scene only, copy.rs), it is drawn first into the cleared swapchain and the scene goes premultiplied over it (RP_COMP_AO)
    let (nhb, nhk) = (mir.nhb, mir.nhk);
    let (pipe, u): (usize, [f32; 20]) = if p[11] != 0.0 && p[22] == 0.0 {
        let u = [strength, p[3], p[8], shear, p[11], p[12], p[13], p[14], p[15], p[16], p[17], p[21], p[18], p[19], p[20], 0.0, cut[0], cut[1], cut[2], cut[3]];
        (RP_COMP_FX, u)
    } else {
        let mut u = [0.0; 20];
        u[..8].copy_from_slice(&[strength, p[3], p[8], shear, cut[0], cut[1], cut[2], cut[3]]);
        (if nhk > 0 { RP_COMP_AO } else if p[22] != 0.0 { RP_COMP_A } else { RP_COMP }, u)
    };
    queue.write_buffer(&g.u_comp, 0, bytemuck::cast_slice(&u));
    if nui > 0 || nhb > 0 || nhk > 0 {
        queue.write_buffer(&g.u_s, 0, bytemuck::cast_slice(&[p[6], p[7], 0.0, 0.0]));
    }
    let mut rp = enc.begin_render_pass(&RenderPassDescriptor {
        label: Some("duel composite"),
        color_attachments: &[color(&swap_view, None, CLEAR0, StoreOp::Store)],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    if nhk > 0 && !off(UI_HUD) {
        g.hud.draw(&mut rp, pipes[RP_HUD].unwrap(), &g.g_empty, &g.g_u_s, true, nhk);
    }
    rp.set_pipeline(pipes[pipe].unwrap());
    rp.set_bind_group(0, &*g.g_empty, &[]);
    rp.set_bind_group(1, &*g.g_empty, &[]);
    rp.set_bind_group(2, &*t.g_comp, &[]);
    rp.set_bind_group(3, &*g.g_u_comp, &[]);
    rp.draw(0..3, 0..1);
    if nui > 0 && !off(UI_HUD) {
        rp.set_pipeline(pipes[RP_UI].unwrap());
        rp.set_bind_group(1, &*g.g_u_s, &[]);
        rp.set_bind_group(2, &*g.g_font, &[]);
        rp.set_bind_group(3, &*g.g_empty, &[]);
        rp.set_vertex_buffer(0, (*g.ui).slice(..));
        rp.draw(0..nui, 0..1);
    }
    if nhb > 0 && !off(UI_HUD) {
        g.hud.draw(&mut rp, pipes[RP_HUD].unwrap(), &g.g_empty, &g.g_u_s, false, nhb);
    }
    drop(rp);
    DREW.store(true, Relaxed);
    #[cfg(feature = "pass-probe")]
    super::probe::encode(crate::page::now_ms() - probe_t0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_pipes() {
        let mut q = [0.0f32; DQ_STRIDE];
        (q[0], q[5], q[10], q[19]) = (1.0, 1.0, 1.0, 1.0);
        assert_eq!(pipe_of(&q, false), Some(RP_LIT));
        assert_eq!(pipe_of(&q, true), None);
        q[28] = 2.0;
        assert_eq!(pipe_of(&q, false), Some(RP_TOON));
        q[28] = 3.0;
        q[0] = -1.0; // mirrored
        assert_eq!(pipe_of(&q, false), Some(RP_HULL + 1));
        q[19] = 0.5; // alpha < 1: the lit transparent pipes whatever the toon mode
        assert_eq!(pipe_of(&q, true), Some(RP_LIT_T + 1));
    }
}
