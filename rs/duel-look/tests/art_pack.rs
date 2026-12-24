//! R6 (「出場時在載入」, docs/duel/DUEL_LILLE_CORE.md): Lille's art pack is absent until he plays, then built above the frozen ids.
use duel_data::Data;
use duel_look::mesh::Meshes;
use duel_look::{Scene, SceneInputs};

fn inputs() -> SceneInputs {
    SceneInputs { width: 640, height: 360, density: 1.0, msaa: 1, render_scale: 1.0, pixel_lights: 8, coarse: false, scene_scale_cap: 1.0, safe_top: 0.0, safe_bottom: 0.0 }
}

#[test]
fn the_pack_loads_when_the_kit_plays_and_moves_no_other_id() {
    let d: &'static Data = Box::leak(Box::new(Data::embedded()));
    assert!(!d.art_loaded() && d.weapons.get("lb-wing-0").is_none() && d.clips.get("br-f2").is_none(), "nothing of Lille's pack at startup");
    assert!(d.bodies.contains_key("lille"), "his bodies are in bodies.json (the sim reads hurt_r)");
    let mut sc = Scene::new(d, inputs());
    let before = sc.fl.ids.clone();
    assert!(sc.load_art("kenpachi").is_none(), "a kit with no pack loads nothing");
    let t = std::time::Instant::now();
    let m = sc.load_art("barro").expect("the pack builds");
    eprintln!("load_art(barro): {:.1} ms (parse + build + install; host native)", t.elapsed().as_secs_f64() * 1e3);
    assert!(sc.load_art("barro").is_none(), "once");
    assert!(d.art_loaded() && d.weapons.get("lb-wing-0").is_some() && d.clips.get("br-f2").is_some() && d.poses.get("br-blown-big").is_some());
    // the other kits' ids are what they were; the new ones are above every old one
    assert_eq!(before.stage.floor, sc.fl.ids.stage.floor);
    for (n, b) in &before.bodies {
        assert_eq!(b.parts, sc.fl.ids.bodies[n].parts, "{n}");
    }
    let first = before.next_id;
    let new: Vec<u32> = m.filled().collect();
    assert!(!new.is_empty() && new.iter().all(|&i| i >= first), "ids {:?}..", &new[..3.min(new.len())]);
    assert_eq!(sc.fl.ids.next_id, new.iter().max().unwrap() + 1);
    for b in ["lille", "lille-jilliel", "lille-jilliel-kin", "lille-shin"] {
        assert!(sc.fl.ids.bodies.contains_key(b) && sc.fl.props(b).is_some(), "{b}");
    }
    assert!(sc.fl.ids.weapons.contains_key("diagramm") && sc.fl.ids.weapons.contains_key("lb-wing-0"));
    assert!(sc.fl.kn.grip_clips.iter().any(|g| std::ptr::eq(*g, &d.clips["br-f2"])), "br-f2 joins the grip clips");
    eprintln!("art pack: {} meshes, {} floats, ids {}..{}", new.len(), new.iter().map(|&i| m.get(i).unwrap().floats.len()).sum::<usize>(), first, sc.fl.ids.next_id);
}

/// The startup build leaves the pack's bodies out: the same ids as before the split (the frozen registry's, none of Lille's).
#[test]
fn the_startup_build_has_no_art_pack_mesh() {
    let d = Data::embedded();
    let m = Meshes::build(&d);
    assert!(m.ids.bodies.keys().all(|n| !Data::is_art_body(n)) && !m.ids.weapons.contains_key("lb-wing-0") && m.ids.arts.is_empty());
    assert_eq!(m.ids.next_id, 876);
}
