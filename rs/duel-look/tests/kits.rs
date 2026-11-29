//! The look registry (M4a-R4, `duel_look::kits`): no generic look module names a kit. A kit's looks are bound to their functions in
//! `kits::LOOKS` only, and its knobs / state live in `kits::KitKnobs` / `KitState`.

/// The generic look modules that dispatched on a kit's hook symbol before the registry, by path.
const GENERIC: [(&str, &str); 6] = [
    ("draw/fighter.rs", include_str!("../src/draw/fighter.rs")),
    ("hud/webhud.rs", include_str!("../src/hud/webhud.rs")),
    ("canvas.rs", include_str!("../src/canvas.rs")),
    ("fx/feedback.rs", include_str!("../src/fx/feedback.rs")),
    ("cine/mod.rs", include_str!("../src/cine/mod.rs")),
    ("fx/hazard.rs", include_str!("../src/fx/hazard.rs")),
];

/// A kit module's path at an identifier boundary (`super::ken::`, `duel_sim::ichigo::clones::`, not `token::`).
fn kit_paths(src: &str) -> Vec<String> {
    let mut hits = Vec::new();
    for kit in ["ken::", "ichigo::", "hisagi::", "yama::", "yamamoto::"] {
        for (i, _) in src.match_indices(kit) {
            let before = src[..i].chars().next_back();
            if !before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
                hits.push(kit.to_string());
            }
        }
    }
    hits
}

#[test]
fn no_kit_arm_in_generic_looks() {
    let mut bad = Vec::new();
    for (path, src) in GENERIC {
        // (a kit's hook symbol, a kit cinematic's arm, or a direct read of a kit's `:hooks` map: the table is resolved once at load)
        let lits = ["\"KEN-", "\"ICHIGO-", "\"HS-", "\"HISAGI-", "\"YAMA-", "\"YAMAMOTO-", "CineName::Ken", "CineName::Ichigo", "CineName::Hisagi", ".hooks."];
        for lit in lits {
            let n = src.matches(lit).count();
            if n > 0 {
                bad.push(format!("{path}: {n} x {lit}"));
            }
        }
        for p in kit_paths(src) {
            bad.push(format!("{path}: a {p} path"));
        }
    }
    assert!(bad.is_empty(), "kit arms left in generic look modules (bind them in kits::LOOKS):\n{}", bad.join("\n"));
}
