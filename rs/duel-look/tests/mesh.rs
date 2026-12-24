//! The meshes against the draw key ($ORACLE/draw, tools/port/oracle/stubs-draw.c's header): every Kenpachi / Ichigo / Hisagi / stage mesh a
//! keyed scene draws equals, float for float (the key's tolerance), what the frozen build passed to r_mesh_new; duel-data's mesh
//! registry (tables.json mesh_ids) equals the key's meshes.json. The tests fail without the key (duel_sim::oracle_dir); they skip only under `ORACLE=none` (M6-R7).
use duel_data::Data;
use duel_look::mesh::Meshes;
use std::collections::BTreeMap;
use std::io::Read;
use std::path::PathBuf;

fn draw_dir() -> PathBuf {
    duel_sim::oracle_dir().expect("ORACLE=none: the test returned before this").join("draw")
}

/// The key's meshes.json: id -> (name, verts).
fn key_names() -> BTreeMap<u32, (String, u32)> {
    let v: serde_json::Value = serde_json::from_slice(&std::fs::read(draw_dir().join("meshes.json")).unwrap()).unwrap();
    v["meshes"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(id, m)| (id.parse().unwrap(), (m["made_by"].as_str().unwrap().to_string(), m["verts"].as_u64().unwrap() as u32)))
        .collect()
}

fn u32le(r: &mut impl Read) -> u32 {
    let mut b = [0u8; 4];
    r.read_exact(&mut b).unwrap();
    u32::from_le_bytes(b)
}

/// Every mesh any scene draws (the .bin files' mesh blocks; the frames are not read): meshes.json's id -> (scene, floats). A mesh in
/// two scenes must be the same bits. Ids are per process: a scene's own ids are read through its `.log`'s `draw mesh ID VERTS NAME`
/// lines to meshes.json's by name (a scene's image may make them in another order: Task 1's first strips-hs-bk / -r2 / -s did). Such
/// a scene is named and fails: its frames' mesh ids are its own, so `draw --check` could not replay it against meshes.json.
fn key_meshes(names: &BTreeMap<u32, (String, u32)>) -> BTreeMap<u32, (String, Vec<f32>)> {
    let by_name: BTreeMap<&str, (u32, u32)> = names.iter().map(|(id, (n, v))| (n.as_str(), (*id, *v))).collect();
    assert_eq!(by_name.len(), names.len(), "meshes.json's names are unique");
    let mut renumbered: Vec<String> = Vec::new();
    let mut out: BTreeMap<u32, (String, Vec<f32>)> = BTreeMap::new();
    let mut files: Vec<_> = std::fs::read_dir(draw_dir()).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "bin")).collect();
    files.sort();
    assert_eq!(files.len(), 139, "139 scenes (M3A_NOTES §1: 44; the 3 page-dt ones since Task 9 fix round 2, §9; M3B_NOTES §1: the 17 shell scenes; M4a Task 1: Hisagi's 34; M4b Task 1: Yamamoto's 35; M4b Task 10: hint-on; M5 Task 1: practice-hud, -phone, -pause, -pause-phone; M5 Task 10: Task 5's t5-hitboxes, -softflame, -cards, -nodraw)");
    for p in files {
        let scene = p.file_stem().unwrap().to_string_lossy().to_string();
        let log = std::fs::read_to_string(p.with_extension("log")).unwrap_or_else(|e| panic!("{scene}.log: {e}"));
        let ids: BTreeMap<u32, u32> = log
            .lines()
            .filter_map(|l| l.strip_prefix("draw mesh "))
            .map(|l| {
                let mut w = l.split_whitespace();
                let (id, verts, name) = (w.next().unwrap().parse().unwrap(), w.next().unwrap().parse::<u32>().unwrap(), w.next().unwrap());
                let &(key, kv) = by_name.get(name).unwrap_or_else(|| panic!("{scene}: mesh {id} {name} is not in meshes.json"));
                assert_eq!(verts, kv, "{scene}: mesh {id} {name}");
                (id, key)
            })
            .collect();
        assert_eq!(ids.len(), names.len(), "{scene}: its log names every mesh once");
        assert_eq!(ids.values().collect::<std::collections::BTreeSet<_>>().len(), names.len(), "{scene}: its log names each mesh once");
        if ids.iter().any(|(own, key)| own != key) {
            renumbered.push(scene.clone());
        }
        let mut r = std::io::BufReader::new(std::fs::File::open(&p).unwrap());
        let mut magic = [0u8; 8];
        r.read_exact(&mut magic).unwrap();
        assert_eq!(&magic, b"SDDRW1\0\0", "{scene}");
        let (_w, _h, n, _frames) = (u32le(&mut r), u32le(&mut r), u32le(&mut r), u32le(&mut r));
        for _ in 0..n {
            let (own, nf) = (u32le(&mut r), u32le(&mut r) as usize);
            let id = ids[&own];
            let mut b = vec![0u8; nf * 4];
            r.read_exact(&mut b).unwrap();
            let f: Vec<f32> = b.as_chunks::<4>().0.iter().map(|c| f32::from_le_bytes(*c)).collect();
            match out.get(&id) {
                Some((s0, f0)) => assert!(f0.iter().map(|x| x.to_bits()).eq(f.iter().map(|x| x.to_bits())), "mesh {id}: {s0} and {scene} differ"),
                None => {
                    out.insert(id, (scene.clone(), f));
                }
            }
        }
    }
    assert!(renumbered.is_empty(), "scenes whose image numbers the meshes unlike meshes.json: {renumbered:?}");
    out
}

/// The ids built: the Kenpachi, Ichigo, Hisagi and Yamamoto bodies and 南's skeleton, their kits' weapons and props, the stage and the
/// ink shadow: every id of the registry since M4b Task 5.
fn in_scope(name: &str) -> bool {
    const WEAPONS: [&str; 11] =
        ["KEN-KATANA", "NOZARASHI", "KE-BROKEN", "ZANGETSU-LONG", "TENSA", "KAZESHINI", "HS-SEALED", "HS-ORB", "RYUJIN-JAKKA", "ZANKA", "YA-CANE"];
    name.starts_with("*BODIES*{:KENPACHI")
        || name.starts_with("*BODIES*{:ICHIGO")
        || name.starts_with("*BODIES*{:HISAGI")
        || name.starts_with("*BODIES*{:YAMAMOTO")
        || name.starts_with("*BODIES*{:SKELETON")
        || WEAPONS.iter().any(|w| name.starts_with(&format!("*WEAPONS*{{:{w}}}")))
        || name.starts_with("*ST-")
        || name == "*SHADOW-MESH*"
}

/// Meshes the faces' rebuild (the user, 2026-12-17: the chins read sunken; docs/style/FACES.md, DEVLOG §899) moved on purpose: their
/// vertex counts and floats are no longer the key's (docs/bevy/PARITY_RETIRED.md). Every other mesh is still compared.
const RETIRED: [&str; 14] = [
    "*BODIES*{:KENPACHI}.PARTS[4]",
    "*BODIES*{:KENPACHI}.HULLS[19][1]",
    "*BODIES*{:KENPACHI-NOMI}.PARTS[4]",
    "*BODIES*{:KENPACHI-NOMI}.HULLS[19][1]",
    "*BODIES*{:KENPACHI-ONI}.PARTS[4]",
    "*BODIES*{:KENPACHI-ONI}.HULLS[20][1]",
    "*BODIES*{:ICHIGO}.PARTS[4]",
    "*BODIES*{:ICHIGO}.HULLS[29][1]",
    "*BODIES*{:ICHIGO-KESSA}.PARTS[4]",
    "*BODIES*{:ICHIGO-KESSA}.HULLS[29][1]",
    "*BODIES*{:HISAGI}.PARTS[4]",
    "*BODIES*{:HISAGI}.HULLS[14][1]",
    "*BODIES*{:HISAGI-BANKAI}.PARTS[4]",
    "*BODIES*{:HISAGI-BANKAI}.HULLS[14][1]",
];

#[test]
fn mesh_table_matches_key() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    let d = Data::embedded();
    let mut table: BTreeMap<u32, (String, u32)> = d.mesh_ids().into_iter().map(|(id, p, v)| (id, (p, v))).collect();
    let key = key_names();
    // Rukia's 205 meshes (DUEL_RUKIA_CORE batch 1's 96, the zero / Bankai bodies' and the ice blade's 105, and the four bodies' `face-closed` extras, DEVLOG §925) have ids 670..875 and no key: the frozen build has no Rukia
    let mut rukia = table.split_off(&670);
    // PAINT FLAKES' flake (875, docs/style/STYLE_OIL.md §5): no key either
    let flake = rukia.split_off(&875);
    assert!(flake.len() == 1 && flake[&875].0 == "*PAINT-FLAKE*", "the flake mesh: {flake:?}");
    assert!(rukia.len() == 205 && rukia.keys().copied().eq(670..875) && rukia.values().all(|(p, _)| p.contains("RU-") || p.contains("RUKIA") || p.contains("SODE-NO-SHIRAYUKI")), "{} meshes above the key", rukia.len());
    assert_eq!(table.len(), 670);
    // a retired mesh keeps its id and path; its vertex count is the rebuilt one
    let strip = |t: &BTreeMap<u32, (String, u32)>| -> BTreeMap<u32, (String, u32)> {
        t.iter().map(|(id, (p, v))| (*id, (p.clone(), if RETIRED.contains(&p.as_str()) { 0 } else { *v }))).collect()
    };
    assert!(RETIRED.iter().all(|r| key.values().any(|(p, _)| p == r)), "every retired path is in the key");
    assert_eq!(strip(&table), strip(&key), "duel-data's mesh_ids differ from the key's meshes.json");
}

#[test]
fn meshes_match_key() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    let d = Data::embedded();
    let names = key_names();
    let key = key_meshes(&names);
    let m = Meshes::build(&d);

    // the filled ids are exactly the in-scope names
    let want: Vec<u32> = names.iter().filter(|(_, (n, _))| in_scope(n)).map(|(id, _)| *id).collect();
    let got: Vec<u32> = m.filled().filter(|&id| id < 670).collect(); // (Rukia's 670.. have no key: mesh_table_matches_key)
    assert_eq!(m.filled().count() - got.len(), 206, "Rukia's meshes and PAINT FLAKES' flake (875)");
    assert_eq!(want.len(), 670, "368 before M4a, Hisagi's 85, Yamamoto's and the skeleton's 217 (M4b): the whole registry");
    let extra: Vec<_> = got.iter().filter(|id| !want.contains(id)).map(|id| &names[id].0).collect();
    let missing: Vec<_> = want.iter().filter(|id| !got.contains(id)).map(|id| &names[id].0).collect();
    assert!(extra.is_empty() && missing.is_empty(), "{} filled but out of scope: {:?}; {} in scope but empty: {:?}", extra.len(), &extra[..extra.len().min(10)], missing.len(), &missing[..missing.len().min(10)]);

    let (mut drawn, mut floats, mut inexact, mut worst, mut worst_at) = (0usize, 0usize, 0usize, 0f32, String::new());
    let mut retired = 0usize;
    for id in &want {
        let (name, verts) = &names[id];
        let ours = &m.get(*id).unwrap().floats;
        if RETIRED.contains(&name.as_str()) {
            let table = d.mesh_ids().into_iter().find(|r| r.0 == *id).unwrap().2;
            assert_eq!(ours.len(), table as usize * 9, "retired mesh {id} {name}: tables.json's count is the rebuilt one");
            assert_ne!(table, *verts, "retired mesh {id} {name}: its count still equals the key's (un-retire it)");
            retired += key.contains_key(id) as usize;
            continue;
        }
        assert_eq!(ours.len(), *verts as usize * 9, "mesh {id} {name}: {} verts, the key's meshes.json {verts}", ours.len() / 9);
        let Some((scene, theirs)) = key.get(id) else { continue }; // undrawn: the count above is all the key holds
        drawn += 1;
        assert_eq!(ours.len(), theirs.len(), "mesh {id} {name} ({scene}): {} floats, the key {}", ours.len(), theirs.len());
        for (i, (a, b)) in ours.iter().zip(theirs).enumerate() {
            let e = (a - b).abs() / b.abs().max(1.0);
            assert!(
                e <= 1e-5,
                "mesh {id} {name} ({scene}): vertex {} slot {} ({}): ours {a} key {b}",
                i / 9,
                i % 9,
                ["x", "y", "z", "nx", "ny", "nz", "r", "g", "b"][i % 9]
            );
            inexact += (a.to_bits() != b.to_bits()) as usize;
            if e > worst {
                (worst, worst_at) = (e, format!("mesh {id} {name} vertex {} slot {}", i / 9, i % 9));
            }
        }
        floats += ours.len();
    }
    assert_eq!(drawn + retired, 558, "the in-scope meshes the scenes draw (277 in the 44 M3a scenes; the shell scenes add one, M3B_NOTES §1; Hisagi's 85; Yamamoto's and the skeleton's 195 of 217, M4b)");
    println!("meshes_match_key: {drawn} drawn meshes, {floats} floats ({inexact} not bit-equal); {} undrawn by count only; largest |a-b|/max(1,|b|) {worst:e} at {worst_at}", want.len() - drawn);
}

/// Startup heap optimization: building meshes once, dropping build-only sources (`Body.spec`, `Weapon.sections`, `mesh_ids`),
/// constructing `Scene::new_with_ids` / `View::new_with_ids`, and streaming floats out via `take_mesh` keeps runtime data intact.
#[test]
fn drop_mesh_sources_and_take_mesh_preserve_scene() {
    let mut d = Data::embedded();
    let mut m = Meshes::build(&d);
    let ids = m.ids.clone();
    let total = m.filled().count();
    assert!(total >= 875);
    let first_id = m.filled().next().unwrap();
    assert!(m.take_mesh(first_id).is_some());
    assert!(m.get(first_id).is_none());
    d.drop_mesh_sources();
    assert!(d.bodies.iter().all(|(n, b)| Data::is_art_body(n) || b.spec.is_empty())); // (the art pack's bodies keep theirs for `build_art`)
    assert!(d.weapons.values().all(|w| w.sections.is_empty()));
    assert!(!d.tables.contains_key("mesh_ids"));
    assert!(d.bodies["rukia"].hurt_r > 0.0 && d.weapons["sode-no-shirayuki"].len > 0.0);
    let d: &'static Data = Box::leak(Box::new(d));
    let inputs = duel_look::SceneInputs {
        width: 640,
        height: 360,
        density: 1.0,
        msaa: 4,
        render_scale: 1.0,
        pixel_lights: 8,
        coarse: false,
        scene_scale_cap: 1.0,
        safe_top: 0.0,
        safe_bottom: 0.0,
    };
    let _sc = duel_look::Scene::new_with_ids(d, inputs, ids.clone());
    let _vw = duel_look::view::View::new_with_ids(d, inputs, ids);
}
