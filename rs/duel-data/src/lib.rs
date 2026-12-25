//! Plain data tables (kits, moves, clips, bodies, tuning ...) loaded bit-exact from the extractor's JSON (rs/duel-data/data,
//! tools/port/extract). Every typed struct denies unknown fields, so a schema drift fails the load. No Bevy, ever.
#![forbid(unsafe_code)]
use serde::de::{self, Deserializer, MapAccess, SeqAccess, Visitor};
use serde::Deserialize;
use std::borrow::{Borrow, Cow};
use std::collections::BTreeMap;
use std::ops::Index;
use std::path::Path;
use std::sync::OnceLock;

pub mod body;
pub mod checksum;
pub mod clips;
pub mod fx;
pub mod kits;
pub mod moves;
pub mod tables;
pub mod tuning;

pub use body::{Body, Rig, RigJoint, Section, Weapon};
pub use clips::Clip;
pub use kits::{Core, Kit, Kits, Meter, MoveClass};
pub use moves::{AdvBlock, HitWin, Move, Params};
pub use tables::{DebugRange, Glyph};

/// The data files, in the checksum's order (by name). manifest.json is read apart; hud-font/ is raw bytes for the HUD.
pub const FILES: [&str; 14] = [
    ART_FILE,
    "bodies.json",
    "clips.json",
    "cines.json",
    "debug_ranges.json",
    "fx.json",
    "glyphs.json",
    "kits.json",
    "moves.json",
    "poses.json",
    "rig.json",
    "tables.json",
    "tuning.json",
    "weapons.json",
];

/// The kit art pack (docs/bevy/DATA_FORMAT.md "Art packs"): the kit whose art is loaded only when it plays, its file (the weapons, poses
/// and clips of its rows, apart from bodies.json: the bodies' rows stay, without their `spec`: the sim reads their scalars at startup), and the prefix of its bodies' names.
/// ponytail: one pack; a second kit turns these three constants into a table and `Data`'s `art` into a vector of sources.
pub const ART_KIT: &str = "barro";
pub const ART_FILE: &str = "art-barro.json";
pub const ART_BODY: &str = "lille";
macro_rules! embed {
    ($($f:literal),*) => { [$(($f, include_bytes!(concat!(env!("OUT_DIR"), "/", $f, ".z")) as &'static [u8])),*] };
}
/// `hud-font/metrics.bin`: tools/sdf-bake.py's glyph table (paint.lisp PAINT-FONT-INIT reads it; outside the checksum).
pub static HUD_METRICS: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/data/hud-font/metrics.bin"));
/// `hud-font/atlas.r8`: tools/sdf-bake.py's SDF atlas, one R8 texel per byte, metrics.bin's width x height (render.c r_hud_atlas_new
/// uploads it, once; outside the checksum).
pub fn hud_atlas() -> Vec<u8> {
    inflate(include_bytes!(concat!(env!("OUT_DIR"), "/atlas.r8.z")))
}

/// Every file, compressed by build.rs: 13.8 MB of text and texels that would otherwise stay in the page's memory for the session take 3 MB
/// (each is inflated when it is parsed and let go; the art pack only when its kit plays, `Data::ensure_art`).
static EMBEDDED: [(&str, &[u8]); 15] = embed!(
    "art-barro.json", "bodies.json", "clips.json", "cines.json", "debug_ranges.json", "fx.json", "glyphs.json", "kits.json", "moves.json", "poses.json", "rig.json",
    "tables.json", "tuning.json", "weapons.json", "manifest.json"
);

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub counts: BTreeMap<String, usize>,
    pub float_checksum: String,
    pub skipped_tuning: usize,
}

#[derive(Debug)]
pub struct Data {
    pub moves: Vec<Move>,
    pub kits: Kits,
    pub clips: Overlay<Clip>,
    /// Named poses, 68 floats each (+POSE-N+).
    pub poses: Overlay<Vec<f32>>,
    pub rig: Rig,
    pub bodies: BTreeMap<String, Body>,
    pub weapons: Overlay<Weapon>,
    /// fx.json / cines.json (docs/style/FX_JSON.md).
    pub fx: fx::FxFile,
    pub cines: fx::CineFile,
    pub glyphs: Vec<Glyph>,
    pub debug_ranges: Vec<DebugRange>,
    pub tables: tables::Tables,
    pub tuning: tuning::Tuning,
    pub manifest: Manifest,
    /// The files in FILES order (the checksum's input, and the art pack's until `ensure_art`).
    raw: Vec<Src>,
}

/// build.rs's `.z`: the length (u32, little-endian), then the deflate stream.
fn inflate(z: &[u8]) -> Vec<u8> {
    let (n, z) = z.split_first_chunk::<4>().expect("embedded data: no length");
    let mut out = vec![0; u32::from_le_bytes(*n) as usize];
    let got = miniz_oxide::inflate::decompress_slice_iter_to_slice(&mut out, std::iter::once(z), false, false).expect("embedded data: inflate");
    assert_eq!(got, out.len(), "embedded data: inflate");
    out
}

/// A data file: compressed (embedded) or text (read from a directory / the page's data/ files).
#[derive(Debug)]
enum Src {
    Z(&'static [u8]),
    Text(Vec<u8>),
}
impl Src {
    fn bytes(&self) -> Cow<'_, [u8]> {
        match self {
            Src::Z(z) => Cow::Owned(inflate(z)),
            Src::Text(t) => Cow::Borrowed(t),
        }
    }
}

/// art-<kit>.json: the weapons, poses and clips of one kit's art (a row as in weapons.json / poses.json / clips.json).
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct ArtPack {
    pub weapons: BTreeMap<String, Weapon>,
    pub poses: BTreeMap<String, Vec<f32>>,
    pub clips: BTreeMap<String, Clip>,
    /// The kit's bodies' `spec` (their rows in bodies.json keep every other field, `"spec":[]`): mesh-build only.
    pub specs: BTreeMap<String, Vec<Vec<Datum>>>,
}
impl ArtPack {
    /// Release the weapons' section vertices and the bodies' specs once `duel_look::mesh::Meshes::build_art` has run (as
    /// `Data::drop_mesh_sources`).
    pub fn drop_mesh_sources(&mut self) {
        for w in self.weapons.values_mut() {
            w.sections = Vec::new();
        }
        self.specs.clear();
    }
}

/// A named table with a lazily added part: the rows of weapons.json / poses.json / clips.json (`base`) and, once `Data::install_art`
/// ran, the art pack's (`extra`, set once, read through `&self`: a `&'static Data` loads a kit's art when it plays). Reads see both.
#[derive(Debug)]
pub struct Overlay<V> {
    base: BTreeMap<String, V>,
    extra: OnceLock<BTreeMap<String, V>>,
}
impl<V> Overlay<V> {
    fn new(base: BTreeMap<String, V>) -> Self {
        Overlay { base, extra: OnceLock::new() }
    }
    pub fn get<Q: Ord + ?Sized>(&self, k: &Q) -> Option<&V>
    where
        String: Borrow<Q>,
    {
        self.base.get(k).or_else(|| self.extra.get()?.get(k))
    }
    pub fn get_key_value<Q: Ord + ?Sized>(&self, k: &Q) -> Option<(&String, &V)>
    where
        String: Borrow<Q>,
    {
        self.base.get_key_value(k).or_else(|| self.extra.get()?.get_key_value(k))
    }
    pub fn contains_key<Q: Ord + ?Sized>(&self, k: &Q) -> bool
    where
        String: Borrow<Q>,
    {
        self.get(k).is_some()
    }
    /// Every row in key order (the art pack's rows interleaved).
    pub fn iter(&self) -> impl Iterator<Item = (&String, &V)> {
        let mut v: Vec<_> = self.base.iter().chain(self.extra.get().into_iter().flatten()).collect();
        v.sort_by(|a, b| a.0.cmp(b.0));
        v.into_iter()
    }
    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.iter().map(|e| e.0)
    }
    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.iter().map(|e| e.1)
    }
    /// Rows now readable: the file's, plus the pack's once it is loaded.
    pub fn len(&self) -> usize {
        self.base.len() + self.extra.get().map_or(0, BTreeMap::len)
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// The art pack's rows (0 until it is loaded).
    pub fn extra_len(&self) -> usize {
        self.extra.get().map_or(0, BTreeMap::len)
    }
    /// The file's own rows (what the manifest counts for it).
    pub fn base_len(&self) -> usize {
        self.base.len()
    }
}
impl<V, Q: Ord + ?Sized> Index<&Q> for Overlay<V>
where
    String: Borrow<Q>,
{
    type Output = V;
    fn index(&self, k: &Q) -> &V {
        self.get(k).expect("no such row (an art pack row of a kit that is not loaded: `Data::ensure_art`)")
    }
}

impl Data {
    /// tables.json `mirror_rim`: body.lisp `*mirror-rim*`, a mirror match P2's model rim (RIM-VEC, 3 linear-rgb floats; read as
    /// serde reads an f32: f64, then `as f32`, the float checksum's bits).
    pub fn mirror_rim(&self) -> [f32; 3] {
        let v = self.tables.get("mirror_rim").and_then(|v| v.as_array()).expect("tables.json mirror_rim");
        let f = |i: usize| v.get(i).and_then(|x| x.as_f64()).expect("mirror_rim: 3 floats") as f32;
        assert_eq!(v.len(), 3, "mirror_rim: 3 floats");
        [f(0), f(1), f(2)]
    }

    /// tables.json `mesh_ids`: the frozen image's mesh registry, `(id, path, verts)` by id ascending (tools/port/extract/extract.lisp
    /// X-MESH-IDS: the shortest path to each MESH from a special variable, as the draw key's meshes.json names it).
    pub fn mesh_ids(&self) -> Vec<(u32, String, u32)> {
        serde_json::from_value(self.tables.get("mesh_ids").expect("tables.json mesh_ids").clone()).expect("mesh_ids: [[id, path, verts] ...]")
    }

    /// From the files on disk (development: `--data DIR`, `DUEL_DATA_DIR`; docs/bevy/BEVY_PORT.md §7.3).
    pub fn load(dir: &Path) -> Result<Data, String> {
        Self::load_with(|f| std::fs::read(dir.join(f)).map_err(|e| format!("{f}: {e}")))
    }

    /// From each file's bytes as READ returns them (FILES and manifest.json): the page's `?data=dev` hands in the files it fetched.
    pub fn load_with(read: impl Fn(&str) -> Result<Vec<u8>, String>) -> Result<Data, String> {
        Self::parse(|f| read(f).map(Src::Text))
    }

    /// The one line a dev-loaded Data prints: where from, its float checksum and the manifest's (they differ while a file is edited;
    /// check-data still fails on that, the load does not).
    pub fn dev_line(&self, src: &str) -> String {
        format!("data: dev {src}, checksum {:016x} (manifest {})", checksum::floats(self), self.manifest.float_checksum)
    }

    /// From the files compiled into the binary (release / wasm). The art pack is not loaded (`ensure_art`).
    pub fn embedded() -> Data {
        Self::parse(|f| Ok(Src::Z(EMBEDDED.iter().find(|e| e.0 == f).unwrap().1))).expect("embedded data")
    }

    /// The art pack, parsed and not installed: `duel_look::mesh::Meshes::build_art` reads its weapons' vertices, `install_art` then
    /// makes its rows readable.
    pub fn parse_art(&self) -> ArtPack {
        serde_json::from_slice(&self.file(ART_FILE)).unwrap_or_else(|e| panic!("{ART_FILE}: {e}"))
    }

    /// Make the pack's weapons, poses and clips readable through `weapons` / `poses` / `clips`. False when it already was.
    pub fn install_art(&self, p: ArtPack) -> bool {
        let new = self.weapons.extra.set(p.weapons).is_ok();
        let _ = (self.poses.extra.set(p.poses), self.clips.extra.set(p.clips));
        new
    }

    pub fn art_loaded(&self) -> bool {
        self.weapons.extra.get().is_some()
    }

    /// Parse and install the art pack of KIT's kit (a no-op for a kit without one, or when it is loaded): the call the look and the page
    /// make when the kit plays (docs/bevy/DATA_FORMAT.md "Art packs"). True when the kit has a pack.
    pub fn ensure_art(&self, kit: &str) -> bool {
        if kit != ART_KIT {
            return false;
        }
        if !self.art_loaded() {
            self.install_art(self.parse_art());
        }
        true
    }

    /// A body of the art pack's kit: its row is in bodies.json with an empty `spec` (the pack's `specs` has the shapes).
    pub fn is_art_body(name: &str) -> bool {
        name == ART_BODY || name.strip_prefix(ART_BODY).is_some_and(|r| r.starts_with('-'))
    }

    /// Release mesh-build-only data (`Body.spec`, `Weapon.sections`, and the `mesh_ids` / `plaza_cracks` / `stage_ruins` tables)
    /// once `duel_look::mesh::Meshes::build` has run, so the WASM allocator can reuse that memory for `Game` / `Scene` / Bevy.
    /// Keeps all runtime body and weapon metadata (`scale`, `width`, `hurt_r`, `hurt_h`, `palette`, `clips`, `len`, `base`, …).
    pub fn drop_mesh_sources(&mut self) {
        for b in self.bodies.values_mut() {
            b.spec = Vec::new();
        }
        for w in self.weapons.base.values_mut() {
            w.sections = Vec::new();
        }
        for k in ["mesh_ids", "plaza_cracks", "stage_ruins"] {
            self.tables.remove(k);
        }
    }

    fn parse(read: impl Fn(&str) -> Result<Src, String>) -> Result<Data, String> {
        let raw = FILES.iter().map(|f| read(f)).collect::<Result<Vec<_>, _>>()?;
        fn de<T: de::DeserializeOwned>(f: &str, b: &Src) -> Result<T, String> {
            serde_json::from_slice(&b.bytes()).map_err(|e| format!("{f}: {e}"))
        }
        let at = |f: &str| &raw[FILES.iter().position(|x| *x == f).unwrap()];
        let manifest = de("manifest.json", &read("manifest.json")?)?;
        let moves: Vec<Move> = de("moves.json", at("moves.json"))?;
        let mut kits: Kits = de("kits.json", at("kits.json"))?;
        for kit in kits.kits.values_mut().flat_map(|forms| forms.values_mut()) {
            kit.move_ix = kit
                .moves
                .iter()
                .map(|id| (id.rsplit('/').next().unwrap_or(id).to_string(), moves.iter().position(|m| &m.id == id).map(|i| i as u16)))
                .collect();
            kit.move_ix.sort_by(|a, b| a.0.cmp(&b.0));
        }
        Ok(Data {
            moves,
            kits,
            clips: de("clips.json", at("clips.json")).map(Overlay::new)?,
            poses: de("poses.json", at("poses.json")).map(Overlay::new)?,
            rig: de("rig.json", at("rig.json"))?,
            bodies: de("bodies.json", at("bodies.json"))?,
            weapons: de("weapons.json", at("weapons.json")).map(Overlay::new)?,
            fx: de("fx.json", at("fx.json"))?,
            cines: de("cines.json", at("cines.json"))?,
            glyphs: de("glyphs.json", at("glyphs.json"))?,
            debug_ranges: de("debug_ranges.json", at("debug_ranges.json"))?,
            tables: de("tables.json", at("tables.json"))?,
            tuning: de("tuning.json", at("tuning.json"))?,
            manifest,
            raw,
        })
    }

    /// (file name, text) in FILES order (an embedded file is inflated: an owned copy).
    pub fn files(&self) -> impl Iterator<Item = (&'static str, Cow<'_, [u8]>)> {
        FILES.iter().copied().zip(self.raw.iter().map(Src::bytes))
    }

    pub fn file(&self, name: &str) -> Cow<'_, [u8]> {
        self.raw[FILES.iter().position(|f| *f == name).unwrap_or_else(|| panic!("no data file {name}"))].bytes()
    }

    /// Entries per file, as the manifest counts them: kits.json = forms, rig.json = joints, the art pack = its rows (all three
    /// tables), else top-level entries. The art pack is loaded for the count; weapons / poses / clips count the files' own rows.
    pub fn counts(&self) -> BTreeMap<String, usize> {
        self.ensure_art(ART_KIT);
        let n = [
            self.weapons.extra_len() + self.poses.extra_len() + self.clips.extra_len(),
            self.bodies.len(),
            self.clips.base_len(),
            self.cines.len(),
            self.debug_ranges.len(),
            self.fx.fx.len(),
            self.glyphs.len(),
            self.kits.kits.values().map(|c| c.len()).sum(),
            self.moves.len(),
            self.poses.base_len(),
            self.rig.joints.len(),
            self.tables.len(),
            self.tuning.len(),
            self.weapons.base_len(),
        ];
        FILES.iter().map(|f| f.to_string()).zip(n).collect()
    }
}

/// A free Lisp value in a positional list (body shapes, on-frame entries, a kit's blade): T → `true`, NIL → `null`, a
/// keyword → its name. A float token is a single-float, `{"f64":"…"}` a double (the same slot can hold either).
#[derive(Clone, Debug, PartialEq)]
pub enum Datum {
    Null,
    Bool(bool),
    Int(i64),
    F32(f32),
    F64(f64),
    Str(String),
    List(Vec<Datum>),
}

impl Datum {
    /// A number as f32 (a double rounds to nearest, as COERCE to single-float).
    pub fn as_f32(&self) -> Option<f32> {
        match *self {
            Datum::Int(i) => Some(i as f32),
            Datum::F32(x) => Some(x),
            Datum::F64(x) => Some(x as f32),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        if let Datum::Str(s) = self { Some(s) } else { None }
    }
}

impl<'de> Deserialize<'de> for Datum {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Datum;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a Lisp datum")
            }
            fn visit_unit<E>(self) -> Result<Datum, E> {
                Ok(Datum::Null)
            }
            fn visit_bool<E>(self, b: bool) -> Result<Datum, E> {
                Ok(Datum::Bool(b))
            }
            fn visit_i64<E>(self, i: i64) -> Result<Datum, E> {
                Ok(Datum::Int(i))
            }
            fn visit_u64<E: de::Error>(self, u: u64) -> Result<Datum, E> {
                i64::try_from(u).map(Datum::Int).map_err(E::custom)
            }
            fn visit_f64<E>(self, x: f64) -> Result<Datum, E> {
                Ok(Datum::F32(x as f32)) // serde's own f32 path (tests: serde_float_path_is_exact)
            }
            fn visit_str<E>(self, s: &str) -> Result<Datum, E> {
                Ok(Datum::Str(s.to_owned()))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Datum, A::Error> {
                let mut v = Vec::new();
                while let Some(x) = a.next_element()? {
                    v.push(x);
                }
                Ok(Datum::List(v))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<Datum, A::Error> {
                let (k, s): (String, String) = a.next_entry()?.ok_or_else(|| de::Error::custom("empty object"))?;
                if k != "f64" || a.next_key::<String>()?.is_some() {
                    return Err(de::Error::custom("an object in a datum other than {\"f64\":…}"));
                }
                s.parse().map(Datum::F64).map_err(de::Error::custom)
            }
        }
        d.deserialize_any(V)
    }
}

/// T / NIL as written (`true` / `null`; the writer has no `false`) → bool.
pub(crate) fn lbool<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    Ok(Option::<bool>::deserialize(d)?.unwrap_or(false))
}
