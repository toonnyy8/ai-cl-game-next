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
