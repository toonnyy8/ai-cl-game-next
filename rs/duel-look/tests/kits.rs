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

/// Every hazard look the sim can spawn binds a look function (HAZARD-DRAW's FUNCALL: an undefined one is the Lisp's error, so
/// fx/hazard.rs has it `unreachable!`): the `Sym("…-LOOK")` / `Sym("…-WAVE")` literals in duel-sim's sources (SPAWN-LOOK's and the
/// waves' and fires' own) through `kits::hz_look`. (The moves' `:look` values are `LookTable::new`'s load check.)
#[test]
fn every_hazard_look_resolves() {
    fn walk(dir: &std::path::Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                let src = std::fs::read_to_string(&p).unwrap();
                for (i, _) in src.match_indices("Sym(\"") {
                    let t = &src[i + 5..];
                    let name = &t[..t.find('"').unwrap()];
                    if name.ends_with("-LOOK") || name.ends_with("-WAVE") {
                        out.push(name.to_string());
                    }
                }
            }
        }
    }
    let mut syms = Vec::new();
    walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../duel-sim/src"), &mut syms);
    syms.sort();
    syms.dedup();
    assert!(syms.len() >= 17, "{syms:?}");
    for s in &syms {
        assert!(duel_look::kits::hz_look(s).is_some(), "{s}: no hazard look in kits::LOOKS");
    }
    duel_look::kits::LookTable::new(&duel_data::Data::embedded()); // (the moves' :look values)
}
