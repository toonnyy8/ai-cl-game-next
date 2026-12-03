//! The answer key's directory for the tests that read it (M6-R7): `duel_sim::oracle_dir`, the one implementation (duel-sim's own
//! tests and integration tests cannot reach this binary crate). `ORACLE`, else this checkout's git-ignored build/oracle; None only for
//! `ORACLE=none` (the key's tests skip, saying so); a directory without traces/ panics with how to get the key (docs/bevy/M6_NOTES.md §1).
use std::path::PathBuf;

pub fn dir() -> Option<PathBuf> {
    duel_sim::oracle_dir()
}

#[cfg(test)]
mod tests {
    /// `ORACLE=none`: the key's tests skip (None), saying so.
    #[test]
    fn oracle_dir_none_skips() {
        assert_eq!(duel_sim::oracle_dir_from(Some("none")), None);
    }

    /// `ORACLE` an empty directory (a fresh clone's build/oracle, or a wrong path): a panic that says how to get the key.
    #[test]
    #[should_panic(expected = "docs/bevy/M6_NOTES.md §1")]
    fn oracle_dir_empty_panics_with_help() {
        let d = std::env::temp_dir().join(format!("oracle-empty-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        duel_sim::oracle_dir_from(Some(d.to_str().unwrap()));
    }
}
