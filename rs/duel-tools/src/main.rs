//! Port tools. `check-data [dir]`: load the data (from DIR, else the embedded copy), print the counts and the float checksum,
//! exit 1 unless both equal the manifest's. `replay <trace> [--max-steps N] [--data DIR]`: the brainless replay of an oracle
//! trace (exit 0 OK, 1 diverged / trace error, a Lisp error halting the run among them). (M1's stubbed mode, `--stub` / `--mask`, left
//! in M4b: M1_NOTES §3.) `--snap N`: a 40-step rollout every N battle ticks, restored from a clone (must stay OK: a rollout whose Lisp
//! error halts it keeps the halt on the restored match, so the run stops there; its summary line after the outcome). An unknown
//! argument, a flag without its value or with a bad one exits 2 with the usage.
//! `--bench`: a cmds trace's T lines read first, then the match timed on them alone, 11 runs (`steps <n> secs <s> steps/s <r>`, the
//! median; exit 1 unless every run's steps and last H equal the trace's); `--live --bench`: the same match with both CPUs thinking
//! (nothing injected), plus its CPU rollouts a second.
//! M2: `--live` (a cmds or vs trace with the brains thinking, nothing injected; T compared right after BRAIN-SYSTEM, C, A, the log, H,
//! B; a trials trace is refused, exit 3), `--resync` (a T / A mismatch noted, the recorded vpads / sim stream / plan written back, the
//! run goes on; exit 1, the first 20 listed after the outcome), `--inject-side N` (a vs trace's human side injected),
//! `--inject-plan` (MC-FULL-STEP's plan changes copied from the next record at each step's end, the job sections not compared). Each needs `--live`.
//! `repin-data [DIR]`: rewrite DIR's manifest.json (default rs/duel-data/data) from its data: the counts and the float checksum, so
//! check-data passes after a hand edit of the JSON (M6-R3; the embedded copy changes on the next build).
//! `cvc [--seed N] [--pairs ii,ik,kk] [--check FILE | --write FILE]`: G2's CPU matches, their RESULTS and hash lines (cvc.rs).
//! `arena --pairs yk [--one 0|1|01] …`: win rates of CPU matches, the one brain on or off (arena.rs, DUEL_AI_ONE).
//! Without DIR / `--data DIR`, check-data, replay, cvc and draw read the env `DUEL_DATA_DIR` (dev only: `tool_data`), else the embedded copy.
//! `draw --check FILE.bin [--arrays …] [--frames A-B] [--skip A-B]… [--exact] [--log] [--unretire] [--data DIR]`: a draw-key scene replayed and its
//! frames compared (draw.rs).
//! `clip-fk --body B --weapon W (--clip NAME | --clip-json FILE) [--speed S] [--ease N] [--data DIR]`: a clip's frames through the game's
//! sampling and FK as JSON (clip_fk.rs; skills/duel-anim-pipeline reads it).
mod arena;
mod clip_fk;
mod cvc;
mod draw;
mod draw_dev;
mod frame_time;
#[cfg(test)]
mod oracle;
mod replay;
#[allow(dead_code)]
mod trace;
use duel_data::{checksum, Data};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let plain = |a: &[String]| a.iter().all(|x| !x.starts_with("--"));
    match (args.first().map(String::as_str), &args[args.len().min(1)..]) {
        (Some("check-data"), a) if a.len() <= 1 && plain(a) => check_data(a.first()),
        (Some("repin-data"), a) if a.len() <= 1 && plain(a) => {
            let dir = a.first().map_or(concat!(env!("CARGO_MANIFEST_DIR"), "/../duel-data/data"), String::as_str);
            match repin(dir.as_ref()) {
                Ok(m) => {
                    print!("repin-data {dir}/manifest.json: {m}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("repin-data: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        (Some("parse-trace"), [t]) if plain(&args[1..]) => parse_trace(t),
        (Some("replay"), a) => replay_cmd(a),
        (Some("cvc"), a) => cvc::cvc_cmd(a),
        (Some("arena"), a) => arena::arena_cmd(a),
        (Some("draw"), a) => draw::draw_cmd(a),
        (Some("clip-fk"), a) => clip_fk::clip_fk_cmd(a),
        _ => {
            eprintln!("usage: duel-tools check-data [dir] | repin-data [dir] | parse-trace <trace> | cvc [--seed N] [--pairs ii,ik,kk] [--check FILE | --write FILE]\n{}\n{}\n{}", replay::USAGE, draw::USAGE, clip_fk::USAGE);
            ExitCode::from(2)
        }
    }
}

/// The tools' data, the one seam: DIR (check-data's argument, `--data DIR`), else the env `DUEL_DATA_DIR` (the dev loop: an edited
/// copy without a rebuild; its `data: dev` line on stderr), else the embedded copy. Host tests never come here.
pub fn tool_data(dir: Option<&str>) -> Result<Data, String> {
    match (dir, std::env::var_os("DUEL_DATA_DIR")) {
        (Some(p), _) => Data::load(p.as_ref()),
        (None, Some(p)) => Data::load(p.as_ref()).inspect(|d| eprintln!("{}", d.dev_line(&p.to_string_lossy()))),
        (None, None) => Ok(Data::embedded()),
    }
}

fn check_data(dir: Option<&String>) -> ExitCode {
    let d = match tool_data(dir.map(String::as_str)) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("load failed: {e}");
            return ExitCode::FAILURE;
        }
    };
    if check(&d) { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// Print D's counts and float checksum against its manifest's; true when both equal.
fn check(d: &Data) -> bool {
    let mut ok = true;
    for (f, n) in d.counts() {
        let want = d.manifest.counts.get(&f).copied();
        ok &= want == Some(n);
        println!("{f:<18} {n:>6}{}", if want == Some(n) { "" } else { "  MISMATCH manifest" });
    }
    // fx.json / cines.json: every expression, name and primitive compiles (docs/style/FX_JSON.md)
    match duel_look::fxjson::Table::compile(d) {
        Ok(_) => println!("fx.json + cines.json compile"),
        Err(e) => {
            ok = false;
            println!("fx data: {e}");
        }
    }
    let sum = format!("{:016x}", checksum::floats(d));
    ok &= sum == d.manifest.float_checksum;
    println!("float_checksum {sum} manifest {}", d.manifest.float_checksum);
    println!("{}", if ok { "check-data PASS" } else { "check-data FAIL" });
    ok
}

/// DIR's manifest.json rewritten from DIR's data (counts, float checksum; `skipped_tuning` kept: the extractor's count): the new text.
fn repin(dir: &std::path::Path) -> Result<String, String> {
    let d = Data::load(dir)?;
    let m = serde_json::json!({ "counts": d.counts(), "float_checksum": format!("{:016x}", checksum::floats(&d)),
        "skipped_tuning": d.manifest.skipped_tuning });
    let text = format!("{m}\n");
    std::fs::write(dir.join("manifest.json"), &text).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(text)
}

fn replay_cmd(args: &[String]) -> ExitCode {
    let o = match replay::parse_args(args) {
        Ok(o) => o,
        Err((code, msg)) => {
            eprintln!("{msg}");
            return ExitCode::from(code);
        }
    };
    let data = match tool_data(o.data.as_deref()) {
        Ok(d) => d,
        Err(e) => {
            println!("replay: data: {e}");
            return ExitCode::FAILURE;
        }
    };
    let data: &'static Data = Box::leak(Box::new(data));
    if o.bench {
        let r = replay::bench(&o.trace, data, 11, o.live);
        return match r {
            Ok(b) => {
                let (n, secs, med) = (b.steps as f64, &b.secs, b.secs[b.secs.len() / 2]);
                println!(
                    "steps {n} secs {med:.4} steps/s {:.0} (median of {} runs; {:.0}-{:.0}){}{}",
                    n / med,
                    secs.len(),
                    n / secs[secs.len() - 1],
                    n / secs[0],
                    if o.live { format!(" rollouts {} rollouts/s {:.0}", b.rollouts, b.rollouts as f64 / med) } else { String::new() },
                    if b.same { "" } else { "  (NOT the trace's run)" }
                );
                if b.same { ExitCode::SUCCESS } else { ExitCode::FAILURE }
            }
            Err(e) => {
                println!("replay: {e}");
                ExitCode::FAILURE
            }
        };
    }
    let (lines, code) = replay::report(&o, &replay::run_opts(&o, data));
    for l in lines {
        println!("{l}");
    }
    ExitCode::from(code)
}

/// `parse-trace <trace>`: stream the whole trace through the parser, print the item counts (exit 1 on a trace error).
fn parse_trace(path: &str) -> ExitCode {
    let res = (|| {
        let mut r = trace::open(path)?;
        let (_, fields) = r.start()?;
        let (mut steps, mut events, mut frames) = (0u64, 0u64, 0u64);
        for it in r {
            match it? {
                trace::Item::Step { .. } => steps += 1,
                trace::Item::Event { .. } => events += 1,
                trace::Item::Frame => frames += 1,
            }
        }
        Ok::<_, String>(format!("{} B fields, {steps} steps, {events} events, {frames} frames", fields.len()))
    })();
    match res {
        Ok(s) => {
            println!("parse-trace OK {s}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            println!("parse-trace: {e}");
            ExitCode::FAILURE
        }
    }
}

/// The binary's allocator: the system's, counting this thread's allocations (`draw`'s per-frame count, `replay::tests::bench_allocs`).
pub mod alloc_count {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::cell::Cell;
    thread_local! { static N: Cell<u64> = const { Cell::new(0) }; }
    pub struct Counting;
    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            let _ = N.try_with(|n| n.set(n.get() + 1));
            unsafe { System.alloc(l) }
        }
        unsafe fn realloc(&self, p: *mut u8, l: Layout, size: usize) -> *mut u8 {
            let _ = N.try_with(|n| n.set(n.get() + 1));
            unsafe { System.realloc(p, l, size) }
        }
        unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
            unsafe { System.dealloc(p, l) }
        }
    }
    #[global_allocator]
    static A: Counting = Counting;
    /// This thread's allocations so far.
    pub fn count() -> u64 {
        N.with(Cell::get)
    }
}

#[cfg(test)]
mod tests {
    /// `repin-data` on a copy of the data: unchanged, it writes today's manifest.json byte for byte; with one float changed, check-data
    /// fails before it and passes after it; the original data still passes.
    #[test]
    fn repin_data_round_trips() {
        let src = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../duel-data/data"));
        let tmp = std::env::temp_dir().join(format!("repin-data-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        for f in duel_data::FILES.iter().chain(&["manifest.json"]) {
            std::fs::copy(src.join(f), tmp.join(f)).unwrap();
        }
        let manifest = std::fs::read(src.join("manifest.json")).unwrap();
        super::repin(&tmp).unwrap();
        assert_eq!(std::fs::read(tmp.join("manifest.json")).unwrap(), manifest, "an unchanged repin rewrites the manifest byte for byte");
        let t = std::fs::read_to_string(tmp.join("tuning.json")).unwrap();
        assert!(t.contains("\"*AI-BURST-LOW*\":0.5,"));
        std::fs::write(tmp.join("tuning.json"), t.replacen("\"*AI-BURST-LOW*\":0.5,", "\"*AI-BURST-LOW*\":0.55,", 1)).unwrap();
        assert!(!super::check(&duel_data::Data::load(&tmp).unwrap()), "a changed float fails check-data before the repin");
        super::repin(&tmp).unwrap();
        assert!(super::check(&duel_data::Data::load(&tmp).unwrap()), "check-data passes after the repin");
        assert!(super::check(&duel_data::Data::load(src).unwrap()), "the original data still passes");
        std::fs::remove_dir_all(&tmp).unwrap();
    }
}
