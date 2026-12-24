//! The deterministic sim (no Bevy): port of the Lisp core, fixed 60 Hz steps.
#![forbid(unsafe_code)]
pub mod cine;
pub mod cl;
pub mod combat;
pub mod components;
pub mod consts;
pub mod control;
pub mod core;
pub mod core_sim;
pub mod cpu;
pub mod debug;
pub mod fighter;
pub mod gauges;
pub mod hazards;
pub mod hisagi;
pub mod rukia;
pub mod barro;
pub mod yama;
pub mod gate;
pub mod sp;
pub mod ecs;
pub mod flow;
pub mod hashline;
pub mod hitvol;
pub mod ichigo;
pub mod ken;
pub mod keys;
pub mod kit;
pub mod knobs;
pub mod log;
pub mod look;
pub mod math;
pub mod pads;
pub mod practice;
pub mod rng;
pub mod round;
pub mod rules;
pub mod screens;
pub mod settings;
pub mod state;
pub mod thumb;
pub mod time;
pub mod vpad;

/// port: CLOG — `clog!(m, "fmt", args…)` with `m: &mut Match` (an owned match: `clog!(&mut m, …)`); the arguments are not evaluated while the log is off.
#[macro_export]
macro_rules! clog {
    ($m:expr, $($arg:tt)*) => {
        if $m.log_on && !$m.clog_mute {
            // (formatted first: the arguments may read the match `$m` is the `&mut` of)
            let line = format!($($arg)*);
            $crate::log::clog($m, format_args!("{line}"));
        }
    };
}

pub const VERSION: &str = "0.0.0";

/// The answer key's directory for the tests that read it (M6-R7): `oracle_dir_from(ORACLE)`. The one implementation: duel-sim's
/// own and integration tests use it, duel-tools' through `oracle::dir`, duel-look's tests directly (a plain pub fn: a `#[cfg(test)]`
/// lib item is invisible to integration tests).
#[doc(hidden)]
pub fn oracle_dir() -> Option<std::path::PathBuf> {
    oracle_dir_from(std::env::var("ORACLE").ok().as_deref())
}

/// VAR, `ORACLE`'s value: "none" gives None (the key's tests skip, saying so); else the directory VAR names (unset or empty: this
/// checkout's git-ignored build/oracle), which must hold the key's traces/, or a panic that says how to get the key.
#[doc(hidden)]
pub fn oracle_dir_from(var: Option<&str>) -> Option<std::path::PathBuf> {
    if var == Some("none") {
        eprintln!("skipped: ORACLE=none (the answer key's tests skip)");
        return None;
    }
    let d = std::path::PathBuf::from(var.filter(|v| !v.is_empty()).unwrap_or(concat!(env!("CARGO_MANIFEST_DIR"), "/../../build/oracle")));
    assert!(
        d.join("traces").is_dir(),
        "no answer key at {} (no traces/ there). Get the key as docs/bevy/M6_NOTES.md §1 says (its backup tar, or tools/port/oracle/gen.py \
         on the branch lisp-archive) and point ORACLE at it (default: this checkout's build/oracle); ORACLE=none skips every test that reads the key",
        d.display()
    );
    Some(d)
}

#[cfg(test)]
mod tests {
    #[test]
    fn sim_crate_builds() {
        assert_eq!(super::VERSION, "0.0.0");
    }
}
