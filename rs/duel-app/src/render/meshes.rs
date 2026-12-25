//! port: engine/c/render.c r_mesh_new: every mesh of `duel_look::mesh::Meshes` uploaded once into 4 MB vertex-buffer chunks (a mesh =
//! chunk, first vertex, count; 36-byte vertices: position, normal, sRGB colour), a few per frame during the load (the frozen game's
//! `:load` steps), indexed by the Lisp mesh id the draw records carry (record[23]).
use bevy::render::render_resource::{Buffer, BufferDescriptor, BufferUsages};
use bevy::render::renderer::{RenderDevice, RenderQueue};
use duel_look::mesh::Meshes;

/// render.c R_CHUNK.
const CHUNK: u64 = 4 << 20;
/// Bytes uploaded per frame during the load.
pub const BUDGET: u64 = 2 << 20;

#[derive(Clone, Copy, Default)]
pub struct RMesh {
    pub buf: u32,
    pub first: u32,
    pub count: u32,
}

/// One `Meshes` to upload: the ids left, the next one. The first (the startup set) goes BUDGET bytes a frame; a later one (a kit's art
/// pack, R6) goes in the frame it arrives, so the first frame of the match that needs it already has it.
struct Job {
    src: Meshes,
    todo: Vec<u32>,
    next: usize,
    at_once: bool,
}

#[derive(Default)]
pub struct MeshGpu {
    pub chunks: Vec<Buffer>,
    used: u64,
    cap: u64,
    /// By mesh id (count 0: none).
    pub table: Vec<RMesh>,
    jobs: Vec<Job>,
    /// The ink shadow's disc: the cast shadows replace it (copy.rs `Mirror::skip`); PAINT FLAKES' mark casts none.
    pub blob: u32,
    pub flake: u32,
    started: bool,
    finished: bool,
}

impl MeshGpu {
    /// Take ownership of meshes to upload.
    pub fn add_source(&mut self, m: Meshes) {
        if !self.started {
            (self.blob, self.flake) = (m.ids.shadow, m.ids.flake);
        }
        let todo = m.filled().collect();
        self.jobs.push(Job { src: m, todo, next: 0, at_once: self.started });
        self.started = true;
    }
    pub fn done(&self) -> bool {
        self.finished && self.jobs.is_empty()
    }
    /// Upload the next meshes, about BUDGET bytes (a late source: all), freeing each mesh's CPU floats immediately after GPU upload.
    pub fn step(&mut self, dev: &RenderDevice, queue: &RenderQueue) {
        let mut sent = 0u64;
        while let Some(job) = self.jobs.first_mut() {
            while job.next < job.todo.len() && (job.at_once || sent < BUDGET) {
                let id = job.todo[job.next];
                job.next += 1;
                let md = job.src.take_mesh(id).expect("filled mesh");
                let v = &md.floats;
                let n = (v.len() / 9) as u32;
                let size = n as u64 * 36;
                if self.table.len() <= id as usize {
                    self.table.resize(id as usize + 1, RMesh::default());
                }
                if n == 0 {
                    continue;
                }
                if self.chunks.is_empty() || self.used + size > self.cap {
                    self.cap = size.max(CHUNK);
                    self.chunks.push(dev.create_buffer(&BufferDescriptor {
                        label: Some("duel mesh chunk"),
                        size: self.cap,
                        usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    }));
                    self.used = 0;
                }
                self.table[id as usize] = RMesh { buf: self.chunks.len() as u32 - 1, first: (self.used / 36) as u32, count: n };
                queue.write_buffer(self.chunks.last().unwrap(), self.used, bytemuck::cast_slice(&v[..n as usize * 9]));
                self.used += size;
                sent += size;
            }
            if job.next < job.todo.len() {
                break; // (this frame's budget is spent)
            }
            self.jobs.remove(0);
            self.finished = true;
        }
    }
}
