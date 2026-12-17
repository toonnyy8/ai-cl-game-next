//! Hisagi's still commands against the draw key (M4a Task 9, docs/bevy/M4A_NOTES.md §9): the clip strips (83910-83964, 83500-83549,
//! 83560-83589), the two model sheets (83980-83994) and the art probes (83901 / 83902: probe-hs), `duel-tools draw --check --exact`
//! on every array, 0 allocations a frame. Each fails when the key is missing (`$ORACLE`, else `build/oracle`); each skips only under `ORACLE=none` (M6-R7).
use std::process::Command;

fn oracle() -> String {
    // (duel_sim::oracle_dir: `ORACLE`, else build/oracle; no key there panics with how to get it, M6-R7)
    duel_sim::oracle_dir().expect("ORACLE=none: the test returned before this").to_str().unwrap().to_string()
}

/// Runs `draw --check --exact` on SCENE with EXTRA arguments; asserts `draw OK`, 0 allocations a frame, and returns the output.
fn check_with(scene: &str, extra: &[&str]) -> String {
    let file = format!("{}/draw/{scene}.bin", oracle());
    assert!(std::path::Path::new(&file).exists(), "{file}: missing (set ORACLE)");
    let o = Command::new(env!("CARGO_BIN_EXE_duel-tools")).env_remove("DUEL_DATA_DIR").args(["draw", "--check", &file, "--exact"]).args(extra).output().unwrap();
    let out = String::from_utf8_lossy(&o.stdout).to_string();
    println!("{out}");
    // (or RETIRED: a requested change gave up some of its arrays, the rest still compared: docs/bevy/PARITY_RETIRED.md, §890)
    let ok = out.starts_with(&format!("draw OK {scene} ")) || out.starts_with(&format!("draw RETIRED {scene} "));
    assert!(o.status.success() && ok, "{scene} {extra:?}: {out}{}", String::from_utf8_lossy(&o.stderr));
    assert!(out.contains("; allocs 0 in ") && out.contains("draw_frame allocs 0 in "), "{scene}: allocations in steady state: {out}");
    out
}

/// The `log F: LINE` lines of a `--log` run that start with PREFIX, as LINE.
fn logged<'a>(out: &'a str, prefix: &str) -> Vec<&'a str> {
    out.lines().filter(|l| l.starts_with("log ")).filter_map(|l| l.split_once(": ").map(|x| x.1)).filter(|l| l.starts_with(prefix)).collect()
}

/// The key log's lines of SCENE that start with PREFIX.
fn key_lines(scene: &str, prefix: &str) -> Vec<String> {
    let key = std::fs::read_to_string(format!("{}/draw/{scene}.log", oracle())).unwrap();
    key.lines().filter(|l| l.starts_with(prefix)).map(String::from).collect()
}

/// 83902's `duel hisagi tip` lines (probe-hs, frame 60) equal to the key's, every number as printed: his drawn-reach-equals-hit-reach
/// check (<= 0.15 m; <= 0.50 m for TSUMUJI's orbit), computed by the port's HS-POSE and HISAGI-DRAW, never copied. The scene's frames
/// (frame 60 holds the 330 measuring draws: the commands run after BEGIN-FRAME) equal bit for bit.
#[test]
fn tip_lines_match_key() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    let out = check_with("probe-hs", &["--log"]);
    let want = key_lines("probe-hs", "duel hisagi tip");
    assert_eq!(want.len(), 63, "the key's tip lines");
    assert_eq!(logged(&out, "duel hisagi tip"), want);
}

/// 83901's five `duel hisagi look consing` lines: the port's bytes, 0 (the key's are 0 too).
#[test]
fn consing_lines_match_key() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    let out = check_with("probe-hs", &["--log"]);
    let want = key_lines("probe-hs", "duel hisagi look consing");
    assert_eq!(want.len(), 5, "the key's consing lines");
    assert_eq!(logged(&out, "duel hisagi look consing"), want);
}

/// The four strip scenes (304 keyed frames: per slot i = 2, 4, 5 from view 0, the card held) and the two model sheets.
#[test]
fn strips_and_sheets_match() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    for s in ["strips-hs-s", "strips-hs-bk", "strips-hs-r2", "strips-hs-kb", "sheet-83980", "sheet-83986"] {
        check_with(s, &[]);
    }
}
