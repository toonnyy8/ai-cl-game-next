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
