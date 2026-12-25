//! Print every registered mesh's id and vertex count, after a body changed: `cargo run -p duel-look --example mesh_counts` ->
//! tables.json's `mesh_ids` counts (docs/bevy/DATA_FORMAT.md §5; `--write` puts them there).
fn main() {
    let d = duel_data::Data::embedded();
    let m = duel_look::mesh::Meshes::build(&d);
    for id in m.filled() {
        println!("{id} {}", m.get(id).unwrap().floats.len() / 9);
    }
}
