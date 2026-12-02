# M6 notes: the switch-over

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
