//! `duel-tools cvc [--seed N] [--pairs ii,ik,kk] [--check FILE]`: G2's CPU-vs-CPU matches (tools/simgate.py --cvc, tests/style-gates.py
//! cvc) with both CPUs thinking: per pair, debug 2102 (turbo) then 3000 / 4000 / 5000 + SEED (START-CVC: II / IK / KK, seed 7 by
//! default), played to its end. Prints GO-RESULTS's RESULTS line and HASH-LOG's 600-tick hash lines, each after its pair's name:
//! build/oracle/cvc-tag.txt's format (MC-FULL-LOG's and STRAT-LOG's cost lines are not G2's: not printed, never compared).
//! `--check FILE`: those lines against FILE's lines of the same pairs (its `#` lines skipped); exit 1 on any difference.
//! `--write FILE`: those lines into FILE under a `#` header (the seed, the pairs, the commit): a Rust-vs-Rust reference that `--check`
//! compares (M6-R3, docs/bevy/ref/README.md; the old G2 `--cvc` regeneration). Never the answer key's docs/bevy/cvc-tag*.txt.
//! `--rulings all|none`: the matches with every user ruling on (`Rulings::ALL`, the shipped page's play) or none (the default: the
//! frozen Lisp's behaviour, so every key check against cvc-tag*.txt is unchanged). A docs/bevy/ref baseline of the shipped game is
//! written with `--write --rulings all` and checked with `--check --rulings all`; the header records the flag and `--check` refuses a
//! file written with the other one.
//! Hisagi's pairs `kh,hk,hi,ih,hh` (M4a-R6, build/oracle/cvc-tag-h.txt) are debug 2102 then 2000 + their own seed (START-CVC draws the
//! pair from it: KH 12, HK 41, HI 18, IH 2, HH 4); `--seed` is the G2 three's only.
//! Yamamoto's pairs `yk,ky,yi,iy,yh,hy,yy` (M4b-R4, build/oracle/cvc-tag-y.txt) likewise: 2000 + YK 28, KY 47, YI 1, IY 25, YH 16, HY 3,
//! YY 11 (docs/bevy/M4B_NOTES.md §1.4's scan).
use duel_sim::components::{Character, Flow};
use duel_sim::cpu::Search;
use duel_sim::flow::{self, PilotInput};
use duel_sim::hashline::state_hash_line;
use duel_sim::state::{Match, Rulings, Winner};
use std::process::ExitCode;

const USAGE: &str = "usage: duel-tools cvc [--seed N] [--pairs ii,ik,kk,kh,hk,hi,ih,hh,yk,ky,yi,iy,yh,hy,yy,rk,kr,ri,ir,rh,hr,ry,yr,rr,bk,kb,bi,ib,bh,hb,by,yb,br,rb,bb] [--rulings all|none] [--check FILE | --write FILE]";
/// Every pair, in the printing order: G2's three, Hisagi's five, Yamamoto's seven, Rukia's nine (DUEL_RUKIA_CORE §12), then Lille Barro's
/// eleven (`b`, DUEL_LILLE_CORE §8; Rust against Rust: no key).
const PAIRS: [&str; 35] = [
    "ii", "ik", "kk", "kh", "hk", "hi", "ih", "hh", "yk", "ky", "yi", "iy", "yh", "hy", "yy",
    "rk", "kr", "ri", "ir", "rh", "hr", "ry", "yr", "rr",
    "bk", "kb", "bi", "ib", "bh", "hb", "by", "yb", "br", "rb", "bb",
];

/// HASH-LOG and GO-RESULTS's log lines of one match (no device: both seats are CPUs).
struct Lines {
    pair: &'static str,
    out: Vec<String>,
    results: bool,
}

/// (no screen press: a headless replay)
impl duel_sim::screens::ScreenInput for Lines {}
impl PilotInput for Lines {
    fn read(&mut self, _m: &mut Match, _side: usize) {}
    fn rollout_read(&mut self, _m: &mut Match, _side: usize) {}
    /// `*step-hook*`'s place in SIM-STEP is HASH-LOG's; GO-RESULTS ran earlier in this step if the flow became RESULTS (its line: the
    /// tick and Konpaku are the step's last).
    fn step_end(&mut self, m: &mut Match, _s: &mut Search) {
        if m.flow == Flow::Battle && m.match_tick > 0 && m.match_tick % 600 == 0 {
            self.out.push(format!("{} {}", self.pair, state_hash_line(m)));
        }
        if m.flow == Flow::Results && !self.results {
            self.results = true;
            let k = |e| m.gauges.get(e).map_or(0, |g| g.konpaku);
            let w = match m.winner {
                Some(Winner::Side(0)) => "P1",
                Some(Winner::Side(_)) => "P2",
                _ => "DRAW",
            };
            self.out.push(format!(
                "{} duel -> RESULTS winner {w} konpaku {}-{} ticks {} secs {}",
                self.pair,
                k(m.p1),
                k(m.p2),
                m.match_tick,
                duel_sim::cl::fmt_fixed_f32(m.match_tick as f32 / 60.0, 1)
            ));
        }
    }
}

/// One pair's match (`ii` / `ik` / `kk` at SEED; Hisagi's five and Yamamoto's seven at their own seeds): its lines, or the Lisp error
/// that halted it (`Match.fatal`).
pub fn run_pair(data: &'static duel_data::Data, pair: &'static str, seed: i64, rulings: Rulings) -> Result<Vec<String>, String> {
    let ru_pair = match pair {
        "bk" => Some([Character::Barro, Character::Kenpachi]),
        "kb" => Some([Character::Kenpachi, Character::Barro]),
        "bi" => Some([Character::Barro, Character::Ichigo]),
        "ib" => Some([Character::Ichigo, Character::Barro]),
        "bh" => Some([Character::Barro, Character::Hisagi]),
        "hb" => Some([Character::Hisagi, Character::Barro]),
        "by" => Some([Character::Barro, Character::Yamamoto]),
        "yb" => Some([Character::Yamamoto, Character::Barro]),
        "br" => Some([Character::Barro, Character::Rukia]),
        "rb" => Some([Character::Rukia, Character::Barro]),
        "bb" => Some([Character::Barro, Character::Barro]),
        "rk" => Some([Character::Rukia, Character::Kenpachi]),
        "kr" => Some([Character::Kenpachi, Character::Rukia]),
        "ri" => Some([Character::Rukia, Character::Ichigo]),
        "ir" => Some([Character::Ichigo, Character::Rukia]),
        "rh" => Some([Character::Rukia, Character::Hisagi]),
        "hr" => Some([Character::Hisagi, Character::Rukia]),
        "ry" => Some([Character::Rukia, Character::Yamamoto]),
        "yr" => Some([Character::Yamamoto, Character::Rukia]),
        "rr" => Some([Character::Rukia, Character::Rukia]),
        _ => None,
    };
    let mut m = Match::new(data);
    m.rulings = rulings;
    flow::go_title(&mut m);
    let (s, mut l) = (&mut Search::new(), Lines { pair, out: vec![], results: false });
    if let Some(picks) = ru_pair {
        m.turbo = true;
        duel_sim::gate::start_cvc(&mut m, s, seed, Some(picks));
    } else {
        let cmd = match pair {
            "ii" => 3000 + seed,
            "ik" => 4000 + seed,
            "kk" => 5000 + seed,
            "kh" => 2012,
            "hk" => 2041,
            "hi" => 2018,
            "ih" => 2002,
            "hh" => 2004,
            "yk" => 2028,
            "ky" => 2047,
            "yi" => 2001,
            "iy" => 2025,
            "yh" => 2016,
            "hy" => 2003,
            "yy" => 2011,
            _ => return Err(format!("no pair {pair}")),
        };
        m.cmds.extend([2102, cmd]);
    }
    for _ in 0..2_000_000 {
        let go = flow::frame_headless(&mut m, s, &mut l, &mut duel_sim::look::NoLook);
        m.log.clear();
        if !go {
            return Err(format!("{pair}: game-frame: {}", m.fatal.unwrap_or("?")));
        }
        if m.gate.is_empty() && !m.gate_busy && m.gate_results.is_empty() && !flow::battle_p(&m) {
            return Ok(l.out);
        }
    }
    Err(format!("{pair}: no end after 2000000 frames"))
}

pub fn cvc_cmd(args: &[String]) -> ExitCode {
    // RULINGS unset: --write plays as the page (all: a baseline gates what the player gets), --check as FILE's header says (the key's
    // cvc-tag files have none: none), a bare print as the key (none).
    let (mut seed, mut pairs, mut file, mut out, mut rulings) = (7, vec!["ii", "ik", "kk"], None, None, None::<Rulings>);
    let mut it = args.iter();
    while let Some(k) = it.next() {
        let v = it.next();
        match (k.as_str(), v) {
            ("--seed", Some(v)) if v.parse::<i64>().is_ok_and(|n| (0..1000).contains(&n)) => seed = v.parse().unwrap(),
            ("--pairs", Some(v)) if v.split(',').all(|p| PAIRS.contains(&p)) => {
                pairs = PAIRS.into_iter().filter(|p| v.split(',').any(|x| x == *p)).collect()
            }
            ("--rulings", Some(v)) if v == "all" || v == "none" => rulings = Some(if v == "all" { Rulings::ALL } else { Rulings::default() }),
            ("--check", Some(v)) if out.is_none() => file = Some(v.clone()),
            ("--write", Some(v)) if file.is_none() => out = Some(v.clone()),
            _ => {
                eprintln!("cvc: bad argument {k:?}{}\n{USAGE}", v.map_or(String::new(), |v| format!(" {v:?}")));
                return ExitCode::from(2);
            }
        }
    }
    let text = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()); // (an unreadable FILE fails in check)
    let rulings = pick_rulings(rulings, out.is_some(), text.as_deref());
    let data: &'static duel_data::Data = match crate::tool_data(None) {
        Ok(d) => Box::leak(Box::new(d)),
        Err(e) => {
            println!("cvc: data: {e}");
            return ExitCode::from(3);
        }
    };
    let mut got = vec![];
    for p in &pairs {
        match run_pair(data, p, seed, rulings) {
            Ok(l) => got.extend(l),
            Err(e) => {
                println!("cvc: {e}");
                return ExitCode::from(3);
            }
        }
    }
    if let Some(f) = out {
        return match write(&f, &pairs, seed, rulings, &got) {
            Ok(()) => {
                println!("cvc wrote {} lines of {} to {f}", got.len(), pairs.join(","));
                ExitCode::SUCCESS
            }
            Err(e) => {
                println!("cvc: {f}: {e}");
                ExitCode::FAILURE
            }
        };
    }
    let Some(file) = file else {
        got.iter().for_each(|l| println!("{l}"));
        return ExitCode::SUCCESS;
    };
    match check(&file, &pairs, rulings, &got) {
        Ok(n) => {
            let sd = if pairs.iter().any(|p| ["ii", "ik", "kk"].contains(p)) { format!("seed {seed} ") } else { String::new() }; // (the other pairs: their own seeds)
            println!("cvc OK {sd}{}: {n} lines equal to {file}", pairs.join(","));
            ExitCode::SUCCESS
        }
        Err(e) => {
            println!("cvc{e}");
            ExitCode::FAILURE
        }
    }
}

/// GOT, the lines of PAIRS, into FILE under one `#` header line (`--check` skips it): the reference `--check` compares.
fn write(file: &str, pairs: &[&str], seed: i64, rulings: Rulings, got: &[String]) -> std::io::Result<()> {
    let rev = std::process::Command::new("git").args(["describe", "--always", "--dirty", "--abbrev=8"]).output();
    let rev = rev.ok().filter(|o| o.status.success()).map_or("?".into(), |o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    let head = format!(
        "# duel-tools cvc --seed {seed} --pairs {} --rulings {} --write (at {rev}): RESULTS and 600-tick hash lines, a Rust-vs-Rust reference for --check (M6-R3)\n",
        pairs.join(","),
        if rulings == Rulings::ALL { "all" } else { "none" }
    );
    std::fs::write(file, head + &got.iter().map(|l| format!("{l}\n")).collect::<String>())
}

/// The rulings a run plays: GIVEN (`--rulings`), else a `--write` (WRITE) plays as the page (`Rulings::ALL`: a baseline gates what the
/// player gets), a `--check` as its file's header says (CHECK_TEXT; the key's cvc-tag files have no such header: none), a print none.
fn pick_rulings(given: Option<Rulings>, write: bool, check_text: Option<&str>) -> Rulings {
    match given {
        Some(r) => r,
        None if write => Rulings::ALL,
        None if check_text.is_some_and(header_all) => Rulings::ALL,
        None => Rulings::default(),
    }
}

/// FILE's text T: its `#` header says `--rulings all` (a baseline written as the page plays).
fn header_all(t: &str) -> bool {
    t.lines().take_while(|l| l.starts_with('#')).any(|l| l.contains("--rulings all"))
}

/// GOT, played with RULINGS, against FILE's lines of the same PAIRS (its `#` lines skipped): Ok(lines equal), or Err(": FILE: why" /
/// " DIFFERS ..."). A file whose header says `--rulings all` (a `--write --rulings all` baseline) needs RULINGS all, any other none.
fn check(file: &str, pairs: &[&str], rulings: Rulings, got: &[String]) -> Result<usize, String> {
    let t = std::fs::read_to_string(file).map_err(|e| format!(": {file}: {e}"))?;
    let all = header_all(&t);
    if all != (rulings == Rulings::ALL) {
        return Err(format!(": {file} was written with --rulings {}: check it with the same flag", if all { "all" } else { "none" }));
    }
    let want: Vec<&str> = t.lines().filter(|l| !l.starts_with('#') && pairs.iter().any(|p| l.starts_with(&format!("{p} ")))).collect();
    match (0..want.len().max(got.len())).find(|&i| want.get(i).copied() != got.get(i).map(String::as_str)) {
        None => Ok(got.len()),
        Some(i) => Err(format!(
            " DIFFERS at line {} of {} (want {}):\n  want {:?}\n  got  {:?}",
            i + 1,
            got.len(),
            want.len(),
            want.get(i),
            got.get(i)
        )),
    }
}

#[cfg(test)]
mod tests {
    /// G2's three matches at seed 7 equal the committed docs/bevy/cvc-tag.txt line for line (the gate's step 1; the key's copy is
    /// byte-equal, so this test never needs build/oracle and never skips).
    #[test]
    fn cvc_equals_the_tag() {
        let tag = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/bevy/cvc-tag.txt"));
        let data: &'static duel_data::Data = Box::leak(Box::new(duel_data::Data::embedded()));
        let mut got = vec![];
        for p in ["ii", "ik", "kk"] {
            got.extend(super::run_pair(data, p, 7, super::Rulings::default()).unwrap());
        }
        let want: Vec<&str> = tag.lines().filter(|l| !l.starts_with('#')).collect();
        assert_eq!(got, want);
    }

    /// Unflagged runs (Final review I2): `--write` makes a page-play baseline, `--check` follows the file's header, so a baseline written
    /// without flags passes its own check without flags; the key's header-less cvc-tag files and a bare print stay rulings off.
    #[test]
    fn unflagged_write_is_the_page_and_check_follows_the_header() {
        use super::{pick_rulings, Rulings};
        assert_eq!(pick_rulings(None, true, None), Rulings::ALL);
        assert_eq!(pick_rulings(None, false, Some("# duel-tools cvc --seed 7 --pairs ii --rulings all --write (at x)\nii 1\n")), Rulings::ALL);
        assert_eq!(pick_rulings(None, false, Some("# duel-tools cvc --seed 7 --pairs ii --rulings none --write (at x)\nii 1\n")), Rulings::default());
        let tag = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/bevy/cvc-tag.txt"));
        assert_eq!(pick_rulings(None, false, Some(tag)), Rulings::default(), "the key's tag file checks with the rulings off");
        assert_eq!(pick_rulings(None, false, None), Rulings::default());
        assert_eq!(pick_rulings(Some(Rulings::default()), true, None), Rulings::default(), "--rulings none wins");
    }

    /// A reference `cvc --write` makes passes its own `--check` (M6-R3, Review Focus 4): seed 7, pair ii, with the rulings off (the
    /// default) and with every ruling on (`--rulings all`, a shipped-game baseline); a file is refused under the other flag.
    #[test]
    fn cvc_write_then_check_passes() {
        let data: &'static duel_data::Data = Box::leak(Box::new(duel_data::Data::embedded()));
        for (r, other) in [(super::Rulings::default(), super::Rulings::ALL), (super::Rulings::ALL, super::Rulings::default())] {
            let got = super::run_pair(data, "ii", 7, r).unwrap();
            let f = std::env::temp_dir().join(format!("cvc-write-{}-{}.txt", std::process::id(), r == super::Rulings::ALL));
            let f = f.to_str().unwrap();
            super::write(f, &["ii"], 7, r, &got).unwrap();
            assert!(std::fs::read_to_string(f).unwrap().starts_with("# "), "a header line");
            assert_eq!(super::check(f, &["ii"], r, &got), Ok(got.len()));
            assert!(super::check(f, &["ii"], other, &got).is_err(), "the other --rulings is refused");
            let mut moved = got.clone();
            moved[0].push('x');
            assert!(super::check(f, &["ii"], r, &moved).is_err(), "a moved line fails the check");
            std::fs::remove_file(f).unwrap();
        }
    }
}
