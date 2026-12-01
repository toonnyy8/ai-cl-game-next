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

## 5. The look-side debug commands (Task 5)

### 5.1 The route

- A `LOOK_RANGES` row's command goes to the look as `LookEvent::DebugLook { code }` (duel-sim `look.rs`, one variant), queued by
  `debug::ranges::dispatch` when the winning row is a look row (not a pending one). It rides the frame's look queue as 87448 / 87480's
  `KitProbe` does: in program order with the frame's other looks, after DEBUG-COMMAND's prologue (the held cinematic's rule), and in
  every driver that has a `Scene` (the page, `duel-tools draw`, the tests). Nothing in duel-app changed for it: the page prints a probe's
  `Scene.lines` after `msgs`, as before.
- duel-look `draw/debug.rs` applies it (`apply`): the switches (`Scene.dbg`), the post knobs, the consing probes (`draw/consing.rs`);
  the kits' look halves `ken_probe` / `ichigo_probe` are reached from `kits::probe` (Task 4's no-op arms), and Ichigo's three debug
  cinematics' looks from `cine/ichigo.rs` (`IcCine::Flame / Clip / Pose`).

### 5.2 The rows

| range | Lisp | port |
|---|---|---|
| 2103 | `*hitboxes*`, DRAW-HITBOXES in DRAW-SCENE after CINE-DRAW | `draw::debug::draw_hitboxes` (DRAW-CIRCLE, DRAW-VOL without a target, the reach line, the hazards' rings), at SLOW-DRAW's places |
| 2104 | `*intents*`, DEBUG-HUD (HUD-DRAW's last form) | `debug_hud`: each brain's `act` (`~a`: no colon) centred over 2.7 m, UI-TEXT at the UI scale with its shadow; no `String` (UI-TEXT moved from duel-app `game.rs` to `canvas::ui_text`, both callers share it) |
| 2120-2123 | `*no-draw*` k: 0 HUD-DRAW, 1 the fighters, 2 the stage, 3 HAZARD-DRAW and CINE-DRAW | **a sim row** (`Match.no_draw`): CINE-DRAW's DURING forms write sim state, so `flow::frame_headless` skips it too; `draw_frame` reads all four |
| 2328 2329 2390 2391 2392 2519 | the consing probes, GRIP-DRIFT-CHECK | no-ops: DIVERGENCES §2, **for the lead's ruling** (below) |
| 2507 | `*hand*` flipped for the run (APPLY-SETTINGS sets it again on a SETTINGS write) | **a sim row**: `Settings.left` is `*hand*` (set by `apply_settings`, flipped by 2507); the deck (`touch::onehand`), WEBHUD's v[42] and the `duel page:` line read it |
| 2509 | `*lhud-shapes*` NIL -> T -> :BACK | `hud::cards` `shapes_card` (all twelve cells; :BACK's slab on the back layer and `*render-transparent*`) |
| 2514 | `*scene-transparent*` | dead in the frozen game (WEBUI-SYNC writes it again in FLOW-UPDATE before a draw): a no-op |
| 2515 | WEBHUD-CONSING | its first WEBHUD-SYNC, then its two lines (every count 0) |
| 2518 | `*lhud-still*`, LHUD-DRAW's last form | `hud::cards` `card` + `card_demo` (the hot boxes framed under the menus' mouse; `*lhud-demo-st*` in `Hud.cards`) |
| 2520-2599 | `(camera-shift-x *camera*)` | dead in the frozen game (GAME-FRAME zeroes it before the camera): a no-op |
| 88000-88003, 88010-88020 | `*soft-flame*` k, `*flame-alpha*` n / 10 | `Post.soft_flame` / `Post.flame_alpha`: draw/frame.rs already held them as fields with the defaults 2 / 0.8, so frame.rs (Task 7's file) is **not edited** |
| 71000 (KitProbe) | `*reiatsu-glass*` see-through <-> opaque | `fx.knobs.glass` [3 3 2 2 3] <-> 0 |
| 2365 | FORCE-SPECIAL 65's `(emit :rung *p1* t)` | an EMIT (`Event::Rung`, fix round 1), FEEDBACK-SYSTEM's `:rung` arm in `fx/feedback.rs`: his Shikai's branch, TIER-UP and RYOTE (small, his side) |
| 74906 / 74907 (KitProbe) | ICHIGO-LOOK-CONS-CHECK / ICHIGO-HUD-CONS-CHECK | the draws run (10 cloak poses, 30 ICHIGO-DRAWs standing / at K1's / RANGETSU's first hit on a copy of the match; 10 ICHIGO-DECKs) into `Scene.pre_out`; their constant `duel ichigo … consing` lines (every count 0) are the sim's `m.log` lines, after ICHIGO-TEST 7's for 74907 (fix round 1) |
| 74989, 74990-74999, 86140-86199 (KitProbe) | `*ic-pose-ang*` + 90 mod 360; ICHIGO-POSE's PLAY-CLIP at speed 0; `*ic-clip-t*` / `*ic-clip-test*` | `Scene.dbg.ic`; the pose clip by `Scene::clip` after IC-POSE-CINE's CineAt (queue order checked) |
| IC-FLAME / CLIP / POSE-CINE | their AT 0 (card, SHOT-ON, LENS 42, the clips) and the flame's DURING (IC-FLAME-PREVIEW: IC-FLAME-SHEETS x 9 and a light) | `cine/ichigo.rs` `ic_preview_at`, `ic_flame_preview`, `ic_flame_sheets` |
| 2109 | TOGGLE-CAM | no camera half: SET-CAM-BEHIND's `*cam-cut*` is already the `CamCut` look (Task 4's finding) |
| 2600-2699 | `*red-threshold*` | a sim knob (Task 4) |

**Against the brief:** 2120-2123 and 2507 move from `LOOK_RANGES` to `RANGES` (the union test is unchanged: 72 + 2 sim rows, 17 - 2
look rows); 2514 and 2520-2599 are dead writes in the Lisp; 2109, 2516 and 2600-2699 are not look rows (Task 4); "88018 / 88020" are two
commands of 88010-88020.

### 5.3 The consing probes (for the lead's ruling)

2328 / 2329 / 2390 / 2391 run their looks 10 or 100 times on stand-ins and log ECL's consed bytes; their draws reach retired kits'
looks the port does not have (VFX-RIFT, MOVE-BEATS' KE-CHARGE ghost, BCAP-EXIT, BRUSH-LINE, %ROLL-UP, the old :heat aura). 2519 logs
wall-clock ms and vertex counts of 33 HUD / menu views under forced state. 2392 samples the grip clips' FK (an art analysis like the
viewers of M5-R6). None of their lines starts with `duel ` (the page key's msg stream) and no script sends them. They are no-ops with a
DIVERGENCES §2 row; porting them is about 500 lines kept only for these probes, and the property they measure (0 B a frame) is the
port's 0-allocations test.

### 5.4 Tests and gates (on b6a0a272 + this note; the page dist `dist/rs-t5` built from b6a0a272)

| gate | result |
|---|---|
| `ORACLE=… cargo test --release --workspace` | 506 passed, 0 failed, 3 ignored (503 + duel-look `tests/debug_looks.rs`' 3: `switches_and_knobs`, `overlays_draw`, `kit_probes`; the I4 test `a_pending_job_sees_a_commands_globals` now also asserts 74507's `window_override` in the job's slot) |
| `cargo clippy --workspace --all-targets`, `--release`, duel-sim / -data / -look / -app on wasm32 (build-web.sh's RUSTFLAGS) | 0 warnings each |
| `replay-gate.sh` plain / `--snap` / `--wasm` | 79 / 79 / 79 OK |
| `--live` / `--live --snap` / `--wasm --live` | 87 / 87 / 87 OK |
| `duel-tools cvc --check` cvc-tag / -h / -y | 88 / 193 / 224 lines equal |
| `duel-tools draw --check --exact`, all 134 | 130 exact; battle-2001, battle-2025, cine-ic-kessa-getsuga within the tolerance and practice-pause (Task 6's), as on 28e96e9f |
| `stills.py --twice` | 132 stills in 14 scenarios, byte-identical twice; min SSIM 0.9976 |
| `page-smoke.sh dist/rs-t5` | 15 / 15 (row 1 passed this time) |
| `page-log-check.sh dist/rs-t5` | rows 1-16 PASS (1-14 in one run, which then hit its 9000 s bound at load ~120; 15-16 rerun with `ROWS`) |
| duel-touch-left.json on the Rust page (`--mobile --size 390x844 --dpr 1`; no page-log-check row runs it, and the hand moved to `Settings.left`) | its five `duel ` lines equal the key's `pages/duel-touch-left.log` (the page prints `debug 2105` for the key's `debug cmd 2105`, §4.7's carry) |
| `script-sweep.py --only` | not run: Task 1's tool is not in the tree. It could not see these rows anyway: duel-stake's `webhud` lines and the flame knobs leave nothing in the key's streams |

**The draw key for the new rows (Step 2).** `gen.py`'s own `draw_scene` recorded four scenes from the frozen image into a scratch key
(nothing pinned; ORACLE_OUT in the scratchpad, the lead checkout's root and its `build/simgate/muslm.so`), each twice, identical:
t5-hitboxes (2004 with 2103 + 2104 at frame 10, frames 0-400/20), t5-softflame (88001, 88014, then 84000), t5-cards (2500, 2509, 2518,
2509), t5-nodraw (2500, 2121, 2120, 2123, 2122). `duel-tools draw --check --exact --arrays fu,p,fxa,fxb,ui,ft,hb,hk,rng`: t5-cards,
t5-nodraw, t5-softflame exact, sound and vpad equal; t5-hitboxes within the tolerance: fxb max 1.81e-7, the first difference one ulp
of a y on P1's hurt ring at frame 320 (about 1.5 ulp at |y| 1.5). The ring's y is `p[1] + 0.05` / `p[1] + hurt-h` in singles as in the Lisp, so the ulp is P1's drawn height there, which also feeds his meshes in the excluded `dq`: most likely the same drawn-position drift that keeps battle-2001 / battle-2025 inside the tolerance (not traced further). `dq`
is left out: the weapon meshes' ids depend on the recording process's memory layout (draw.lisp's own comment on `*dw-cmds*`), so a
scratch recording's ids do not match the pinned meshes.json (frame 0's record 65: KAZESHINI's id in the key, ZANGETSU-LONG's here).
The scenes could be added to draw-scenes.json by Task 1's lane if the lead wants them pinned.

### 5.5 Edits outside the lane (M5-R10), each the smallest the port needed

- duel-sim: `look.rs` (the `DebugLook` variant), `debug/ranges.rs` (`dispatch` queues it; 2120-2123 / 2507 moved into `RANGES`),
  `state.rs` (`Match.no_draw`, `Settings.hand` / `left`), `settings.rs` (`apply_settings` sets `left`; the page line reads it),
  `flow.rs` (`frame_headless` skips CINE-DRAW under `no_draw[3]`), `debug/mod.rs` (the I4 test).
- duel-look `hud/webhud.rs` (Task 6's file): `hand_row` gone, v[42] reads `settings.left`, `at_stake` `pub(crate)` for 2515's line.
  `hud/model.rs` (`*LHUD-STAMP*` in `Tweens`), `hud/battle.rs` (`Hud.cards`), `draw/yama/shikai.rs` (its DRAW-CIRCLE copy replaced by
  the shared one in `draw/debug.rs`), `touch/onehand.rs` (`left_hand` reads `settings.left`).
- duel-app `game.rs`: UI-TEXT moved to `duel_look::canvas::ui_text` (the page's stop text and 2104 share it).
- The page prints a look probe's `Scene.lines` before the frame's `m.log` (duel-app `main.rs`), so a sim line of an earlier command in the
  same frame prints after a probe's line: one route-level DIVERGENCES §2 row (fix round 1). 74906 / 74907's lines are constants and moved
  into the sim's log, which gives the Lisp's order; the probes formatted from look state (87448 / 87449, Hisagi's 83901 / 83902) keep it.

### 5.6 Fix round 1 (the review's Important 1-2, Minors 3, 4, 5, 7, 8) and its gates (on 003f7616)

2365's `:rung` is an EMIT (`Event::Rung`, the `:rung` arm in `fx/feedback.rs`); 74906 / 74907's constant lines are the sim's `m.log`
lines; 2515 runs its first WEBHUD-SYNC; the probe arms are explicit (`unreachable!` past them); `no_draw_3_skips_cine_draw_headless`
(duel-sim: KEN-KR-KIKON-CINE's DURING blow-away skipped under 2123 in `frame_headless`, back after a second 2123) and a 2122 check in
`overlays_draw`; DIVERGENCES §2: the 2365 / 2515 rows gone, one route-level row (`Scene.lines` before `m.log`), the consing row's
leftovers completed.

| gate | result |
|---|---|
| `cargo test --release --workspace --no-fail-fast` | 506 passed, 1 failed, 3 ignored: the failure is duel-look `meshes_match_key`, which pins 134 scenes while the shared ORACLE now holds 135 (another lane's `practice-pause-phone`, added 09:37); nothing of this branch |
| clippy debug / `--release` / wasm32 x4 | 0 / 0 / 0 |
| replay plain / `--snap` / `--wasm` | 79 / 79 / 79 OK |
| `--live` / `--live --snap` / `--wasm --live` | 87 / 87 / 87 OK |
| cvc | 88 / 193 / 224 lines equal |
| `draw --check --exact`, all 135 | 130 exact; the 3 known KESSA C scenes within the tolerance; practice-pause and the new practice-pause-phone (Task 6's PRACTICE pause rows, not on this branch) |
