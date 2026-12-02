# M6 notes: the switch-over

## 3. The gates after the switch: a loud key, frozen flags, Rust baselines (Task 3)

### 3.1 A missing key fails loudly (M6-R7, Review Focus 1)

M6-R7 as ruled in fix round 1 (the lead, 2026-12-02): a key that is missing by accident fails loudly with how to get it (an unset
`ORACLE` with no build/oracle, or `ORACLE` naming a directory without `traces/`). `ORACLE=none` is an explicit opt-out the person
typed: every test that reads the key skips under it, each printing `skipped: ORACLE=none (the answer key's tests skip)`, so
`ORACLE=none cargo test --workspace --release` is green on a fresh clone. The earlier "never skipped" rulings were about a key
missing by accident, which still panics.

- **One implementation.** `duel_sim::oracle_dir() -> Option<PathBuf>` is a plain `#[doc(hidden)] pub fn` (the lead's Pre-1). It is
  `oracle_dir_from(ORACLE)`, a pure function of the variable's value, so it can be tested without `set_var`, which is unsafe in
  edition 2024 and racy across parallel tests.
  - `ORACLE=none` returns None, and the caller skips with `skipped: ORACLE=none`.
  - Otherwise the directory is `ORACLE`, or this checkout's `build/oracle` when the variable is unset or empty. It must hold
    `traces/`, or the call panics with `no answer key at DIR (no traces/ there). Get the key as docs/bevy/M6_NOTES.md §1 says (its
    backup tar, or tools/port/oracle/gen.py on the branch lisp-archive) and point ORACLE at it ...; ORACLE=none skips every test
    that reads the key`.
  - `duel_tools::oracle::dir()` (`rs/duel-tools/src/oracle.rs`, compiled under `cfg(test)`: only tests read the key) calls it.
- **The silent skips: 18 sites, not the plan's 20.** Counted by grep at e8c6f168: replay.rs `oracle_trace` 13 call sites, hashline.rs
  `trace_head` 2, yamamoto.rs `scene_lines` 2, cvc.rs 1.
  - replay.rs, hashline.rs and yamamoto.rs go through the helper. None now means only `ORACLE=none`. A key that lacks the one
    trace or scene log a test reads panics with the path; before, it skipped that scene (yamamoto.rs's `.ok()?` and `continue`).
  - yamamoto.rs read only `ORACLE`, with no build/oracle default; it takes the helper's default now.
  - replay.rs's three sites that panicked without the key (`look_queue_no_alloc`, `scene_sink_no_alloc`, `scene_draw_no_alloc`:
    M5's 0-allocation checks) now skip under `ORACLE=none` like the rest (fix round 1); a key missing by accident still panics.
  - cvc.rs's `cvc_equals_the_tag` reads the committed docs/bevy/cvc-tag.txt by `include_str!` (byte-equal to the key's copy) and
    never skips.
- **The loud readers.** fk, mesh, heat, scene and audio (duel-look), look.rs (duel-sim), and draw and draw_hisagi_stills (duel-tools)
  failed without the key before. Their lookup now goes through the same helper, so a missing key gives the same help text and not
  a cryptic `none/fk/...: No such file`.
  - fk, mesh and heat had no build/oracle default before (`ORACLE` must be set); they take it now.
  - Fix round 1: each of their 35 key-reading tests starts with `let Some(_) = duel_sim::oracle_dir() else { return };`, so under
    `ORACLE=none` it skips with the same notice; their path helpers keep an `expect` that the guard makes unreachable. With the 3
    replay sites, 38 tests that failed under `none` now skip.
- **Evidence before fix round 1** (`-p duel-sim -p duel-tools`, logs build/gates/rf1-*.log; §3.6 has fix round 1's):
  - `ORACLE=none`: the 18 sites skip. The failures are exactly the loud readers: look.rs 2, draw.rs 21 and draw_hisagi_stills.rs 3
    (each saying `ORACLE=none: this key is never skipped`), plus replay's three 0-allocation checks (`ORACLE=none: this
    0-allocation check is never skipped`; build/gates/rf1-none-tools.log, rerun after that edit). So `ORACLE=none cargo test` is not
    green: it skips the key's comparisons, but not the checks that earlier rulings made loud. Workspace-wide, duel-look adds 9
    (audio 3, fk 1, heat 1, mesh 2, scene 2; rf1-none-look.log), so 38 tests stay red under `none`.
  - `ORACLE=<an empty directory>`: every key test panics with the help text above. That is 46 failures: hashline 2, yamamoto.rs 2,
    replay 16 (the silent sites), and look.rs 2, draw.rs 21, draw_hisagi_stills.rs 3 (the loud readers).
- **Tests:** `oracle_dir_none_skips` (`Some("none")` gives None) and `oracle_dir_empty_panics_with_help` (an empty temp directory
  panics with `docs/bevy/M6_NOTES.md §1`).

### 3.2 Rust-vs-Rust baselines (M6-R3, Review Focus 4)

- **`duel-tools cvc [--seed N] [--pairs P] [--rulings all|none] --write FILE`** writes the lines `--check` compares, under one `#`
  line that names the seed, the pairs, the rulings and `git describe --dirty`. `--check` and `--write` exclude each other.
  - The compare is now `cvc::check(file, pairs, got) -> Result<usize, String>`, the same code `--check` prints from.
  - `--rulings all` plays with `Rulings::ALL` (the shipped page's play); the default `none` keeps the frozen Lisp's behaviour, so
    every key check against cvc-tag*.txt is unchanged. Without it, a change behind `Match.rulings` could never show in a Rust
    baseline (it closes a finding of Task 11's review). **A docs/bevy/ref baseline of the shipped game is written with
    `--write --rulings all` and checked with `--check --rulings all`.** The header records the flag; `--check` refuses a file
    written with the other one (fix round 1).
  - Test: `cvc_write_then_check_passes` (seed 7, pair ii, once with the rulings off and once with `--rulings all`: the written file
    passes its own check, the other flag is refused, and a moved line fails).
  - The other duel-tools subcommands that build a Match, `replay` and `draw`, have no rulings choice: both replay the answer key's
    traces and scenes, a parity check, never a post-port baseline (M6-R3 names `cvc --write`, `stills.py --base` and `repin-data`).
    `stills.py --base` runs the page with `?stills`, without `lisp`, so the rulings are on.
- **`duel-tools repin-data [DIR]`** (default rs/duel-data/data) rewrites `manifest.json` from the data: the counts and the float
  checksum, keeping `skipped_tuning` (the extractor's count). The checksum leaves manifest.json out (`Data::files` is `FILES`), so
  this is not circular. check-data's printing became `check(&Data) -> bool`.
  - Test `repin_data_round_trips`:
    1. A repin of an unchanged copy writes today's manifest.json byte for byte, which proves the writer's format (compact JSON
       plus `\n`).
    2. With `*AI-BURST-LOW*` 0.5 → 0.55 in the copy's tuning.json, check-data fails before the repin and passes after it.
    3. The original data still passes.
- **`stills.py --base DIST`** renders the Rust dist BASE as the reference side (`rust-base/`) against `--rust` NEW. Both run
  `?stills`: the shipped page, the user's rulings on. The sheets read Base | New | diff x4, with stills.tsv as before. Each still's
  note is `base: bytes identical` or `base: DIFFER` (exit 1). The frozen-wasm check is skipped in this mode.
  - The stills table's note column now carries the row's note: `base: ...` and the `--twice` result, which was only printed before.
  - The frozen side's runs now pass `--max-heap 110` explicitly (run.mjs's default moved; below).
  - `--rust`'s default is `dist/rs-m6`.
- **`looks_scenarios()` copy (M6-R5):** stills.py carries tests/style-gates.py's lines 45 and 112-217 (`cmd`, `LOOKS_*`,
  `looks_scenarios`) at e8c6f168, unchanged, with that source in a comment. `--selftest` asserts the copy equals the original while
  that file exists: equal, 11 scenarios, 137 stills with stills.py's own five.
- **`--selftest`** renders a 2-still scene (the title, then 2005's fight) with `--base` of a dist against itself, and checks both
  stills `base: bytes identical`. On dist/rs-t3: OK, rendered in 26 s.
- **docs/bevy/ref/README.md** gives the procedure: base, change, check (cvc, stills, data), and parity rows to retire.
  **docs/bevy/PARITY_RETIRED.md** is the header and an empty table.

### 3.3 The script flags become a table (M6-R6, Review Focus 3)

- **tools/port/script-flags.json** has one row per script the sweep runs:
  `{"<script>.json": {"secs", "fixed_dt" (null: the wall clock), "size", "mobile", "dpr" (1 for the phone runs, null: run.mjs's
  default)}}`.
  - It was written once from today's scan (`script_flags`) by a one-off script.
  - **115 rows, not 131.** 131 is every file in tests/scripts/: 126 `duel-*.json`, `engine-check.json`, `duel.py`, `duel-view.py`
    and two more. Of the 126, the 11 art and VFX viewer scripts (`duel-view*`) are not the game page's (M5-R6). The other 115 are
    exactly the key's INDEX.json names (111 stable).
  - Numbers are JSON ints when the text has no `.`, else floats rendered back with `repr`. `%g` would turn 16.666667 into 16.6667.
- **`script-sweep.py --selftest-flags`** compares three things and prints each difference (exit 1 on any):
  1. the table's key set against `scripts()`;
  2. each row against a fresh scan's row, and its run.mjs argv against `flag_args(scan)`;
  3. each row's argv against the key's recorded `run_mjs_args` in INDEX.json.

  Result: `script-sweep selftest-flags: 115 rows, 115 scripts scanned, 115 key entries; 0 differences`. A mutated table, with one
  row's secs changed and one row deleted, gives 4 differences and exit 1.
- **The sweep reads the table only.** `run()` takes the row's argv (`row_args`); `main()` sorts and picks the fixed-dt compare from
  the row, not the key's INDEX flags. A stable script without a row is a FAIL, `no flags row: add "<name>.json" to
  tools/port/script-flags.json (M6-R6)`.
  - The scan (`script_flags`, `_doc_lines`, `_block_secs`) stays for `--selftest-flags` and for gen.py pages, which imports it.

### 3.4 run.mjs, page-smoke, deploy-pages

- **run.mjs:** the default `--max-heap` is 116.6 (the Rust page's gate, M4b-R2), and its header comment says so. To keep the frozen
  page's own gate at 110, page-log-check.sh's frozen runs and stills.py's `lisp` runs now pass `--max-heap 110` explicitly. Before,
  they relied on the old default.
- **page-smoke.sh** and (fix round 1) **page-log-check.sh:** the default dist is `dist/rs-m6` (Task 2 builds it). Until Task 2 merges, the gates pass the dist explicitly
  (Pre-4).
- **deploy-pages.sh:** the guard (line 7) and the copy (line 20) take `dist/rs-release`, built by
  `tools/port/build-web.sh duel-app dist/rs-release release`; the header says so.
  - Checked by `bash -n` and `sh -n`, and by running the guard line alone (`sh -c "set -eu; <line 7>"` with no dist/rs-release):
    `no dist/rs-release: run tools/port/build-web.sh duel-app dist/rs-release release first`, exit 1.
  - The script itself was never run.

### 3.5 Gates

Run on this lane's tree, with the release dist `dist/rs-t3` built by `tools/port/build-web.sh duel-app dist/rs-t3 release` (Pre-4:
there is no dist/rs-m6 yet), and `ORACLE` the main bevy tree's key. Four lanes were building at once: the load average was 33-57 for
the native gates, 80-117 during page-log-check and 93-342 during the sweep. Logs are in build/gates/ (git-ignored).

| Gate | Result | Log |
|---|---|---|
| tests (workspace, release) | 545 passed / 0 failed / 3 ignored on fd805337 (541 + the 4 new) | t3c-test.log (the first run, t3-test.log, gave the same 545 before the last two test-only edits) |
| clippy native / wasm32 / features | 0 / 0 / 0 after the fix to mesh.rs's `PathBuf::from(PathBuf)` (the first run's only error) | t3b-clippy.log (t3-clippy.log before the fix) |
| replay-gate | 83 plain, `--snap`, `--wasm`; 99 `--live`, `--live --snap`, `--wasm --live` | t3-replay.log |
| cvc | 88 / 193 / 224 equal to the key's cvc-tag*.txt | t3-cvc.log |
| draw | 139: 135 `--exact`, plus battle-2001, battle-2025, cine-ic-kessa-getsuga and t5-hitboxes within the tolerance (largest 2.05e-7); 0 allocations (`draw_frame allocs 0` in all 139) | t3-draw.log, draw-tol-*.log |
| page-smoke | 17/18 in the run (row 1, the wall clock, ended with no `perf:` line: startup took 7.1 s at load ~33); row 1 alone PASS at load 55. So 18/18 | t3-smoke.log, t3-smoke-row1.log |
| page-log-check | rows 1-18 PASS | t3-plc.log |
| script-sweep, from the table, `--jobs 8` | 111 PASS, 0 FAIL, 4 SKIP of 115 (duel-extras, duel-gate, duel-perf, duel-shots: no key, as at M5's close). No Yamamoto phone early end in this pool | t3-sweep.log |
| `script-sweep.py --selftest`, `--selftest-flags` | OK; 0 differences (115 rows) | scratchpad t3-selftest-flags.txt |
| stills `--twice` (`--out build/gates/stills`, both sides fresh) | 137 stills in 16 scenarios, all `rust twice: bytes identical`; none under 0.98, minimum SSIM 0.9976 (cvc-hk w0-0, as at M5's close) | t3-stills.log |
| `stills.py --selftest` | OK, 2 stills `base: bytes identical` | stills-selftest.log |
| `ORACLE=none` / an empty `ORACLE` | as in §3.1 | rf1-none.log, rf1-none-tools.log, rf1-none-look.log, rf1-empty.log |

### 3.6 Fix round 1 (the lead's rulings on the concerns, 2026-12-02)

- **`ORACLE=none` skips every key-reading test** (M6-R7's wording in §3.1). That is 35 guards in the loud readers plus replay's 3
  0-allocation sites. A key missing by accident still panics with the help text (`oracle_dir_empty_panics_with_help`).
  - `ORACLE=none cargo test --workspace --release`: **545 passed, 0 failed, 3 ignored**. 55 of the passes return early with
    `skipped: ORACLE=none`: 38 loud readers and 17 tests of the 18 silent sites. The cvc site no longer needs the key. The 56th
    notice is `oracle_dir_none_skips`'s own. Counted with `--nocapture --test-threads=1` (build/gates/f1-test-none-nocap.log; a
    plain run captures the notices).
  - With the key: 545 / 0 / 3 unchanged (f1-test.log).
- **`cvc --rulings all|none`:** the default is `none`, so the key gates are unchanged: 88 / 193 / 224 equal to cvc-tag*.txt.
  - A docs/bevy/ref baseline of the shipped game is written with `--write --rulings all` and checked with `--check --rulings all`.
    The header records the flag, and `--check` refuses a file written with the other one.
  - Round trip on Hisagi's five pairs: `--write --rulings all` gives 193 lines; `--check --rulings all` passes; `--check` without
    the flag is refused, exit 1 (f1-cvc.log).
  - Those 193 lines equal cvc-tag-h.txt's: the one ruling (`hs_clear_shikai`) moves no line of these five matches.
  - The unit test covers both flags.
- **page-log-check.sh's default dist is dist/rs-m6.** Checked with `bash -n`, and its row 1 run once on dist/rs-t3 passed
  (f1-plc-row1.log).
- **Clippy:** 0 / 0 / 0 (f1-clippy.log).
