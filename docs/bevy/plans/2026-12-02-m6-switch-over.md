# M6 Switch-over (the Rust game becomes the repo; the Lisp moves to `lisp-archive`) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** After M6, `main` is the Rust/Bevy game:
- `rs/` builds, tests and ships the page with no `duel/`, `engine/`, `vendor/` or Lisp test in the tree.
- The tools, gates, skills, AGENTS.md and README point at `rs/`, and there are Rust-vs-Rust gates for a change the user asks for after the port.
- The Lisp build, its tools and its answer-key generators live on the branch `lisp-archive`, from which the key can be regenerated.
- M5's carries are done or written up:
  - the Yamamoto phone early end;
  - wasm32's 2-4 %;
  - Task 10's 3-6 %;
  - the art viewer (M5-R6);
  - the tidiness lists;
  - the user's DIVERGENCES §1 rulings, when they come.

**Architecture:**
- **BEVY_PORT §7's M6 row** (as M5's close left it):
  - the switch-over;
  - a replacement for the art viewer before `duel/` leaves `main`;
  - M5's carries (M5_NOTES §11.3);
  - the user's go-ahead of 2026-12-02: 「完成後就自行開始 M6 的計畫撰寫與開工」.
- **The lead's survey** (2026-12-02, facts, not decisions): `docs/bevy/plans/2026-12-02-m6-surveys/m6-survey.md`. It covers:
  - every tool's reads outside `rs/`;
  - every `rs/` reference to `duel/`, `tests/` or `vendor/`;
  - `tests/` as the Rust side uses it;
  - docs, skills and root files;
  - ten hazards.
- **The order (the advisor's review of this plan, 2026-12-02):**
  - preserve first;
  - make `rs/` stand alone;
  - harden the gates and add the Rust-vs-Rust baselines;
  - then the docs and skills that name them;
  - the switch (one commit) last, behind an entry gate run on a tree with the Lisp deleted.
- **Lanes.** Four at once in separate worktrees, as M5 ran, under the integration branch `bevy-m6` in `../ai-cl-game-next-bevy`, with lanes `bevy-m6-tN` in `../ai-cl-game-next-bevy-tN`. The graph is in "Lanes" below.

**Tech Stack:**
- Rust 1.99 (edition 2024), Bevy =0.20.1 (`duel-app` only).
- Node + headless Chrome (`tools/run.mjs`), Python 3.
- Task 1 only, on `lisp-archive`: host ECL 24.5.10, emsdk 4.0.12.

**Spec:** `docs/bevy/BEVY_PORT.md` (§3 the freeze and repo rules, §6 the gates, §7 the M6 row). Also read:
- `docs/bevy/M5_NOTES.md` §11 (the close: §11.3 the carries, §11.4 the gates, §11.6 the questions to the user);
- `docs/bevy/DIVERGENCES.md`;
- the survey above;
- `docs/bevy/plans/2026-11-30-m5-parity-sweep.md` (the shape this plan follows; M5-R6 for the viewer).

## Global Constraints

- **The freeze holds until Task 9.** Never edit, move or delete `duel/`, `engine/`, `tests/`, `vendor/` or `tools/simgate/stubs.c` before Task 9's switch commit. A file `rs/` needs from there is **copied** in Tasks 2-5; Task 9 deletes the original.
- **The answer key never moves.** It lives in `build/oracle`, pinned in `docs/bevy/oracle-index.json`, and the 4 committed `docs/bevy/cvc-tag*.txt` files are part of it. Rust-vs-Rust baselines (Task 3) are new files beside it, never an edit of it.
- **The gates stay green after every task**, with the numbers of M5's close (M5_NOTES §11.4, as the final review fix pass left them):
  - tests;
  - clippy native / wasm32 / features;
  - replay-gate 83 / 99 in six modes;
  - cvc 88 / 193 / 224;
  - draw 139 (135 exact, 4 within tolerance, 0 allocations);
  - page-smoke 18/18, page-log-check rows 1-18;
  - stills `--twice` byte-identical;
  - script-sweep: all stable scripts PASS, but the open item until Task 4 closes it.

  Each commit message quotes the gates it ran.
- **Crates and code rules as M5:**
  - `duel-sim` has no Bevy and `#![forbid(unsafe_code)]`; `duel-look` depends on `duel-sim` / `duel-data` only; Bevy only in `duel-app`;
  - no new dependency without a line of reason;
  - 0 heap allocations per battle step and per rendered frame;
  - floats per M1's rules;
  - the user's rulings behind `Match.rulings` (off for every key check, `Rulings::ALL` on the page, `?lisp` turns them off).
- **Answer key path.** `ORACLE=/media/8tsp/projects/ai-cl-game-next-bevy/build/oracle`.
- **Repo rules:**
  - Bounded waits only, and never `pkill` / `pgrep` in any form.
  - `"${S:?}"` before an `rm -rf` of a variable path.
  - The shell is zsh: an unquoted `$var` does not split.
  - Subagents never push, merge, deploy or publish, never edit the DEVLOG or the manual, and never dispatch subagents.
  - Never commit `build/`, `rs/target/`, `tests/shots/`, `dist/` or `*.profraw`.
  - Commit subjects start with `Bevy port M6:` and end with the session's two trailer lines.
  - Ignore CONTEXT WARNING hook lines.
- **Deploying (`tools/deploy-pages.sh`) waits for the user's word.** `gh-pages` keeps serving the Lisp page after M6 until the user asks. Pushing `main` and `lisp-archive` is the lead's, in Task 10.

## Rulings made while planning (the lead's; each with its cost if wrong)

- **M6-R1, `lisp-archive` is cut from `main` at this plan's commit (M5 merged), not from the tag.**
  - The tag `lisp-freeze` (395fd0b6) has no `tools/port/`, and its `tools/simlib.py` / `tools/simgate/build.lisp` differ from HEAD (survey §0), so the tag alone cannot regenerate the key.
  - `git diff lisp-freeze lisp-archive -- duel engine tests` must be empty. The tag stays.
  - The cost if wrong: none found; the branch is a superset of the tag.
- **M6-R2, the key is backed up outside every worktree before anything else.**
  - `build/oracle` (with `frozen-dist`, wasm sha256 e35032a7…) is git-ignored, so one `git clean -fdx` loses it.
  - Task 1 tars it to `/media/8tsp/projects/ai-cl-game-next-oracle/oracle-<date>.tar` with a sha256 list, and tests whether `./build.sh duel` on `lisp-archive` reproduces `frozen-dist`'s wasm byte for byte.
  - If it does not, the backup is the only copy of the frozen page: two copies in separate directories, both hashes recorded in M6_NOTES §1.
  - The cost if wrong: about 1 GB of disk.
- **M6-R3, after M6 the key stays the port's parity reference, and Rust-vs-Rust baselines carry the user's changes.**
  - replay, draw, cvc against `cvc-tag*.txt`, page-log-check and stills against `frozen-dist` keep running with the rulings off. They prove nothing drifted.
  - A change the user asks for after the port is gated the way the Lisp's was, by Rust baselines:
    - `duel-tools cvc --write FILE` regenerates a reference (the old G2 `--cvc` regeneration), kept in `docs/bevy/ref/`;
    - `stills.py --base DIST` compares a Rust BASE dist with a Rust NEW dist byte for byte (the old looks gate);
    - `duel-tools repin-data` re-pins `rs/duel-data/data/manifest.json` after a hand edit. The JSON becomes the source once the extractor leaves `main`.
  - A parity row that a requested change moves is retired with one line in `docs/bevy/PARITY_RETIRED.md`: row, date, the change and its DEVLOG §. No tool reads that file; the gate commands name the rows they skip.
  - The cost if wrong: a list kept by hand; a tool can read it once a second row retires.
- **M6-R4, what moves into `rs/` (copies in Task 2, originals deleted in Task 9):**
  - `duel/web/*` (head.html, pwa.js, sw.js, manual.html, manifest, 4 icons) goes to `rs/duel-app/web/`, beside its index.html; `tools/port/build-web.sh` reads only that.
  - `duel/FONT-LICENSE-*.txt` (the OFL licences of the baked atlas) goes to `rs/duel-data/data/hud-font/`.
  - The test inputs read from the Lisp side become fixtures under each crate's `tests/fixtures/`:
    - Ichigo's and Kenpachi's CLOG tag lists (`ichigo_ki.rs:1396`, `ken_ki.rs:1428`);
    - `*clips-5*` (`duel-look/tests/art.rs:422`);
    - the lhud tag-form characters (`lhud.rs:129-247`);
    - the SDL gamepad enum and mapping string (`duel-sim/tests/pads.rs:8`).

    Each fixture's header names its frozen source and line.
  - `rs/spikes/m0a` leaves the workspace and the tree: M0a's record is M0A_SPEED.md.
  - The cost if wrong: after Task 9 the manual lives at `rs/duel-app/web/manual.html`; AGENTS.md says so.
- **M6-R5, `tests/` keeps only `tests/scripts/`.**
  - The JSON scripts plus `duel.py` and `duel-view.py`, their generators, are the page's test inputs. Every other file in `tests/` (the Lisp host tests, trials, `style-gates.py`, `shots/`, probes) leaves with the Lisp.
  - `stills.py` takes a copy of `looks_scenarios()` (Task 3).
  - The cost if wrong: `tests/` with one subdirectory; renaming it is churn for nothing.
- **M6-R6, the script flags become a committed table.**
  - `script-sweep.py` derives each script's `run.mjs` flags by scanning comments in docs, tools and tests (survey hazard 3), so rewriting a doc would change a run silently.
  - Task 3 writes `tools/port/script-flags.json` once from today's scan, for all 131 scripts, and proves it equal. `script-sweep.py` then reads only the table.
  - `gen.py` keeps its scan on `lisp-archive`.
  - The cost if wrong: a new script needs a table row (the sweep fails loudly without one).
- **M6-R7, a missing key fails loudly.**
  - Today 20 oracle-dependent tests print "skipped" and pass when `build/oracle` is absent (replay.rs:953-964, hashline.rs:505-512, cvc.rs:151-158, yamamoto.rs:1071 / 1115).
  - One helper, `duel_tools::oracle::dir() -> Option<PathBuf>`, used by every such test, decides:
    - `ORACLE=none` skips, saying so;
    - an unset `ORACLE` with no `build/oracle`, or a directory without `traces/`, panics with how to get the key (M6_NOTES §1).
  - `cvc.rs`'s test reads `docs/bevy/cvc-tag.txt`, which is committed, so it never skips.
  - The cost if wrong: a fresh clone's `cargo test` fails until the key is fetched; `ORACLE=none` is the documented way out.
- **M6-R8, what leaves `main` with the Lisp (Task 9):**
  - `build.sh`, `tools/build.lisp`, `pkgcheck.*`, `unit-forms.lisp`, `sp-cost-table.lisp`, `simgate.py`, `simlib.py`, `tools/simgate/`;
  - `aieval.py`, `matchup-eval.py`, `combo-trial.py`, `strategy-*.py`, `teach-*.py`, `mc-*.py`;
  - `setup-cloud-env.sh`, `vendor-*.sh`, `glyph-bake.py`, `sdf-bake.py`;
  - `tools/port/{oracle,extract,capture}/`, `cl-vectors.lisp`, `sim-bench.lisp`, `musl-hash.c`, `m0a-perf.py`;
  - `compile_flags.txt`, `vendor/`, `duel/`, `engine/`, `tests/` but `tests/scripts/`;
  - `skills/lisp-wasm-game` and its `.claude/skills` link.

  These stay:
  - `run.mjs`, `pose-solve.py`, `toon_check.py`;
  - `pwa-icons.py`, retargeted to `rs/duel-app/web/`;
  - `deploy-pages.sh`, retargeted to the Rust release dist;
  - `tools/port/{build-web.sh,check-deps.sh,replay-gate.sh,replay-wasm.mjs,page-smoke.sh,page-log-check.sh,stills.py,script-sweep.py}`.

  The name `tools/port/` stays.
  - The cost if wrong: a tool someone still needs is one `git show lisp-archive:<path>` away.
- **M6-R9, the docs stay whole; the Lisp-implementation ones get a header line.**
  - `docs/engine/*`, `DUEL_LISP_HUD.md`, `docs/guides/TUTORIAL.zh-TW.md` and DUEL_GAMEPLAY's Lisp sections (Build, Files, Time model, Entities, Kits, Test scripts, Pacing gate, Host tests) get one line under the title: "Lisp implementation record: the code is on the branch `lisp-archive`; the game is `rs/` (docs/bevy/BEVY_PORT.md)."
  - The design records stay as they are.
  - The cost if wrong: readers meet Lisp names in design docs; the header says where the code went.
- **M6-R10, the art viewer is a mode of the Rust page (`?view`), not a new crate.**
  - It ports the commands the motion-style skill reviews clips with, from tests/duel-view.lisp's header:
    - `1000000+1000*i+k`: the strip of clip i, clips sorted by name; k 0 gives 4 frames, k 1 gives 8, k 2 gives 8 from 33° off the front;
    - `900000+i`: clip i looping live;
    - `3000+d`: the turntable;
    - `4000`: the stage off / on;
    - `6000+i` / `6100+i`: the cameras on actor i;
    - `2000+k`: scenes 0, 1, 3, 4.
  - The sounds list (5000+i), the faces (6200+ / 6300+), the grip strips (7000+k), the proportions log (4005) and the weapons alone (4100+) stay on `lisp-archive`.
  - The viewer has no key. Its clip index list must equal the Lisp's sorted names (a test), and its strips are checked by eye on a sheet. It runs the existing `tests/scripts/duel-view-strips.json` unchanged.
  - The cost if wrong: a viewer command missed shows up in the next motion review, as a missing strip.
- **M6-R11, the user's phone check gates only Task 9's switch commit**, as BEVY_PORT's M6 row says. Every other task runs without waiting.
  - If every other task is done and the check is still open, the lead asks the user once, and holds Task 9.
  - The cost if wrong: a few hours with a finished branch unmerged.
- **M6-R12, the phone early end is the switch's entry condition (the M5 final review's I3).**
  - `run.mjs` gains the guard: at a `--fixed-dt` run's end it compares the page's `_raf_frames()` with `_frames_done()` and exits 3 with `stall: N rAF frames, M frames done`. A page without the exports is not checked.
  - `script-sweep.py` reruns a stalled script once, alone, and reports it as STALL apart from FAIL.
  - The cause is hunted for 4 hours at most. If it is found and it is in Rust, it is fixed. Otherwise it is written up with the guard's evidence.
  - The cost if wrong: a real Rust stall hidden as STALL. The STALL count is quoted in every gate report, so it stays visible.
- **M6-R13, performance is one time-boxed task (6 hours):**
  - wasm32's 2-4 % against native (M4a §8.2);
  - Task 10's 3-6 % on the K / I / H pairings, the pacing port the suspect (M5_NOTES §11.1).

  It profiles with the feature-gated probes. A fix that keeps every gate is taken; else the numbers are written up.
  - The cost if wrong: a few percent left; the 3× gate holds by a wide margin (5.8-9.2×).
- **M6-R14, the tidiness lists: one batch of named items, the rest to a backlog file.**
  - The items done (Task 7):
    - the masher's tables into `Knobs`;
    - the fifth pad (index 4);
    - the final review's M1 (`probe_update` where the Lisp errors), M2 (debug handlers' `expect` panics become `Match.halt` with the Lisp's texts), M5 (the three `halt` names) and M6 (one generic outside-the-snapshot cell);
    - Task 11's two minors;
    - `SlowDraw.now`.
  - Every other carried minor of M5_NOTES §11.3's tidiness rows becomes one line in `docs/bevy/BACKLOG.md` with its source.
  - The cost if wrong: a backlog the user never asked for, but it replaces a dozen scattered lists.
- **M6-R15, the user's DIVERGENCES §1 rulings are a floating task (Task 11), run when the answers come.**
  - Each ruled row goes behind `Match.rulings` with a test, as the first ruling did (9ba4d278, 「卍解後就清除」).
  - A row ruled "keep the Lisp's" gets only its DIVERGENCES line.
  - The cost if wrong: none; nothing waits on it.

## Review Focus

1. **A fresh clone with no key:** `cargo test` should say how to get the key, not pass and not die cryptically. Task 3 gets a test with `ORACLE` set to an empty directory (it panics with the message) and one with `ORACLE=none` (it skips).
2. **An installed PWA after the move:** the rebuilt dist must list the same files as M5's and change sw.js's `VERSION`, or phones keep the old page. Task 2 checks that `rs-m6`'s file list equals `rs-m5-release`'s and that sw.js's precache list names every file.
3. **The script flags after the docs rewrite:** Task 8 rewrites the comments the old scan read. Task 3 proves the table equal to the scan before Task 8 starts; Task 8's gate run shows the sweep unchanged.
4. **A requested change after the port:** a cvc reference written by `--write` must pass its own `--check`, and `stills.py --base` of a dist against itself must be byte-identical. Task 3 tests both.
5. **The viewer's clip numbering:** a strip command must show the clip the Lisp's number named. Task 5 tests the index list against the frozen sorted names.

---

## Lanes

```
A: T1 (preserve) ─────────────────────────────────────────────┐
B: T2 (rs stands alone) → T5 (viewer) ─────────┐               │
C: T3 (gates, baselines) → T4 (early end) ─────┼→ T8 (docs, skills) → T9 (switch) → T10 (close)
D: T6 (performance) → T7 (tidiness) ───────────┘
T11 (the user's rulings): whenever the answers arrive, its own worktree
```

- **Lane C before T4:** T3 and T4 both edit `script-sweep.py` and `run.mjs`.
- **Lane D:** T6 and T7 both touch `duel-sim`'s hot files.
- **T8 waits for T2, T3 and T5**, whose paths and commands it documents.
- **T9 waits for every task, the phone check (M6-R11) and T4's entry condition.**

### Task 1: Preserve the Lisp and the key

**Files:**
- Create: branch `lisp-archive` (local only);
- Create: `/media/8tsp/projects/ai-cl-game-next-oracle/` (backup);
- Create: `docs/bevy/M6_NOTES.md` §1.

- [ ] **Step 1:** `git branch lisp-archive <this plan's commit>`. `git diff lisp-freeze lisp-archive -- duel engine tests` → empty.
- [ ] **Step 2:** Back up the key:
  - `tar -cf` `build/oracle` (dereferenced, with `frozen-dist`) into the backup directory;
  - `sha256sum` of the tar, and of `frozen-dist/index.wasm` (expect e35032a7…).
- [ ] **Step 3:** In a worktree of `lisp-archive`, `./build.sh duel`, then compare `dist/duel/index.wasm`'s sha256 with `frozen-dist`'s.
  - Equal: the frozen page is reproducible.
  - Not equal: a second copy of `frozen-dist` goes into another directory, both hashes recorded (M6-R2).
- [ ] **Step 4:** Regeneration proof: in that worktree, run `python3 tools/port/oracle/gen.py sim --check` (and `replay --check` if it finishes in under an hour) against the backed-up key. Expect every line equal.
- [ ] **Step 5:** M6_NOTES §1 "The answer key after M6":
  - where the backups are, with their hashes;
  - how to regenerate the key (the worktree command, ECL and emsdk paths, `ORACLE_OUT`, `ORACLE=<that>/build/oracle`);
  - how to restore the backup.
- [ ] **Step 6:** Commit M6_NOTES on `bevy-m6-t1`, with the measured hashes in the subject.

### Task 2: `rs/` stands alone

**Files:**
- Create:
  - `rs/duel-app/web/{head.html,pwa.js,sw.js,manual.html,manifest.webmanifest,icon-192.png,icon-512.png,icon-maskable-512.png,apple-touch-icon.png}` (copies);
  - `rs/duel-data/data/hud-font/FONT-LICENSE-*.txt` (copies);
  - `rs/duel-sim/tests/fixtures/{ichigo-clog-tags.txt,ken-clog-tags.txt,sdl-gamepad.txt}`;
  - `rs/duel-look/tests/fixtures/{clips-5.txt,lhud-chars.txt}`;
  - `tools/port/lispless-check.sh`.
- Modify:
  - `tools/port/build-web.sh:12-35`;
  - `rs/duel-sim/src/cpu/ichigo_ki.rs:1396`, `ken_ki.rs:1428`;
  - `rs/duel-look/tests/{art.rs:422,lhud.rs:129-247}`;
  - `rs/duel-sim/tests/pads.rs:8`;
  - `rs/Cargo.toml` (members);
  - `tools/pwa-icons.py:70`.
- Delete: `rs/spikes/m0a/`.

**Interfaces:**
- Produces:
  - `tools/port/lispless-check.sh DIST_NAME`: makes a temp worktree of HEAD, deletes M6-R8's list, runs the workspace tests (with `ORACLE`), clippy, `build-web.sh duel-app DIST_NAME release`, `page-smoke.sh` and `page-log-check.sh`, then removes the worktree. Exit 0 = the Lisp-less tree passes. Task 9's entry gate.
  - `rs/duel-app/web/` is the page's only source.

- [ ] **Step 1:** Write `lispless-check.sh` and run it on HEAD. Expect FAIL: the compile errors of `ichigo_ki.rs` / `ken_ki.rs` / `art.rs`, and build-web finding no `duel/web`. Keep the log.
- [ ] **Step 2:** Copy the page files and the licences. Point `build-web.sh` and `pwa-icons.py` at `rs/duel-app/web/`; drop the emsdk `wasm-opt` fallback if it reads `vendor/`.
- [ ] **Step 3:** Write the fixtures. Each one is generated by a one-off command quoted in its header, from the frozen file and line, and the tests read them by `include_str!` from `tests/fixtures/`.
- [ ] **Step 4:** Take `spikes/m0a` out of the workspace and the tree.
- [ ] **Step 5:** Run `lispless-check.sh rs-m6`. Expect exit 0, with the gate numbers of Global Constraints. Then compare the file list of `dist/rs-m6` with `dist/rs-m5-release` (Review Focus 2): same names; sw.js's precache list names every file and its `VERSION` differs.
- [ ] **Step 6:** Run every gate on the normal tree, then commit.

### Task 3: The gates after the switch: a loud key, frozen flags, Rust baselines

**Files:**
- Create:
  - `rs/duel-tools/src/oracle.rs`;
  - `tools/port/script-flags.json`;
  - `docs/bevy/ref/README.md`;
  - `docs/bevy/PARITY_RETIRED.md` (header only).
- Modify:
  - `rs/duel-tools/src/{main.rs,cvc.rs,replay.rs:953-964}`, `rs/duel-sim/src/hashline.rs:505-512`, `rs/duel-sim/tests/yamamoto.rs:1071,1115`;
  - `tools/port/{script-sweep.py,stills.py,page-smoke.sh}`;
  - `tools/run.mjs` (default `--max-heap`);
  - `tools/deploy-pages.sh:6,19`.

**Interfaces:**
- Produces:
  - `duel_tools::oracle::dir() -> Option<PathBuf>` (M6-R7). `duel-sim`'s tests that cannot depend on `duel-tools` get the same logic as `duel_sim::oracle_dir()` behind `#[cfg(test)]`, both reading `ORACLE` the same way.
  - `duel-tools cvc [--pairs P] --write FILE`: writes the lines `--check` compares.
  - `duel-tools repin-data [DIR]`: rewrites `manifest.json`'s counts and `float_checksum` from the data. `check-data` passes after it.
  - `stills.py --base DIST`: Rust BASE against Rust NEW, byte for byte, with the stills table as today. `--lisp` stays the default for the parity sheet.
  - `script-sweep.py` reads `tools/port/script-flags.json` only: `{"<script>.json": {"secs": n, "fixed_dt": x, "size": "WxH", "mobile": bool, "dpr": n}}`.

- [ ] **Step 1: Failing tests first:**
  - `oracle_dir_none_skips` and `oracle_dir_empty_panics_with_help` (Review Focus 1);
  - `cvc_write_then_check_passes` (Review Focus 4; seed 7, pairs `ii`);
  - `repin_data_round_trips` (repin a copy of the data with one float changed, then `check-data` on it passes, and on the original still passes);
  - a Python self-check in `stills.py` (`--selftest`: `--base` of a 2-still scene against the same dist gives byte-identical stills).

  Run them. Expect FAIL (functions missing).
- [ ] **Step 2:** Implement `oracle::dir()` and route all 20 silent skips through it. Implement `cvc --write`, `repin-data` and `stills.py --base`. `stills.py` takes `looks_scenarios()` as a copy (M6-R5), with its source line in a comment.
- [ ] **Step 3:** Write `script-flags.json` from the current scan with a one-off script. Then add `script-sweep.py --selftest-flags`, which prints a diff between the table and a fresh scan; expect an empty diff for all 131 scripts. Switch `script-sweep.py` to the table only. A script with no row is a FAIL, "no flags row".
- [ ] **Step 4:**
  - `run.mjs`'s default `--max-heap` becomes 116.6, the Rust page's gate (the Lisp page's 110 is gone);
  - `page-smoke.sh`'s default dist becomes `dist/rs-m6`;
  - `deploy-pages.sh` publishes the Rust release dist (`dist/rs-release`, built by `build-web.sh duel-app rs-release release`). Check it with `bash -n` and the guard's message only. **Never run it.**
- [ ] **Step 5:** Write `docs/bevy/ref/README.md` (the Rust-vs-Rust procedure, M6-R3) and `PARITY_RETIRED.md`'s header.
- [ ] **Step 6:** Run the tests (expect PASS), every gate, and the sweep from the table. Expect the same counts as before. Then commit.

### Task 4: The phone early end (the switch's entry condition)

**Files:**
- Modify: `tools/run.mjs`, `tools/port/script-sweep.py`.
- Modify if the cause is in Rust: `rs/duel-app/…`.
- Modify: DIVERGENCES §2 (the open row), M6_NOTES §4.

- [ ] **Step 1:** Check that the Rust page exports `_raf_frames()` and `_frames_done()` (or the equivalents its bridge has). If not, add them in `rs/duel-app/src/bridge.rs` as counters with no effect on the sim.
- [ ] **Step 2:** Add the guard to `run.mjs` (M6-R12; exit 3, `stall: …`). Prove it on a forced stall: a page query that stops calling `frame` after N rAFs, behind a test-only query, e.g. `?stall=600`. Expect exit 3. A normal run exits 0.
- [ ] **Step 3:** `script-sweep.py`: on exit 3, rerun the script alone once; report STALL (rerun passed) or FAIL. Check it with `--selftest`.
- [ ] **Step 4:** Hunt for the cause (4 hours at most):
  - the sweep at `--jobs 8` with the guard on;
  - winit's Occluded under phone emulation;
  - the rAF delivery.

  Write what was found to M6_NOTES §4. If the cause is fixed, the DIVERGENCES row closes; if not, it stays open with the guard's numbers.
- [ ] **Step 5:** Entry condition for Task 9: the sweep's 111 stable scripts give 0 FAIL at `--jobs 8`, with the STALL count reported. Run every gate, then commit.

### Task 5: The art viewer (`?view`)

**Files:**
- Create: `rs/duel-app/src/view.rs`; `rs/duel-look/src/view.rs` (the pure parts: the clip index, the strip frames, the camera poses).
- Modify: `rs/duel-app/src/{main.rs,bridge.rs}` (the `?view` mode and its debug commands).
- Test: `rs/duel-look/tests/view.rs`.

**Interfaces:**
- Produces:
  - `duel_look::view::clip_index(data: &Data) -> Vec<&str>`: every clip name, sorted as the Lisp sorts them (`string<`);
  - `duel_look::view::strip_frames(clip, k: u8) -> SmallVec<[u32; 8]>`. For DEFSTRIKE clips: 0, S, S+A, end. Otherwise: 0, 1/3, 2/3, end. Both for `:sh-` clips. k 1 and k 2 give 8 frames.

- [ ] **Step 1: Failing tests:**
  - `clip_index_matches_lisp`: the list equals the fixture `rs/duel-look/tests/fixtures/view-clips.txt`, generated from the frozen `duel-view.lisp` image's sorted clip names (header: the command);
  - `strip_frames_defstrike` and `strip_frames_plain` (Review Focus 5).

  Expect FAIL.
- [ ] **Step 2:** Implement the pure parts, then the page mode with the M6-R10 commands. The viewer allocates nothing per frame.
- [ ] **Step 3:** Run `tests/scripts/duel-view-strips.json` and `duel-view-looks.json` on `dist/rs-m6?view` under `run.mjs`. Put them on one sheet beside the frozen viewer's stills, if `build/oracle` has them (else build `dist/duelview` once in Task 1's `lisp-archive` worktree, read-only). This is for the lead's eyes; no SSIM gate.
- [ ] **Step 4:** Tests and every gate (the viewer is off without `?view`; page-smoke unchanged), then commit.

### Task 6: Performance (time box 6 hours)

**Files:** `rs/duel-sim/…` (only where a profile points), M6_NOTES §6.

- [ ] **Step 1:** Run `replay --bench` on the cvc rows at Task 10's parent (5c41bac8) and at HEAD, native and wasm32 (`replay-wasm.mjs`), three runs each, to reproduce M5_NOTES §11.1's table.
- [ ] **Step 2:** Profile with the feature-gated probes (`duel-look/frame-timing`, `duel-tools/frame-timing`) and `perf` natively. Name the top three costs of the 3-6 % and of wasm32's gap.
- [ ] **Step 3:** For each candidate fix: every gate stays green, 0 allocations hold, and the bench shows a gain beyond the run-to-run spread. Take it, or write up why not.
- [ ] **Step 4:** M6_NOTES §6 (the table, what was found, what was taken). Commit.

### Task 7: The tidiness batch

**Files:** as each item needs (M6-R14's list). Create: `docs/bevy/BACKLOG.md`.

- [ ] **Step 1:** For each named item with a behaviour change (the fifth pad; M1; M2), write its test first and see it fail:
  - `fifth_pad_after_unplug` (pads);
  - `probe_update_without_brain_halts` (the Lisp errors in the step, so `Match.halt` gets the Lisp's text);
  - each M2 site's halt text.
- [ ] **Step 2:** Make them pass. Do the pure refactors (masher tables into `Knobs`, the `halt` names, one generic outside-snapshot cell, `SlowDraw.now`, Task 11's minors) with the gates as their test.
- [ ] **Step 3:** Write `BACKLOG.md`: one line per remaining minor from M5_NOTES §11.3's tidiness rows and the final review's deferred list, each with its source.
- [ ] **Step 4:** Every gate, then commit.

### Task 8: The docs and skills point at `rs/`

**Files:**
- Modify: `AGENTS.md`, `README.md`, `docs/README.md`.
- Modify: `skills/{sim-balance-gates,procedural-ink-style,game-dev-workflow,duel-character,duel-character-rework,duel-move-modules,duel-motion-style,duel-character-cpu}/{SKILL.md,reference.md}`.
- Modify: the M6-R9 header lines.

**Interfaces:**
- Consumes:
  - Task 2's `rs/duel-app/web/` and `lispless-check.sh`;
  - Task 3's `cvc --write`, `repin-data`, `stills.py --base`, `docs/bevy/ref/`, `PARITY_RETIRED.md` and `script-flags.json`;
  - Task 5's `?view` commands.

- [ ] **Step 1: AGENTS.md.**
  - Keep every standing rule and every quote of the user's words verbatim.
  - Rewrite the implementation sections:
    - "What this is";
    - the repo map;
    - "Build and run";
    - "Tests and gates";
    - the architecture screen;
    - the docs map;
    - "Skills and tools";
    - "Gotchas".
  - Map each rule's commands to the Rust ones:
    - "Rebuild what the user runs" → `build-web.sh`;
    - G2 `--cvc` → `duel-tools cvc --check`;
    - the looks gate → `stills.py --base`;
    - host tests → `cargo test`;
    - the 0 B probe → the allocation tests;
    - `Module._debug_cmd` → the page bridge;
    - graphify's input → `rs/` + docs.
  - The accepted-exceptions paragraph stays as history under a line saying the balance gates left with the Lisp (the user's 「以後不用跑平衡測試」 already retired them).
- [ ] **Step 2: README.md (zh-TW).** Build requirements become Rust, Node and Chrome; drop the ECL sections; folders as after Task 9; the game's own sections unchanged.
- [ ] **Step 3: docs/README.md.** Add the Bevy rows (M5_NOTES, M6_NOTES, the M5 / M6 plans, BACKLOG, PARITY_RETIRED, ref/), and mark the engine / Lisp-HUD rows "lisp-archive".
- [ ] **Step 4: Skills.**
  - In each skill, replace the Lisp commands and paths with the Rust ones, from survey §5. The design method stays.
  - Authoring forms (`defkit`, `defmove`, `defstrike`, `define-debug-range`) point at the Rust kit modules, the `duel-data` JSON with `repin-data`, and `debug::ranges`.
  - `skills/lisp-wasm-game` is untouched here (it leaves in Task 9).
  - No skill may name a path M6-R8 deletes (a grep check in the report).
- [ ] **Step 5:** `script-sweep.py --selftest-flags` still shows the table unchanged (Review Focus 3). Then the sweep and every gate. Commit.

### Task 9: The switch

**Entry gate (all true, quoted in the commit):**
- the user's phone check is done (M6-R11);
- Task 4's sweep shows 0 FAIL;
- Task 1's backup exists, with its hashes checked again;
- `lispless-check.sh rs-m6` exits 0 on `bevy-m6`'s tip.

- [ ] **Step 1:** In a worktree of `bevy-m6`, `git rm -r` M6-R8's list, including `skills/lisp-wasm-game` and `.claude/skills/lisp-wasm-game`. `tests/scripts/` stays.
- [ ] **Step 2:** Clean the leftovers:
  - `grep -rn 'duel/\|engine/\|vendor/\|build\.sh\|ECL' AGENTS.md README.md skills tools rs/*/src rs/*/tests`. Every hit is a comment naming the frozen source (`// port: duel/lisp/…`, kept: the Lisp is one `git show lisp-archive:` away) or a fix.
  - `.gitignore` and the root files per survey §6.
- [ ] **Step 3:** Every gate on the switched tree:
  - tests;
  - clippy ×3;
  - replay ×6;
  - cvc;
  - draw;
  - `build-web.sh duel-app rs-m6 release`;
  - page-smoke;
  - page-log-check;
  - stills `--twice`;
  - the sweep;
  - `ORACLE=none cargo test` (skips, says so).

  Expect M5's numbers plus Tasks 2-7's new tests.
- [ ] **Step 4:** Commit: `Bevy port M6: the switch-over: duel/, engine/, vendor/ and the Lisp tests and tools leave main (on lisp-archive)`, with the gate numbers.

### Task 10: Close

- [ ] **Step 1:**
  - M6_NOTES §10: the numbers, the gates, the carries checked off, the release dist's sha256 list.
  - BEVY_PORT §7: the M6 row closes, and a short "After the port" section with M6-R3's procedure.
  - DIVERGENCES: the closed rows.
  - docs/README.md.
- [ ] **Step 2 (the lead):**
  - the DEVLOG §;
  - merge `bevy-m6` into `main`; push `main` and `lisp-archive`;
  - playtest v9 at the same Artifact URL (the release dist, from a scratchpad copy, every file's hash compared);
  - graphify retargeted to `rs/` and rebuilt;
  - the memory;
  - the report to the user. Deploying still waits for the user's word.

### Task 11 (floating): the user's DIVERGENCES §1 rulings

- [ ] For each ruled row:
  - a test with the ruling on and off: off equals the key, on gives the ruled behaviour;
  - the code behind `Match.rulings`;
  - the DIVERGENCES line with the user's words.

  A row ruled "keep the Lisp's" gets only its line. Every gate (the rulings are off for every key check), then commit. The lead writes the DEVLOG §, and updates the manual if players see the change.
