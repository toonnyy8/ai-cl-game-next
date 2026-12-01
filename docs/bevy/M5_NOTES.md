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
