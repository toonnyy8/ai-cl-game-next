# M6 notes: the switch-over

## 1. The answer key after M6

Task 1 (2026-12-02). The Lisp and the key are preserved before anything leaves `main` (M6-R1, M6-R2).

**The Lisp.** Branch `lisp-archive` (local until Task 10) is cut at `e8c6f168`, main with M5 merged. `git diff lisp-freeze lisp-archive -- duel engine tests` is empty. The tag `lisp-freeze` (395fd0b6) stays; it has no `tools/port/`, so only the branch can regenerate the key.

**The backups** (`/media/8tsp/projects/ai-cl-game-next-oracle/`, outside every worktree):

| file | sha256 |
|---|---|
| `oracle-2026-12-02.tar` (22,391,592,960 B; `build/oracle` of the bevy tree, dereferenced, with `frozen-dist`) | `22956a70ccfd4d4de2fb47c1da7a296aa07a2a4f0aa573141a8b75c950ab6b10` |
| `frozen-dist/index.wasm` (second copy, beside the tar) | `e35032a74d6bcdd46adfde54caffbffcb63e68a7e6ed3c1dd86e8748ed8bf0d8` |

`frozen-dist.sha256` lists all 11 files of the frozen page; both the tar's copy and the directory's verify against it.

**The frozen page is NOT byte-reproducible.** `./build.sh duel` on `lisp-archive` gives `index.wasm` `bbaee3d885a0b001f1633fc3c6f642eb4a680870713a420dd179653cb7f56016` (11,899,492 B against 11,899,490 B), and `sw.js` differs only in its `VERSION` stamp. Every other file (index.html, index.js, pwa.js, manual.html, icons, manifest) is byte-identical. So the frozen wasm cannot be rebuilt: the two backup copies are the only copies (M6-R2).

**Regenerating the key** (proved 2026-12-02): in a worktree of `lisp-archive`,
```
export ECL_HOST=/media/8tsp/projects/ecl-24.5.10/ecl-emscripten-host/bin/ecl EMSDK_DIR=/media/8tsp/projects/emsdk
git worktree add ../ai-cl-game-next-lisp-archive lisp-archive
cd ../ai-cl-game-next-lisp-archive && ./build.sh duel
python3 tools/port/oracle/gen.py sim        # writes build/oracle/ (ORACLE_OUT overrides; a non-default one needs rec/ copied in)
ORACLE=<that worktree>/build/oracle cargo test ...
```
`gen.py` has no `sim --check`; the proof is the regenerated traces against the backed-up `INDEX.json`: of 115 traces, 99 are sha1-identical; 14 are identical once the A lines are stripped (the pinned form of the trial / scr traces); `trial-sp-costs` is identical once its header's `build/oracle2/` path is normalised (the key was recorded with `ORACLE_OUT=build/oracle2`); `trial-sp-kits-hisagi` hit the 3600 s per-trace limit (machine load about 65) and is incomplete, to be rerun alone (`gen.py sim trial-sp-kits-hisagi`) on a quiet machine. The cvc-tag files were not written (the run aborted at that timeout). `replay --check` was not run. The frozen page (`frozen-dist`) cannot be regenerated; restore it from the backup.

**Restoring the backup:**
```
cd /media/8tsp/projects/ai-cl-game-next-bevy/build && sha256sum -c <(echo "22956a70ccfd4d4de2fb47c1da7a296aa07a2a4f0aa573141a8b75c950ab6b10  /media/8tsp/projects/ai-cl-game-next-oracle/oracle-2026-12-02.tar") && tar -xf /media/8tsp/projects/ai-cl-game-next-oracle/oracle-2026-12-02.tar   # recreates build/oracle
```
Only the frozen page: `cp -a /media/8tsp/projects/ai-cl-game-next-oracle/frozen-dist build/oracle/`. A restore test (frozen-dist and INDEX.json extracted from the tar to scratch) matched the originals.

## 2. `rs/` stands alone (Task 2)

`rs/` builds, tests and ships the page with nothing of `duel/`, `engine/`, `vendor/` or the Lisp tests in the tree (M6-R4). What it read
from there is copied; the originals leave only in Task 9.

### 2.1 What moved (copies)

- **The page files**: `duel/web/{head.html,pwa.js,sw.js,manual.html,manifest.webmanifest,icon-192.png,icon-512.png,icon-maskable-512.png,apple-touch-icon.png}`
  → `rs/duel-app/web/`, beside its `index.html` (byte-identical copies). `tools/port/build-web.sh` reads only that folder; its copy loop
  now skips `index.html` too (the shell, spliced into the out dir's own). After Task 9 the manual lives at `rs/duel-app/web/manual.html`.
- **The OFL licences** of the baked HUD atlas: `duel/FONT-LICENSE-*.txt` (5) → `rs/duel-data/data/hud-font/` (outside duel-data's
  `include_bytes!`: shipped with the source, not in the wasm).
- **`tools/pwa-icons.py`** writes `rs/duel-app/web/*.png`.
- **build-web's `wasm-opt` fallback stays**: it is emsdk's (`/media/8tsp/projects/emsdk/upstream/bin/wasm-opt`), not `vendor/`'s, and no
  `wasm-opt` is on `PATH` here; `WASM_OPT=` overrides it.

### 2.2 The fixtures (the Lisp-side test inputs)

Each is generated from the frozen file (tag `lisp-freeze` 395fd0b6; `git diff lisp-freeze HEAD -- duel tests/duel-rules vendor/sdl3-webgpu`
is empty) by the one-off command quoted in its header, and read by `include_str!`:

| fixture | frozen source | read by |
|---|---|---|
| `rs/duel-sim/tests/fixtures/ichigo-clog-tags.txt` | `duel/lisp/cpu-ki-ichigo.lisp` lines 415, 804, 814, 823, 829, 871, 883; `cpu-ki-ichigo-r2b2a1.lisp` line 64 (8 CLOG strings) | `ichigo_ki.rs` `ichigo_c_tags_have_a_site` |
| `rs/duel-sim/tests/fixtures/ken-clog-tags.txt` | `duel/lisp/cpu-ki-ken.lisp` (26 sites), `cpu-kh-ken.lisp` lines 38, 102 (28 CLOG strings) | `ken_ki.rs` `ken_c_tags_have_a_site` |
| `rs/duel-sim/tests/fixtures/sdl-gamepad.txt` | `vendor/sdl3-webgpu/include/SDL3/SDL_gamepad.h` lines 155-232 (the enum constants) and `lib/libSDL3.a`'s `default,*,` emscripten mapping | `tests/pads.rs` `pad_map_is_sdls` |
| `rs/duel-look/tests/fixtures/clips-5.txt` | `tests/duel-rules/core.lisp` line 670, `*CLIPS-5*` (249 clips, sorted) | `tests/art.rs` `core_lisp_clip_reads` |
| `rs/duel-look/tests/fixtures/lhud-chars.txt` | `duel/lisp/lhud-*.lisp` (17 files): each tag form's characters (LC-STRIP / LC-FORMS), one line per tag | `tests/lhud.rs` `lhud_charset_checks` |

Proof of equality: the CLOG and gamepad tests keep their own count / value assertions (8 and 28 strings, the 17 W3C buttons' map); the
clips list and the per-tag character sets were also produced by the old Rust readers (`clips_5`, `lisp_strip` + `lisp_forms`, compiled
apart with rustc over the frozen files) and compared byte for byte with the fixtures: equal. The charset test's first check is now
"the fixture holds the five tags in order" (it was "at least two lhud-*.lisp files"); its 5 checks stay 5.

### 2.3 The M0a spike

`rs/spikes/m0a` left the workspace and the tree (its record is M0A_SPEED.md): it `include_bytes!`'d the git-ignored
`build/port/capture/frames.bin`, so `cargo build --workspace` and wasm32 clippy failed without it. Its 3 unit tests (capture.rs's parser)
left with it: the workspace count is 541 - 3 = 538. `Cargo.lock` lost the `m0a` package.

### 2.4 `tools/port/lispless-check.sh DIST_NAME` (Task 9's entry gate)

A temp worktree of HEAD (committed work only) under `$TMPDIR` (`mktemp -t lispless.*`), M6-R8's list deleted from it (each entry checked present before and gone after, `tests/` left with `scripts/` only; else exit 2), then the workspace
tests (`--release`, with `ORACLE`), clippy native / wasm32 / features, `build-web.sh duel-app dist/DIST_NAME release` (into the calling
tree's `dist/`), `page-smoke.sh` and `page-log-check.sh`; the worktree is removed on exit (its two links unlinked first). The temp tree's
`build/oracle` links to the key (`$ORACLE`, else the calling tree's `build/oracle`) and its `rs/target` to the calling tree's
`rs/target` (shared read-write, `TARGET=` for another: the registry crates are built once, the workspace's own crates are keyed by
their path, so the two trees' builds do not evict each other; run it and the normal tree's gates one after the other, as both write
`target/release/duel-tools` and the wasm). Logs: `build/lispless-DIST_NAME/`. Exit 0 = the Lisp-less tree passes.

- **On e8c6f168 (before this task)** it failed as expected: duel-sim's lib tests did not compile (`ichigo_ki.rs:1396`, `ken_ki.rs:1428`:
  `couldn't read duel-sim/src/cpu/../../../../duel/lisp/cpu-ki-*.lisp`; cargo stops at that crate, so `art.rs`'s read of
  `tests/duel-rules/core.lisp` was never reached), so tests and native / features clippy failed; wasm32 clippy failed on m0a's
  `frames.bin`; build-web built the wasm and then failed copying `duel/web/*`; the page rows were not run.
- **On this task's commit (02e43436)** it passes, exit 0: tests 538 passed / 0 failed / 3 ignored (no "skipped" line), clippy native /
  wasm32 / features 0, build-web, page-smoke 18/18, page-log-check rows 1-18 (under a load average of 60-190 from four lanes).

### 2.5 Review Focus 2: the installed PWA after the move, and the gates

- `dist/rs-m6` (built by lispless-check from the Lisp-less tree) has the same 12 file names as M5's release dist
  (`ai-cl-game-next-bevy-t11/dist/rs-m5-release`). sw.js's precache list is unchanged, `['./', apple-touch-icon.png, icon-192.png,
  icon-512.png, icon-maskable-512.png, index.gzip.wasm, index.html, index.js, manifest.webmanifest, manual.html, pwa.js]`: every file
  in the dist but sw.js itself and index.wasm (left out on purpose, M3B_NOTES §8: the page loads index.gzip.wasm), nothing listed that
  is not there. `VERSION` differs: `soulduel-2a49f8d31718` (M5) → `soulduel-aec1ee08b98b`, so an installed app refetches.
- Ten of the twelve files are byte-identical to M5's, **index.wasm, index.gzip.wasm and index.js among them** (this task's Rust edits
  are all test code). index.html differs only by its comment line (where head.html comes from), and `VERSION` changes for that and
  because build-web's hash now also reads the shell index.html (it sits in the page folder): not a code change.
- The normal tree's `dist/rs-m6-tree` equals `dist/rs-m6` file for file (the two trees build the same page).
- Gates on the normal tree (logs `build/gates/t2-*.log`): tests 538 / 0 / 3; clippy 0 / 0 / 0; replay-gate 83 (plain, `--snap`,
  `--wasm`) and 99 (`--live`, `--live --snap`, `--wasm --live`); cvc 88 / 193 / 224; draw 139 (135 `--exact`, battle-2001, battle-2025,
  cine-ic-kessa-getsuga, t5-hitboxes within the tolerance), 0 allocations; check-deps 0 / 0 / 0; page-smoke 17/18 on `dist/rs-m6-tree` (row 1, the wall clock, failed at load averages 60 and, alone, 236-241: the lead's load rule; it passed in lispless-check's run on the byte-identical `dist/rs-m6`); page-log-check rows
  1-18; stills `--twice` (from `dist/rs-m6`): 137 stills in 16 scenarios byte-identical twice, minimum SSIM 0.9976 (cvc-hk w0-0, as
  M5); script-sweep **not completed**: at load averages 270-350 its first (longest) script, duel-yama-s1, had not finished after 95 minutes, and the run was stopped (it would also need the Yamamoto phone scripts' alone-reruns). Not a pass. What stands for it: the page's index.wasm, index.gzip.wasm, index.js, pwa.js, manual.html, manifest and icons are byte-identical to M5's release dist, which passed the sweep, and page-log-check rows 6-18 (the same scripts' mechanism against the frozen page) passed on both dists. The lead's merge-time gate run reruns it.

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

## 4. The phone early end: the stall guard (Task 4, M6-R12; the switch's entry condition)

M5's open item (M5_NOTES §10.10 item 3, DIVERGENCES §2): inside script-sweep.py's pools some Yamamoto phone scripts ended with exit 0
but thousands of ticks short. Bevy's updates (and the page's `perf:` lines) stopped while index.html's own rAF loop moved run.mjs's
virtual clock on to `--secs`. Each passed alone.

### 4.1 The counters (Step 1)

Nothing to add. The Rust page already exports both on `Module` once the wasm is up (index.html):
- `_raf_frames()`: page.rs `RAF`, ticked once per browser frame by index.html's rAF loop (ruling R32);
- `_frames_done()`: render/mod.rs `DONE`, one per Bevy update that rendered (`duel_frame`'s ready path sets `DREW`; `count_frames`
  counts it when the GPU has finished it). It counts Bevy renders, not `Game::frame` calls: a halted or paused game keeps rendering
  its last frame, so it keeps counting.

Before the wasm is up index.html's placeholder `Module` returns 0 for both, so a page that never starts reads 0 against 0. The frozen
page has no `_raf_frames`, so it is never checked.

### 4.2 The guard (Step 2)

`tools/run.mjs`, at the end of a `--fixed-dt` run (after the final `waitUntil(secs)` and its settle, so done = submitted): one
`Runtime.evaluate` reads both counters. If `raf - done > STALL_GAP` (120) it prints `stall: N rAF frames, M frames done` and exits 3.
- Exit 1 wins over 3: a run with a JS exception, a 404, a WebGPU error, a heap over budget or a TIMEOUT stays a plain failure and is
  never rerun as a stall.
- Not checked: a page without both exports (the frozen page), and a page that printed `engine fatal` (a loud stop, which says more).
- One-sided: a Bevy update an input event triggers also renders, so `done` can run ahead of `raf`; only a page that rendered fewer
  frames than its browser counted is a stall.
- Every checked run prints `[run] frames: N rAF, M done (visibility V, focus F, viewport WxH, canvas X Y W H)`, the evidence for a
  stall and for the threshold.
- `RUN_FRAMES=1` (the hunt's sampler) also prints `[run] frames at T s: N rAF, M done` every 10 s of wall time while a `--fixed-dt`
  run waits: where a gap opens and whether it closes.
- STALL_GAP 120 (2 s of frames). A passing run's gap is the browser frames before the renderer was ready, a constant count, not a
  time, because run.mjs's clock moves one frame per browser frame whatever the load. Measured: 7-11 in all 108 `--fixed-dt` runs of
  the hunt's full sweep at load 58-258 (12 x 7, 27 x 8, 61 x 9, 7 x 10, 1 x 11; the three wall-clock cvc scripts are not checked) and 8
  in the plain proof run below; M5 saw 7-11 too. A stall's gap is the rest of the run: 607 in the forced one, thousands in M5's. A
  partial stall under 120 frames is still caught by the sweep's `ticks` rule if it leaves the page short of the key's last tick.

**The forced stall.** `?stall=N`, test-only (bridge.rs `set_stall` / `stall`, one line each in main.rs): past browser frame N the
update mode becomes Reactive with no wake-up (`wait: Duration::MAX`, no event reacts), so bevy_winit requests no more redraws and
Bevy's updates stop, as in M5's runs; index.html's rAF loop goes on moving the clock. It prints `page: stall at browser frame R
(?stall=N)`. Without the query `set_stall` stores 0 and `stall` returns after one atomic load: no effect on the sim, the frame loop or
the allocations.
- Proof (`dist/rs-m6-t4`, a fight by debug 2005 at virtual 1 s, `--fixed-dt 16.666667 --size 640x360 --secs 20`, both runs at once,
  load 50-61; build/gates/t4-forced*.log):
  - `RUN_QUERY='?stills&log&stall=600'`: `page: stall at browser frame 601 (?stall=600)`, then `[run] frames: 1199 rAF, 592 done`,
    `stall: 1199 rAF frames, 592 frames done`, **exit 3**; no hash line at tick 600 (the match stopped with the updates);
  - `RUN_QUERY='?stills&log'`: `duel hash t=600`, `[run] frames: 1199 rAF, 1191 done`, **exit 0**.

**The hunt's log.** bridge.rs `page_events` prints `page: occluded B at T ms` for winit's `Occluded` (the page's visibility and the
canvas's IntersectionObserver) and `page: lifecycle L at T ms` for Bevy's `AppLifecycle` (a Suspended app requests no redraw:
bevy_winit state.rs 751). Both are rare events; neither is in a compared stream (`page:` lines are not `duel ` lines).

### 4.3 script-sweep's STALL (Step 3)

A run that ends with exit 3 is held back from the verdict; once the pool has drained, each such script runs again alone. A clean PASS
alone (exit 0, every stream equal) reports `STALL name (tick T; in the pool: run.mjs exit 3; stall: N rAF frames, M frames done; ...;
alone: PASS)`; anything else is FAIL with both runs' reasons. The first log stays (`<script>.log`), the rerun's goes beside it
(`<script>.rerun.log`). The summary counts STALL apart from PASS and FAIL, and only FAIL makes the exit 1. The verdict is
`sweep(todo, one, jobs, report)`; `--selftest` drives it with a fake runner: 3 then a clean pass is STALL, 3 then 3 is FAIL, 3 then a
stream difference is FAIL, an exit 1 is FAIL with no rerun, a halt's STOP and a clean pass are unchanged, only stalled runs rerun, and
the reruns come after every pool run.

### 4.4 The hunt (Step 4; 4 hours at most)

2026-12-02 19:10-23:10, on `dist/rs-m6-t4` (this task's release build: the guard, `?stall`, the event log). The machine was shared
with Tasks 5 and 7's builds and gates and this task's own gates; the load average is sampled every 60 s beside each sweep
(build/gates/hunt*-load.log).

**What M5's affected runs show, re-read** (M5's last failing pool, bevy tree build/script-sweep/run.kgiku94b, the 04:00 sweep of
§10.11): in s1 / j1 / s3-phone every line is equal up to the script's last step (`=== END`), then one `perf:` line (and s1's hash at
tick 6000) and the run's end. So in each the page's updates stopped within about 2-4 s of page time after the last scripted step,
not at a random point of the idle tail: a chain broken mid-script would have lost the later `debug cmd` lines, and none was lost.
s4-phone passed in that pool. The last steps are debug evals (87448 / 87449, the looks' 0-byte "consing" probes, which draw every
Yamamoto look ten times in one frame; j1's 87500 heat and 2109 the camera), the same as in the desktop twins, which never failed. None
of these scripts has a touch step: their phone mode is the emulation alone (`--mobile --size 390x844 --dpr 1`, touch emulation on).

**Run 1: the full sweep at `--jobs 8`, with the guard and RUN_FRAMES** (19:09-21:49, load 58-258, most of it 150-240; build/gates/
hunt1-sweep.log, the runs in build/script-sweep/run.pgw65eiz): **111 PASS, 0 FAIL, 0 STALL, 4 SKIP of 115.** All four of M5's
affected scripts passed whole (s1-phone tick 17400, `[run] frames: 17999 rAF, 17990 done`; j1-phone 8400, 8999 / 8990; s3-phone 8400,
8999 / 8990; s4-phone 7200, 7799 / 7791), and so did every other phone script.
- The gap mid-run: 7,544 RUN_FRAMES samples over the 108 fixed-dt runs, gap 4-12 everywhere (12 at most after the first 5 s): it never
  opened, so no update chain broke and healed unseen.
- winit's `Occluded`: **no `page: occluded` line in any run**, phone or desktop; the IntersectionObserver and `visibilitychange` sent
  nothing (the guard's own line reads `visibility visible, focus true, viewport 390x844, canvas 0 0 390 844` on every phone run).
- Bevy's lifecycle: one `page: lifecycle Running` per run (at 50-83 ms, the start); never `WillSuspend` / `Suspended`, which would stop
  bevy_winit's redraw requests (state.rs 751).

**Run 2: the 26 stable Yamamoto phone scripts alone, `--only ... --jobs 8`** (21:50-22:50, load 33-245; build/gates/hunt2-sweep.log,
build/script-sweep/run.8l45xevi): eight phone pages at once all the way through, the pool with the most of M5's affected kind. **26
PASS, 0 FAIL, 0 STALL.** s1 / j1 / s3 / s4-phone at 17400 / 8400 / 8400 / 7200; end gaps 7-10; 2,705 mid-run samples, gap at most 11;
again no `page: occluded`, one `page: lifecycle Running` per run.

**The rAF delivery, read in the code** (no run reproduced it, so this is the reading only):
- bevy_winit 0.20.1 on wasm under `UpdateMode::Continuous` sets `ControlFlow::Wait` and asks for a redraw at every iteration
  (state.rs 690-757); its only clock is winit's own `requestAnimationFrame` (winit 0.30.13 web `AnimationFrameHandler`, re-requested by
  each update's `request_redraw`). If one such request is lost, nothing but an input event starts the loop again, and these tails
  have none. index.html's own rAF loop (the pads, `raf_tick`) is separate, so run.mjs's clock goes on: exactly M5's signature.
- Where a request could be lost: winit's `send_events` drops into its queue without running when the runner is borrowed or polling
  (runner.rs 489-517: the redraw id stays in `redraw_pending` until some later run), and run.mjs's `--fixed-dt` wrapper re-queues a held
  callback under the same handle and forwards `cancelAnimationFrame` (M3A_NOTES §11's fix). Neither path was seen to fail; neither can
  be told apart from the other without a reproduction.

**Verdict: the cause is not found and nothing in Rust is changed for it.** The early end did not reproduce in 137 pooled runs
on this tree (two at `--jobs 8`, load 33-258), nor in Task 3's sweep (111 PASS at load 93-342); it showed in M5's pools at 1-4 of 4
per sweep. Whether something since M5 made it rarer (Tasks 6 and 11 changed the sim since M5's close, Task 2 moved the page files unchanged, and this task adds its own two systems) or it is
only rare is open. What changed is that it can no longer pass silently or fail without a name: the guard ends such a run with exit 3
and its numbers, the sweep reruns it alone and reports STALL apart from FAIL, and `page: occluded` / `page: lifecycle` lines and
RUN_FRAMES samples are there for the next one. DIVERGENCES §2's row stays open with these numbers; the user's phone check of a long
idle fight remains the real device's answer.


### 4.5 The entry condition and the gates (Step 5)

**Entry condition for Task 9: met on this tree.** The full sweep at `--jobs 8` (hunt run 1, which is also this task's gate sweep, on
the release dist of the committed code): **111 stable scripts PASS, 0 FAIL, 0 STALL** (4 SKIP, the unstable four with no key), load
58-258. With the 26 phone scripts' pool, 137 pooled runs and no STALL. This says the early end was not seen, not that it is gone
(§4.4); Task 9's quiet entry run quotes its own STALL count.

Gates (`dist/rs-m6-t4`, `tools/port/build-web.sh duel-app dist/rs-m6-t4 release`; logs in build/gates/, git-ignored):

| gate | result |
|---|---|
| `ORACLE=… cargo test --workspace --release --no-fail-fast` | 546 passed, 0 failed, 3 ignored (t4-test.log; the tree's count before this task, no test added) |
| clippy `-D warnings`: native, wasm32, the features | 0 / 0 / 0 (t4-clippy.log) |
| replay-gate plain / `--snap` / `--wasm` | 83 / 83 / 83 OK |
| `--live` / `--live --snap` / `--wasm --live` | 99 / 99 / 99 OK (t4-replay.log) |
| cvc | 88 / 193 / 224 lines equal (t4-cvc.log) |
| draw, 139 scenes | 135 `--exact` + battle-2001, battle-2025, cine-ic-kessa-getsuga, t5-hitboxes within the tolerance; 0 allocations in all 139 (t4-draw*.log) |
| `page-log-check.sh dist/rs-m6-t4` | rows 1-18 PASS (t4-plc.log; load 60-258, beside the hunt sweeps) |
| `page-smoke.sh dist/rs-m6-t4` | 18/18, row 1 included (t4-smoke.log; load 60-133); its 11 checked `--fixed-dt` runs end with gaps 6-10, no stall |
| `script-sweep.py dist/rs-m6-t4 --jobs 8` | **111 PASS, 0 FAIL, 0 STALL, 4 SKIP of 115** (hunt1-sweep.log, load 58-258; run with `RUN_FRAMES=1`, the read-only sampler) |
| `script-sweep.py --selftest`, `--selftest-flags` | OK (the stall rule's cases); 115 rows, 0 differences |
| forced stall `?stall=600` / plain | exit 3 / exit 0 (t4-forced*.log) |
| `stills.py --twice --rust dist/rs-m6-t4` | 137 stills byte-identical twice, min SSIM 0.9976 against the frozen page (t4-stills.log; load 7-100) |

## 5. The art viewer, `?view` (Task 5)

Ruling M6-R10: the frozen art viewer (`dist/duelview`, tests/duel-view.lisp) is a mode of the Rust page, so the motion reviews keep
their strips after the Lisp leaves `main`. `index.html?view` boots the viewer instead of the game (no match, no HUD, no sound):
`rs/duel-look/src/view.rs` (the clip index, the strip frames, the clip owners, the camera poses, the posed bodies over the stage into
`FrameOut`, 0 allocations per frame) and `rs/duel-app/src/view.rs` (the page: the window, a frame per browser frame, the commands;
`main.rs` branches to it on `?view`). It prints the frozen viewer's clip list (`clip I NAME DUR[ S/A/R s/a/r]`, the strip index) at
its first frame and each strip's `view: strip ...` line.

### 5.1 The commands

| Command | What |
|---|---|
| `1000000+1000*i+k` | the strip of clip i: k 0 four frames (0, S, S+A, end for a DEFSTRIKE clip; 0, 1/3, 2/3, end otherwise), k 1 eight frames from the side, k 2 the eight from 33° off the front; a shared `sh-` clip shows an Ichigo row and a Kenpachi row |
| `900000+i` | clip i looping live on the actors that own it |
| `3000+d` (d < 1000) | the turntable at d degrees |
| `4000` | the stage off / on |
| `6000+i` / `6100+i` | the camera on actor i: full body / head and chest |
| `2000+k` | scene k: 0 base forms, 1 awakened, 3 mirror match, 4 on the stage |

Each range is bounded (the Lisp's COND order would send a dropped branch's codes into the next one: 6200 to the close-up, 4100 to the
turntable); any other code changes nothing and logs `view: command N is not in the Rust viewer (the frozen one on the branch
lisp-archive has it)`. **Left on `lisp-archive`:** the sounds (5000+i), the faces (6200+, 6210+, 6300+), the grip strips (7000+k), the
weapons alone (4100+ / 4110+), the cracks (4002 / 4003), actors off (4004), the proportions log (4005), the spin (4001), scenes 5 / 6 /
7 / 9, the keyboard (1-5, arrows, Space, N / P, G), and the Yamamoto K2 build (its own clip numbering, `duel-view-yama-k2.json`).

### 5.2 The numbering (Review Focus 5)

- The index is the frozen image's clips: body.lisp's `sh-`, ken-art's `ke-`, ichigo-art's `ic-`, 196 names sorted by STRING<. The
  data holds 400 clips; Hisagi's `hs-` sort before `ic-`, so taking every clip would renumber every strip the scripts and the skill
  name. Hisagi's and Yamamoto's clips (and the skeletons' `sk-`) are not in `?view`: Hisagi has his strip stills in the game (83940+),
  the Yamamoto K2 viewer stays on `lisp-archive`.
- Two fixtures from the frozen viewer itself (their headers give the build and run lines, on `lisp-archive`):
  `rs/duel-look/tests/fixtures/view-clips.txt` (its 196 clip-log lines) and `view-strips.txt` (STRIP's line for every clip and k 0 / 1
  / 2: 588 commands, so each number's clip, frames and S/A/R). `rs/duel-look/tests/view.rs` checks the index, the clip lines and all
  588 strip lines byte for byte (the Lisp's ROUNDs are half to even: `(round 17 2)` is 8), the bounded commands, and 0 allocations over
  seven commands' frames.

### 5.3 The sheet

`build/view-sheet.png` (not committed): every still of `tests/scripts/duel-view-looks.json` and `duel-view-strips.json`, frozen
`dist/duelview` (built once on `lisp-archive`) left, `dist/rs-m6-t5?view` right (`RUN_QUERY=?view`, `--fixed-dt 16.666667`, run from a
scratch directory: shots are written relative to the working directory). For the lead's eyes: no SSIM gate (the viewer has no key).

- The looks script ran unchanged on both pages (the frozen one at 1280x720, the Rust one at 640x360). The strips script's 195
  commands and shot names ran in order but on a time-compressed copy (`build/view-strips-fast.json`, not committed: the script's 195 evals and
  shots in their order, the j-th eval at 4 + 0.1 j s and its shot 0.05 s after it, instead of 1.35 s apart), at 640x360 on both pages: at load averages 150-180 the pages rendered
  roughly a virtual second per one to three minutes of wall time at 1280x720, so the unchanged script (263 virtual seconds) would have
  taken many hours per page. The Rust page then ran the unchanged strips script too (640x360, 274 virtual seconds, exit 0: all 195 shots, its 195 `view:
  strip` lines equal to the frozen page's), so `?view` runs it as it is; the frozen page ran only its first six strips unchanged. A strip is
  a frozen pose, so the wait before its shot changes only the stage's drifting ash; the sheet scales every still to 320x180.
- **The in-betweens ease as the game draws them.** The frozen viewer's build has no main.lisp, the one place that sets `*key-ease*` 1,
  so it sampled clips with the engine's default smoothstep; the Rust viewer uses the game's ease-out cubic (rig.json's `key_ease`), what a
  motion review wants to see. Key frames match; frames between keys (a plain clip's 1/3 and 2/3, the 8-frame strips' anticipation and
  recovery) differ by that easing. `View::frame` passes `fl.kn.key_ease` to `Anim::eval`; passing 0 there gives the frozen viewer's smoothstep.
- The strips script's own names run one short past `ic-k-xb` (duel-view.py's clip scan misses DEFCLIP-MIRROR, its own comment), on both
  pages alike: the numbers, not the file names, pick the clip.

### 5.4 Gates

On this task's tree (logs `build/gates/t5-*.log`; load averages 100-180 for most of the run, 20-60 at its end): tests 544 passed / 0
failed / 3 ignored (538 + the 5 of `duel-look/tests/view.rs` + `view::tests`); clippy native / wasm32 / features 0 / 0 / 0
(`t5-clippy2.log`, after a too-many-arguments fix the first run caught); replay-gate 83 (plain, `--snap`, `--wasm`) and 99 (`--live`,
`--live --snap`, `--wasm --live`); cvc 88 / 193 / 224; draw 139 (135 `--exact`, battle-2001, battle-2025, cine-ic-kessa-getsuga,
t5-hitboxes within the tolerance), 0 allocations; stills `--twice` from `dist/rs-m6-t5`: 137 stills in 16 scenarios byte-identical twice,
minimum SSIM 0.9976 (cvc-hk w0-0, as M5); page-smoke 17/18: **row 1 (the wall clock) not passed**, failed in the full run and alone twice
(load averages 30 and 57: the page had not reached its `startup:` line in 8 s of wall time); M5's release dist
(`ai-cl-game-next-bevy-t11/dist/rs-m5-release`) fails it the same way alone at the same load, so it is the load, not this change (the
default page's only new code is `main.rs`'s `?view` test before the App is built). Row 1's logs: `build/gates/smoke-row1-*.log`. page-log-check rows 1-18
pass. After the fix, `cargo test --release -p duel-look -p duel-app` (with `ORACLE`): 121 passed / 0 failed (`t5-test-after-fix.log`);
the 544 is the whole workspace on the tree just before that argument-packing change (both are in 51761344).

- **script-sweep not run to completion; not a pass.** It started at a load average of 175 (8 jobs, per-script timeouts up to 5.5 h; Task 2's
  first script had not finished after 95 minutes at a similar load) and was stopped after about 5 minutes: its output is buffered to the
  end, so a time-boxed run leaves no partial results. What stands for it: the default page's only new code is the 3-line `?view` test in
  `main.rs` before the App is built (no `?view`, no viewer code runs), and page-log-check rows 1-18, page-smoke rows 2-18 and stills
  `--twice` ran on the same dist. The lead's merge-time gate run reruns it.

## 6. Performance (Task 6, M6-R13: a 6-hour box, 2026-12-02 11:15-17:15)

The box covered the two costs M5 left unexplained:
- Task 10 of M5 cost 3-6 % natively on the Kenpachi / Ichigo / Hisagi pairings (M5_NOTES §11.1).
- wasm32 lost 2-4 % against M3b while native held (M4A_NOTES §12.1). M5's one experiment ruled out the hook calls (M5_NOTES §8.2).

**The machine.** The bench is only quiet for the first half hour of the box.
- Three other lanes built and ran their full gates (SwiftShader page rows, the script sweep) through the rest of it. The 1-minute load
  average was 2-4 until 11:20, 45-130 until 14:30 and 180-320 after.
- The machine has 24 threads: 8 P-cores with SMT and 8 E-cores.
- Under that load a 20 ms bench run never runs clean. Medians fell to 35-60 % of the quiet figure and alternated runs spread 20-200 %,
  best-of-11 included.
- Those runs are discarded. The figures below come from two windows only:
  - Step 1's native table, run at load 2-4.
  - The paired runs of §6.3, which measure each run's own thread CPU time (`CLOCK_THREAD_CPUTIME_ID`, a local harness in `replay::bench`,
    never committed). They take each run's ratio to the base's run in the same round, over 25-40 rounds, and quote the median and the
    interquartile range. Their sensitivity is checked against Step 1's known effect.

**Profiling.**
- `perf` is not usable: `kernel.perf_event_paranoid` is 4, and there is no sudo, valgrind or qemu-user.
- The native "profile" is therefore an ablation decomposition: the suspect code switched off one part at a time and benched against the
  base. Beside it, an instrumented build (its own worktree, never committed) counted the suspect's work per step.
- The wasm32 profile is V8's sampler: `node --cpu-prof`, 50 µs, the wasm's own name section, demangled with `c++filt`. Only samples under
  `duel_sim::flow::frame` count (the timed loop, not each run's trace parsing). The profiles were taken at load 45-130, so they give
  shares, not times.

### 6.1 Step 1: M5's table reproduced (native, load 2.3-4.1)

Method:
- Task 10's parent 5c41bac8 (base) and the head e8c6f168 were each built in their own target dir.
- They were run alternately, pinned to `taskset -c 5`.
- Each figure is the median of three rounds of `replay --live --bench`, each round the median of 11 runs.
- The spread is each binary's three rounds. It was ≤ 0.7 % but for one preempted KK round (28.8 %, the median unaffected) and HH's base
  (11.7 %).

| trace | base steps/s | head steps/s | head / base | M5_NOTES §11.1's head / M4b |
|---|---|---|---|---|
| cvc-kk-s1 | 944,176 | 916,935 | **0.971** | 0.991 |
| cvc-ki-s1 | 833,551 | 801,296 | **0.961** | 0.966 |
| cvc-ii-s1 | 584,147 | 547,686 | **0.938** | 0.981 |
| cvc-hk-s1 | 889,605 | 841,322 | **0.946** | 0.960 |
| cvc-hi-s1 | 746,837 | 700,260 | **0.938** | 0.957 |
| cvc-hh-s1 | 523,507 | 498,885 | **0.953** | 0.975 |
| cvc-yk-s1 | 820,446 | 806,418 | 0.983 | 1.018 |
| cvc-yi-s1 | 713,326 | 695,228 | 0.975 | 1.004 |
| cvc-yy-s1 | 728,037 | 716,741 | 0.984 | 1.014 |

- Task 10's loss reproduces: 2.9-6.2 % on the K / I / H pairings.
- It also costs the Yamamoto pairings 1.6-2.5 % against Task 10's parent. M5 compared those pairings with M4b's binary, so it could not
  see this: before Task 10 they ran a few percent above M4b.
- wasm32's Step 1 was run at load 5-13 and spread 45-130 %. It is discarded, and no quiet window came again (§6.3).

### 6.2 Step 2: where the cost is

**Task 10's cost is the pacing port.**

The ablation, paired as §6.3 describes (40 rounds, load 182-321, CPU time):

| trace | head / base, median (IQR) | `noall` / base: PACE a no-op, CUP-ACC-STEP, the frame's `lines.clear` and `pace_line` off |
|---|---|---|
| cvc-kk-s1 | 0.978 (0.953-1.014) | 0.998 (0.982-1.030) |
| cvc-ii-s1 | 0.963 (0.954-0.975) | 0.990 (0.980-1.001) |
| cvc-hk-s1 | 0.973 (0.953-0.980) | 0.997 (0.978-1.007) |

- The head / base ratios land within 1 point (KK) and 2.5-2.7 points (II, HK) of Step 1's quiet ones. So at this load the method sees
  the known loss, if not all of it.
- With the pacing work off, all three return to the base within the spread.

What the pacing work does per step. The counts come from the instrumented build, per run of the bench (rollouts included; `with` is one
access to `Match.pacing`):

| trace | steps | `with` a step | PACE a step | keys compared a PACE | snapshot `clone_from`s a run |
|---|---|---|---|---|---|
| cvc-kk-s1 | 18,133 | 1.79 | 0 | - | 0 |
| cvc-ki-s1 | 21,368 | 2.29 | 0.47 | 41.5 | 36 |
| cvc-ii-s1 | 19,423 | 2.83 | 1.01 | 36.4 | 198 |
| cvc-hk-s1 | 24,675 | 2.89 | 1.04 | 9.5 | 0 |
| cvc-hi-s1 | 20,216 | 3.23 | 1.41 | 15.6 | 36 |
| cvc-hh-s1 | 23,047 | 3.77 | 1.94 | 7.9 | 606 |
| cvc-yy-s1 | 24,631 | 1.87 | 0 | - | 882 |
| cvc-yk-s1 | 24,864 | 1.79 | 0 | - | 810 |

The top costs, in order:

1. **PACE's key search (the Ichigo pairings).**
   - PACE found its key by a linear search comparing `PaceKey`s by content.
   - An Ichigo side holds 40-60 keys, mostly his move names. `ic-k-n1b` and `ic-k-n1b-hit` share a length and a prefix, so each compare
     is a `memcmp`.
   - KESSA-TICKS, which he counts every step of his awakened form, is among the newest keys, so a step compared about 37 of them.
   - A micro-benchmark with 43 of his real keys and that key last: 50-57 ns a call at load about 100 (134 ns at load 184).
   - In II, at 1.01 PACE a step, that is at most 3 % of the quiet 1,830 ns step. It is an upper bound: loaded ns against a quiet
     step overstate the share, perhaps twofold.
2. **The lock on every access (every gate match).**
   - `Match.pacing` was an `Arc<Mutex<Pacing>>`, `practice::Shared`'s pattern. Natively an uncontended lock and unlock are two atomic
     instructions.
   - The micro-benchmark, at load about 100: 12.6-14.4 ns a lock and write, against 1.0-1.2 ns through a `RefCell` (about 12 : 1).
   - At 1.8-3.8 accesses a step this bounds the cost at about 2 % of KK's quiet 1,090 ns step (KK has no PACE: only CUP-ACC-STEP's and
     the clear's accesses), and 1-2.5 % elsewhere. These are upper bounds, for the same reason.
   - §6.3 could not confirm this part: taken alone it gave no gain beyond the spread on any trace.
3. **CUP-ACC-STEP's own work and the frame's clear.**
   - In KK the fixed tree still pays 2.3 % against `noall` (0.977, IQR 0.963-0.999).
   - That is within the ±2 % that two binaries running the same instructions differ by at this load. The variant `f3m` runs KK's steps
     exactly as the head does and measured 0.983 (0.961-0.993) against it.
   - So it is left unresolved.
4. **Smaller items.** The snapshots' refcount atomics are negligible: at most 882 `clone_from`s a run, about 10 µs of a 34 ms run.
   Task 10 also added per-hit work that `pacing_log` does not gate, so it runs in rollouts too: Hisagi's `hs_pulls.has(&x.name)` in his
   `:hit`, his `:struck`'s windmill test, and Ichigo's hazard-look and contact compares in ICHIGO-HIT. It runs per hit, not per step,
   and is not measured separately.

**wasm32's 2-4 %: not pinned.**
- No quiet window came for an alternated m3b / m4a / head wasm run. The binaries are built: 69c0b280, 8d0cd769 and the head, native and
  wasm32.
- The profiles of M3b's and M4a's wasm (KK, KI, II together, load 45-130) differ only by functions that moved in or out of line. M4a
  adds `hooks_of` 0.8 %, `core_segments_iter`'s `Successors` 0.6 %, `cpu_q_move` 0.6 %, `bind_of` 0.4 %, `run_on_frame` 0.3 % and
  `KwInts::chance` 0.2 % of the samples as functions of their own. M3b's `ichigo::call` 1.3 %, `kit::resolve` 0.4 % and
  `strat_feats_into`'s closure 0.5 % go.
- Outlined calls cost more under V8 than natively. That fits a wasm-only loss of this size, but it is a hypothesis: `#[inline]` on
  those functions, benched in a quiet window, is the test.
- **The absolute gap between wasm32 and native** (wasm32 runs at about 60-65 % of native's steps/s) has two causes the profile shows
  plainly:
  - `memcmp` is 8-10 % of the wasm's samples. wasm's is compiler-builtins' byte loop; glibc's native one is vectorised.
  - libm 0.2.16's soft `sqrtf` is 2-3 %. Its wasm32 `f32.sqrt` path needs the nightly `unstable-intrinsics` feature; natively it is
    `sqrtss`.
- The wasm's head profile puts the pacing work at 1.7 % of KK + KI + II's samples (PACE 1.1 %, CUP-ACC-STEP 0.4 %). wasm32-wasip1 has
  no threads, so its `Mutex` is already a plain cell.

**The largest cost in the wasm32 profile is neither of the two** but the strategy layer's interpretation of its JSON. Native was
never profiled; its `memcmp` is far cheaper, so the share there is unknown.
- `plist_get` (serde_json `Map` lookups by string), `strat_ante` (each cue found by name in a slice), `strat_value_of` and their
  `memcmp` are about 15-25 % of the wasm's samples, inclusive (KK: `plist_get` 15.5 %).
- `cai_class_of` and `kit_move` add string compares of their own.
- Pre-resolving each strategy's rules into indices once would cut most of it. That is a refactor of the CPU's hot path (its float
  summation order must stay) and touches Task 7's files, so it is for the backlog, not this box.

### 6.3 Step 3: the candidates

Every candidate keeps the sim's outputs bit for bit by construction. PACE's rows print the same keys in the same order with the same
counts (`tests/gate.rs`' two keys pass). A `RefCell` instead of a `Mutex` changes no result.

The paired runs (CPU time, the per-round ratio to the head's run, median and IQR; a gain counts only if the IQR clears 1.000):

| candidate | KK | II | HK | load, rounds |
|---|---|---|---|---|
| F1: `PacingCell` an `Rc<RefCell>` | 1.025 (0.993-1.054); 1.001 (0.969-1.015) | 1.008 (0.993-1.020); 1.003 (0.991-1.018) | 1.002 (0.989-1.025); 1.008 (0.986-1.035) | 306-321, 30 + 25 |
| F3m: PACE's fingerprint and slots alone (the `Mutex` kept) | 0.983 (0.961-0.993) | 1.009 (0.985-1.020) | 0.986 (0.978-0.997) | 309-315, 25 |
| **F3: F1 + the fingerprint and slots** | 1.000 (0.984-1.023); 1.030 (0.995-1.044); 1.003 (0.978-1.013) | **1.022 (1.009-1.035); 1.016 (1.000-1.036); 1.024 (1.008-1.032)** | 0.995 (0.987-1.015); 1.000 (0.982-1.009); 0.997 (0.987-1.017) | 182-321, 40 + 30 + 25 |
| sqrt: `f32::sqrt` for `libm::sqrtf` (bit-identical: IEEE sqrt is exact; replay `--wasm` 83 / 99 OK with it) | (natively the same `sqrtss`) | | | wasm32 wall clock at load 310: IQR ±20 %, nothing measurable |

**Taken: F3** (gate.rs; this commit).
- PACE computes the key's FNV-1a fingerprint and looks first in a 64-slot table per side (`fp % 64` -> the index the key was last found
  at). It searches the list only when the slot misses, comparing the fingerprint before the parts.
- `PacingCell` is an `Rc<RefCell<Pacing>>`. No match crosses a thread: the page holds its `Game` as a `NonSend`, and no tool or test
  spawns one.
- The micro-benchmark has old search : fingerprinted search : slot hit at about 1 : 0.55 : 0.2 (134 : 76 : 27 ns at load 184, the
  hash 12 ns of the slot hit).
- In the bench, F3 recovers 1.6-2.4 points of II's 6.2 in all three batches. That is the only gain beyond the spread.
- KK and HK show none beyond it. For HK that fits: Hisagi's keys are few and short, and the old search's compares mostly stopped at the
  length, so hashing every call costs about what it saves (F3 against F1 on HK: 0.988, 0.981-1.007).

**The committed binary on its own** (fb92c8b4 with the CPU-time patch, `fin`; 20 rounds at load 184-270, against the head):
- II 1.020 (IQR 1.006-1.037), KK 1.003 (0.980-1.030).
- In the same rounds F3 (with the sqrt swap) gave II 1.025 (1.002-1.035) and KK 1.015 (1.002-1.024).
- `fin` / F3 was II 1.008 (0.991-1.013) and KK 0.997 (0.967-1.016), so the sqrt swap is neutral natively, as expected.

**Not taken:**
- **F1 alone:** no gain beyond the spread on any trace. It is kept only as the measured unit F3 was benched as.
- **F3m:** within the spread.
- **The sqrt swap:** not measurable at this load. The profile predicts about 2 % on wasm32 and nothing natively. It is one function,
  `math::sqrtf`, behind the 25 `libm::sqrtf` sites (M1's libm rule needs one line: sqrt is exact, not transcendental). It
  should be benched in a quiet window. Of the benched binaries, F3 and F3m carried it; the head and F1 did not. F1-against-F3
  comparisons therefore mix the two. The committed binary (without it) was benched on its own (below).

**For Task 7** (the final review's M6, one generic outside-the-snapshot cell): make that cell an `Rc<RefCell>` as here, not
`practice::Shared`'s `Arc<Mutex>`. `McRecs`, read in every rollout's setup, then loses its atomics too, and `Match` is already `!Send`.

**Left over:** most of Task 10's cost on KK and HK, at most 2-3 %, and wasm32's 2-4 %.
- Neither is resolvable on this machine at this load.
- The 3× gate holds on all nine rows: the least is HK at 5.80× in M5's table.
- A quiet rerun of §6.1's method with this tree's binary would settle both. The tools are not committed:
  `/media/8tsp/projects/ai-cl-game-next-bevy-m6-t6/build/bench/ab.py` (the alternation), `paired.py` (the paired ratios), `quiet.py`
  (waits for an idle P-core pair), `cpuclock.py` (the CPU-time patch) and `prof.py` / `callers.py` (the V8 profiles). The old
  binaries are kept beside them in `bin/`: M3b, M4a, base, head and the variants.

### 6.4 Gates

The committed tree is F3, gate.rs only.

**On the committed tree** (fb92c8b4, `build/final-check.sh`; load 270-350):
- tests: 541 passed, 0 failed, 3 ignored;
- clippy: 0 native, 0 wasm32, 0 with the features `duel-look/frame-timing,duel-tools/frame-timing,duel-app/pass-probe`;
- replay-gate: 83 OK plain, `--snap` and `--wasm`; 99 OK `--live`, `--live --snap` and `--wasm --live`;
- cvc: 88 / 193 / 224 lines equal to the key;
- draw: 139 of 139 OK within the tolerance, 0 allocations in every scene.

**On the same tree with the sqrt swap** (`build/gates.sh f3`, the full gate script; the sim's bits are the same: replay `--wasm` passes
with it):
- the same tests, clippy, replay ×6 and cvc;
- draw: 135 `--exact`, plus battle-2001, battle-2025, cine-ic-kessa-getsuga and t5-hitboxes within the tolerance (largest fx error
  1.6-2.1e-7); 0 allocations;
- page-smoke: 17 of 18. Row 1, the wall-clock row, fails at load 107; the lead's note expects this above about 27. The load never came
  back under 27 for a rerun.
- page-log-check: rows 1-15 PASS. Rows 16-18, the script sweep and the stills `--twice` did not finish inside the box at load
  300+, so they were stopped.

## 7. The tidiness batch (Task 7, M6-R14)

M6-R14's named items, each with its test or gate; every other carried minor is one line of `docs/bevy/BACKLOG.md` (119 lines, 94
entries, each with its source). Baseline on this tree before any change: 542 passed, 0 failed, 3 ignored.

| item | what changed | test / gate |
|---|---|---|
| the masher's tables into `Knobs` (M5 Task 3's carry) | `*MASHER-BUTTONS*` / `-STICKS*` typed once at load (`masher::Buttons`, `masher::Sticks`, the knob loader's `Err` naming a bad row), `-HOLD*` / `-GAP*` as `Window`s; `pick` / `next` / `step` read `Knobs` (a field borrow, no Arc clone) | pure: masher.lisp's 19 checks (tests/masher.rs), `masher_step_allocates_nothing`, the masher traces in replay |
| the fifth pad (index 4; DIVERGENCES §2's pads row) | index.html copies `getGamepads()` indices 0-7 (`pads::W3C_NPAD`, `bridge::PADS_IN`); `Pads::pump` opens a pad only on the pump it appears in, as platform.c's pf_pad_added runs once per SDL GAMEPAD_ADDED (the lowest free slot, else never opened, even after a slot frees) | duel-sim `fifth_pad_after_unplug`: RED with the wider pump alone (`[Some(0), Some(4), Some(2), Some(3)]` against `[Some(0), None, Some(2), Some(3)]`: the rescan slotted the never-opened fifth), GREEN. page-smoke row 16 (five pads at once, index 4 no pad) passes unchanged (it passed on the old page too: index 4 was never copied); the page-side copy (index.html's 8 records against `bridge::PADS_IN`) was checked by reading |
| the final review's M1 | PROBE-UPDATE without P2's brain (2320 in a VS PLAYER battle) halts inside the step with `practice::NO_BRAIN`; it was skipped | `probe_update_without_brain_halts`: RED `(None, 1)` against `(Some(NO_BRAIN), 1)`; GREEN (no step end, no FEEDBACK-SYSTEM; a detached seat plays on) |
| the final review's M2 | the panicking debug sites halt with ECL's text at the Lisp's point: 2306 and 74004 in VS PLAYER (`NO_BRAIN`, before / after FORCE-CMD), 2508 without fighters (`debug::scenes::NO_FIGHTER`), PLACE without fighters (2440-2449, 2701, 2703: `NO_MODEL`, after CLEAR-HAZARDS / FX-CLEAR / TIME-RESET). The brain sites share `scenes::p2_brain` (over `practice::brainless`: a brainless replay's detached seat writes nothing). ichigo/debug.rs:84 (74905) was already behind the 74900-74909 `sides` guard | `debug_handlers_halt_with_ecl_texts`: RED (2306's `expect("P2's brain")` panicked), GREEN |
| the final review's M5 | `Match.halt` -> `Match.fatal`, `debug::scenes::halt` -> `fatal` (SHOW-FATAL's name); `fighter::halt` stays (HALT!'s port), so "halt" names one thing | pure: the gates bit-identical |
| the final review's M6 | one generic `state::Outside<T>` (an `Rc<RefCell>`, the rule written once) for `practice::Shared`, `gate::PacingCell`, `cpu::mcts_lite::McRecs` and `debug::scenes::Probe` (was `Arc<Mutex>` / `Arc<AtomicI64>` / its own `Rc<RefCell>`; Task 6's ruling) | pure: the gates bit-identical, 0 allocations |
| M5 Task 11's review minors 1 and 2 | the waiting-DRIVE alloc test's assertion states its 1-rollout margin; flow.rs's GATE-UPDATE halt comment says `look.frame` may run the drawer's frame pass. (Its minor 3, the pacing port as Task 10's cost, was settled by Task 6's profile, §6.) | comments only |
| `SlowDraw.now` (M3a's final review) | emptied at SLOW-DRAW-BEGIN: SLOW-DRAW-END reads only what BEGIN wrote that frame; with entity generations it grew one entry per hazard ever slow-drawn, past its reserve | pure: draw scenes (slowmo-2513 among them) |

**ECL's texts.** Probed on the host ECL (`ecl-emscripten-host`) against `ai-cl-game-next-bevy/build/simgate/duel.fas` (built
2026-11-26; that tree's `duel/lisp` and `engine/lisp` equal `lisp-freeze`), each handler run in its scene inside a `handler-case`
printing the condition through SHOW-FATAL's 32-126 filter: 2306 / 74004 / PROBE-UPDATE in VS PLAYER give NO_BRAIN; 2508 gives
STRUCTURE-REF … FIGHTER; 2440, 2445, 2701, 2703 give STRUCTURE-SET … MODEL (`(model nil)` is NIL: the component getter takes the NIL
handle). DIVERGENCES §2's halt-text row lists them; the older descriptive texts stay (a BACKLOG line).

**Docs.** DIVERGENCES §2: the halt-text row (the new ECL texts, `fatal`), the pads row (the fifth pad closed; index 8+ is the new
ceiling), §1's NIL-entry row (`m.fatal`). page-smoke row 16's comment says why index 4 is still no pad.

**For the lead.** A `.halt` that Tasks 4 / 5 add on `Match` (duel-app main.rs / bridge.rs) must read `.fatal` at merge. bridge.rs's
pads buffer grew from 4 to 8 records (`W3C_NPAD`), a local edit beside Task 4 / 5's functions.

### 7.1 Gates

On the tree 19755ee8 (every code change of the task), `build/gates.sh t7 dist/rs-m6-t7` (the lead's script, logs moved to
`build/gates/t7-*.log` in the worktree), at load 40-175 from the other lanes. Every key check runs with `Match.rulings` off.

- tests: **545 passed, 0 failed, 3 ignored** (542 + `fifth_pad_after_unplug`, `probe_update_without_brain_halts`,
  `debug_handlers_halt_with_ecl_texts`);
- clippy: **0 native, 0 wasm32, 0** with `duel-look/frame-timing,duel-tools/frame-timing,duel-app/pass-probe`;
- replay-gate: **83 OK** plain, `--snap`, `--wasm`; **99 OK** `--live`, `--live --snap`, `--wasm --live`;
- cvc: **88 / 193 / 224 lines** equal to the key;
- draw: **135 `--exact`**, plus battle-2001 (fxa 1.94e-7), battle-2025 (1.64e-7), cine-ic-kessa-getsuga (2.05e-7) and t5-hitboxes
  (fxb 1.81e-7) within the tolerance, the same maxima as M5's close (t7-drawtol.log); **0 allocations** in all 139;
- the release page `dist/rs-m6-t7` built; page-smoke **17 of 18**: row 16 (five pads) PASS; row 1, the 8 s wall clock, FAILED at
  load ~50 (no `startup:` inside 8 s), the load row the lead expects to fail above about 27: its rerun alone is in §7.2;
- page-log-check: **rows 1-18 PASS**;
- script-sweep: run after page-log-check at load ~155; its result is in §7.2;
- stills `--twice`: not run (not in the gate script; `SlowDraw.now`'s draw is covered by the draw scenes, and index.html's change is
  its pads copy only).


### 7.2 The page rows the load stopped (not passed)

- **page-smoke row 1** (the 8 s wall clock), rerun alone (`ROWS=1 tools/port/page-smoke.sh dist/rs-m6-t7`, 22:15, load ~237;
  `build/gates/t7-smoke1.log`): **FAIL** again (no `startup:` inside the 8 s), as the lead's note expects above about 27. Not passed:
  for Task 9's quiet entry run.
- **script-sweep** (`--jobs 8`) started at 21:22 at load ~155 and rose to ~240; at 22:15 about 22 of 115 scripts had run (two every
  9 minutes, some 6 hours left), so the gates job was stopped there. **Unfinished, not passed**: for Task 9's quiet entry run. No
  stable script's result was read from the partial run.

## 8. The docs and skills point at `rs/` (Task 8)

Markdown only; no code, no gate run but the two checks below (the lead's ruling: the machine at load 170-200, Task 9 reruns every gate).

- **AGENTS.md** (English): every standing rule kept, and all 24 quoted user sentences byte-identical (checked by extracting every
  「…」 before and after). Rewritten: "What this is", the repo map, "Build and run", "Tests and gates", the architecture screen, the docs
  map, "Skills and tools", "Gotchas". The rules' commands: "Rebuild what the user runs" → `tools/port/build-web.sh duel-app
  dist/rs-release release` (deploy-pages.sh's dist); G2 `--cvc` → `duel-tools cvc --check docs/bevy/cvc-tag*.txt`, and for a change the
  user asks for a `docs/bevy/ref/` baseline (`--write` then `--check`) plus PARITY_RETIRED; the looks gate → `stills.py --base`; host
  tests → `cargo test`; the 0 B probe → `duel-app/tests/alloc.rs` and `draw --check`'s `allocs 0`; the native combo trials → the trial
  rows of `replay-gate.sh` (`NAMES=…`) and `cargo test -p duel-sim --test <char>`; `Module._debug_cmd` → the page bridge (index.html →
  `page.rs` `debug_cmd`); a debug range claim → DUEL_GAMEPLAY, `debug_ranges.json`, `debug/ranges.rs`, `repin-data`; graphify → `rs/` +
  docs. The accepted exceptions stay, as the retired balance gates' history.
- **README.md** (zh-TW): build and test sections for Rust, the requirements Rust 1.99 / wasm32 target, wasm-bindgen-cli 0.2.130,
  binaryen's wasm-opt, Node ≥ 22, Chrome, Python 3; the ECL / vendor sections out; the folders as after Task 9; the game's links to the
  Rust CPU files and to `rs/duel-app/web/manual.html`.
- **docs/README.md**: rows for M6_NOTES, BACKLOG, PARITY_RETIRED, ref/ and the committed key; the engine section, TUTORIAL,
  DUEL_LISP_HUD and DUEL_GAMEPLAY's Lisp sections marked lisp-archive.
- **M6-R9's header line**, verbatim in English (also in TUTORIAL.zh-TW), under the title of `docs/engine/*` (8), DUEL_LISP_HUD and
  TUTORIAL, and under DUEL_GAMEPLAY's eight Lisp headings (Build, Files, Time model, Entities, Characters as data, Test scripts, Pacing
  gate, Host tests).
- **Skills** (all but `lisp-wasm-game`, which leaves in Task 9): each SKILL.md names only Rust commands and modules (a Lisp name only
  marked "the Lisp's …, on `lisp-archive`"); each reference.md got a header saying its evidence is the Lisp build's, with the Rust
  map, and its runnable lines (gate tables, the shipped build, the retire / remove procedure) rewritten. Two facts the skills now state
  because the extractor left: the class table and the SP prices the Lisp computed at load are data (`kits.json` `cls` and `sp`), so a
  new or retuned segment needs them written by hand, then `repin-data`; the knobs' history goes in the design § and the DEVLOG (the JSON
  has no docstrings).
- **Checks.** `tools/port/script-sweep.py --selftest-flags`: `115 rows, 115 scripts scanned, 115 key entries; 0 differences`, before
  the edits, after the docs/ edits and at the end (the scan reads docs/**/*.md; AGENTS.md, README.md and skills/ are outside it). The
  M6-R8 grep (the paths that leave main, outside lines naming `lisp-archive`; md links relative to docs/ and rs/ crates' `tests/`
  excluded): 0 hits in AGENTS.md, README.md, docs/README.md and the eight SKILL.md; reference.md hits, each under its header: sim-balance-gates 27,
  procedural-ink-style 13, game-dev-workflow 7, duel-character-rework 3, duel-move-modules 1.

## 9. The switch (Task 9)

**Entry condition** (M6-R11): the user's phone check on playtest v9 (dist/rs-m6, 6e6d613f's release build; the same Artifact URL;
read-back hashes gzip.wasm 4571c945, index.js 1f6e49fd, sw.js d8095865). The user, 2026-12-03: 「手機端沒問題」.

**The other entry items, all met before the commit:**
- Task 4's full sweep: 111 PASS, 0 FAIL, 0 STALL (§4.5).
- The backups rechecked in `ai-cl-game-next-oracle/`: frozen-dist 11 of 11 files OK, `oracle-2026-12-02.tar` sha256 OK.
- `tools/port/lispless-check.sh rs-m6` exit 0 on 6e6d613f: 771 tracked files deleted in a scratch copy; tests 555 / 0 / 3, clippy 0,
  build-web, page-smoke and page-log-check 18 / 18.
- The regeneration proof, finished on `lisp-archive` (Task 1 left one trace and the tag files to a quiet machine): `gen.py sim
  trial-sp-kits-hisagi` gives a 3.2 GB trace with A lines; with gen.py's `strip_a` (drop the `A ` lines and the `# A fields:` line,
  M4a-R5's key form, as for the other 14 A-line traces) it is byte-identical to the key's 1.04 GB file (sha1 8a07dd33c8cc). The 15 cvc
  traces and `cvc-tag.txt` / `-h` / `-y` regenerate equal. So **all 115 traces and the 3 tag files regenerate from the frozen Lisp**.

**The commit** (736f8820, merged as 95d24612):
- Removed (772 paths; all on `lisp-archive`): `build.sh`, `compile_flags.txt`, `vendor/`, `duel/`, `engine/`, the `lisp-wasm-game`
  skill and its `.claude/skills/` link; under `tools/`: build.lisp, pkgcheck.{sh,lisp}, unit-forms.lisp, sp-cost-table.lisp,
  simgate{,.py}, simlib.py, aieval.py, matchup-eval.py, combo-trial.py, setup-cloud-env.sh, glyph-bake.py, sdf-bake.py, strategy-*,
  teach-*, mc-*, vendor-*.sh; under `tools/port/`: oracle/, extract/, capture/, cl-vectors.lisp, sim-bench.lisp, musl-hash.c,
  m0a-perf.py, lispless-check.sh (its "present before" check cannot pass after the delete; Task 8's ruling); every `tests/` file outside
  `tests/scripts/`.
- `.gitignore` rewritten for the Rust tree (build/, dist/, rs/target/, `*.profraw`, tests/shots/, `tests/scripts/pt-*`, .refs/,
  `.claude/*` but its skills).
- `script-sweep.py` loses the doc scan (`_DOC`, `script_flags`, `table_row`, `DOC_SOURCES` and the rest): gen.py imported it until the
  switch, so it left in the same commit (the lead's ruling). `--selftest-flags` now checks the flag table against the scripts and the
  key's INDEX.json: 115 rows, 115 scripts, 115 key entries, 0 differences.
- The gate tools' default dist is `dist/rs-release`, what deploy-pages.sh publishes (page-smoke, page-log-check, stills.py; Task 8's
  ruling); AGENTS.md says so, and its sweep and run.mjs rows name the stall guard.
- The leftover grep for the removed paths: 50 hits, every one in docs/ (Lisp-era records, or a comment naming the frozen source).
  None needed a change.

**Gates on the switched tree** (`dist/rs-release` built from it; the load 70-100 when the run ended):

| gate | result |
|---|---|
| `cargo test --workspace --release` | 555 passed, 0 failed, 3 ignored |
| the same with `ORACLE=none` | 555 / 0 / 3, exit 0 (the key's readers return early; the `skipped: ORACLE=none` line is on stderr, which cargo shows with `--nocapture`) |
| clippy native / wasm32 / features | 0 / 0 / 0 |
| replay-gate plain / `--snap` / `--wasm` | 83 / 83 / 83 |
| `--live` / `--live --snap` / `--wasm --live` | 99 / 99 / 99 |
| cvc | 88 / 193 / 224 lines equal to the key |
| draw, 139 scenes | 135 `--exact`; battle-2001, battle-2025, cine-ic-kessa-getsuga, t5-hitboxes within the tolerance (the same four and errors as M5's); 0 allocations. The commit message's "135 rows, 0 errors" counted only the exact rows |
| page-smoke | 18 / 18 |
| page-log-check | rows 1-18 PASS |
| script-sweep | 111 PASS, 0 FAIL, **0 STALL**, 4 SKIP of 115 |
| `stills.py --twice` | 137 stills in 16 scenarios, byte-identical twice |

## 10. The close (Task 10)

**M6 is done** (2026-12-03). `main` holds the Rust game alone; the Lisp, its engine, its tools and the key's generator live on the
branch `lisp-archive` (and the frozen page and the key in two backups, §1).

**The numbers at the close** (the switched tree, §9): 555 tests (541 at M5's close), clippy 0 / 0 / 0, replay 83 brainless and 99 live rows in six modes, cvc 88 / 193 / 224, draw 139 scenes (135 exact, 4
within the tolerance) with 0 allocations, page-smoke 18 / 18, page-log-check rows 1-18, the script sweep 111 PASS / 0 FAIL / 0 STALL,
137 stills byte-identical twice. Native sim 5.8-9.2x the Lisp with both CPUs on (§6.1; the 3x gate holds on all nine rows).

**M5's carries and M6's plan, checked off:**

| item | where | state |
|---|---|---|
| the Lisp and the key preserved, regenerable | §1, §9 | done: `lisp-archive`, two backups, all 115 traces and 3 tag files regenerated |
| `rs/` stands alone | §2 | done: `lispless-check` exit 0 before the switch |
| a loud key, `ORACLE=none`, Rust-vs-Rust baselines, the flag table | §3 | done (BEVY_PORT §7.2, `docs/bevy/ref/README.md`) |
| the Yamamoto phone scripts' early end | §4, DIVERGENCES §2 | guarded (run.mjs exit 3, the sweep's STALL); not seen in two full sweeps; cause not found |
| the art and VFX viewers (M5-R6) | §5 | the art viewer `?view` (196 clips, the strips, the live loop, the turntable, the cameras, scenes 0 / 1 / 3 / 4); the VFX viewer (`dist/duelvfx`) and the art viewer's sounds, faces, grip strips, proportions log and weapons stay on `lisp-archive` (M6-R10) |
| wasm32's 2-4 %, Task 10's pacing cost | §6 | gate.rs's fingerprint and slots (II +1.6-2.4 points); KK / HK's 2-3 % and wasm32's 2-4 % left (a quiet rerun, BACKLOG) |
| the masher's tables into `Knobs`, the fifth pad, the final review's minors | §7 | done; the rest one line each in `docs/bevy/BACKLOG.md` |
| the docs and skills at `rs/` | §8 | done |
| the user's DIVERGENCES §1 rulings | §11 | q1, q2, q4 fixed behind `Match.rulings`; the other nine kept |
| the phone check | §9 | the user, 2026-12-03: 「手機端沒問題」 |
| the switch | §9 | done |

**Corrected forecast.** M5_NOTES §11.6 q4 and DEVLOG §883 said the victim's facing after a Kikon would be the one visible change of the
ruling. It is not: nothing visible changes (§11.3; DEVLOG §884 corrects it).

**The release dist** (`tools/port/build-web.sh duel-app dist/rs-release release` on the merged `bevy-m6`, 95d24612). Every file is
byte-identical to playtest v9's (dist/rs-m6, 6e6d613f), so the page the user checked on the phone is the one that ships; the
Artifact was not republished. sha256:

```
01977fb64663b2a5b3fef847aa997d4669af9370d8113f7f10f6c1adfec53951  apple-touch-icon.png
350d602b8bcb3424b2ff512531323e87ddf64f6322cc8164631a5f087aec3c03  icon-192.png
a8e1c62508da2f00a381b26543de679f2f93b6dd699b481a57b5958972630e20  icon-512.png
f27a8839077d0126a924b67c77dc3b19c366f7910bc32e074a239872707e6c50  icon-maskable-512.png
4571c945c047cbf1fc1008c3411b7dfc7fe45d734d8311b298e0f4f4c382b252  index.gzip.wasm
1f77cb911633e66d7d8b1bc37fdfb0573cd88473d18f2d716f0c51070af33b4f  index.html
1f6e49fde76f3cd20e35249eaa45d0c715b37858848fa67ec30ee5d835125b3d  index.js
7f41486700fc7a149cc3fc08730328cae7246fc67b1f36c8852da5010aa66685  index.wasm
fd1ac6e20cd7ce95f71fde3643e7c030a4a986e2e9396da97b3298d50b395b97  manifest.webmanifest
504139a7f6f06adda3c9d98b66ae8194ab65bf3e06852739a7deb876ea3c4ade  manual.html
45bd19341866be4d8a5b0bf9ab29e7130b72d0d5fe5b67c99117e5cf66baa7ce  pwa.js
d8095865f8efa7eb5adc3a9116c9dee52d244c05dd065a29023ea960330d8167  sw.js
```

### 10.1 The final review (after the merge)

A whole-branch review (Fable, `e8c6f168..d9ba9dc3`, the ~772 deletions left out) ran after the push; it should have run before the
merge (the lead's miss). Critical 0, Important 3, Minor 9. The five Review Focus items hold. Fixed on main:

- **I1** `tools/port/script-sweep.py` read the key through `ORACLE_OUT`, not `ORACLE` as every other gate: with `ORACLE=<key>` and no
  build/oracle, `--selftest-flags` printed `0 key entries; 0 differences` and passed, and the sweep died with a traceback. Now it reads
  `ORACLE` (else build/oracle); a missing key exits 1 with how to get it; `ORACLE=none` checks the table against the scripts only and
  says so. Checked: with the key 115 / 115 / 115, 0 differences; without it exit 1; `none` exit 0; `--selftest` OK.
- **I2** `duel-tools cvc --write` defaulted to the rulings off, so an unflagged baseline gated the frozen Lisp's match, not the page's
  (KK, KH and YK differ between the two). Now `--write` plays `Rulings::ALL` unless `--rulings none`, and `--check` without `--rulings`
  follows the file's header (the key's `cvc-tag*.txt` have none: rulings off, unchanged). Test `unflagged_write_is_the_page_and_check_
  follows_the_header` (`pick_rulings`); `cvc --check docs/bevy/cvc-tag.txt` 88 lines OK unflagged; an unflagged `--write` / `--check`
  round trip on KK OK, `--rulings none --check` of it refused. ref/README, AGENTS and sim-balance-gates say so. (The §3 text above is
  Task 3's record of the old default.)
- **I3** `tests/scripts/duel-view.py` opened `duel/lisp/*-art.lisp` at import, so it could not run on main. It left for `lisp-archive`;
  the `duel-view-*.json` it wrote stay, frozen, for `?view`.
- **M7** the frozen page's two backups were on one disk; a third copy is on the remote: `lisp-archive:frozen-page/` (39b3f756, the 11
  files and `SHA256SUMS`, checked).
- The other eight Minors are lines in `docs/bevy/BACKLOG.md` ("From M6's final review").

**After M6.** Changes the user asks for are gated by Rust baselines (BEVY_PORT §7.2). Deploying (`tools/deploy-pages.sh`, from
`dist/rs-release`) waits for the user's word. **Deployed 2026-12-03** on the user's 「部署」 (DEVLOG §885): gh-pages dd414c89 from main
d9ba9dc3, the release dist above (its sha256 checked against this list before the deploy). The site serves the Rust page from now on;
the Lisp page's last deploy was gh-pages 2489ca7e (from main 28bc2780). The old Lisp page's lanes (`retired-kits`, `frozen-modes`, the `yama-*` branches)
stay as they are.

## 11. The user's DIVERGENCES §1 rulings (Task 11, M6-R15)

The user, 2026-12-02, on M5_NOTES §11.6's questions: 「照建議」 (every recommended option; DEVLOG §883). Three rows are fixed behind
`Match.rulings` (`duel_sim::state::Rulings`), one field each. Every field is off by default, which is the frozen Lisp's behaviour: every
key check, tool and test runs with them off, and `?lisp` turns them off on the page (page-log-check, stills, script-sweep). The page
plays `Rulings::ALL`. The other nine questions are kept as the Lisp has them. Each DIVERGENCES §1 row now carries a "Ruled 2026-12-02"
line, except the HSS row and the stun row, which were ruled before and are left as they were.

| §11.6 | row | ruling | field / site |
|---|---|---|---|
| q1 | `*practice*` outside the snapshot | fix | `practice_aw_live`: `practice::step` |
| q2 | DUMMY-STARTS' NIL entry | fix | `dummy_nil_no_cancel`: `practice::dummy_press` |
| q4 | a played cinematic's DURING forms | fix | `cine_during_per_step`: `flow::sim_core`, `cine::cine_during` |
| q3, q5, q6, q7, q8, q10, q11, q12, q14 | UCB, stand-in, `*mc-sure*`, `*mc-recs*`, %ROT-COLS!, DIR-YAW, HAZARD-CONNECTED, trial Reishi, dead branches | keep | DIVERGENCES line only |

### 11.1 q1: the P1 AWAKEN latch follows the live P1

- **Cause.** `*practice*` is shared by the live match and every rollout (M5-R3). A rollout in which P1 awakens applies the row and sets
  `aw_done`, and the live P1 then never gets his DRIVE level.
- **Change.** In `practice::step`, the AWAKEN row runs only when `!o.aw_done && !(rulings.practice_aw_live && m.in_rollout)`. Every
  rollout sets `in_rollout` (`mcts::with_rollout`: SIM-ROLLOUT, which also serves `replay --snap`, MC-FULL and STRAT). The whole row is
  gated, not just the latch's write: skipping only the write would reapply the row on every later rollout step and hold the
  rollout's DRIVE at the level.
- **Test.** `tests/practice.rs` `aw_latch_follows_the_live_p1_when_ruled`:
  - off: the rollout applies DRIVE 50 and the latch leaks (the key's);
  - ruled: no leak, and the rollout's P1 is not given the row. Then the live P1 awakens, and on the next step he has DRIVE 50 and
    the latch is set.

### 11.2 q2: the NIL entry no longer stops the game

- **Cause.** DUMMY-CANCEL-PRESS's DESTRUCTURING-BIND on DUMMY-STARTS' `(NIL)` is a Lisp error inside PRACTICE-STEP, so the page halted.
- **Change.** `practice::dummy_press`: `Err(()) if rulings.dummy_nil_no_cancel => None`, so the dummy does not cancel. This equals
  dropping the NIL: only the AS and NA / SA branches keep a NIL, each as the list's only entry, so without it the list is empty and
  DUMMY-CANCEL-PRESS answers NIL.
- **Test.** `tests/practice.rs` `nil_start_plays_on_when_ruled`, on `nil_start_halts_the_step`'s scene:
  - off: it halts with ECL's text;
  - ruled: no halt, the dummy presses nothing, and 120 more frames play.

### 11.3 q4: a Kikon's DURING forms reach the match once per step

- **Cause.** CINE-DRAW runs once per rendered frame, after the frame's steps, and its DURING forms write the actors' TRANSFORMs:
  Kenpachi's KR / ZH / Z-1 / S-1 / S-2, through `ken::cine::draw` (KE-KK-AT, KE-KK-YAW). So the sim depends on which cinematic frames
  get drawn: a frame with two steps skips one, and turbo skips all. The visible effects are the H / B lines inside the cinematic, and
  the victim's leftover yaw after it.
- **Where the writes happen in the port.**
  - `cine::cine_draw` is called by duel-look's `draw_scene` (the page and the draw tool) and by `flow::frame_headless` (the replayer).
  - It calls each kit's `Reg.cines.draw`. Only Kenpachi's writes anything.
  - The writes are absolute: places and yaws, a function of the cinematic's line and frame.
- **Options weighed.**
  - Taking the writes out of the draw does not work. `draw_scene` draws the fighters before CINE-DRAW, and the HUD (`aura_cap_update`)
    and the probe read the places after it. With the writes moved to the end of a step, every frame would draw the fighters one
    cinematic frame ahead. Restoring the places after the draw would also break: then the fighters would never be drawn at a DURING place.
  - Running them in `cine_step` before the step's H line has the same frame-early problem.
- **Change (least code).** At the top of `flow::sim_core`'s cinematic branch, before PILOT-READ and CINE-STEP:
  `if rulings.cine_during_per_step { cine::cine_during(m) }`. That runs the DURING sim writes at the current cinematic frame, which is
  the one the last draw used if a draw ran. `cine_draw` keeps running them per rendered frame (refactored to call `cine_during`). A
  draw's writes are rewritten with the same values at the next step's start, before any system reads them. So the state after every
  step depends on the steps alone: the same inputs give the same match at any frame rate, turbo included. Nothing the player sees
  changes, because at a steady rate the draw already wrote what the step now writes.
- **Not what §11.6 q4 predicted.** The question said the one visible change would be the victim's facing after the cinematic. It does
  not change: he keeps the cinematic's last facing until the next round reset, as in the Lisp. That facing is now the one you get when
  every frame is drawn, the same on every screen. The user's goal (the same match on any screen) is met. Resetting the facing would be
  an extra change, and it would make what the player sees differ from the frozen page; this is for the lead to tell the user.
- **The gap.** A debug command run between a draw and the next step (at the next frame's start) reads the drawn places. Only debug
  commands can do that. RESET POSITION respawns the pair, so it is not affected.
- **Tests.**
  - duel-sim `tests/ken.rs` `kikon_during_per_step_when_ruled`. It runs 84006 (鈴: the window and the leftover yaw) and 84096 (狂嵐),
    in a hand loop of the page's frame (`flow::frame`, CINE-DRAW unless turbo, `frame_end`), and records every step's H line at
    dt 1/120 and 1/30.
    - Off: the two rates differ (the key's).
    - Ruled: they are equal, and equal to the key's at 1/120, where every cinematic frame is drawn anyway.
    - RED before the code: 84006 ruled differed at t=80 (the victim's yaw 180 against 157).
  - duel-app `tests/game.rs` `ruled_kikon_draws_as_the_key_at_a_steady_rate`. It runs the five Kikons (84094, 84095, 84096, 84097,
    84006) on two pages, one with the rulings off and one with `ALL`, at dt 1/60 and 1/120. On every frame it compares both actors and
    every buffer `draw_frame` fills, bit for bit. It passed on the first run: there is no visible change.

### 11.4 Gates

Run on 8f23a8b2's tree with the rulings off; four lanes were building, so the load was 60-340. Logs are in `build/gates/` (not
committed).

| gate | result |
|---|---|
| tests | 545 passed / 0 failed / 3 ignored (M5's 541 plus the four new) |
| clippy | 0 native / 0 wasm32 / 0 features |
| replay-gate | 83 / 83 / 83, and `--live` 99 / 99 / 99 |
| cvc | 88 / 193 / 224 |
| draw | 139: 135 `--exact`, and the usual four within the tolerance; 0 allocations |
| page-log-check | rows 1-18 PASS |
| page-smoke | rows 2-18 PASS |
| script-sweep | subset: 9 of 9 PASS |

Notes on the rows above:

- **page-log-check.** Row 18 timed out on *both* pages inside the pool, at load ~300 (virtual 51.6 of 55.1 s, empty diff). It passed
  when rerun alone, at load 142.
- **page-smoke.** The default rows run `Rulings::ALL`, and none of them moved. Row 1 (8 s of wall clock) fails at load 138 even alone:
  no `perf:` line appears within 8 s, and the startup heap is 112.8 MB against the 116.6 MB gate. The script's header gives the
  limit as a load of about 27.
- **script-sweep.** The full sweep was stopped after 20 minutes. Three sweeps were running at once at load ~340, and it would have
  taken hours. It runs with `?lisp`, so the rulings are off; that path is shown bit for bit by replay, cvc, draw and plc. The subset
  was the nine stable PRACTICE and Kenpachi scripts.
- **Not run:** stills `--twice`. stills.py runs `?stills&lisp`, so the rulings are off there, and the draw path did not change
  (`cine_draw` was only split).
