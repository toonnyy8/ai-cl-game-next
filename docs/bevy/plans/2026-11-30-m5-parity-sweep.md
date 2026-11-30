# M5 Parity sweep (PRACTICE, the masher, every debug command, the phone, performance, the `unported!` scaffolding out) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** After M5 the Rust page does everything the frozen page does:
- PRACTICE plays, with its dummy, its options and its pause rows.
- The masher (debug 81030-81033) plays.
- Every debug command the frozen registry claims has a Rust handler. An unclaimed one does nothing, as in the Lisp.
- Every `tests/scripts/duel-*.json` the frozen page runs gives the same combat log, hash and LOG-MSG streams on the Rust page, the phone scripts included.
- The dynamic render scale of a phone is ported.
- The `unported!` macro and its guards are gone.

M5 closes with every gate of BEVY_PORT §6, the numbers of §6.4, playtest v8 and the user's phone check. The §1 Lisp bugs then go to the user for rulings, before M6.

**Architecture:**
- **BEVY_PORT §7's M5 row** ("practice, every debug command the scripts use, the manual, the phone, performance targets"), plus the carries of M4B_NOTES §11.3 "Carried to M5".
- **Surveys** (2026-11-30, the lead's; facts, not decisions):
  - `m5-survey-practice.md`: PRACTICE is ~345 Lisp lines (practice.lisp, control.lisp 198-269, flow.lisp, debug.lisp, hisagi.lisp 1435-1444). The masher is 88.
  - `m5-survey-sweep.md`: the debug commands the scripts send that Rust lacks, the phone, the manual, the ten carries, performance, DIVERGENCES.
  - Both are summarised into "Rulings" below; a task brief quotes what it needs.
- **Three facts from the frozen source settle the design:**
  - **An unclaimed debug int does nothing.** `debug-command` (debug.lisp 474) logs `debug cmd N` and calls `debug-dispatch`, and a number no `define-debug-range` claims runs no form. In Rust, `_ => unported!` (debug.rs 103) stops the page instead, and real scripts hit it (2108, 2109, 36008…).
  - **A Lisp error inside a debug handler stops the page.** `%frame` (engine/lisp/app.lisp 121) wraps `run-frame`, which runs the queued debug commands first. Its `handler-case` calls `show-fatal "game-frame"` and the main loop ends. A Rust debug handler where the Lisp signals an error therefore halts the page with the fatal overlay. Nothing inside a sim step needs a guard.
  - **The rollouts run PRACTICE's step.** `sim-step-lean` (sim-state.lisp 42) calls `sim-systems`, whose `match-system` calls `practice-step` in PRACTICE. `*practice*` is a global the snapshot does not save, so a rollout's write to `po-aw-done` stays in the live match. The Rust port keeps that (M5-R3).
- **Where the code goes:**
  - **`duel-sim`:**
    - `practice.rs` (practice.lisp, its flow parts, the dummy);
    - `control.rs` (the dummy rules of control.lisp 198-269);
    - `cpu/masher.rs`;
    - `debug/` (debug.rs becomes a module: `ranges.rs` with the registry table, and the handlers by family).
  - **`duel-look`:** the look-side debug handlers (overlays, lens, knobs), the pause panel's 14 rows.
  - **`duel-app`:** the page carries (render-scale ladder, key order, stamps, pads), the MODE refusal out.
- **Lanes.** Four at once in separate worktrees, as M4b ran. The graph and the file ownership per lane are in "Lanes" below. The lead merges; each lane's merged gate is named in its task.

**Tech Stack:** Rust 1.99 (edition 2024), Bevy =0.20.1 (`duel-app` only), `libm` =0.2.16. Host ECL 24.5.10, gcc -m32 and Python 3 for the
Task 1 recorder. Node + headless Chrome (`tools/run.mjs`) for the page checks. `llvm-tools` (rustup) for coverage.

**Spec:** `docs/bevy/BEVY_PORT.md` (§2 goals: PRACTICE and "the debug commands the tests use" are in scope; §3; §6 every gate; §6.4
performance; §7 the M5 row). Also read:
- `docs/bevy/M4B_NOTES.md` §10 (every `unported!` site and what reaches it), §11.1 (the numbers to beat or explain), §11.3 (the carries);
- `docs/bevy/DIVERGENCES.md` §2 (the PRACTICE refusal, `*auto-render-scale*`, the 14 sites: rows M5 closes);
- `docs/bevy/plans/2026-11-30-m4b-yamamoto.md` (the shape this plan follows);
- `docs/duel/DUEL_GAMEPLAY.md` "Debug commands" (every range; PRACTICE 2800-2815, masher 81030-81033);
- the lead's surveys in `docs/bevy/plans/2026-11-30-m5-surveys/` (`m5-survey-practice.md`, `m5-survey-sweep.md`).

## Global Constraints

- **Freeze.** Lisp is frozen at tag `lisp-freeze` (395fd0b6). Never edit `duel/`, `engine/`, `tests/` or `tools/simgate/stubs.c`.
  Reading them, or loading them into a scratch image under `build/`, is fine.
- **No redesign, no look changes.** A Lisp bug is ported as a bug and listed in `docs/bevy/DIVERGENCES.md` §1. A drift is fixed in Rust,
  never in the key. The user's rulings stay behind `Match.rulings` (off for every key check, `Rulings::ALL` on the page).
- **The old key does not move.** The 103 traces, `cvc-tag.txt` (88), `cvc-tag-h.txt` (193), `cvc-tag-y.txt` (224), the 131 draw scenes
  and the 83 looks stills keep their pinned hashes (`docs/bevy/oracle-index.json`). New key files go beside them.
- **Crates.** `duel-sim` has no Bevy and `#![forbid(unsafe_code)]`; `duel-look` depends on `duel-sim` / `duel-data` only, the same forbid;
  `duel-app` is the only crate with Bevy. No new dependency; one needs a line of reason in the task report.
- **Data, never retyped.** A missing table (the debug registry, `*masher-buttons*` if absent, the practice levels) goes into
  `tools/port/extract/extract.lisp`, then a re-extraction and a new checksum pin. Code is ported by hand and names its Lisp source
  (`// port: duel/lisp/practice.lisp PRACTICE-STEP`).
- **Floats** (M1's rules): bare literals single-float, doubles only from `d0` / `(float x 1d0)` / double data / `pi`; CL contagion;
  transcendentals through `libm`; no `mul_add`; CL helpers in `duel_sim::cl`.
- **Determinism.** Sim draws only from the sim stream, looks only from the cosmetic stream; native and wasm32 bit for bit.
- **Tolerances against the key.** Sim byte-identical; draw arrays / PCM `|a − b| ≤ 1e-5 · max(1, |b|)`, integers exact; a scene needing
  the tolerance is written up.
- **Hot path.** 0 heap allocations per battle step with both CPUs on (PRACTICE's step included) and per rendered frame (the 14 pause rows
  included: no `String` per frame).
- **The gates stay green after every task** (M4b's close; each commit message quotes the ones it ran):
  - `tools/port/replay-gate.sh`: 79 OK, also `--snap` and `--wasm`; `--live`: 87 OK, also `--snap` and `--wasm --live`;
  - `duel-tools cvc --check`: 88 / 193 / 224 lines;
  - `ORACLE=… cargo test --release --workspace`: 475 passed, 0 failed, 3 ignored (+ the new);
  - `duel-tools draw --check --exact`: 128 of 131 (the three KESSA C scenes within the tolerance);
  - page checks: `page-smoke.sh` 15/15 (heap gate 116.6 MB), `page-log-check.sh` rows 1-16, `stills.py --twice` byte-identical;
  - `cargo clippy --workspace --all-targets`: 0 warnings, also `--release` and the four crates on wasm32.
- **Answer key path.** `ORACLE` = `/media/8tsp/projects/ai-cl-game-next-bevy/build/oracle`.
- **Repo rules.**
  - Bounded waits only; never `pkill` / `pgrep` of any form (wait on a PID).
  - Subagents never push, merge, deploy or publish, and never edit the DEVLOG or the manual.
  - Never commit `build/`, `rs/target/`, `tests/shots/`, `dist/`, `*.profraw`.
  - Commit subjects start with `Bevy port M5:`.
  - Ignore hook lines that say CONTEXT WARNING.

## Rulings made while planning (the lead's; each with its cost if wrong)

- **M5-R1, the debug registry is ported as data.**
  - `extract.lisp` writes the frozen registry (every `define-debug-range`'s low and high, after load) to `debug-ranges.json`.
  - `duel-sim`'s `debug::ranges::RANGES` holds one row per range: low, high, handler. The narrowest range wins, as `debug-dispatch` /
    engine/lisp/debug-ranges.lisp do.
  - A test asserts that the Rust table's ranges plus the look side's equal the extracted registry, row for row.
  - An unclaimed int only logs `debug cmd N`, which Rust already prints as the Lisp does.
  - This test replaces the net `_ => unported!` gave.
  - The cost if wrong: a range missing from the table fails the test, not a page.
- **M5-R2, every range the registry claims gets its Lisp behaviour.** That covers the ranges the scripts send (the survey's §1b) and the
  ones no script sends (2104, 2110-2199, 2120-2123, 2328-2329, 2390-2391, 2400, 2514-2519, 2520-2599, 2600-2699, 2829-2833, 22000,
  23000, 71000-71004, 74100-74999, 81030-81033).
  - An exception is allowed only with a DIVERGENCES §2 row and the lead's yes at review.
  - The cost if wrong: dev-only commands ported for nothing, a few hundred lines.
- **M5-R3, PRACTICE's options live outside the snapshot, as in the Lisp.**
  - `PracticeOpts` sits on `Match` but out of `snapshot` / `restore`, so a rollout's write to `aw_done` stays.
  - It is a Lisp bug kept: a DIVERGENCES §1 row, "for the user to rule on".
  - Task 1 keys a trace that exercises it (Review Focus 1).
  - The cost if wrong: if the frozen page never shows the leak, the row is moot; the trace says which.
- **M5-R4, the `unported!` end state.**
  - The macro, `Match.unported`, `Scene.unported`, `Search.cut`, replay's exit 3 / `check_unported`, the hook table's `stub` column and
    every `.unported` guard go (Task 9).
  - Each of M4B_NOTES §10.4's 14 sites becomes its Lisp behaviour:
    - (a) **a Lisp error in a debug handler:** `Match.halt: Option<&'static str>`, set only by a debug handler between steps. The page
      draws the fatal overlay with `game-frame: …` and stops, as `show-fatal` does. That covers 2393 without fighters, 2311 / 2510-2512
      without P1, a gate on a bad slot, and 87470-87479 out of form.
    - (b) **a Lisp computation:** ported with a host test. That covers float damage under a float Reishi (`cl::Num`, DIVERGENCES §1's
      trial row) and IKS integer weights.
    - (c) **a look data guard:** a load check, plus `unreachable!` naming it (M4b Task 10's method).
    - (d) **an unclaimed int:** silent (R1).
  - No guard runs inside a step.
  - The cost if wrong: a Lisp error in a step (none known) would panic instead of halting. The coverage run (Task 11) lists any `halt`
    site a scene reaches.
- **M5-R5, the frozen page's script logs are key artifacts.**
  - Task 1 runs every `tests/scripts/duel-*.json` the frozen dist runs, with each script's own flags from its header comment (the phone
    ones `--mobile --size 390x844`). It runs each twice, and keeps the stable ones in `build/oracle/pages/<script>.log`: the LOG-MSG,
    combat and hash streams, pinned in oracle-index.json.
  - A script whose frozen logs differ between the two runs is listed with its reason and left out.
  - `tools/port/script-sweep.py` runs the Rust page only and compares stream by stream, not interleaving (DIVERGENCES §4).
  - The cost if wrong: a noisy script excluded hides a gap; the list is in M5_NOTES for review.
- **M5-R6, the art viewer and the VFX viewer are not ported in M5.** These are `dist/duelview` (`tests/duel-view.lisp`, the `duel-view*.json`
  scripts, debug 1000000+) and `dist/duelvfx`, dev tools beside the game. The motion-style skill reviews clips through them, so **M6
  needs a replacement before `duel/` leaves `main`**: a `duel-tools` strip renderer or a Rust viewer page. That goes in BEVY_PORT §7's M6
  row and the close's carries.
  - The cost if wrong: the clip-review workflow breaks at switch-over unless M6 plans it; the row makes that visible.
- **M5-R7, `*auto-render-scale*` is ported, on the Lisp's own signal.**
  - The signal is r_timing (engine/c/render.c 393-433): wall-clock frame dt between END-FRAMEs, 1 s windows, a step down over 1.25 ×
    budget (18 ms), up after 3 windows under budget, backoff 10-120 s; levels 0.1 resolution steps down to 0.7, then pixel lights 3, then 1.
  - On the page it is `performance.now()` per rendered frame, on when the pointer is coarse (onehand.lisp 160), as in the Lisp.
  - The `perf:` line's constant fields (render-scale, pixel-lights, draws, tris) report real values.
  - The cost if wrong: a phone that drops resolution where the frozen page did not, which the user's phone check sees.
- **M5-R8, performance work measures first.**
  - Task 8 splits Yamamoto's Bankai frame (55-72 ms SwiftShader) into the game's draw-list build (native, timed) and the rest
    (Bevy / GPU).
  - Only the game's own code is fixed. Bevy's cost is reported and accepted (BEVY_PORT §1).
  - The wasm32 2-4 % against M3b is time-boxed to one experiment (direct dispatch for the hottest hook) and reported either way: the 3×
    gate holds.
  - The cost if wrong: an unfound game-code cost ships; the phone check judges.
- **M5-R9, the manual stays as it is.** build-web.sh copies `duel/web/manual.html` unchanged (sha256 504139a7…). Once PRACTICE plays,
  every line in it is true of the Rust page. The close re-reads it against the page.
- **M5-R10, lanes own files.**
  - A lane edits only its files ("Lanes").
  - `debug/mod.rs`, `flow.rs`, `state.rs`, `M5_NOTES.md` and PORTED.md are shared. Each lane adds its own function, row or section, and
    nothing else there.
  - Task 4 owns the dispatch table. A handler merged before Task 4 is moved into the table by Task 4; one merged after adds its row.
  - The cost if wrong: a merge conflict the lead resolves.
- **M5-R11, notes go in `docs/bevy/M5_NOTES.md`**, one § per task, as M4B_NOTES.

## Review Focus

1. **PRACTICE under the CPU's rollouts.**
   - The setup: dummy = CPU (2832), P1's AWAKEN row at a DRIVE level before he has awakened (`aw_done` false), refill on, both CPUs
     running full-sim jobs.
   - Expected: the frozen leak (M5-R3): a rollout that awakens P1 sets `aw_done` in the live match. The hash lines match the key.
   - Test: Task 1's `practice-rollout` trace, `replay-gate.sh --live` and `--live --snap` (Task 2), and `practice_opts_outlive_a_rollout`
     (Task 2): the options before and after a snapshot / rollout / restore, as in the Lisp.
2. **The dummy against every class and wave.**
   - GUARD ALL's cancel presses against NS / AS / SA / NA of each kit, Ichigo's wave hazards (the `:threat` hook's first caller), COUNTER
     J1 after hit and block.
   - Expected: the frozen presses frame for frame.
   - Test: Task 1's practice-cancel traces (the six pairs of `duel-practice-cancel.json` as sim traces), and the 41 dummy checks of
     duel-control-test.lisp 266-342.
3. **A K.O. and a reset in PRACTICE.**
   - A K.O. (both rows restored, `reset-round`, no RESULTS), RESET POSITION mid-cinematic (`abort-cine`), each with hazards alive.
   - Expected: the frozen state and logs ("duel practice K.O. -> reset", "duel practice reset").
   - Test: `duel-practice.json` in the sweep, and `practice_ko_resets` (Task 2).
4. **Debug commands mid-match and on the title.**
   - Every claimed range sent on the title, in a fight, during a cinematic (`cine-still-command-p` keeps the hold), twice in one frame
     (main.c queues 16).
   - Expected: the Lisp's effect, a halt where the Lisp errors (R4a), nothing where no range claims it.
   - Test: `registry_matches_the_frozen_ranges` and `unclaimed_is_silent` (Task 4); the sweep (Task 10).
5. **The phone at DPR 3 under load.**
   - `--mobile --size 390x844 --dpr 3`, Yamamoto's Bankai, the render-scale ladder stepping down and back.
   - Expected: the frozen ladder's levels for the same frame times; the portrait band inside mobile-probe.py's limits.
   - Test: `ladder_matches_r_timing` (Task 7, a host test feeding r_timing's frame-time sequences), and mobile-probe.py on the Rust dist at
     DPR 1 and 3 (Task 7).

---

## Lanes

```
wave 0   Task 1  the key (K)           Task 2  PRACTICE's sim (S)     Task 4  the debug registry, sim side (D)   Task 7  page carries, render scale (A)
wave 1   Task 3  the masher (C)        Task 6  PRACTICE on the page (P)   Task 5  look-side debug commands (L)   Task 8  performance (F)
wave 2   Task 9  `unported!` out (S)
wave 3   Task 10 the sweep, stills, PORTED audit (P2)
wave 4   Task 11 close
```

| Task | Needs | Lane's files (R10) |
|---|---|---|
| 1 | nothing | `tools/port/oracle/`, `tools/port/script-sweep.py`, `docs/bevy/oracle-index.json` |
| 2 | nothing; its traces need 1 | `rs/duel-sim/src/practice.rs`, `control.rs`, `flow.rs`'s three sites, `hisagi/debug.rs` 83811-83814, `ichigo/` (the `:threat` caller only) |
| 3 | 2's flow merge; its traces need 1 | `rs/duel-sim/src/cpu/masher.rs`, `cpu/core_ai.rs`, `cpu/mod.rs`, `flow.rs`'s START-MATCH line |
| 4 | nothing | `tools/port/extract/`, `rs/duel-data/data/debug-ranges.json`, `rs/duel-sim/src/debug/`, `ken/`, `ichigo/` debug files |
| 5 | 4 | `rs/duel-look/src` debug handlers, overlays; `duel-app`'s debug route |
| 6 | 2 | `rs/duel-sim/src/screens/`, `rs/duel-look/src/hud/webhud.rs`, `duel-app` MODE, `DIVERGENCES.md` §2's PRACTICE row, `page-log-check.sh` |
| 7 | nothing | `rs/duel-app/`, `rs/duel-look/src/draw/frame.rs` (render scale, pixel lights), `rs/duel-sim/src/combat.rs` `HwRef` only |
| 8 | nothing (measures `main`) | `rs/duel-sim/src/cl.rs` (`musl_powf`), whatever its fixes touch (reported first) |
| 9 | 2, 3, 4, 5, 6 | every crate's `unported!` / `.unported` sites |
| 10 | 9 and 1 | `tools/port/stills.py`, `rs/duel-sim/tests/PORTED.md`, ports of the unported host checks |
| 11 | all | docs |

Each task has a reviewer. The lead runs each lane's merged gate after the merge and writes it into `M5_NOTES.md` under that task.

---

## Task 1: The key (PRACTICE, the masher, the frozen pages' logs)

**Files:** `tools/port/oracle/gen.py`, `scenarios/` (new trial-style files), `draw-scenes.json`, new `tools/port/script-sweep.py`,
`docs/bevy/oracle-index.json`, `M5_NOTES.md` §1.

**Interfaces:**
- **Produces:**
  - traces `practice-<pair>` (the six cancel pairs KK KI IK IH HK HI: 2800+3a+b, GUARD ALL, the scripted P1 presses of
    `duel-practice-cancel.json`, then 2809-2815);
  - `practice-rollout` (Review Focus 1);
  - `practice-ko` (a K.O. and RESET POSITION);
  - `masher-p1` / `masher-p2` / `masher-both` (81030 / 81031 / 81032 before a seeded CPU match, KK and one Yamamoto pairing);
  - draw scenes `practice-phone` (2506), `practice-pause` (the 14 rows, via `devices`), `practice-hud` (the ∞ clock, the combo from the
    first hit);
  - `build/oracle/pages/*.log` (M5-R5);
  - `script-sweep.py RUST_DIST [--only NAME…] [--jobs N]` → `PASS name` / `FAIL name (first differing line per stream)` / a summary.

- [ ] **Step 1:** Write the trial-style scenarios. Each is a file under `scenarios/` sending `E cmd 2800+…` and the P1 vpad steps, so no
  new recorder code is needed. Record them with `gen.py sim NAME`: "OK twice, identical".
  - Expected: each new trace's hash lines differ from a VS CPU trace's (V0 bit 16 and V1 = -1 show PRACTICE).
  - `practice-rollout` must log at least one full-sim job (an A line) while `aw_done` is false: report the tick.
- [ ] **Step 2:** The masher traces (`gen.py sim`, with A lines).
  - Expected: `duel masher P1` / `P2` / `both` in each log, and presses with `:act :mash` in the combat log.
- [ ] **Step 3:** The three draw scenes (`gen.py draw NAME`, "draw OK twice, identical", `--check` PASS).
- [ ] **Step 4:** `gen.py pages`.
  - It runs every `tests/scripts/duel-*.json` but `duel-view*` (M5-R6) on `build/oracle/frozen-dist` (wasm sha256 e35032a7), each twice,
    with its header's flags.
  - It strips shots, keeps the three streams, and writes the stable ones.
  - It lists the unstable ones with a reason in `M5_NOTES` §1.
  - Expected: a table of scripts: stable / unstable, lines per stream.
- [ ] **Step 5:** `script-sweep.py` (the Rust side, same flags, same stripping). Run it on `dist/rs-m4b-release`.
  - Expected: FAILs exactly where the survey's §1b says (missing commands, PRACTICE). Paste the summary in M5_NOTES §1 as the baseline.
- [ ] **Step 6:** Pin every new file's sha256 in oracle-index.json (`m5_t1_note`). Commit.

## Task 2: PRACTICE's sim

**Files:**
- Create: `rs/duel-sim/src/practice.rs`.
- Modify: `control.rs` (control.lisp 198-269: DUMMY-GUARD-LEFT, DUMMY-COUNTER-NOW-P, DUMMY-CANCEL-PRESS, WAVE-ARRIVAL, the knobs),
  `flow.rs` (START-MATCH's practice line, MATCH-OVER, MATCH-SYSTEM, PRACTICE-RESET), `state.rs` (`Match.practice: PracticeOpts`, outside
  snapshot / restore: M5-R3), `debug/` (one arm each for 2800-2815, 2832, 2506's sim half: LHUD-SCENE practice), `hisagi/debug.rs`
  (83811-83814 HS-J1-CANCEL-SCENE).
- Test: `rs/duel-sim/tests/practice.rs`.

**Interfaces:**
- **Produces:**
  - `PracticeOpts { dummy: Dummy, counter: bool, refill: bool, inf: bool, fs: u8, rows: [i32; 4], aw: u8, aw_done: bool }` with the
    Lisp's defaults;
  - `practice::step(m)`, `practice::set(m, side)`, `practice::reset(m)` (flow's PRACTICE-RESET), `practice::aw_apply(m)`,
    `practice::option_label(m, key, buf: &mut LabelBuf)` (for Task 6, no allocation);
  - `practice::debug_scene(m, c)`.
- **Consumes:**
  - `kit_sp_start_p`, `kit_core_move`, `mv_ns_next`, `core_seg_ok_p`, `kit_sa_move`, `next_window_lead`, `core_verdict` (existing);
  - the `threat` hook (ported in M4a, no caller until DUMMY-WAVE-THREAT).

- [ ] **Step 1:** Port the 18 checks of tests/duel-rules/practice.lisp and the 41 of duel-control-test.lisp 266-342 as failing tests.
  Run: `cargo test -p duel-sim --test practice`. Expected: FAIL (missing items).
- [ ] **Step 2:** Port practice.lisp and control.lisp 198-269, function by function (`// port:` comments).
  - Expected: the 59 checks pass.
- [ ] **Step 3:** Port flow.lisp's PRACTICE parts and the debug scenes. Replace flow.rs's three `unported!` with the ports.
  - Expected: `replay-gate.sh --only practice-*` all OK, also `--snap`; `--live --only practice-rollout` OK, also `--snap`.
- [ ] **Step 4:** Tests:
  - `practice_opts_outlive_a_rollout`: options and the B line around snapshot, 40 steps, restore, as the Lisp.
  - `practice_ko_resets`: against `practice-ko`'s log.
  - `practice_step_allocates_nothing`: a battle step with dummy CPU and both brains on.
  - A DIVERGENCES §1 row for M5-R3, with what `practice-rollout` showed.
- [ ] **Step 5:** All gates (Global Constraints). Commit.

## Task 3: The masher

**Files:**
- Create: `rs/duel-sim/src/cpu/masher.rs` (masher.lisp: the two tables from data, MASHER-WEIGHTED, -PICK, -NEXT, -STEP, MASHER-APPLY!).
- Modify: `cpu/core_ai.rs` (CORE-BRAIN-STEP's route, replacing `unported!("masher-step")`), `cpu/mod.rs` (`start_match_cpu` calls
  `masher::apply`), `debug/` (81030-81033), `state.rs` (`Match.masher_seats`).
- Test: `rs/duel-sim/tests/masher.rs` (masher.lisp's 19 checks).

- [ ] **Step 1:** The 19 checks as failing tests. Expected: FAIL.
- [ ] **Step 2:** Port masher.lisp (the tables from `rs/duel-data/data`; if `*masher-buttons*` / `*masher-sticks*` are absent, extract them
  first). Expected: 19 pass.
- [ ] **Step 3:** Expected: `replay-gate.sh --live --only masher-*` OK, also `--snap` and `--wasm --live`.
- [ ] **Step 4:** duel-tools replay.rs `snap_rollout_keeps_unported` loses its masher source (its one in-step `unported!`): mark it
  `#[ignore = "Task 9 deletes it with the macro"]` and say so in the report.
- [ ] **Step 5:** All gates. Commit.

## Task 4: The debug registry and the sim-side commands

**Files:**
- `tools/port/extract/extract.lisp` (the registry), `rs/duel-data/data/debug-ranges.json` (+ checksum pin).
- `rs/duel-sim/src/debug.rs` → `debug/mod.rs` + `debug/ranges.rs` + family files.
- The kit debug modules for the ranges below.

**Interfaces:**
- **Produces:**
  - `debug::ranges::RANGES: &[Range { lo: i32, hi: i32, f: DebugFn }]`, the narrowest-wins `debug::dispatch(m, c)`, and `Match.halt`
    (R4a);
  - `debug::LOOK_RANGES: &[(i32, i32)]` (the ranges Task 5 handles on the look side, so the registry test sees both).

- [ ] **Step 1:** Extract the registry. Write the failing tests:
  - `registry_matches_the_frozen_ranges`: RANGES ∪ LOOK_RANGES equal debug-ranges.json row for row.
  - `unclaimed_is_silent`: 2108, 36008 and an int no range holds: only `debug cmd N` logged, the state hash unchanged, no halt.
  - `narrowest_range_wins`.
- [ ] **Step 2:** Move every existing arm into RANGES unchanged.
  - Expected: all gates unchanged, and the draw sweep 128 of 131.
- [ ] **Step 3:** Port the sim-side ranges, each from its Lisp handler:
  - 2108 (no-op range), 2109 TOGGLE-CAM (its sim half, if any);
  - 2113 / 2110-2199 START-GATE; 2300-2399's missing FORCE-SPECIAL k (2300-2303, 2307, 2314); 2320 PROBE-MASH, 2321 FORCE-BURST;
  - 2387 / 2388 KEN BANKAI-TEST; 2400 god; 2610-2612 BURST-BURN-TEST; 2820-2828 and 2829-2833 SP scenes;
  - 22000 / 23000 gg-regen; 71000-71004; 74000-74009 / 74908 / 74909 ICHIGO-TEST rows and steal scenes; 74100-74999 knob sets;
  - 84010-84097 KEN-CORE-DEBUG's tail; 86100-86199 ICHIGO-SUB-DEBUG.
  - FORCE-CMD presses no default button for a kit command outside its list (the M3b carry), with the ICHIGO-TEST rows.
  - The halting sites of R4a set `Match.halt`.
  - Expected: each script of the survey's §1b that only lacked these passes `script-sweep.py --only` (rebuild the dist first).
- [ ] **Step 4:** All gates. Commit.

## Task 5: The look-side debug commands

**Files:** `rs/duel-look/src` (overlays, camera, post knobs), the page's debug route in `duel-app` (the route 87448 / 87480 use since
M4b Tasks 6-7), `debug::LOOK_RANGES`.

- [ ] **Step 1:** Port, each from its Lisp handler:
  - 2103 / 2104 the hitbox overlays (DRAW-HITBOXES, debug.lisp 582);
  - 2109's camera half;
  - 2120-2123 `*no-draw*`; 2328-2329 / 2390-2391 consing lines; 2514-2519 (transparent scene, WEBHUD-CONSING's no-op);
  - 2520-2599 lens shift; 2600-2699 `*red-threshold*`;
  - 88000-88003 `*soft-flame*`, 88018 / 88020 `*flame-alpha*` (draw/frame.rs's fixed 2 and 0.8 become the knobs, default unchanged).
- [ ] **Step 2:** A draw key scene for the overlay and one knob, if the frozen draw image can record them (`gen.py draw`). Otherwise the
  sweep's logs plus a still in Task 10's sheet, said in the report.
- [ ] **Step 3:** Expected: `registry_matches_the_frozen_ranges` passes with LOOK_RANGES filled; `script-sweep.py --only` the
  yama-* / j0* / soft-flame* / shots scripts PASS. All gates. Commit.

## Task 6: PRACTICE on the page

**Files:** `rs/duel-sim/src/screens/` (MODE's refusal out, `PauseKey` grows to PRACTICE's 14 keys, `pause_keys` over a 14-slot array,
`pause_do` writes `Match.practice` and logs "duel practice <label>"), `rs/duel-look/src/hud/webhud.rs` (the rows 10+i up to 20, V18),
`page-log-check.sh` (rows 17-18: duel-practice, duel-practice-fs-phone), `DIVERGENCES.md` §2 (the PRACTICE row closes).

- [ ] **Step 1:** Failing tests:
  - `practice_confirms`: MODE → PRACTICE → SELECT "CHOOSE THE DUMMY" → a PRACTICE match.
  - `practice_pause_rows`: the 14 labels against the frozen strings, e.g. "DUMMY  STAND", "P1 HP  100%".
  - `pause_frames_allocate_nothing`.
  - `practice_is_refused` is deleted.
- [ ] **Step 2:** Implement (labels through `practice::option_label` into a fixed buffer).
  - Expected: tests pass; `draw --check practice-pause --exact` and `practice-hud`, `practice-phone` OK.
- [ ] **Step 3:** page-log-check rows 17-18 PASS; `script-sweep.py --only` the five PRACTICE scripts, duel-sp-cues and duel-sp-break PASS.
  All gates. Commit.

## Task 7: Page carries and the render scale

**Files:** `rs/duel-app/` (page.rs, main.rs, input.rs, bridge.rs, web/index.html), `rs/duel-look/src/draw/frame.rs` (render scale < 1 and
pixel lights 8 / 3 / 1 honoured, if not already), `rs/duel-sim/src/combat.rs` (`HwRef::Perfect` only).

- [ ] **Step 1:** **The render-scale ladder (M5-R7).**
  - A pure `RenderLadder::frame(dt_ms, t_ms) -> level`, ported from r_timing with its constants and its order of float ops.
  - The test `ladder_matches_r_timing`: frame-time sequences (steady 30 ms, steady 15 ms, an oscillation, a 300 ms stall), each with
    levels computed by hand from render.c's rules, written in the test.
  - It is on for a coarse pointer, as ONEHAND-INIT. The `perf:` line prints the real render-scale, pixel-lights, draws and tris.
- [ ] **Step 2:** **Key order.**
  - Read Bevy's `KeyboardInput` messages in order, not `just_pressed` then `just_released`.
  - The test `release_then_press_in_one_update_ends_down`.
- [ ] **Step 3:** **Small carries:**
  - `touch_stamp` past 64 follows platform.c's overflow rule: a test with 65 events.
  - A page-smoke row with a stubbed `navigator.getGamepads` returning 5 pads: index ≥ 4 dropped as platform.c / pwa.js do. Measure the
    frame of lag and fix it or write it up.
  - `HwRef::Perfect` reads `*perfect-hw*` as a load-time snapshot if the Lisp does, with a test that changes the knob mid-run.
- [ ] **Step 4:** **Write-ups:**
  - The real GPU-failure overlay and the hidden-tab case: M5_NOTES, plus a line for the user's phone check.
  - Run `tests/mobile-probe.py` against the Rust dist at DPR 1 and 3 (it reads `--dpr`). Expected: PASS at both, otherwise a finding.
- [ ] **Step 5:** All gates, page-smoke 16/16. Commit.

## Task 8: Performance (measure first, M5-R8)

**Files:** `docs/bevy/M5_NOTES.md` §8; `rs/duel-sim/src/cl.rs` (`musl_powf` inline); fixes only after the report.

- [ ] **Step 1:** **The Bankai split.**
  - Native: time `draw_frame` + HUD + deck per frame over a Yamamoto Bankai scene (a battle-2028 key scene from its awakening) against a
    Shikai scene and battle-2005.
  - Page: the `perf:` windows with the look's passes switched off one at a time by a debug probe in the dev build only (never shipped).
  - Report ms per part.
- [ ] **Step 2:** **wasm32 2-4 %, one experiment.** Direct dispatch for the hottest hook (find it with `perf`'s native profile of
  `--live` KK), `replay-wasm.mjs --live --bench` before and after, interleaved. Keep it only if it wins beyond the spread.
- [ ] **Step 3:** **`musl_powf`** `#[inline(always)]`. Run replay, `--live`, `--wasm` and cvc after.
- [ ] **Step 4:** Report. Fix a game-code cost only if Step 1 found one over 5 % of the frame, with the gates after. Commit.

## Task 9: The `unported!` scaffolding out (M5-R4)

**Files:** every crate. M4B_NOTES §10.2 and §10.4 list the sites; `grep -rn 'unported' rs` lists them today.

- [ ] **Step 1:**
  - Delete the macro, `Match.unported`, `Scene.unported`, `Search.cut`, replay's exit 3 and `check_unported`, the hook table's `stub`
    column (`unp`, `set_stub`, `Hooks::stubbed` and their two tests, rewritten to probe real rows), and every `.unported` guard.
  - duel-app's STOPPED line becomes the halt's fatal overlay (`game-frame: …`, the frozen page's text shape).
- [ ] **Step 2:** The 14 sites, by kind (R4):
  - (a) `Match.halt`;
  - (b) float damage under a float Reishi via `cl::Num` (test from trial.lisp's `:p2-reishi`), IKS integer weights (test with an integer
    mix);
  - (c) load checks + `unreachable!`.
- [ ] **Step 3:** Expected: `grep -rn 'unported' rs` prints nothing but history comments. `duel-app` test `halt_surfaces_on_page` (2393
  on the title) replaces `unported_surfaces_on_page`. All gates. Commit.

## Task 10: The sweep, the stills, the host-test audit

**Files:** `tools/port/stills.py` (scenario `practice`), `rs/duel-sim/tests/PORTED.md`, ports of unported host checks.

- [ ] **Step 1:** Run `script-sweep.py` on the release dist of the merged tree.
  - Expected: every stable script PASS. A FAIL is fixed in its task's files, or written up with the lead's ruling.
- [ ] **Step 2:** stills.py `--twice` with a `practice` scenario (2800, the pause panel, the phone's ∞ tab).
  - Expected: byte-identical twice, none under 0.98.
- [ ] **Step 3:** **PORTED.md covers every `tests/*.lisp` file**, not only `tests/duel-rules/`:
  - duel-control-test (116);
  - touch-test (ported: rs/duel-look/tests/touch.rs);
  - hud-engine-test (rs/duel-look/tests/hud_engine.rs);
  - practice, masher;
  - debug-ranges-test (its rules → `registry_*`);
  - test-math, paint-shapes-test, input-test, cine-test, ecs-test.
  - Each is a row: checks, ported, deferred with reason. Port what is missing, or give its reason.
- [ ] **Step 4:** All gates. Commit.

## Task 11: Close

- [ ] **Step 1:** The numbers of §6.4 against M4b's column (M4B_NOTES §11.1's table and method), PRACTICE's step included.
- [ ] **Step 2:** Coverage (M4b's method): which of the new code no scene reaches, and every `Match.halt` site's reach.
- [ ] **Step 3:** **The carries, checked against the code:**
  - the M4b list checked off;
  - M1_NOTES §10's tidiness list and the M3a / M3b / M4a / M4b minors: each done or carried to M6 with a reason.
- [ ] **Step 4:** Every gate of §6 on the final tree (the table of M4B_NOTES §11.4 plus the sweep, page-smoke 16/16, page-log 1-18, the
  draw sweep with the new scenes).
- [ ] **Step 5:** The release dist and its sha256 list (for the lead's playtest v8).
- [ ] **Step 6:** Docs:
  - BEVY_PORT §7 (the M5 row closes; the M6 row gains M5-R6's viewer);
  - DIVERGENCES (§2's closed rows, §1's new row);
  - docs/README.md;
  - **M5_NOTES §11.6 "For the user":** the phone check's list, and every DIVERGENCES §1 row as a question with its options. BEVY_PORT §2
    says the user rules on them after parity.
