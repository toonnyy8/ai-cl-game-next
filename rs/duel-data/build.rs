//! Compresses the data files (`data/*.json`) and the HUD's SDF atlas into OUT_DIR for `include_bytes!`: a wasm data segment is copied into
//! linear memory and stays there for the whole session (docs/bevy/DATA_FORMAT.md "Embedded compressed"). Level 10 (miniz_oxide's best):
//! deterministic.
use std::{env, fs, path::Path};

fn main() {
    let (src, out) = (Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("data"), env::var("OUT_DIR").unwrap());
    let files = fs::read_dir(&src).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json"));
    for p in files.chain([src.join("hud-font/atlas.r8")]) {
        let z = Path::new(&out).join(format!("{}.z", p.file_name().unwrap().to_str().unwrap()));
        // (only what changed: the whole set takes a while in an unoptimised build script)
        let at = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok();
        if at(&z).is_none() || at(&z) <= at(&p).max(at(&src.join("../build.rs"))) {
            let text = fs::read(&p).unwrap();
            // (its length first: the page inflates into one buffer of that size, never a growing one)
            fs::write(z, [&(text.len() as u32).to_le_bytes()[..], &miniz_oxide::deflate::compress_to_vec(&text, 10)].concat()).unwrap();
        }
    }
    println!("cargo:rerun-if-changed=data");
}
