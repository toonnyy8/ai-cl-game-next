//! The meshes: every Kenpachi / Ichigo / Hisagi / stage mesh the frozen build makes at startup, built in pure Rust into the ids of the
//! frozen image's own mesh registry (duel-data tables.json `mesh_ids`), so a draw record's mesh id is the Lisp's.
//! - `meshgen` (the brief's `gen.rs`: `gen` is a reserved word in edition 2024): engine/lisp/meshgen.lisp (the builder, its primitives, the ink hull);
//! - `body`: the bodies' parts, tagged parts, glows and hulls (engine/lisp/body.lisp BUILD-PARTS over bodies.json's spec);
//! - the weapons: weapons.json's section verts are the built meshes (the extractor ran each DEFWEAPON section on a fresh builder,
//!   as BUILD-WEAPON does), plus their hulls (duel/lisp/body.lisp BUILD-WEAPON);
//! - the ink shadow (body.lisp BODIES-INIT) and `stage` (stage.lisp STAGE-INIT).
//!
//! Every body and weapon of the registry is built since M4b Task 5 (Yamamoto's three bodies, 南's `skeleton`, `ryujin-jakka`, `zanka`,
//! `ya-cane`; Hisagi's in M4a Task 6: `PORTED`).
pub mod body;
pub mod material;
pub mod meshgen;
pub mod stage;

use duel_data::Data;
use meshgen::{hexc, hull, Mb, V3};
use std::collections::BTreeMap;

/// The characters whose looks are ported: their bodies (the name or `<name>-…`), their kits' weapons and intro props (`:intro-weapon`),
/// and the weapons their own looks draw that no kit names (HISAGI-DRAW's orb, hisagi-draw.lisp DRAW-WEAPON :hs-orb). `skeleton` is no
/// character: 南's dead, a look body Yamamoto's looks pose (yama-look.lisp; it has no kit, so only its body is built).
pub const PORTED: [(&str, &[&str]); 6] = [("kenpachi", &[]), ("ichigo", &[]), ("hisagi", &["hs-orb"]), ("yamamoto", &[]), ("skeleton", &[]), ("rukia", &[])];

/// One mesh as `r_mesh_new` gets it: 9 floats a vertex (position, normal, sRGB colour).
pub struct MeshData {
    pub floats: std::sync::Arc<Vec<f32>>,
}

/// A body's meshes by the Lisp's indices: PARTS per joint, EXTRAS and HULLS in BUILD-PARTS' list order.
#[derive(Clone)]
pub struct BodyIds {
    pub parts: Vec<Option<u32>>,
    pub extras: Vec<ExtraId>,
    pub hulls: Vec<HullId>,
    /// PAINT FLAKES (docs/style/STYLE_OIL.md §5): points on each joint's solid surface, in the joint's frame: position, normal, sRGB
    /// colour (the triangle the flake leaves, so it is the colour that surface is drawn in).
    pub samples: Vec<Vec<[f32; 9]>>,
}
/// BUILD-PARTS' EXTRAS #(joint mesh tint emissive tag): TINT None for a tagged solid part, the glow's colour for a glow.
#[derive(Clone)]
pub struct ExtraId {
    pub joint: usize,
    pub id: u32,
    pub tint: Option<V3>,
    pub emissive: f32,
    pub tag: Option<String>,
}
/// BUILD-PARTS' HULLS #(joint mesh tag).
#[derive(Clone)]
pub struct HullId {
    pub joint: usize,
    pub id: u32,
    pub tag: Option<String>,
}
/// BUILD-WEAPON's #(mesh tint emissive hull): TINT None for a solid section (toon like the body), the colour for a glow.
#[derive(Clone)]
pub struct WeaponPartId {
    pub id: u32,
    pub tint: Option<V3>,
    pub emissive: f32,
    pub hull: Option<u32>,
}
/// stage.lisp's meshes.
#[derive(Clone)]
pub struct StageIds {
    pub floor: u32,
    pub walls: u32,
    pub town: u32,
    pub burnt: u32,
    /// *ST-ROCKS*: (chip, its ink hull) x 3.
    pub rocks: Vec<(u32, u32)>,
}

/// The lookup the draw path uses: body part / weapon section / stage piece -> mesh id (keys: the data's lower-case names).
#[derive(Clone)]
pub struct Ids {
    pub bodies: BTreeMap<String, BodyIds>,
    pub weapons: BTreeMap<String, Vec<WeaponPartId>>,
    pub shadow: u32,
    pub stage: StageIds,
    /// PAINT FLAKES: the flake's own mesh (a flat flat-brush flake, both faces facing +Y: shaded like the body point it left), and
    /// each weapon's surface samples (its solid sections, in the weapon's frame) as `BodyIds::samples`.
    pub flake: u32,
    pub weapon_samples: BTreeMap<String, Vec<[f32; 9]>>,
    /// The next free mesh id (above the frozen registry's, then above each art pack built: `Meshes::build_art`).
    pub next_id: u32,
    /// The kits whose art pack is built into these ids (`Meshes::build_art`, `Ids::merge`).
    pub arts: Vec<&'static str>,
}

impl Ids {
    /// Add an art pack's ids (`Meshes::build_art`'s).
    pub fn merge(&mut self, extra: Ids) {
        self.bodies.extend(extra.bodies);
        self.weapons.extend(extra.weapons);
        self.weapon_samples.extend(extra.weapon_samples);
        self.next_id = self.next_id.max(extra.next_id);
        self.arts.extend(extra.arts);
    }
}

/// PAINT FLAKES' surface samples: one per this many m² (15 cm²), at least / at most per part.
const SAMPLE_AREA: f32 = 0.0015;
const SAMPLES_MIN: usize = 8;
const SAMPLES_MAX: usize = 192;

/// Points spread over the triangles of MESHES (9 floats a vertex) by area (the user, 2026-12-20: 「不能以面積為單位取樣嗎？面積越大取樣數量
/// 越高」): one per SAMPLE_AREA m² of surface (at least SAMPLES_MIN, at most SAMPLES_MAX), stratified along the cumulative area, each at
/// its own place inside its triangle; position, normal (the triangle's mean), colour.
fn surface_samples(meshes: &[&[f32]]) -> Vec<[f32; 9]> {
    let tris: Vec<&[f32]> = meshes.iter().flat_map(|m| m.as_chunks::<27>().0.iter().map(|t| &t[..])).collect();
    let area = |v: &[f32]| {
        let (a, b) = (
            [v[9] - v[0], v[10] - v[1], v[11] - v[2]],
            [v[18] - v[0], v[19] - v[1], v[20] - v[2]],
        );
        let c = [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ];
        0.5 * (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt()
    };
    let areas: Vec<f32> = tris.iter().map(|v| area(v)).collect();
    let total: f32 = areas.iter().sum();
    if tris.is_empty() || total <= 0.0 {
        return vec![];
    }
    let n = ((total / SAMPLE_AREA) as usize).clamp(SAMPLES_MIN, SAMPLES_MAX);
    let mut out = Vec::with_capacity(n);
    let (mut t, mut acc) = (0usize, areas[0]);
    for k in 0..n {
        let target = (k as f32 + 0.5) / n as f32 * total;
        while acc < target && t + 1 < tris.len() {
            t += 1;
            acc += areas[t];
        }
        let v = tris[t];
        // a point inside the triangle (a fixed low-discrepancy pair, folded into it)
        let (mut a, mut b) = (
            ((k as f32) * 0.618_034).fract(),
            ((k as f32) * 0.381_966 + 0.5).fract(),
        );
        if a + b > 1.0 {
            (a, b) = (1.0 - a, 1.0 - b);
        }
        let mut q = [0.0f32; 9];
        for c in 0..3 {
            q[c] = v[c] + a * (v[9 + c] - v[c]) + b * (v[18 + c] - v[c]);
            q[3 + c] = (v[3 + c] + v[12 + c] + v[21 + c]) / 3.0;
            q[6 + c] = v[6 + c];
        }
        q[6] = material::red(q[6]);
        out.push(q);
    }
    out
}

/// PAINT FLAKES (the user, 2026-12-20: 「只有最外層的表面會飄散顏料塊」): keep only the samples on a body's outermost surface. The body
/// is posed at rest (JM); from each sample a ray goes 15 cm out along its normal; if it meets any other solid triangle of the body (a
/// robe over the shihakusho, a sleeve over the arm) the point is covered and is dropped. A grid of 8 cm cells keeps it fast (at start).
fn outer_only(
    samples: &mut [Vec<[f32; 9]>],
    solids: &[Vec<&[f32]>],
    jm: &[crate::rig::Mat4; crate::rig::NJ],
) {
    use std::collections::HashMap;
    const CELL: f32 = 0.08;
    const REACH: f32 = 0.15;
    let xf = |m: &crate::rig::Mat4, v: &[f32]| crate::rig::joint_point(m, [v[0], v[1], v[2]]);
    let mut tris: Vec<[[f32; 3]; 3]> = vec![];
    for (j, ms) in solids.iter().enumerate() {
        for m in ms {
            for t in m.as_chunks::<27>().0 {
                tris.push([
                    xf(&jm[j], &t[0..3]),
                    xf(&jm[j], &t[9..12]),
                    xf(&jm[j], &t[18..21]),
                ]);
            }
        }
    }
    let key = |p: [f32; 3]| {
        (
            (p[0] / CELL).floor() as i32,
            (p[1] / CELL).floor() as i32,
            (p[2] / CELL).floor() as i32,
        )
    };
    let mut grid: HashMap<(i32, i32, i32), Vec<u32>> = HashMap::new();
    for (i, t) in tris.iter().enumerate() {
        let lo = key([0, 1, 2].map(|c| t[0][c].min(t[1][c]).min(t[2][c])));
        let hi = key([0, 1, 2].map(|c| t[0][c].max(t[1][c]).max(t[2][c])));
        for x in lo.0..=hi.0 {
            for y in lo.1..=hi.1 {
                for z in lo.2..=hi.2 {
                    grid.entry((x, y, z)).or_default().push(i as u32);
                }
            }
        }
    }
    let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let cross = |a: [f32; 3], b: [f32; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    // Moller-Trumbore: the ray O + t D meets T at 0.004 < t < REACH (the start is off the sample's own face)
    let hits = |o: [f32; 3], d: [f32; 3], t: &[[f32; 3]; 3]| {
        let (e1, e2) = (sub(t[1], t[0]), sub(t[2], t[0]));
        let pv = cross(d, e2);
        let det = dot(e1, pv);
        if det.abs() < 1e-9 {
            return false;
        }
        let tv = sub(o, t[0]);
        let u = dot(tv, pv) / det;
        if !(0.0..=1.0).contains(&u) {
            return false;
        }
        let qv = cross(tv, e1);
        let v = dot(d, qv) / det;
        if v < 0.0 || u + v > 1.0 {
            return false;
        }
        let tt = dot(e2, qv) / det;
        tt > 0.004 && tt < REACH
    };
    for (j, ss) in samples.iter_mut().enumerate() {
        ss.retain(|s| {
            let o = xf(&jm[j], &s[0..3]);
            let n = [0, 1, 2].map(|c| jm[j][c] * s[3] + jm[j][4 + c] * s[4] + jm[j][8 + c] * s[5]);
            let l = dot(n, n).sqrt().max(1e-6);
            let d = n.map(|x| x / l);
            let mut seen: Vec<u32> = vec![];
            for k in 0..=((REACH / (CELL * 0.5)) as usize) {
                let p = [0, 1, 2].map(|c| o[c] + d[c] * (k as f32 * CELL * 0.5));
                if let Some(ix) = grid.get(&key(p)) {
                    for &i in ix {
                        if !seen.contains(&i) {
                            seen.push(i);
                            if hits(o, d, &tris[i as usize]) {
                                return false;
                            }
                        }
                    }
                }
            }
            true
        });
    }
}

/// The flake: a flat-brush mark in the XZ plane (X along: the square loaded start at -0.5, the dry, broken end at +0.5; Z across),
/// every vertex's normal +Y and colour white (the draw's tint is the surface colour), each triangle twice (both windings: seen from
/// either side, shaded as the front).
fn flake_mesh() -> Vec<f32> {
    let rim: [[f32; 2]; 9] = [
        [-0.5, -0.5],
        [-0.5, 0.5],
        [0.2, 0.5],
        [0.5, 0.35],
        [0.32, 0.17],
        [0.48, 0.0],
        [0.32, -0.17],
        [0.5, -0.35],
        [0.2, -0.5],
    ];
    let mut f = Vec::with_capacity(2 * 9 * 27);
    let v = |f: &mut Vec<f32>, x: f32, z: f32| {
        f.extend_from_slice(&[x, 0.0, z, 0.0, 1.0, 0.0, 1.0, 1.0, 1.0])
    };
    for i in 0..9 {
        let (a, b) = (rim[i], rim[(i + 1) % 9]);
        v(&mut f, 0.0, 0.0);
        v(&mut f, a[0], a[1]);
        v(&mut f, b[0], b[1]);
        v(&mut f, 0.0, 0.0);
        v(&mut f, b[0], b[1]);
        v(&mut f, a[0], a[1]);
    }
    f
}

/// The built meshes: a sparse table by Lisp mesh id, and the ids by piece.
pub struct Meshes {
    meshes: Vec<Option<MeshData>>,
    pub ids: Ids,
}

/// duel-data's registry: path -> id. `grow` is the next free id for an art pack's meshes (`Meshes::build_art`): a path the frozen
/// registry does not hold gets the next id above it, in build order.
struct Registry(BTreeMap<String, u32>, Option<u32>, Built);
/// The vertex data built so far, by hash: a fighter's forms share most of their pieces, and equal ones are kept once until the upload
/// (the startup heap: DEVLOG §964).
type Built = std::collections::HashMap<u64, Vec<std::sync::Arc<Vec<f32>>>>;

impl Meshes {
    pub fn get(&self, id: u32) -> Option<&MeshData> {
        self.meshes.get(id as usize).and_then(|m| m.as_ref())
    }
    /// Take and free mesh ID's vertex floats (used by GPU upload so CPU-side mesh floats are reclaimed as they stream to VRAM).
    pub fn take_mesh(&mut self, id: u32) -> Option<MeshData> {
        self.meshes.get_mut(id as usize).and_then(Option::take)
    }
    /// The ids that hold a mesh, ascending.
    pub fn filled(&self) -> impl Iterator<Item = u32> + '_ {
        self.meshes.iter().enumerate().filter(|m| m.1.is_some()).map(|m| m.0 as u32)
    }

    fn put(&mut self, reg: &mut Registry, path: &str, mut floats: Vec<f32>) -> u32 {
        let id = match (reg.0.get(path), reg.1.as_mut()) {
            (Some(i), _) => *i,
            (None, Some(next)) => {
                let i = *next;
                *next += 1;
                reg.0.insert(path.to_string(), i);
                i
            }
            (None, None) => panic!("mesh {path}: not in the registry (tables.json mesh_ids)"),
        };
        if self.meshes.len() <= id as usize {
            self.meshes.resize_with(id as usize + 1, || None);
        }
        let slot = &mut self.meshes[id as usize];
        assert!(slot.is_none(), "mesh {path} (id {id}) built twice");
        let key = {
            use std::hash::Hasher;
            let mut h = std::hash::DefaultHasher::new();
            floats.iter().for_each(|f| h.write_u32(f.to_bits()));
            h.finish()
        };
        let same = reg.2.entry(key).or_default();
        let floats = match same.iter().find(|v| ***v == floats) {
            Some(v) => v.clone(),
            None => {
                floats.shrink_to_fit();
                let v = std::sync::Arc::new(floats);
                same.push(v.clone());
                v
            }
        };
        *slot = Some(MeshData { floats });
        id
    }

    /// port: duel/lisp/body.lisp BUILD-WEAPON of one weapon: its sections' meshes and hulls into the registry's ids.
    fn add_weapon(&mut self, reg: &mut Registry, name: &str, w: &duel_data::Weapon, t_ink: &body::Ink) {
        let key = format!("*WEAPONS*{{:{}}}.MESHES", name.to_uppercase());
        let solids: Vec<Vec<f32>> = w
            .sections
            .iter()
            .filter_map(|s| match s {
                duel_data::Section::Solid { verts, .. } => Some(verts.iter().flatten().copied().collect()),
                _ => None,
            })
            .collect();
        let sl: Vec<&[f32]> = solids.iter().map(|v| v.as_slice()).collect();
        self.ids.weapon_samples.insert(name.to_string(), surface_samples(&sl));
        let mut parts = vec![];
        for (i, s) in w.sections.iter().enumerate() {
            let part = match s {
                duel_data::Section::Solid { ink, ink_color, verts } => {
                    let floats: Vec<f32> = verts.iter().flatten().copied().collect();
                    let h = (*ink > 0.0).then(|| {
                        let mut h = vec![];
                        hull(&mut h, &floats, 0, floats.len(), *ink, 0.8, hexc(ink_color.unwrap_or_else(|| t_ink.of(None))));
                        h
                    });
                    let mut floats = floats;
                    for v in floats.as_chunks_mut::<9>().0 {
                        let m = material::of_weapon([v[6], v[7], v[8]]);
                        material::mark(v, m);
                    }
                    let id = self.put(reg, &format!("{key}[{i}][0]"), floats);
                    WeaponPartId { id, tint: None, emissive: 0.0, hull: h.map(|h| self.put(reg, &format!("{key}[{i}][3]"), h)) }
                }
                duel_data::Section::Glow { emissive, color, verts } => {
                    let id = self.put(reg, &format!("{key}[{i}][0]"), verts.iter().flatten().copied().collect());
                    WeaponPartId { id, tint: Some(hexc(*color)), emissive: *emissive, hull: None }
                }
            };
            parts.push(part);
        }
        self.ids.weapons.insert(name.to_string(), parts);
    }

    /// port: duel/lisp/body.lisp BUILD-BODY of one body (BODY-INK: the data's default ink for a body with no `ink` row).
    fn add_body(&mut self, reg: &mut Registry, d: &Data, name: &str, b: &duel_data::Body, default_ink: &duel_data::tuning::Value) {
        let ink = b.ink.as_ref().map_or_else(|| body::Ink::from_value(default_ink), |rows| body::Ink::parse(rows));
        let p = body::build_body(b, &d.rig, &ink);
        let key = format!("*BODIES*{{:{}}}", name.to_uppercase());
        let solids: Vec<Vec<&[f32]>> = (0..p.parts.len())
            .map(|j| {
                let mut ms: Vec<&[f32]> = p.parts[j].iter().map(|f| f.as_slice()).collect();
                ms.extend(p.extras.iter().filter(|e| e.joint == j && e.tint.is_none() && e.tag.is_none()).map(|e| e.mesh.as_slice()));
                ms
            })
            .collect();
        let mut samples: Vec<Vec<[f32; 9]>> = solids.iter().map(|ms| surface_samples(ms)).collect();
        if solids.len() == crate::rig::NJ {
            let mut jm = [[0.0f32; 16]; crate::rig::NJ];
            let props = crate::rig::Proportions::of(&d.rig, b);
            crate::rig::pose_fk(&[0.0; crate::anim::POSE_N], &props, 0.0, 0.0, 0.0, 0.0, b.scale, b.hunch, &mut jm);
            outer_only(&mut samples, &solids, &jm);
        }
        let parts = p.parts.into_iter().enumerate().map(|(j, mesh)| mesh.map(|f| self.put(reg, &format!("{key}.PARTS[{j}]"), f))).collect();
        let extras = p
            .extras
            .into_iter()
            .enumerate()
            .map(|(i, e)| ExtraId { joint: e.joint, id: self.put(reg, &format!("{key}.EXTRAS[{i}][1]"), e.mesh), tint: e.tint, emissive: e.emissive, tag: e.tag })
            .collect();
        let hulls = p
            .hulls
            .into_iter()
            .enumerate()
            .map(|(i, h)| HullId { joint: h.joint, id: self.put(reg, &format!("{key}.HULLS[{i}][1]"), h.mesh), tag: h.tag })
            .collect();
        self.ids.bodies.insert(name.to_string(), BodyIds { parts, extras, hulls, samples });
    }

    /// The meshes of the art pack's kit (PACK's weapons and the data's `ART_BODY` bodies), built when the kit plays (R6: 「出場時在載入」,
    /// docs/duel/DUEL_LILLE_CORE.md). Their ids start at `first_id` (the `Ids::next_id` of what is built: above the frozen registry, so no
    /// other kit's id moves), in this build order: weapons by name, then bodies by name. Upload `.filled()` and `ids.merge(m.ids)`.
    pub fn build_art(d: &Data, pack: &duel_data::ArtPack, first_id: u32) -> Meshes {
        let mut reg = Registry(BTreeMap::new(), Some(first_id), Built::new());
        let mut m = Meshes {
            meshes: Vec::new(),
            ids: Ids { bodies: BTreeMap::new(), weapons: BTreeMap::new(), shadow: 0, stage: StageIds { floor: 0, walls: 0, town: 0, burnt: 0, rocks: vec![] }, flake: 0, weapon_samples: BTreeMap::new(), next_id: first_id, arts: vec![duel_data::ART_KIT] },
        };
        let default_ink = d.tuning.get("*BODY-INK*").expect("tuning *BODY-INK*");
        let t_ink = body::Ink::from_value(default_ink);
        for (name, w) in &pack.weapons {
            m.add_weapon(&mut reg, name, w, &t_ink);
        }
        for (name, b) in d.bodies.iter().filter(|(n, _)| Data::is_art_body(n)) {
            let b = duel_data::Body { spec: pack.specs.get(name).unwrap_or_else(|| panic!("art pack: no spec for body {name}")).clone(), ..b.clone() };
            m.add_body(&mut reg, d, name, &b, default_ink);
        }
        m.ids.next_id = reg.1.unwrap();
        m
    }

    pub fn build(d: &Data) -> Meshes {
        let table = d.mesh_ids();
        let mut reg = Registry(table.iter().map(|(id, p, _)| (p.clone(), *id)).collect(), None, Built::new());
        let reg = &mut reg;
        let n = table.iter().map(|t| t.0 as usize + 1).max().unwrap_or(0);
        let mut m = Meshes {
            meshes: (0..n).map(|_| None).collect(),
            ids: Ids { bodies: BTreeMap::new(), weapons: BTreeMap::new(), shadow: 0, stage: StageIds { floor: 0, walls: 0, town: 0, burnt: 0, rocks: vec![] }, flake: 0, weapon_samples: BTreeMap::new(), next_id: n as u32, arts: vec![] },
        };
        let ported = |name: &str| PORTED.iter().any(|(c, _)| name == *c || name.starts_with(&format!("{c}-")));

        // port: duel/lisp/body.lisp BODIES-INIT: the ink shadow, a flat unit disc of 24 sides (a = 2 pi (k / 24), long-floats)
        let mut mb = Mb::with_color(hexc(0x14151C));
        let disc: Vec<V3> = (0..24)
            .map(|k| {
                let a = 2.0 * meshgen::PI * (k as f64 / 24.0);
                [duel_sim::math::cos_d(a) as f32, 0.0, duel_sim::math::sin_d(a) as f32]
            })
            .collect();
        mb.poly_out(&disc, None, [0.0, -1.0, 0.0]);
        m.ids.shadow = m.put(reg, "*SHADOW-MESH*", mb.data);
        let mut flake = flake_mesh();
        material::mark(&mut flake, material::PAINT);
        m.ids.flake = m.put(reg, "*PAINT-FLAKE*", flake);

        // port: duel/lisp/body.lisp BUILD-WEAPON (the ported characters' kits' weapons)
        let default_ink = d.tuning.get("*BODY-INK*").expect("tuning *BODY-INK*");
        let t_ink = body::Ink::from_value(default_ink);
        let mut weapons: Vec<&str> = vec![];
        for (c, looks) in PORTED {
            for k in d.kits.kits.get(c).into_iter().flat_map(|forms| forms.values()) {
                weapons.push(&k.weapon);
                weapons.extend(k.intro_weapon.as_ref().and_then(|w| w[0].as_str()));
            }
            weapons.extend(looks);
        }
        weapons.sort();
        weapons.dedup();
        for name in weapons {
            m.add_weapon(reg, name, &d.weapons[name], &t_ink);
        }

        // port: duel/lisp/body.lisp BUILD-BODY (BODY-LOAD-STEPS: every body is built at startup; the art pack's wait for `build_art`)
        for (name, b) in d.bodies.iter().filter(|(n, _)| ported(n) && !Data::is_art_body(n)) {
            m.add_body(reg, d, name, b, default_ink);
        }

        // port: duel/lisp/stage.lisp STAGE-INIT
        let table_f = |name: &str| -> Vec<Vec<f32>> {
            d.tables[name]
                .as_array()
                .unwrap_or_else(|| panic!("tables.json {name}"))
                .iter()
                .map(|r| r.as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect())
                .collect()
        };
        let ruins: Vec<[f32; 3]> = table_f("stage_ruins").iter().map(|r| [r[0], r[1], r[2]]).collect();
        let st = stage::build(&table_f("plaza_cracks"), &ruins);
        m.ids.stage.floor = m.put(reg, "*ST-FLOOR*", st.floor);
        m.ids.stage.walls = m.put(reg, "*ST-WALLS*", st.walls);
        m.ids.stage.town = m.put(reg, "*ST-TOWN*", st.town);
        m.ids.stage.burnt = m.put(reg, "*ST-BURNT*", st.burnt);
        for (k, (rock, h)) in st.rocks.into_iter().enumerate() {
            let pair = (m.put(reg, &format!("*ST-ROCKS*[{k}][0]"), rock), m.put(reg, &format!("*ST-ROCKS*[{k}]."), h));
            m.ids.stage.rocks.push(pair);
        }
        m
    }
}
