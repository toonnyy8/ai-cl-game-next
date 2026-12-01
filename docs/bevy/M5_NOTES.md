# M5 notes: the parity sweep (one § per task, ruling M5-R11)

## 2. PRACTICE's sim (Task 2)

**Ported** (each function names its Lisp source with a `// port:` comment):

- `rs/duel-sim/src/practice.rs` holds practice.lisp whole:
  - PRACTICE-OPTS as `PracticeOpts`, with `*practice*` as `Match.practice`.
  - PRACTICE-FS-VALUE, PRACTICE-REFILL / -REFILL!, PRACTICE-AW-APPLY!, PRACTICE-HP, PRACTICE-SET! and PRACTICE-DUMMY!.
  - DUMMY-STARTS, DUMMY-WAVE-THREAT (the `:threat` hook's first caller), DUMMY-CANCEL-INPUT, DUMMY-PRESS! and PRACTICE-STEP.
  - From flow.lisp: PRACTICE-RESET (`reset`) and PAUSE-LABEL's ten option rows (`option_label` into a `LabelBuf`, no allocation, for
    Task 6).
  - From debug.lisp: PRACTICE-CANCEL-SCENE (`debug_scene`, 2800-2815) and 2832 (`debug_dummy_cpu`).
- `rs/duel-sim/src/control.rs` gains control.lisp 198-269: DUMMY-GUARD-LEFT, DUMMY-COUNTER-NOW-P and DUMMY-CANCEL-PRESS (with its
  CANCELS-P and first test split out as `dummy_cancels_p` / `dummy_covered_p`). WAVE-ARRIVAL, PRACTICE-REISHI and KONPAKU-STEP were
  already there. `knobs.rs` gains `dummy_cancel_reach` (one row).
- `flow.rs`: START-MATCH's PRACTICE line, MATCH-OVER's PRACTICE branch (both rows, the `duel practice K.O. -> reset` line,
  RESET-ROUND, return) and MATCH-SYSTEM's PRACTICE-STEP (no timer). Its three `unported!` are gone.
- `debug.rs`: one arm each for 2506 (`lhud_scene` with a `practice` flag), 2800-2815 and 2832. `hisagi/debug.rs`: 83811-83814
  HS-J1-CANCEL-SCENE.
- `screens/mod.rs`: one `Msg::Practice(PMsg)` variant, so PRACTICE's LOG-MSG lines are page log lines. It is Task 6's file; this is
  the only touch there.

**Ruling M5-R3 in this port's architecture.**
- A CPU rollout plays on `Search.scratch`, a separate `Match`. So "outside snapshot / restore" alone would leave the scratch with stale
  options and drop the rollout's write.
- `Match.practice` is therefore `practice::Shared`: one `PracticeOpts` behind an `Arc<Mutex<…>>`. `clone` / `clone_from` copy the
  pointer, so the live match, every snapshot slot and the scratch share the Lisp global's one value.
- No `cpu/` file changed for it. The Mutex is uncontended and never allocates.
- `practice_opts_outlive_a_rollout` checks both paths:
  - the scratch (`rollout_start`, 40 lean steps): an option set after the snapshot is seen inside, the rollout's DRIVE write sets the
    live `aw_done`, and the live gauges and B line are untouched;
  - the restore (`replay --snap`'s): the B line comes back, the latch stays set.
- DIVERGENCES §1 has the row, "for the user to rule on". What `practice-rollout` shows is pending Task 1's trace.

**A Lisp error inside a step, found while porting.**
- DUMMY-STARTS can return `(NIL)`: an AS segment with no startable next segment, or an NA / SA that touched P1 with no startable next
  J link.
- DUMMY-CANCEL-PRESS's DESTRUCTURING-BIND on that NIL errors (checked on the host ECL) whenever his hit is coming and the dummy's own
  window does not cover it.
- The port stops there with `unported!` naming it (`practice::cancel_press`). DIVERGENCES §1 has the row. Task 9 decides how a step
  halts (M5-R4 assumed none was known).

**P2 without a brain writes nothing** (`dummy_apply`, `dummy_press`).
- In the Lisp, PRACTICE-DUMMY! with no P2 brain is an error.
- But a brainless replay detaches the brains, as replay.lisp's RP-DETACH does, and the trace's vpad already holds what the brain would
  write. The port cannot tell that case from the title's or VS PLAYER's P2.
- So the title's 2809-2815 / 2832 write the option and nothing else. DIVERGENCES §2 has the row; it needs the lead's yes (M5-R2).

**Added after Task 1's traces landed** in the shared ORACLE:
- debug 2497 (MATCH-OVER on P1's side, which practice-ko sends; one arm, Task 4's table takes it).
- The trace event `E pause KEY DIR`: `trace.rs`'s E_ACTIONS and one `replay.rs` arm.
- `practice::option_do` (PAUSE-DO's ten option rows, with the `duel practice <label>` line), which Task 6's `pause_do` can call.

**Tests** (`rs/duel-sim/tests/practice.rs`, 12):
- the 18 practice.lisp checks and the 41 of duel-control-test.lisp 267-343 (the survey's "266-342" was off by one; PORTED.md has
  both rows);
- `debug_scene_2803`, `debug_scene_on_the_title`, `option_labels`;
- `practice_opts_outlive_a_rollout`;
- `practice_ko_resets`, built from the Lisp: the comparison with `practice-ko`'s log is pending Task 1;
- `practice_step_allocates_nothing`:
  - Ichigo in KESSA with a HARD CPU attached, against the GUARD ALL dummy with COUNTER and INFINITE on: 3,000 counted steps,
    98 steps with the dummy in a move, 0 allocations;
  - then DUMMY CPU (both brains thinking): 3,000 steps, 34 rollouts, 0 allocations.
- Two existing tests flipped: `tests/hisagi.rs` (83811 is now a PRACTICE scene) and duel-app `tests/game.rs`
  `unported_surfaces_on_page` (now sends 81030, the masher, still unported; Task 9 deletes the test).

**Task 1's PRACTICE traces** (`build/oracle/traces/practice-*`, keyed 22:02):

| trace | brainless | `--snap 40` | `--live --inject-side 0` | `--live --inject-side 0 --snap 40` |
|---|---|---|---|---|
| practice-kk / -ki / -ik / -ih / -hk / -hi | OK (3151 / 1779 / 2651 / 1995 / 2115 / 2251 ticks) | OK | OK | OK (71 / 41 / 61 / 46 / 49 / 53 rollouts) |
| practice-ko | OK 482 | OK | OK | OK |
| practice-rollout | DIVERGED at tick 871, `p1.gauges-drive` (the key 0.0233, brainless 100.0) | the same | **OK 1301** | **OK** (32 rollouts) |

- The live rows prove the GUARD ALL dummy's presses frame for frame. They go through the brain's slots and its A line, which the
  brainless rows do not check.
- practice-rollout is live-only, as planned. With no CPU searching, no rollout sets the leaked latch, so the brainless run gives P1
  DRIVE FULL where the frozen game never did. That divergence is M5-R3's leak, seen in the key. DIVERGENCES §1 has it.
- replay-gate.sh injects P1 only for `vs-*` names. The practice rows need `--inject-side 0`: the row's flags are Task 1's / the lead's
  to add.

**Gates** (this lane's tree): see the task report's table; filled in below by the lead after the merge.

## 3. The masher (Task 3)

**Ported** (each function names its Lisp source with a `// port:` comment):

- `rs/duel-sim/src/cpu/masher.rs` holds masher.lisp whole:
  - `*masher-buttons*` / `*masher-sticks*` / `*masher-hold*` / `*masher-gap*` read off tuning.json where used (already extracted: no
    extraction change). A row's name maps to its keyword (`:TOWARD`, `:QUICK`, ...) by a fixed list, since the A line prints them;
    a name not in it is `unreachable!`.
  - MASHER-WEIGHTED (single-float accumulation, strict `<`, the last row past rounding), MASHER-PICK (`(* u2 nh ng)` left to right in
    single-float, then FLOOR, then MIN 120), MASHER-NEXT (U1, U2, U3 drawn in argument order), MASHER-STEP and MASHER-APPLY!.
  - The debug range 81030-81033 (`masher::debug`, a row of `debug::ranges::RANGES`); `PENDING_TASK3` is gone.
- `cpu/core_ai.rs`: CORE-BRAIN-STEP's first line routes a masher brain to `masher::step`, which does its own VPAD-BEGIN-STEP! and
  reader call, as the Lisp's MASHER-STEP (the replayer's and the rollouts' reads stay where the Lisp has them).
- `cpu/mod.rs`: `start_match_cpu` (START-MATCH after the strategies and FQ-ATTACH!) calls `masher::apply`. flow.rs needs no change.
- `state.rs`: `Match.masher_seats: [bool; 2]` (`*masher-seats*`, by FIGHTER-SIDE). A plain field, in the snapshot: only START-MATCH and
  the debug handler read it, between steps, and no rollout writes it, so sharing it (as `Match.practice`) would change nothing. The
  brains' `masher` flags are in the snapshot in both languages.
- The log line `duel masher P1|P2` is a LOG-MSG, not a combat line: it goes through the looks as `screens::Msg::Masher(side)` (a
  `m.log` push is read by the replay as combat log and diverged every masher row at step 0). One variant in `screens/mod.rs`.

**Found on the way** (outside the lane's files; each is a drift fix a gate required):

- **mcts-lite.lisp `*mc-recs*`** (`cpu/mcts_lite.rs` `McRecs`, `Match.mc_recs`, `cpu/mcts.rs`'s four MC-MOVE-REC calls). MC-MOVE-REC
  caches by the move alone; the record's class code is the first call's kit's. masher-p1-yk's live row diverged at tick 5599: the
  Yamamoto masher's Mod+P took him into his Bankai mid-string, the Kenpachi CPU's snap (14 steps late) still held YA-J2 of his base
  kit, and the port, building the record per call in the Bankai kit (KIT-CLASS NIL), deferred its search where the key queued a job
  (mc-plan[5] 1 vs 0). Ported as the Lisp's cache: one preallocated cell per move id, outside the snapshot, shared by every clone.
  The key's traces each run in a fresh ECL process (gen.py `record` per job), as each replay starts from `Match::new`. DIVERGENCES §1
  row, for the user to rule on. Host test `mc_recs_first_call_wins` ports mcts.lisp line 11 (16 / 16).
- **HOHO-RESUME's log name** (`fighter/moves.rs`): the move name for its `HOHO -> ` combat line was built (`to_uppercase`) before
  `clog!`, with the log off too: one allocation per Hoho resume. `masher_step_allocates_nothing` found it (the masher's Mod+Space
  resumes often; no gate trace's battle step had reached it with the log off). Now inside the macro.

**Tests** (`rs/duel-sim/tests/masher.rs`):

- masher.lisp's 19 checks: `masher_lisp_tables` (5, 7, 9, 10, 12, 15), `masher_lisp_pick_distribution` (22, 24, 28-30),
  `masher_lisp_pick_ends` (32-34, 36), `masher_lisp_event_clock` (52-55, the Lisp test's own LCG).
- `masher_seats` (81030-81033 at START-MATCH, the line before the seed line, mid-match applied at once, none without fighters),
  `masher_plays`, `masher_step_allocates_nothing` (seven matches with a masher seat, below), and duel-tools `live_allocs_masher`.
- Failing first: the 6 Lisp-check and seat tests failed against a stub (`masher_step_allocates_nothing` passed there, the stub never
  seating a masher); with the port, 7 of 7.
- duel-tools `snap_rollout_keeps_unported` is `#[ignore = "Task 9 deletes it with the macro"]`: its one in-step `unported!` source
  was the masher. duel-app's page stop test sends 74011 since Task 4, so it needs no change.

**Task 1's masher traces** (seed 1, the pairing gate's one match; `replay-gate.sh` with `NAMES`):

| trace | seats | brainless / `--snap` / `--wasm` | `--live` / `--live --snap` / `--wasm --live` |
|---|---|---|---|
| masher-p1 (KK) | 81030 | OK 13,510 ticks | OK |
| masher-p2 (KK) | 81031 | OK 17,795 | OK |
| masher-both (KK) | 81032 | OK 17,070 | OK |
| masher-p1-yk (YK) | 81030 | OK 17,581 | OK (with `*mc-recs*`) |

**Gates** (this lane's tree, on f7a767f5 + the test-only fix of the next commit; load average 180-200):

| gate | result |
|---|---|
| `replay-gate.sh` plain / `--snap` / `--wasm` | 79 / 79 / 79 OK; the four masher rows 4 / 4 / 4 OK (`NAMES`) |
| `--live` / `--live --snap` / `--wasm --live` | 87 / 87 / 87 OK; the four masher rows 4 / 4 / 4 OK |
| `duel-tools cvc --check` cvc-tag / -h / -y | 88 / 193 / 224 lines equal |
| `ORACLE=… cargo test --release --workspace` | 510 passed, 0 failed, 4 ignored (503 + 7 masher + `mc_recs_first_call_wins`; `snap_rollout_keeps_unported` newly ignored); + `live_allocs_masher` added after: 511 |
| `cargo clippy --workspace --all-targets`, `--release`, the four crates on wasm32 (build-web.sh's RUSTFLAGS) | 0 warnings each |
| 0 B / step | `masher_step_allocates_nothing`: 0 in 7 matches to their end or 20,000 steps (a Kenpachi masher vs an EASY / NORMAL Ichigo, 24 / 38 rollouts, and a HARD Kenpachi; both seats; an Ichigo, a Hisagi, a Yamamoto masher vs a NORMAL Kenpachi, 254 rollouts in the last; every P1 masher awakened); duel-tools `live_allocs_masher`: 0 over the four masher traces (13,200 / 17,520 / 16,800 / 17,280 battle steps, masher-p1-yk 127 decisions, 254 rollouts); `live_allocs*`, `practice_step_allocates_nothing` still 0 |

Not run (a duel-sim change with no look or page file touched): `draw --check`, page-smoke, page-log-check, stills.

## 4. The debug registry and the sim-side commands (Task 4)

### 4.1 The registry as data (M5-R1)

- **The data was already there.** `rs/duel-data/data/debug_ranges.json` (underscore, not the plan's `debug-ranges.json`) has been an
  extracted data file since M0 (cf8eb3ec, `extract.lisp` X-DEBUG-RANGES: every `engine::*debug-ranges*` row after load, `[lo, hi,
  handler-symbol-or-null]`, 90 rows), inside the float checksum and loaded as `Data.debug_ranges`. A re-extraction from the frozen image
  (`build/simgate/duel.fas` of lisp-freeze, `extract.lisp all` into a scratch directory) gives every data file byte-identical, so no data
  file, pin or checksum changed.
- **`duel_sim::debug::ranges`**: `RANGES` (71 sim rows, low then high, each `Range { lo, hi, f }` with the handler it ports), `LOOK_RANGES`
  (17 rows whose handler is all look) and `PENDING_TASK3` (81030-81033, the masher; `PENDING_TASK2`'s 2800-2815 moved into `RANGES` at fix round 1's merge of Task 2):
  the lead moves the two pending rows into `RANGES` at those merges and deletes the lists. `find` is DEBUG-RANGE-FIND over all four
  (narrowest wins; a look or pending row wins over a wider sim row, so 2392 never reaches FORCE-SPECIAL); `dispatch` calls a sim row's
  handler and does nothing otherwise.
- `debug_command` keeps DEBUG-COMMAND's prologue (the combat log on, `*learn-debug-off*`, the held cinematic let go unless
  CINE-STILL-COMMAND-P), then `ranges::dispatch`. The old `_ => unported!("debug N")` net is gone: an unclaimed int is silent.
- **`debug cmd N`.** The Rust sim never printed it (the comment at the prologue was only a comment): the page prints `debug N` (duel-app
  `page.rs`, M3A_NOTES §10, Task 7's lane). `unclaimed_is_silent` therefore asserts the sim side: no log line, the state hash unchanged, no
  halt, the prologue's effects kept.

### 4.2 The split (every row, its Lisp source, its side)

Sim rows (`RANGES`), "existing" = moved unchanged from M3b-M4b's arms, "new" = ported in this task:

| range | Lisp | status |
|---|---|---|
| 2000-2099, 3000-3999, 4000-4999, 5000-5999 | debug.lisp START-CVC rows | existing |
| 2100, 2101, 2102, 2105, 2106, 2107 | debug.lisp toggles / dump | existing |
| 2108 | debug.lisp, an empty body | new: a no-op (checked by `unclaimed_is_silent`) |
| 2109 | flow.lisp TOGGLE-CAM | new: `screens::toggle_cam` (the CAMERA setting and its line): all sim, no camera half |
| 2110-2113, 2114-2117, 2125-2139, 2140-2149, 2150-2199 | gate.lisp START-GATE (2114+ also `*combat-log*` / `*gate-log*` t) | new: `scenes::start_gate` |
| 2200-2299, 2209, 10000-19999, 35000-35999 | FORCE-CINE / the 2209 scene / CINE-AT | existing |
| 2300-2399 | FORCE-SPECIAL | existing k 5 6 8 9 10 11; new k 7 13 14 65; every other k a no-op (CASE without a clause) |
| 2320 / 2321 | PROBE-MASH (+ PROBE-UPDATE each step) / FORCE-BURST | new |
| 2322-2325 | the deck scene (+ a burst for 2322-2324) | 2325 existing, 2322-2324 new |
| 2326 | the clash scene (CLASH!) | new |
| 2387-2388 | ken.lisp KEN-DEBUG BANKAI-TEST | new (`ken::debug`) |
| 2393, 2394-2397, 2401-2404, 2440-2449, 2495, 2500-2503, 2504, 2508, 2513, 2700-2709 | debug.lisp | existing |
| 2400 | `*god*` (+ GOD-UPDATE each step) | new |
| 2496, 2497 | LHUD-SCENE with Kenpachi's Shikai L2; MATCH-OVER P1 in a battle | new |
| 2505-2506 | LHUD-SCENE (2506 in PRACTICE) | 2505 existing; 2506 through `lhud_scene_mode` to START-MATCH's PRACTICE (Task 2's) |
| 2800-2815 | PRACTICE-CANCEL-SCENE | Task 2's `practice::debug_scene`, its row since fix round 1 (it now clears `*probe*` too, as the Lisp's c <= 2808) |
| 2510-2512 | P1's pointer | existing (now a halt without P1) |
| 2516 | P1 knocked down | new (sim, not look: SET-REACTION) |
| 2600-2699 | `*red-threshold*` | new (sim, not look: a rule knob `rules.rs` reads, in `*debug-knobs*`) |
| 2610-2612 | BURST-BURN-TEST | new |
| 2820-2822, 2823-2826, 2827-2828 | the SP scenes | new |
| 2829-2833 | the CPU's control scenes | new: 2829 2830 2831 2833; 2832 Task 2's `practice::debug_dummy_cpu` |
| 22000-22999, 23000-23999 | `*gg-regen*` / `*gg-regen-guardless*` | new, with DEBUG-KNOBS-LINE at START-MATCH |
| 30000-30999, 31101-31199, 81020-81022, 200000-209999 | the gates' knobs, START-PAIR-GATE | existing |
| 71000-71004 | KEN-DEBUG | new: 71001 / 71004 the stills scene; 71000's `*reiatsu-glass*` is a look (`KitProbe`) |
| 74000-75599 | ichigo.lisp ICHIGO-DEBUG | 74007 74904 75000+ existing; new: ICHIGO-TEST rows 0-10 with P2's action, rows 11-79 a halt, 74080+ ICHIGO-AB-GATE, 74100-74499 the kit factors, 74500+ the parry window, 74600 / 74700 / 74800 / 74910+ / 74950+ knobs, 74900-74903 clones, 74905 the combo line, 74908 / 74909 the steal scene, 74990+ ICHIGO-POSE; the looks' 74906 / 74907's line / 74989 / the pose clip as `KitProbe` |
| 83000-83999 and hisagi-stills.lisp's ten rows inside it | HISAGI-DEBUG and its strips / art / cine / look ranges | existing: each row points at `hisagi_debug`, whose first arm routes those spans as their DEFINE-DEBUG-RANGEs do |
| 84000-84099 | ken.lisp KEN-CORE-DEBUG | scenes and cinematics existing; new: 84010, 84011, 84020-84030, 84040-84050, 84060, 84070, 84080-84084 (+ REFRESH-LOOK), 84090-84093 |
| 86100-86199 | ichigo.lisp ICHIGO-SUB-DEBUG | 86110 existing; new: 86100-86108 / 86111 / 86112 scenes, 86120, 86130 (IC-FLAME-CINE), 86140-86189 (IC-CLIP-CINE), 86190-86199 (the look's clip) |
| 87000-87999 | yama.lisp YAMA-DEBUG | existing (its out-of-form segment now a halt) |

Look rows (`LOOK_RANGES`, the sim does nothing; Task 5's): 2103 `*hitboxes*`, 2104 `*intents*`, 2120-2123 `*no-draw*`, 2328 / 2329 / 2390 /
2391 / 2515 / 2519 the consing probes, 2392 GRIP-DRIFT-CHECK (KEN-DEBUG; anim FK on P1's body and its lines), 2507 `*hand*` (the deck's
side for the run: Rust derives the hand from the setting each frame, `touch::TouchDeck`, so the override is the look's), 2509
`*lhud-shapes*`, 2514 `*scene-transparent*`, 2518 `*lhud-still*`, 2520-2599 the lens shift, 88000-88003 `*soft-flame*`, 88010-88020
`*flame-alpha*`.

**Against the lead's look list:** 2516 and 2600-2699 are sim (above); 2109 has no camera half in Rust (TOGGLE-CAM is the setting); 2392,
2507 and 2509 were missing from it; the flame-alpha row is 88010-88020 (the plan's 88018 / 88020 are two of its commands); 2514-2519 is
2514 2515 2518 2519 (2516 sim, 2517 unclaimed). Rows with a sim half and a look half (71000-71004, 74000-75599, 84000-84099,
86100-86199, 2300-2399's k 65) are sim rows whose handler queues its look half as `LookEvent::KitProbe { who, code }` (Kenpachi 71000 /
2365, Ichigo 74906 / 74907 / 74989 / 74990-74999 / 86140-86199) or `RefreshLook`; `duel-look`'s `kits::probe` takes Kenpachi's and Ichigo's
probes as no-ops until Task 5 draws them.

### 4.3 What the ports needed outside the table

- `Match` (state.rs): `halt` (R4 a), `probe` (`*probe*`'s start tick), `god`, `window_override` (74500+k's write to the `:ic-k-parry`
  move's params: Rust's moves are immutable data, so the override sits on `Match` as (move, window), read by the generic
  `fighter::move_window` at the two parry readers, `fighter/react.rs` and `ichigo/hooks.rs` PARRY-WATCH; a generic module names no kit,
  `tests/kit.rs`). **The Lisp's globals outside the snapshot** (fix round 1, Important 4): the knobs, the kits' factors
  (kits are SNAPSHOT-SHARED), `*god*` and the move's window are no snapshot roots, so a CPU job's rollout still to come reads a debug
  command's write. `debug_command` copies the live `knobs` / `kits` / `god` / `window_override` into every pending job's slot (`mc_jobs`,
  `strat_jobs`) after each command (`a_pending_job_sees_a_commands_globals`: 2625, 74125, 2400 between a job's two rollouts). `*probe*`, which
  PROBE-UPDATE writes inside a step, is a cell shared by every clone of the match (`debug::scenes::Probe`, `Arc<AtomicI64>`, as Task 2's
  `practice::Shared`): a rollout's copy that steps past the probe's 60 steps ends the live probe, as in the Lisp (2320, then 2105).
- `flow.rs`: GOD-UPDATE and PROBE-UPDATE at the end of `sim_core` (SIM-STEP's and SIM-STEP-LEAN's place); DEBUG-KNOBS-LINE after START-MATCH's
  seed line; `frame` returns false on a halt (at its start, and right after the command that set it: SHOW-FATAL ends the frame).
- `ichigo/cine.rs`: IC-FLAME-CINE, IC-CLIP-CINE, IC-POSE-CINE as `IcCine::Flame / Clip / Pose` (`:len 9999 :hold 1`; the sim half is the
  flame's and the clip's frame-0 FACE-EACH-OTHER at 9 m); `duel-look`'s two `IcCine` matches take them as no-ops (Task 5 draws them).
- `debug::set_kit_x` generalises Hisagi's (`hisagi/debug.rs` keeps its own copy: Task 2's file).
- Visibility only: `screens::toggle_cam` and `hisagi::debug::{steal_scene_fs, steal_fs_line}` are `pub(crate)`.
- START-GATE reads `*PAIRS*` from tuning.json (ROSTER-PAIRS at load) and queues its pairings whole, the retired ones included (fix
  round 1, Important 2: the §2 exception is gone). `gate::gate_update` halts just before START-CVC of a retired pairing (FIND-KIT's
  error), whether it is a gate's first match (in the handler) or a later one (in that frame's GATE-UPDATE), and `flow::frame` returns
  right after GATE-UPDATE on a halt, before ADVANCE-SIM, as GAME-FRAME's order is (`start_gate_pairings`: Hisagi's 2143 plays HY, HK, then
  halts at HR with no step run). START-PAIR-GATE queues a retired slot the same way; a slot past the roster halts at once (if the gate has
  a seed).

### 4.4 Halts (M5-R4 a)

`Match.halt`, set only between steps (`scenes::halt`), by a debug handler or by GATE-UPDATE starting a retired pairing: 2393 without fighters, 2311 / 2510-2512 without P1, 2314 / 2516 /
2820-2830 / 2823-2826 / 74900-74909 / 84010 / 84011 / 86120 without fighters (fix round 1, Minor 1), 2833 without P2's brain, ICHIGO-TEST past its rows, 84000-84099's gauges clause without P1, a gate reaching a retired pairing
(`gate.rs`), START-PAIR-GATE on a slot past the roster, YAMA-DEBUG's segment out of form (`yama/debug.rs`). duel-app shows it
where it shows `unported` (one added condition; Task 9 draws the real fatal overlay).

### 4.5 The M3b carry: FORCE-CMD's default button

Already closed: `debug::force_cmd` maps only `sp1 sp2 sig breaker` to a button (FORCE-CMD's GETF), `try_kit_command` and `start_move` add
none. `ichigo_test_actions` keys it on ICHIGO-TEST's P2 rows: 2 (`f`: KE-K1, no button), 4 (`breaker`: its button, his brain's press held 60),
10 (`q`: KE-Z-J1, no button).

### 4.6 Tests and gates

| gate | result |
|---|---|
| `tools/port/replay-gate.sh` (also `--snap`, `--wasm`) | 79 OK each |
| `--live` (also `--live --snap`, `--wasm --live`) | 87 OK each |
| `duel-tools cvc --check` cvc-tag / `--pairs kh,hk,hi,ih,hh` cvc-tag-h / `--pairs yk,ky,yi,iy,yh,hy,yy` cvc-tag-y | 88 / 193 / 224 lines equal |
| `ORACLE=… cargo test --release --workspace` | 489 passed, 0 failed, 3 ignored (475 + 14 new) |
| `duel-tools draw --check --exact`, every scene | 128 of 131 exact; battle-2001 (fxa 1.86e-9), battle-2025 (fxa 2.98e-8), cine-ic-kessa-getsuga (fxa 3.73e-9) within the tolerance, the same lines as `main`'s binary on battle-2001 |
| `cargo clippy --workspace --all-targets` (also `--release`; duel-sim / -data / -look / -app on wasm32 with build-web.sh's RUSTFLAGS) | 0 warnings |
| `extract.lisp all` from the frozen image | every data file byte-identical |

The workspace test and the draw loop ran on a view of the ORACLE without `draw/practice-{hud,phone,pause}.bin`, three scenes another lane
added to the shared key on 2026-11-30 at 22:47 (duel-look `meshes_match_key` counts exactly 131 scenes). The page checks (page-smoke,
page-log-check, stills.py) and `script-sweep.py --only` were not run: the sweep needs Task 1's tool and logs (the lead's ruling), and the
page changes are one condition in duel-app and no-op look arms.

### 4.7 Fix round 1 (the review's Important 1-4, Minors 1, 2, 4)

- Merged bevy-m5 (Task 2, 2562e87f): its 2506, 2800-2815, 2832 and 2497 arms are `RANGES` rows; `PENDING_TASK2` deleted.
- Important 1: PARRY-WATCH's rim fades over `fighter::move_window`'s pair, the overridden one after 74500+k
  (`parry_rim_reads_the_written_window`: 74507 at frame 5 is rim 4, the data's window gives 6).
- Important 2, Important 4, Minor 2: above (§4.3). Both DIVERGENCES §2 rows of this task are gone.
- Minor 1: the reachable `expect`s on P1 / P2 where the Lisp errors halt through `scenes::sides`.
- Minor 4: `narrowest_range_wins` asserts the dispatch's own winning row (`find_row`); the knobs line test pins the Lisp-printed load values
  (`0.3`, `5.5`).
- duel-look `meshes_match_key`: 134 scenes (Task 1's practice-hud / -phone / -pause).
- **Carries:** hisagi.lisp 1438 (the 83811-83814 PRACTICE scene) also sets `*probe*` nil: its port (`hisagi/debug.rs`, Task 2's)
  should call `m.probe.set(None)` (review Minor 3). The page prints `debug N` where DEBUG-COMMAND logs `debug cmd ~d`: the sweep's LOG-MSG
  stream must map the two or the page print the Lisp text (Task 7 / Task 10, review Minor 6).

### 4.8 Fix round 1's gates (on d02bf718; the page dist built from 62eda0b3, whose code d02bf718 changes only in tests)

| gate | result |
|---|---|
| `replay-gate.sh` plain / `--snap` / `--wasm` | 79 / 79 / 79 OK |
| `--live` / `--live --snap` / `--wasm --live` | 87 / 87 / 87 OK |
| `duel-tools cvc --check` cvc-tag / -h / -y | 88 / 193 / 224 lines equal |
| `ORACLE=… cargo test --release --workspace` (the shared ORACLE, 134 draw scenes) | 503 passed, 0 failed, 3 ignored |
| `duel-tools draw --check --exact`, all 134 | 130 exact; battle-2001, battle-2025, cine-ic-kessa-getsuga within the tolerance (as before); practice-pause: `hb` 32448 floats vs the key's 48672 at frame 70 (PRACTICE's pause rows on the HUD: Task 6's lane, not merged) |
| `cargo clippy --workspace --all-targets`, `--release`, and duel-sim / -data / -look / -app on wasm32-unknown-unknown with build-web.sh's RUSTFLAGS | 0 warnings each (all three ran) |
| `page-log-check.sh dist/rs-t4` | rows 1-16 PASS (1-9 in one run; 10-16 rerun with `ROWS` after the first run hit its 5000 s bound under load) |
| `stills.py --twice` | 132 stills in 14 scenarios, byte-identical twice; min SSIM 0.9976 |
| `page-smoke.sh dist/rs-t4` (heap gate 116.6) | 14 of 15: row 1 (wall clock, 8 s) failed twice at load average 170-218 (startup took 5.1 s of the 8, so no `perf:` window closed; the script's note: it fails above about 27). A 16 s wall run of the same dist: exit 0, one `startup:` (heap 112.6 MB), 3 `perf:` lines, no rendering error |

## 6. PRACTICE on the page (Task 6)

**Ported** (flow.lisp PAUSE-KEYS / PAUSE-LABEL / PAUSE-DO, webhud.lisp WEBHUD-PAUSE; each names its source):

- `screens/mod.rs`: MODE's PRACTICE row plays (ruling M3b-R1's refusal, `Msg::Refused` and its log line gone). `PauseKey` gains
  `Reset` (RESET POSITION) and `Opt(practice::Opt)` (the ten option rows). `pause_keys` fills a `[PauseKey; PAUSE_MAX]`, PAUSE_MAX 15:
  PRACTICE's 14 rows plus CAMERA with two hands (PAUSE-KEYS appends `:camera` when `(and (vs-cpu-p) (not *one-hand*))`, PRACTICE
  included: the frozen page logs `duel camera CAMERA  BEHIND` from PRACTICE's pause, `pages/duel-practice.log`). `pause_label` writes an
  option row's label into a caller's `LabelBuf` (`practice::option_label`) and returns the fixed rows' strings. `pause_do` takes the
  row's DIR: RESET POSITION is `practice::reset`, an option row `practice::option_do` (which logs `duel practice <label>`). Left / right
  move CAMERA and the option rows (`(member k (cons :camera *practice-option-keys*))`), with the `:select` sound.
- `practice::option_do` (Task 2's) no longer allocates: the HP rows' CYCLE reads `*practice-hp*` in place (it collected a `Vec` per
  move: 8 allocations in the pause test before the fix, 0 after).
- `webhud.rs`: the rows S10 + i over a 15-slot array and one `LabelBuf`, at most 20 (WEBHUD-PAUSE's loop), V18 their count. The look
  side's pause (LHUD-PAUSE-UPDATE, -PZ-MEASURE, -PAUSE-POINTER) already held 20 rows: nothing to change there. SELECT's "CHOOSE THE
  DUMMY" (`menu_data::sel_title`, webui's mode 1) was already ported.
- duel-app: no MODE refusal lived there (it was `screens/`), so duel-app is untouched.
- DIVERGENCES §2's PRACTICE row is gone.

**Tests** (each failed before the change: the TDD run on the base sources):
- duel-look `tests/practice_page.rs` (the page's loop: `flow::frame`, `draw_frame`, `flow::frame_end`, the keyboard device):
  - `practice_confirms`: TITLE -> MODE -> PRACTICE -> SELECT, `sel_title` "CHOOSE THE DUMMY" at the second pick, the match seed line
    `PRACTICE ICHIGO vs KENPACHI NORMAL`, no refusal, 300 battle frames with the timer standing (base: refused, `VsCpu`).
  - `practice_pause_rows`: the 15 model rows against the frozen labels ("DUMMY  GUARD ALL" … "CAMERA  BEHIND"); each option row moved by
    the keyboard, the `duel practice …` lines in order (DUMMY both ways, COUNTER  J1 … DUMMY KONPAKU  1, P1 HP back to 100%), the
    AWAKEN row's `awaken level 50: awaken 50. sub 0. drive 0. awakened NIL`, the model's rows and cursor following, the record; RESET
    POSITION (unpaused, `duel practice reset`, the options kept); one-handed: 14 rows (base: 5 rows).
  - `pause_frames_allocate_nothing`: from the pause on, the cursor over the 15 rows, every option row moved right / left / right / left,
    P1 AWAKEN to DRIVE 50 (waiting: he has not awakened), the resume and 600 steps with the level waiting: 0 allocations (base: the cursor
    wraps at 5 rows, row 7 never reached; with only Task 2's `Vec` back: 8 allocations, the HP rows' four moves).
- duel-sim `tests/screens.rs`: `practice_is_refused` deleted, the other tests' "nothing refused" clauses with it.
- duel-sim `tests/practice.rs` `practice_step_allocates_nothing` (Task 2's carry, the waiting DRIVE level): RESET POSITION with P1
  AWAKEN on DRIVE 50, GAUGES INFINITE off, the DUMMY CPU and P1's stand-in searching: the warm-up pass (1 allocation in 3000 steps, 527
  steps waiting, 48 rollouts; the one allocation is P1's stand-in brain's first CPU slot in a rollout, `core_brain_step`'s `Vec<Slot>`),
  then the row chosen again (PRACTICE-AW-APPLY!: it waits again) and 3000 steps counted: 0 allocations, 57 steps waiting, 32 rollouts.
  The latch flips without P1 awakening on the live side in both passes: M5-R3's leak, seen natively.

**Found (not this lane's to fix):** after any new pair (RESET POSITION, RESTART, START-MATCH) the next rollouts allocate once more:
`mcts::rollout_start` keeps the last stand-in brain only when the snapshot still has the scratch's old entity ids, so a respawn drops it
and the next rollout boxes a new `Brain` (22,528 B + 6,504 B) and grows its `Vec<Slot>` again (seen: a second RESET POSITION's pass,
3 allocations). Reachable from the page through the pause's RESET POSITION; a VS CPU RESTART takes the same code path (expected from
the code, not measured). `cpu/mcts.rs` is in no M5 lane: for the lead to rule on.

**page-log-check rows 17-18**: duel-practice (640x360, 62 s) and duel-practice-fs-phone (`--mobile` 390x844 DPR 1, 55.1 s), Task 1's
flags (`pages/INDEX.json`), both pages, the combat / hash lines as row 1 and the LOG-MSG lines with PRACTICE's own (`duel practice`,
`duel setting`, `duel camera`: the `MSGRE` added to `pair`); minimum counts from the key's logs (38 / 21 LOG-MSG lines, 24 / 14 of them
`duel practice`, 43 / 52 combat, 7 / 2 hash; below the cut 6 / 1 hash lines: the last tick's line falls at it).

**Gates** (this lane's tree, f6f8f291; the page dist `dist/rs-t6` built from 47489b79, whose code f6f8f291 does not change):

| gate | result |
|---|---|
| `replay-gate.sh` plain / `--snap` / `--wasm` | 79 / 79 / 79 OK |
| `--live` / `--live --snap` / `--wasm --live` | 87 / 87 / 87 OK |
| `duel-tools cvc --check` cvc-tag / -h / -y | 88 / 193 / 224 lines equal |
| `ORACLE=… cargo test --release --workspace` | 505 passed, 0 failed, 3 ignored (503 + 3 new − `practice_is_refused`) |
| `duel-tools draw --check --exact`, all 134 | 131 exact (practice-pause now exact: 15 rows); battle-2001, battle-2025, cine-ic-kessa-getsuga within the tolerance (as before) |
| `cargo clippy --workspace --all-targets`, `--release`, duel-sim / -data / -look / -app on wasm32 | 0 warnings each |
| `script-sweep.py --only` duel-practice, -fs, -fs-phone, duel-sp-cues, duel-sp-break (Task 1's tool, run from its tree) | combat, hash and msg streams equal on all five; each FAILs on the debug stream alone (the page prints `debug N` for `debug cmd N`, §4.7's carry, duel-app page.rs: Task 7's lane). With the page's `debug N` lines mapped to `debug cmd N`, `--logs` on the same consoles: 5 PASS |
| `stills.py --twice` | 132 stills in 14 scenarios, byte-identical twice; min SSIM 0.9976 |
| `page-smoke.sh dist/rs-t6` | 14 of 15: row 1 (wall clock) at load ~190, as in every lane |
| `page-log-check.sh dist/rs-t6` | rows 1-18 PASS in one run (17: 43 combat, 6 hash, 38 LOG-MSG lines equal; 18: 52 combat, 1 hash, 21 LOG-MSG lines equal) |

duel-practice-cancel and duel-hisagi-j1-cancel (PRACTICE scripts too) have no key in `pages/INDEX.json` yet: not swept.

## 7. Page carries and the render scale (Task 7)

### 7.1 The render-scale ladder (M5-R7)

- **What.** `duel_app::page::RenderLadder` is render.c r_timing's quality half (engine/c/render.c 393-433), with its statics as fields
  in their C types (`t_prev`, `t_first`, `t_win`, `t_up`, `t_lock` f64; `backoff`, `win_sum` f32; `win_n`, `ok_wins`, `level` int) and
  its float ops in its order. `page::quality(level)` is render.lisp END-FRAME's ladder: level 0..5 = render scale 1.0 / 0.9 / 0.8 / 0.7
  with 8 per-pixel lights, then 0.7 with 3 and with 1.
- **Its signal.** `drive` (main.rs) calls `frame(coarse, now_ms())` once per update that ran a frame (the update draws its last frame),
  after the draw, so the level applies to the next frame, as END-FRAME sets `*render-scale*` / `*pixel-lights*` after `r_frame`. The
  time is `performance.now()`, emscripten_get_now's. `auto` is `TouchDeck.page.coarse`, which ONEHAND-INIT's `*coarse*` reads (page get
  0) and which turns `*auto-render-scale*` on (onehand.lisp 160). Off, the level is 0, as r_timing returns 0. The next update's
  `SceneInputs` carry the level's scale and lights (draw/frame.rs `fill_post` and `u[71]` already read them; gpu.rs `prepare` rebuilds
  the targets when `p[4]` / `p[5]` change).
- **Signature.** The brief names `frame(dt_ms, t_ms)`. The port takes `t_ms` alone and derives dt as r_timing does
  (`(float)(t - r_t_prev)`), so the two cannot disagree.
- **The two constants.** `*frame-budget-ms*` 18 and `*render-scale-min*` 0.7 are engine defvars, not in the extracted tuning, and
  nothing in the game sets them: `page::FRAME_BUDGET_MS` and `RENDER_SCALE_MIN`, with `// port:` lines.
- **The `perf:` line.** Its format and 2 s window stay. Its constant fields now report real values: `render-scale` and `pixel-lights`
  from the ladder's level (8 at level 0, the input value, as r_timing prints it, not the toon shader's 2), `draws` and `tris` from the
  last drawn frame (render/frame.rs `draw_queue` sums records and `count / 3` per record, as r_draw_queue and `r_tris` do; atomics
  beside `DONE`, `render::draw_counts`). The ladder is one `Resource`: `drive` walks it, `perf` reads its level (fix round 1: no
  second copy of the level).
- **Catch-up.** Under `?stills` the first ready update runs several title frames and the ladder sees one frame. Under `--fixed-dt` each
  refresh is 16.67 ms, under the 18 ms budget, so the ladder never moves there, on either page.

Test `page::tests::ladder_matches_r_timing`, each change worked out by hand in the test's comments:

| sequence | changes (t ms, level) |
|---|---|
| steady 30 ms from t 100 | (1120, 1) (2140, 2) (3160, 3) (4180, 4) (5200, 5), then level 5 holds (MAXLEVEL) |
| steady 15 ms from t 100000 | none |
| oscillation from t 100: 30 x 34, 15 x 670, 30 x 34, 15 x 1340 | (1120, 1) (11170, 0) (12190, 1) (32290, 0): the first step down locks to 11120 (r_t_up starts at 0), the up comes at the first good window past it (ok_wins counts on while locked); the second, 1020 ms after an up, locks 20 s |
| oscillation from t 100000: 30 x 34, 15 x 201, 30 x 34, 15 x 670 | (101020, 1) (104035, 0) (105055, 1) (115105, 0): no lock on the first step, a 10 s lock on the second |
| steady 21 ms with a 300 ms stall, from t 100000 | none: the stall is left out of the average (21), counted it would be 28.97 and step down at 101014 |
| auto off, steady 30 ms | 0 throughout |
| 250 ms frames (20) / 249 ms frames (5) from t 100000 (fix round 1) | none (each a stall: no counted frame) / (101245, 1) |
| steady 30 ms from t 0 (fix round 1) | (1050, 1) (2070, 2) (3090, 3) (4110, 4) (5130, 5): the call at 0 is no start, the clock starts at 30 |

`page::tests::ladder_quality`: levels 0..5 as the singles 1.0 0.9 0.8 0.7 0.7 0.7 (bit for bit) and 8 8 8 8 3 1 lights.

On the page: a wall-clock run (`run.mjs dist/rs-m5-t7 --mobile --size 390x844 --secs 30`, debug 2028 at 1 s:
Yamamoto's fight, SwiftShader at DPR 3 on a machine at load ~100+, so 250-400 ms frames, most of them left out as stalls) steps down as
r_timing would: its `perf:` lines read `render-scale 0.80 pixel-lights 8`, then `0.70 pixel-lights 8`, then `0.70 pixel-lights 1`
(draws 101-103, tris 16212-16532). Stepping back up needs frames under 18 ms, which SwiftShader never gives; the host test covers it.
Under `--fixed-dt` (every page check) the `perf:` lines stay `render-scale 1.00 pixel-lights 8` with the coarse pointer on (the
mobile-probe runs, the stills' `mobile`).

### 7.2 Key order

`drive` reads Bevy's `KeyboardInput` messages in order (`input::key_events`: a down that is not a repeat, an up; platform.c
`SDL_EVENT_KEY_DOWN` with `!e.key.repeat`, `SDL_EVENT_KEY_UP`), not `just_pressed` then `just_released`. A held key released and pressed
again in one update now ends down with its press (it ended up). Test `input::tests::release_then_press_in_one_update_ends_down`
(also pressed-then-released: a press, not down; and a repeat is no press). Bevy's own release of every key on a focus loss
(`KeyboardFocusLost`) is not a `KeyboardInput` message; `Game::window_events` releases them (platform.c's FOCUS_LOST), as before.

### 7.3 Small carries

- **The stamps past 64.** bridge.rs `TouchStamps::push` follows pf_touch_push's room rule: full, a move is dropped and anything else
  overwrites the last entry (it dropped the oldest). Test `bridge::tests::touch_stamps_past_64_follow_platform_c`: 65 events (a start,
  63 moves, then a 65th move dropped and a 65th end over the 64th entry); the oldest stamp is kept. Fix round 1 (the review's I1): the
  buffer is a per-update queue as pf_pump's is (`pf_ntev = 0` each frame): `drive` empties it after the update's `TouchInput` loop
  (`bridge::clear_touch_stamps`), so a stamp winit never delivers leaves with its update instead of filling the 64 entries for good
  (the old drop-oldest flushed such stamps; the room rule alone would not). Test `a_stale_stamp_leaves_with_its_update`.
- **The pads.** Measured on rs-m4b-release and the frozen page with a stubbed `navigator.getGamepads` returning five standard pads
  (W3C 0-4):
  - The frozen page (with `gamepadconnected` dispatched for each, which SDL's emscripten joystick needs) logs `gamepad 0` .. `gamepad 3`
    and no `gamepad 4`: pf_pad_added finds no free slot. The Rust page copies indices 0-3 (index.html's tick). Pad 4's A on the title
    does nothing on either page; pad 0's opens MODE on both.
  - The frame of lag: none. The rAF callbacks run `tick` (index.html) before `real` (winit's) in every refresh
    (`tick,real,tick,real,...`, a wrapped requestAnimationFrame), so the frame reads the copy made in its own refresh. The stub's first
    read of pad 0's press and the `duel -> MODE` line carry the same virtual time (4000.000). Each callback re-registers in its own run, so the
    order, once `tick` is first, holds; that winit's first request comes after index.html's (which follows `init()` in the same task)
    is what the run shows, not something this task proved from winit's source. The frozen page samples inside its frame (SDL_PumpEvents).
  - page-smoke row 16 pins both: one `duel ->` line after the stub, MODE, at pad 0's read time.
  - Gap, written up, not fixed: SDL slots pads by connection order, so with W3C index 3 empty and a pad at index 4 the frozen page opens
    it (slot 3); the Rust page never copies index 4. Closing it needs index.html to copy more indices and `Pads::pump` to slot any
    index (duel-sim pads.rs, outside this lane). Reached only by a fifth pad left after a lower one is unplugged.
- **`HwRef::Perfect`.** fighter.lisp's `*PERFECT-HW*` is a DEFPARAMETER built at load. `Match::new` now builds it once from the
  loaded knobs (`combat::perfect_hw`, `Match.perfect_hw`, beside `mirror_rim` in state.rs: one field, listed in `match_clone!`) and
  `hw_of(Perfect)` returns it: no lookup or panic path in the step (fix round 1; the first cut read the data's tuning at each hit), and
  never the match's live `knobs`. Test `combat::tests::perfect_hw_is_a_load_time_snapshot`: the knobs written to 999 / 99 /
  9 through `Arc::make_mut` leave the window at 60 / 36 / 8. No trace writes these knobs, so the gates do not move.

### 7.4 Write-ups

- **A real GPU failure's overlay.** index.html shows the overlay on the log lines Bevy / wgpu print when rendering stops (`Caught
  DeviceLost error`, `Caught rendering error`, `Quitting the application`, `render: pipeline N failed`) and on a wasm trap. page-smoke
  row 5 logs those lines through the page's console; headless Chrome cannot lose a real device (Bevy makes its own, out of the page's
  reach). What stays unchecked is that a real loss prints one of those lines. **The user's phone check:** with the game running, switch
  to other heavy apps until Android kills the GPU process, or turn the screen off for a minute, then come back: the page shows "The game
  stopped: ... Reload to continue." (or keeps playing), never a black or frozen canvas.
- **A scrolled-out canvas whose tab is then hidden.** winit sends `Occluded` only on a change, so a canvas scrolled out of view
  (`Occluded(true)`, ignored while the page is visible: M4a-R11) sends nothing when the tab is then hidden. index.html's
  `visibilitychange` latch (`bridge::page_went_hidden`, read by `take_went_hidden` at the next update) does not depend on winit, so the
  hide still reaches the game as platform.c's WINDOW_HIDDEN (page-smoke row 15 drives the hide, row 14 the scroll). What stays is a
  manual check in a real browser. **The user's phone check:** in a fight against the CPU, scroll the page (if it scrolls) or switch to
  another app and back: the fight is paused on return.
- **mobile-probe.py at DPR 1 and 3.** `tests/mobile-probe.py` reads no `--dpr` (it takes DIST only and runs run.mjs's `--mobile`, whose
  default is DPR 3). The script lacks the flag; DPR 1 ran from a scratch copy with only `"--dpr", "1"` added to its run.mjs call (and
  its log directory moved to build/p2-dpr1).
  - **DPR 1: ALL PASS** (every size and the insets: CvC framing 83/83 = 100 %, every set shot inside the band, text floor met).
  - **DPR 3: 23 FAIL (a finding).** Every size's CvC framing fails (0-7 %), and most set shots. The game sees a 390x844 *physical* window
    at density 3 (`duel frame 390x844 (css 130x281)`), where the frozen page sees 1170x2532 (`platform: 1170x2532 px (density 3.00)`):
    the boxes are laid out for a 130 x 281 CSS screen. The cause is the page's surface, not the game: winit sizes the canvas from
    `ResizeObserver`'s `devicePixelContentBoxSize`, and headless Chrome 158 under run.mjs's `Emulation.setDeviceMetricsOverride` reports
    it as 390 at `devicePixelRatio` 3 (probed: `devicePixelContentBoxSize` 390, `contentRect` 390, `canvas.width` 390, dpr 3), so the
    backing store and Bevy's `physical_width` stay in CSS px while `scale_factor` is 3. SDL (the frozen page) multiplies the CSS size by
    `devicePixelRatio` itself. The draw key's DPR scenes (touch-fight-dpr at 1024x2216, DPR 2.625) are exact natively, so the game's
    portrait camera and deck are right when the surface is. Whether a real phone's Chrome reports `devicePixelContentBoxSize` in device
    pixels (the spec says it does) is not provable headless. Not fixed here: a fix would size the surface by `clientWidth x
    devicePixelRatio` against winit's own observer (Bevy's window plumbing), and the headless case may be the emulator's alone.
    Checked after: rs-m4b-release shows the same 390 backing store at dpr 3 (the failure predates this task), and the frozen page's own
    `#canvas` gets `devicePixelContentBoxSize` 390 too under the same emulation (its backing store is 1170x2532 only because SDL sizes
    it from CSS px x dpr): the emulator reports CSS px for every element, so this is an emulator artifact unless a real phone does the
    same; the phone check decides.
    **The user's phone check:** on the phone, 6 s after load the console line `page: canvas WxH css CxD dpr R` must show W = C x R
    (e.g. 1080x2340 for 360x780 at 3); visibly, the thumb deck and the HUD at their usual size and the picture sharp, not a third of
    the size or blurred.

### 7.5 Rows to close elsewhere (for the lead)

DIVERGENCES.md is not in this lane. Suggested edits:
- §2 `*auto-render-scale*` row: closed by M5 Task 7 (the ladder on r_timing's signal, M5-R7; this section).
- §2 `HwRef::Perfect` row: closed (a load-time read, §7.3).
- §2 the fingers' stamps row: add that the stamp buffer's overflow follows pf_touch_push (§7.3).
- §2 the pads row: add the index-4 gap of §7.3 (SDL slots by connection order).
- §2 (or §4) a new row, the ladder's catch-up: `?stills`' first update runs several title frames, and the ladder sees one frame with
  the summed dt where END-FRAME calls r_timing per frame (the extra frames' dt about 0). Harmless today: one frame under 250 ms cannot
  lift a 1 s window past 22.5 ms (about 21.7 at most), and under `--fixed-dt` the ladder never moves.

### 7.6 Gates

Run on bevy-m5-t7 (a9735474 + this section's docs), the release dist `dist/rs-m5-t7` from `tools/port/build-web.sh duel-app
dist/rs-m5-t7 release` (index.wasm 40,371,334 B, index.gzip.wasm 10,756,856 B), on a machine shared with three other lanes (load
86-220 throughout).

| gate | expected | result |
|---|---|---|
| `tools/port/replay-gate.sh` (also `--snap`, `--wasm`) | 79 OK | 79 / 79 / 79 OK |
| `replay-gate.sh --live` (also `--snap`, `--wasm --live`) | 87 OK | 87 / 87 / 87 OK |
| `duel-tools cvc --check` cvc-tag / -h / -y | 88 / 193 / 224 lines | 88 / 193 / 224 lines equal |
| `ORACLE=… cargo test --release --workspace --no-fail-fast` | 475 + the new, 0 failed, 3 ignored | 479 passed, 1 failed, 3 ignored: the five new tests pass; the failure is duel-look `meshes_match_key`'s count (134 scenes against its 131), the shared key having gained Task 1's `practice-hud` / `-phone` / `-pause` while this ran: not this lane's |
| `duel-tools draw --check --exact`, the 131 pinned scenes (Task 1's three new ones left out) | 128 exact + the known three | 128 exact; battle-2001 (fxa 1.86e-9), battle-2025 (2.98e-8), cine-ic-kessa-getsuga (3.73e-9) at the first frame over 0, as before; sound equal and `allocs 0` / `draw_frame allocs 0` in all 131 |
| `cargo clippy --workspace --all-targets` (also `--release`; the four crates on wasm32 with build-web.sh's RUSTFLAGS) | 0 | 0 / 0 / 0 |
| `tools/port/page-smoke.sh dist/rs-m5-t7` | 16/16 | 15/16: rows 2-16 PASS (row 16 new); row 1 (the 8 s wall clock) FAIL, three times (the last at load 139), as on rs-m4b-release beside it: no `perf:` line in 8 s at load 160+ (the frozen page did not reach its GPU device in 10 s either); its header says row 1 fails above a load of about 27. Row 2's last `perf:` line shows the real fields: `render-scale 1.00 pixel-lights 8 \| draws 145 tris 18600` |
| `tools/port/page-log-check.sh dist/rs-m5-t7 $ORACLE/frozen-dist` | rows 1-16 PASS | rows 1-16 PASS (row 3 / 9 the keyboard through the new key order; 7 / 8 the touches through the new stamp rule) |
| `stills.py --rust dist/rs-m5-t7 --twice --jobs 4` | byte-identical twice, none under 0.98 | 132 stills in 14 scenarios, every Rust still byte-identical over the two renders; none under 0.98, minimum SSIM 0.9976 (cvc-hk w0-0, as at M4b) |
| `tests/mobile-probe.py` | PASS at DPR 1 and 3 | DPR 1 ALL PASS (scratch copy, see §7.4); DPR 3 23 FAIL, the surface's size under headless emulation (§7.4) |

