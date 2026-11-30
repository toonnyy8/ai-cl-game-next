# M5 notes: the parity sweep (one § per task, as M4B_NOTES)

## 4. The debug registry and the sim-side commands (Task 4)

### 4.1 The registry as data (M5-R1)

- **The data was already there.** `rs/duel-data/data/debug_ranges.json` (underscore, not the plan's `debug-ranges.json`) has been an
  extracted data file since M0 (cf8eb3ec, `extract.lisp` X-DEBUG-RANGES: every `engine::*debug-ranges*` row after load, `[lo, hi,
  handler-symbol-or-null]`, 90 rows), inside the float checksum and loaded as `Data.debug_ranges`. A re-extraction from the frozen image
  (`build/simgate/duel.fas` of lisp-freeze, `extract.lisp all` into a scratch directory) gives every data file byte-identical, so no data
  file, pin or checksum changed.
- **`duel_sim::debug::ranges`**: `RANGES` (71 sim rows, low then high, each `Range { lo, hi, f }` with the handler it ports), `LOOK_RANGES`
  (17 rows whose handler is all look), `PENDING_TASK2` (2800-2815, PRACTICE-CANCEL-SCENE) and `PENDING_TASK3` (81030-81033, the masher):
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
| 2505-2506 | LHUD-SCENE (2506 in PRACTICE) | 2505 existing; 2506 goes through `lhud_scene_mode` to START-MATCH's PRACTICE, which is Task 2's (`unported!` there until it merges) |
| 2510-2512 | P1's pointer | existing (now a halt without P1) |
| 2516 | P1 knocked down | new (sim, not look: SET-REACTION) |
| 2600-2699 | `*red-threshold*` | new (sim, not look: a rule knob `rules.rs` reads, in `*debug-knobs*`) |
| 2610-2612 | BURST-BURN-TEST | new |
| 2820-2822, 2823-2826, 2827-2828 | the SP scenes | new |
| 2829-2833 | the CPU's control scenes | new: 2829 2830 2831 2833; 2832 (PRACTICE's DUMMY CPU) left `unported!` for Task 2 |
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
  `tests/kit.rs`). `probe` and `god` are not snapshot roots in the Lisp; Rust clones them
  with the match, so a rollout cannot leak a probe's end into the live match as the Lisp could (unreachable: the probe's P2 brain is off,
  no CPU job runs; §2 row).
- `flow.rs`: GOD-UPDATE and PROBE-UPDATE at the end of `sim_core` (SIM-STEP's and SIM-STEP-LEAN's place); DEBUG-KNOBS-LINE after START-MATCH's
  seed line; `frame` returns false on a halt (at its start, and right after the command that set it: SHOW-FATAL ends the frame).
- `ichigo/cine.rs`: IC-FLAME-CINE, IC-CLIP-CINE, IC-POSE-CINE as `IcCine::Flame / Clip / Pose` (`:len 9999 :hold 1`; the sim half is the
  flame's and the clip's frame-0 FACE-EACH-OTHER at 9 m); `duel-look`'s two `IcCine` matches take them as no-ops (Task 5 draws them).
- `debug::set_kit_x` generalises Hisagi's (`hisagi/debug.rs` keeps its own copy: Task 2's file).
- Visibility only: `screens::toggle_cam` and `hisagi::debug::{steal_scene_fs, steal_fs_line}` are `pub(crate)`.
- START-GATE reads `*PAIRS*` from tuning.json (ROSTER-PAIRS at load); a retired pairing has no kit: the gate halts when it opens on one,
  and is cut before one later in its list (§2 row). `gate.rs` START-PAIR-GATE: a retired slot is no kit (it panicked in START-MATCH).

### 4.4 Halts (M5-R4 a)

`Match.halt`, set only by a debug handler between steps (`scenes::halt`): 2393 without fighters, 2311 / 2510-2512 without P1, 2314 / 2516 /
2820-2830 without fighters, 2833 without P2's brain, ICHIGO-TEST past its rows, 84000-84099's gauges clause without P1, START-GATE opening on a
retired pairing, START-PAIR-GATE on a slot with no kit (`gate.rs`), YAMA-DEBUG's segment out of form (`yama/debug.rs`). duel-app shows it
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
