//! Compresses each art pack (`data/art-*.json`) into OUT_DIR for `include_bytes!`: a pack's JSON would otherwise sit in the wasm's linear
//! memory for the whole session (docs/bevy/DATA_FORMAT.md "Art packs"). Level 10 (miniz_oxide's best): deterministic.
use std::{env, fs, path::Path};

fn main() {
    let (src, out) = (Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("data"), env::var("OUT_DIR").unwrap());
    for e in fs::read_dir(&src).unwrap().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with("art-") && name.ends_with(".json") {
            let z = miniz_oxide::deflate::compress_to_vec(&fs::read(e.path()).unwrap(), 10);
            fs::write(Path::new(&out).join(format!("{name}.z")), z).unwrap();
            println!("cargo:rerun-if-changed=data/{name}");
        }
    }
    println!("cargo:rerun-if-changed=data");
}
