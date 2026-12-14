# The Bevy port's backlog (M6 Task 7, ruling M6-R14)

Every carried minor that M6 Task 7's tidiness batch did not take, one line each, with its source. It replaces the scattered "carried to
M6" lists of M5_NOTES §11.3 and the M5 final review's deferred list. None changes a result or a gate. A line is checked against the code
of its time, not re-checked here unless it says so. "Leaves with the Lisp" marks a line whose file Task 9 deletes (M6-R8): it closes then.
Done in Task 7 and so not listed: the masher's tables, the fifth pad, the final review's M1 / M2 / M5 / M6, M5 Task 11's two review minors,
`SlowDraw.now` (M6_NOTES §7).

## Sim (duel-sim)

- `rules.rs` is not generic over `combat::Queue` (Queue still in combat.rs). (M1_NOTES §10, via M5_NOTES §11.3)
- `Str`'s PRIN1 escapes are not ported. (M1_NOTES §10, via M5_NOTES §11.3)
- The hazard owner's NIL arm. (M1_NOTES §10, via M5_NOTES §11.3)
- `Store::insert` has no alive check. (M1_NOTES §10, via M5_NOTES §11.3)
- `bits_line` / `hash64` allocate (hashline.rs, outside the step). (M1_NOTES §10, via M5_NOTES §11.3)
- `f_min` / `f_max` have no ±0 test vectors. (M1_NOTES §10, via M5_NOTES §11.3)
- The knob list has no compile-time link to the Lisp's names. (M1_NOTES §10, via M5_NOTES §11.3)
- No `tests/systems.rs`. (M1_NOTES §10, via M5_NOTES §11.3)
- `stun_weight(&str)` takes a string (rules.rs). (M1_NOTES §10, via M5_NOTES §11.3)
- hazards.rs writes one state twice. (M1_NOTES §10, via M5_NOTES §11.3)
- `nth_as`'s `expect` (DIVERGENCES §2). (M1_NOTES §10, via M5_NOTES §11.3)
- Two tests check port-computed expectations, not the key's. (M1_NOTES §10, via M5_NOTES §11.3)
- `Kind::of_hit` panics on an unknown kind. (M3a ledger, via M5_NOTES §11.3)
- `LookQueue::push` is `pub`. (M3a ledger, via M5_NOTES §11.3)
- `kit.face`. (M3a ledger, via M5_NOTES §11.3)
- `hint_on` scans. (M3a ledger, via M5_NOTES §11.3)
- M4a Task 3's 83007 test drives `move_commands` directly. (M4a's own, via M5_NOTES §11.3)
- M4a Task 5: `mc_defer_p` recomputes BEST (cpu/mcts.rs). (M4a's own, via M5_NOTES §11.3)
- M4a Task 8: per-frame JSON tuning lookups. (M4a's own, via M5_NOTES §11.3)
- M4a Task 9: a dealloc in `adopt`'s swap branch. (M4a's own, via M5_NOTES §11.3)
- M4a Task 10: a process-global latch static. (M4a's own, via M5_NOTES §11.3)
- M3b Task 7: the recogniser's default knobs are hand-copied. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 7: PORTRAIT-P has two sources, ONE-HAND-EFFECTIVE-P two copies, CORE-TOUCH-P three in core_sim.rs. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 7: `rv_holding_p` is dead. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 7: `Match.thumb` carries look-only data. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 7: `ring` underflows with no seals (every kit has seals). (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 7: canvas.rs and core_sim.rs are over ~600 lines. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 8: the W3C pad shape lives in duel-sim. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 8: `sdl_of_w3c` slices past `W3C_NB`. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 8: `TouchDeck::read`'s `expect` for P2. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 8: the page store sits in `cpu::fq`. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 9a: `force_special`'s dummy distance. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 9a: a missing battle handled two ways. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 9a: `try_kit_command` is `pub`. (M3B_NOTES §11, via M5_NOTES §11.3)
- The RNG chase: the wasm branch of `mod_f32` has no wasm-run test. (M3B_NOTES §11, via M5_NOTES §11.3)
- The debug handlers' older descriptive halt texts (DIVERGENCES §2's row: `debug 2393 without fighters`, `debug 2833: P2 has no brain`, …) are not ECL's; M6 Task 7 probed only the sites it turned from panics into halts. (M6 Task 7, M6_NOTES §7)
- PORTRAIT-TEST 2702 without fighters panics at `expect("P2")` (rs/duel-sim/src/debug/mod.rs:190) and 2704 reads `pos_of`'s zeros, where the Lisp errors (`(pos-of nil)`): both want M2's halt with a probed ECL text. Found while closing M2 for 2701 / 2703. (M6 Task 7, M6_NOTES §7)
- The strategy layer's JSON interpretation (`plist_get`, `strat_ante`, `strat_value_of` and their `memcmp`) is 15-25 % of wasm32's profile samples: a table built at load would take it. (M6 Task 6, M6_NOTES §6)

## Looks and the page (duel-look, duel-app)

- scene.rs:19 says CSS pixels where they are physical. (M3a final review, via M5_NOTES §11.3)
- 86110's hold frame. (M3a ledger, via M5_NOTES §11.3)
- `anim_crossfade_blends`. (M3a ledger, via M5_NOTES §11.3)
- The Nomi body and Oni's glows (Task 7's unreached looks). (M3a ledger, via M5_NOTES §11.3)
- draw's INDEX unwraps. (M3a ledger, via M5_NOTES §11.3)
- AURA-CAP-UPDATE and `*no-draw*`. (M3a ledger, via M5_NOTES §11.3)
- SLOW-DRAW's proofs are prose, not tests. (M3a ledger, via M5_NOTES §11.3)
- M4a Task 6: two `LookTable`s. (M4a's own, via M5_NOTES §11.3)
- M4a Task 11: three cosmetic minors. (M4a's own, via M5_NOTES §11.3)
- art.rs's three doc comments quote stale art.lisp line ranges (PORTED.md gives the frozen file's lines). (M4b, via M5_NOTES §11.3)
- M3b Task 3: stale comments (tests/draw.rs:103, draw.rs:18's exit-2 line). (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 3: the charset check scans Rust literals. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 4: `HudGpu::draw`'s `back: bool`. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 4: hud.rs and gpu.rs import each other. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 4: the blend test checks blend 4's colour factors only. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 5: `floats_but_one_run` accepts any contiguous span. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 5: draw.rs re-implements ONEHAND-INIT's settings. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 5: ten `self.md.clone()` `Rc` bumps a frame in the menu views. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 6: index.html makes a `Float32Array` view per pull. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 6: the bank-into-mixer loop is written three times and the keyed-frame compare twice. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 6: `audio::key` and the recorder ship in the page library. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 6: no `startup:` line if the game stops before its first frame. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 7: RF5's mid-match DPR / insets change is unkeyed. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 8: no automated wake-lock / MANUAL check. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 8: the pads-buffer layout as literals in index.html. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 8: menu.rs's hard-coded pad buttons. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 8: the HAND row searched three times. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 8: the non-number `soulduel.*` case and the `pads: off` line not asserted. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 9b: page-smoke row 6 drives only the fallback branch. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 9b: the cut model against `PageClock` past `TITLE_CATCH_UP`. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 9b: the draw gate's mask covers SELECT only. (M3B_NOTES §11, via M5_NOTES §11.3)
- M3b Task 9b: row 9's `t=1` reasoned, not measured. (M3B_NOTES §11, via M5_NOTES §11.3)
- Page code 1's one-shot and exit-7 paths are unexercised. (M3b Task 1, via M5_NOTES §11.3)
- No match-end vpad read after RESULTS in touch-hold. (M3b Task 1, via M5_NOTES §11.3)
- The playtest list gains "alt-tab away and back on the desktop: the fight is paused, then the keys work" (the focus fix is proven with a stubbed `document.hasFocus` only). (M5 final review M4)

## Tools and gates (duel-tools, tools/port)

- The replayer's B-before-H order, turbo stop and injector seat. (M1_NOTES §10, via M5_NOTES §11.3)
- duel-tools main.rs's `#[allow(dead_code)]`. (M1_NOTES §10, via M5_NOTES §11.3)
- `replay-gate.sh` needs bash >= 4.4. (M1_NOTES §10, via M5_NOTES §11.3)
- stills.py has no test of its own logic, does not clear stale output directories and has no 0.98 threshold in the tool. (M3b Task 10, via M5_NOTES §11.3)
- The idle scenes share `.au` / `.vpad` hashes (not coverage). (M3b Task 1, via M5_NOTES §11.3)
- M3b Task 5: the alloc test's warm-up comment and its missing post-warm rollout count. (M3B_NOTES §11, via M5_NOTES §11.3)
- The RNG chase: the catch-up assumes `now_ms == raf x frame`. (M3B_NOTES §11, via M5_NOTES §11.3)
- The RNG chase: draw-scenes.json lost its trailing newline. (M3B_NOTES §11, via M5_NOTES §11.3)
- lispless-check shares the calling tree's rs/target read-write: never run it alongside that tree's cargo. (M6 Task 2 review)
- The test-vector file's header, parser place and missing rows. Leaves with the Lisp (cl-vectors.lisp). (M1_NOTES §10, via M5_NOTES §11.3)
- The machine-specific oracle fallback. (M1_NOTES §10, via M5_NOTES §11.3; M6 Task 3's `oracle_dir` replaces it)
- The oracle pin's commit field. (M1_NOTES §10, via M5_NOTES §11.3)
- simlib's shared `.tmp`. Leaves with the Lisp (simlib.py). (M1_NOTES §10, via M5_NOTES §11.3)
- gen.py: INDEX `-dirty`, the default settings line, `f[10]`, `.run2.*` never cleaned, the mismatch list named `same`. Leaves with the Lisp (tools/port/oracle/). (M3a ledger and M3b Task 1, via M5_NOTES §11.3)

## Tests to strengthen

- The cross-rate H-line test covers 2 of 5 Kikons (rs/duel-sim/tests/ken.rs ~588). (M6 Task 11 review)
- The visual no-change test does not assert the cinematic ended (rs/duel-app/tests/game.rs ~120). (M6 Task 11 review)
- "Turbo included" for `cine_during_per_step` is untested. (M6 Task 11 review)
- 0 allocations with the rulings on is read, not measured. (M6 Task 11 review)

## Performance and open measurements

- `practice_aw_live` costs a little rollout fidelity: a rollout no longer applies the P1 AWAKEN row. (M6 Task 11 review)
- KK / HK / the Yamamoto pairings and wasm32's 2-4 % against native need a quiet rerun of M6_NOTES §6.1's method (load 45-350 there). (M6 Task 6, M6_NOTES §6; M4A_NOTES §8.2)

## Docs

- AGENTS.md's repo map does not list M5_NOTES or the M5 plan (Task 8 rewrites it). (M5 final review M7)

## From M6's final review (2026-12-03, Minors; the full text in the review's M1-M9)

- `ORACLE=none`'s `skipped:` line is eprintln, captured by cargo on a passing test: visible only with `--nocapture`; print it once per run (a build-time note or a test that fails loudly under `--include-ignored`). (M6 final review M1; duel-sim lib.rs:71)
- index.html writes a bare `8 * REC` pad records beside `pads::W3C_NPAD`: export the count through the bridge so a lowered constant cannot write past the static. (M6 final review M2)
- The stall guard has no regression row: add a page-smoke row `?stills&stall=600` expecting run.mjs exit 3; consider keeping `?stall` out of the release page. (M6 final review M3)
- `tests/scripts/duel-view-yama-*.json` index a viewer build with Yamamoto's clips (only on lisp-archive): under `?view` their numbers wrap into the 196 clips; drop them or append his clips after 195 (Task 5's ruling). (M6 final review M4)
- A script written after the port gets a flags row but no frozen log, so the sweep never runs it: say so in AGENTS / the sweep's output, or give such scripts a Rust baseline log. (M6 final review M5)
- `docs/bevy/oracle-index.json` pins the key but nothing on main reads it: a `duel-tools` key check against it (a wrong or partial build/oracle with traces/ passes `oracle_dir`). (M6 final review M6)
- `duel_look::view::strike_sar` indexes `clip.marks["a"]`: a hand-edited clip with an `s` and no `a` mark panics the viewer; `?`-chain it. (M6 final review M8)
- Stale words: head.html / sw.js comments name build.sh (now tools/port/build-web.sh; these files are byte copies of the frozen ones, so an edit changes sw.js's VERSION), and the review's other M9 lines. (M6 final review M9)
- STYLE_INKWASH deferred (final review, 2026-12-14):
  - `ink_two` (composite-fx) ignores the split, `grade_cut` and bloom during an ink impact frame (M2).
  - Battle effects still drawn manga (M4):
    - the blood scraps in the heavy and guard-break stamps;
    - the clone burst's shards;
    - ZANZO's wisp;
    - `yama/bankai.rs` blobs near line 370;
    - the Bankai smear's BLACK_SMOKE wash;
    - Hisagi's P1 chain kites.
  - ink-ken's wave halo was tuned against an `*INK-BACKING*` of 1.5; at the merged 0.9 it is 0.6 of the reviewed size, so
    `*INK-KEN-WAVE*`[2] should be about 2.7 (M5).
  - Ichigo's charged blades and Shikai Getsuga still use the `INK_REIATSU` yellow. Ask the user whether 「只有劍八保留黃色」 covers
    them (M6).
  - Multiplied stains keep 40 % of their strength at full fog; lerp MUL by `fog` (M7).
  - The crack marks' rays stay near-black in a pile; they could take a paler ink entry.
