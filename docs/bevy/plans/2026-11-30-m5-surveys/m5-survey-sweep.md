# M5 survey: parity sweep (debug commands, phone, manual, carries, performance, DIVERGENCES)

Read-only survey at main 6c8cefc9 (tree == lisp-freeze for duel/ engine/ tests/; `git diff lisp-freeze -- duel/web` empty). `dist/rs-m4b-release` is NOT in this checkout (only dist/duel, duelvfx, duelview); rebuild with `tools/port/build-web.sh duel-app dist/X release`.

## 0. Key finding: unclaimed debug ints STOP the Rust fight, the Lisp no-ops them
`debug.rs:15-104` `debug_command` ends in `_ => unported!(m, "debug N")` (debug.rs:103): sets `Match.unported`, the fight stops, page draws STOPPED. The Lisp (`debug.lisp:474-482` `debug-dispatch`, `define-debug-range`) does NOTHING for a number no range claims, and some ranges are explicit no-ops. So scripts that send harmless/no-op numbers die in Rust:
- 2108: Lisp `(define-debug-range (2108 2108) (c))` no-op (debug.lisp:504, "scripts still send it") -> Rust stops. Sent by bankai, extras, ichigo, ichigo-portrait, keys.
- 36008/36040/36074/36110/36150 (script `bankai`): outside Lisp's 35000-35999 range, so Lisp no-ops; Rust `35000..=35999` also misses them -> stop.
- Cheapest M5 fix for this class: make `_` log and return (as yama/debug.rs:114 and hisagi/debug.rs:37 already do: `m.log.push("duel ...: no debug command N")`) and keep `unported!` only for commands the Lisp really runs.

## 1. Debug commands

Method: regex `_debug_cmd\((\d+)` over tests/scripts/*.json (131 files, 717 distinct ints; the generators duel.py / duel-mobile.py / duel-touch.py / duel-view.py only write those JSONs, so the JSON is the set), plus tools/port/page-smoke.sh (2005, 2107, 2501), page-log-check.sh (2005, 2105, 2106, 2107, 2501, 2505, 83048, 84000, 84006 + each script it replays), m0a-perf.py (4003, 2106), tests/style-gates.py looks scenarios (2000+seed, 2102, 2209, 10000+/35000/75300 cine-at, 4003/4004, 2004), tools/port/stills.py (the 14 looks/M4 scenarios; adds 83965-83997, 83980-83994, Yamamoto cine 87xxx), tests/mobile-probe.py (2105, 2106, 2393, 2700-2703, 4001, 2701, 2702), tests/sp-costs-check.py / simgate tools (native, no page), draw-scenes.json (cmds in INDEX, all keyed; draw `--check` passes 131 scenes so all its commands are handled). Rust handler = my reading of the `match` arms at debug.rs:23-103 + hisagi/debug.rs:21-37 + yama/debug.rs:28-114.

### 1a. Handled (no action)
| command / range | used by | Rust handler |
|---|---|---|
| 2000-2099 (CvC seed), 3000-3999, 4000-4999, 5000-5999 | cvc-*, shots, perf, style-gates, page rows | debug.rs:23 / 51-53 `start_cvc` |
| 2100, 2101, 2102, 2105, 2106 (no-op), 2107 | most scripts, page-smoke, page-log | debug.rs:34-76, 73-81 |
| 2200-2299, 10000-19999, 35000-35999, 75000-75599, 86110, 84006-84008, 84094-84097 | shots, view-ish stills, cine rows | debug.rs:26-35 |
| 2209, 2401-2404, 2440-2449, 2495, 2505, 2508, 2513 | mobile, touch, menus stills | debug.rs:24-25, 59-98 |
| 2393, 2394-2397, 2500-2504, 2700-2709, 2305/2306/2308-2310 (Kenpachi force-special), 2325, 2311, 2510-2512, 84000/84001/84004/84005 | ichigo, strings, keys, mobile-probe, ken-*, hisagi-bankai | debug.rs:56-98 |
| 74007, 74904 | ichigo, ichigo-portrait, steal-cap | debug.rs:92-93 |
| 30000-30999, 31101-31199, 81020-81022, 200000-209999 | gate tools | debug.rs:55-58 |
| 83000-83999 except 83811-83814 | hisagi-*, switch-routes, shikai-dswitch, stills | hisagi/debug.rs:21-37 (inner arms; unknown numbers log) |
| 87000-87999 (all, incl. 87901 deck, 87448/87449 consing) | yama-*, j0/j0b/soft-flame scripts | yama/debug.rs:28-114 |

### 1b. MISSING (fall to `_ => unported!` = fight stops), grouped by script
(`dist/duelview`/`duelvfx`/engine scripts excluded: see 1c.)

| script(s) | missing ints | Lisp meaning (debug.lisp / kit file) | PRACTICE? |
|---|---|---|---|
| bankai, extras, ichigo, ichigo-portrait, keys | 2108 | Lisp no-op (debug.lisp:504) | no |
| 36 yama-* scripts + `ichigo`, `bankai` (all `*-phone` twins too: yama-art-b/c, as4-cut, garb23, j1, j3, k1-k3, k5, lean, s1-s4, s3-strike, tower-cut ...) | 2109 | TOGGLE-CAM (side camera, debug.lisp:505) | no |
| yama-s1 | 2103 | `*hitboxes*` toggle (debug.lisp:499; overlay, draw-hitboxes debug.lisp:582) | no |
| gate | 2113 | START-GATE 3 (debug.lisp:506, simgate stuff) | no |
| shots | 2300, 2301, 2302, 2303, 2307 | FORCE-SPECIAL k (debug.lisp:404; range 2300-2399); Rust ports only 2305/2306/2308-2310 (M3B_NOTES:932) | no |
| stake | 2314, 2515 | FORCE-SPECIAL 14 (P2 at 200 Reishi); 2515 WEBHUD-CONSING (webui removed; likely just a no-op) | no |
| extras | 2320, 2321 | PROBE-MASH, FORCE-BURST | no |
| blue-burn | 2610, 2611, 2612 | BURST-BURN-TEST 0/1/2 (debug.lisp:202) | no |
| bankai | 2387, 2388 | KEN-DEBUG BANKAI-TEST 1/2 (ken.lisp:1030) | no |
| ichigo, ichigo-portrait, steal-cap | 74000, 74001, 74002, 74003, 74006, 74008, 74908, 74909 | ICHIGO-DEBUG (ichigo.lisp:1130): ICHIGO-TEST rows 0-3/6, 74008 steal scene, 74908/74909 steal-scene fs / fs line (74007, 74904 done) | no (74000 etc: P2 actions, M4B_NOTES 10.4 "rows 2,4,10") |
| steal-cap, sp-cues, sp-break | 2820-2822, 2823, 2825, 2826, 2827, 2828 | SP scenes S1/S4/S8: set FS, STEAL-FS-LINE, core-xch-open!/core-break! (debug.lisp:550-555). Rust has `steal_fs_line` (hisagi/debug.rs:34) so cheap | no (but sp-cues / sp-break also send 2800 -> PRACTICE) |
| ken-core, ken-sealed, sublimation | 84010, 84011, 84020, 84030, 84045, 84050, 84060, 84070 | KEN-CORE-DEBUG tail (ken.lisp:1119-1140): P2 NS start / J1, awakening gauge/SUBLIMATION/DRIVE sets, probe line 84070 | no |
| ken-shikai, ken-bankai, ken-armburst | 84020, 84046, 84080, 84081, 84090-84093 | same function: Shikai L=k, Bankai arm pips | no |
| drive-switch(+phone) | 86105, 86107, 86108, 86111, 86112 | ICHIGO-SUB-DEBUG (ichigo.lisp:1100; range 86100-86199): Kessa/drive scenes; 86105 / 86107 are the PHONE variants (sets `*one-hand*`) | no |
| j0-a08/a10, j0b-a08/a10 (+phone) | 88018, 88020 | `*flame-alpha*` knob (debug.lisp:518). Rust has `Post.flame_alpha` fixed 0.8 (draw/frame.rs:260-262) | no |
| soft-flame-c0..c3 (+phone) | 88000-88003 | `*soft-flame*` candidate (debug.lisp:517); Rust fixed 2 (frame.rs:260) | no |
| practice, practice-cancel, practice-fs(+phone), hisagi-j1-cancel, sp-cues, sp-break | 2800, 2801, 2803, 2805-2807, 2809-2815, 2506, 83811-83814 | PRACTICE-CANCEL-SCENE (2800-2815), LHUD-SCENE phone practice (2506: `lhud-scene (= c 2506)`; Rust 2505 only), HS-J1-CANCEL-SCENE (hisagi/debug.rs:29 `unp`) | yes: skip, covered by the PRACTICE survey |

Not in any script but claimed by Lisp ranges Rust lacks (FYI): 2103/2104 overlays, 2110-2139/2140-2199 start-gate, 2120-2123 `*no-draw*` (draw.rs comment "not ported"), 2328-2329/2390-2391 cons checks, 2400 god, 2514 scene-transparent, 2516, 2518-2519, 2520-2599 lens shift, 2600-2699 `*red-threshold*`, 2829-2833, 22000/23000 gg-regen, 71000-71004, 74100-74999 knob sets, 81030-81033 masher (the only in-step `unported!` source: cpu/core_ai.rs:35).

### 1c. Out of scope for the Rust page (other builds)
- `duel-view*.json` (looks, stage, sounds, strings, strips, yama-*): run on `dist/duelview` (tests/duel-view.lisp, art viewer) with ints 1000000+, 1198001+, 2000-6101, 5000-5043: sounds viewer. Not ported at all (no Rust viewer). Decision needed: write up as a divergence or drop.
- `engine-check.json` (2-19): `tests/engine-check.sh`, the engine test page, not duel.
- `duelvfx` dist: no Rust twin.

## 2. The phone

| item | detail |
|---|---|
| run.mjs flags | `--mobile [--dpr N]` (default dpr 3, touch emulation, coarse pointer; tools/run.mjs:13-15, 28-29, 67, 124-128) + `--size WxH`; steps `{"touch":"start\|move\|end\|cancel","x","y","id"}` (199 touch steps in tests/scripts) and `{"size":"WxH"}` steps (duel-shots, duel-touch-left; 3 total) |
| touch scripts (touch input) | duel-touch.json (82 events), duel-touch-left.json (left hand, size step), duel-mobile.json, duel-mobile-insets.json (`globalThis.gamePage.testInsets=[47,34]`) |
| `--mobile --size 390x844` scripts by header comment | the 36 `*-phone.json` (drive-switch, j0/j0b a08 a10, soft-flame c0-c3, yama-*, practice-fs-phone: they send debug 87901 = deck on, or 86105/2506 and take stills), plus duel-mobile / -insets / -touch / -touch-left, tests/mobile-probe.py (4 sizes + insets, 2700-2703, CvC YK 45 s, PASS = framing band + text floor), tests/mobile-sheet.py (contact sheet) |
| Already compared on the Rust page | page-log-check row 7 `duel-mobile` and row 8 `duel-touch` (`--mobile --dpr 1`, SIZE 390x844, tools/port/page-log-check.sh:232-241; combat log + hash + LOG-MSG lines equal; duel-touch gets 2505/2105 appended); stills.py scenario `mobile` (390x844 `--mobile --dpr 1`, SSIM vs frozen); draw key scenes touch-menus, touch-fight, touch-fight-dpr (1024x2216 DPR 2.625), touch-hold, insets, rotate, reduced, touch-menus-h, touch-fight-h, deck-83000, deck-83010, deck-87030, deck-87446 (all natively `draw --check --exact`, M3B_NOTES:129-140, oracle draw-scenes.json) |
| NOT run on the Rust page | duel-mobile-insets (draw `insets` only; page-side `testInsets` is read: game.rs:196-206 but no page row), duel-touch-left, mobile-probe.py (needs 2700-2703 = handled, but never run against Rust; also depends on `?`-less default page), every `*-phone.json` (36; most need 2109, 88xxx, 86105/86107, 2506: see 1b), real DPR 3 / 2.625 on the page (page rows are DPR 1: M3B_NOTES:1419) |
| Touch tests ported? | `tests/touch-test.lisp` (95 check forms): YES, `rs/duel-look/tests/touch.rs` (100 runs, line 334; M3B_NOTES:772, 1405) but it is NOT in `rs/duel-sim/tests/PORTED.md` (no row; M4b totals "18 files" = rows there). `tests/input-test.lisp` 33/33 (PORTED.md row 1). `tests/duel-control-test.lisp` (116 checks): no row in PORTED.md and no `control-test` mention in rs/ or docs/bevy; `rs/duel-sim/src/control.rs` has 0 `#[test]`, pads.rs / vpad.rs tests may cover part. Needs a check. `tests/hud-engine-test.lisp` (74): ported as `rs/duel-look/tests/hud_engine.rs`. Not ported / no row: `tests/debug-ranges-test.lisp` (engine registry; Rust has no registry), `tests/test-math.lisp`, `tests/paint-shapes-test.lisp` (shapes tests may be inside hud/shapes.rs). `onehand`: ported in `duel-look/src/touch/onehand.rs`, checked through the draw key's deck scenes and `touch_vpad_matches_key`, `touch_released_across_pause_and_cine`, `rotate_mid_match_relayouts` (duel-tools/tests/draw.rs, M3B_NOTES:777), not by a Lisp test file (none exists) |
| What a phone parity row needs | (1) page-log-check rows for duel-touch-left, duel-mobile-insets (+ a `testInsets` eval step) and a sample of `-phone` scripts at `--mobile --size 390x844 [--dpr 3]`; (2) port the missing debug ints they send (2109, 2506, 86105/86107, 88xxx or drop) and make `_` non-fatal (section 0); (3) a DPR != 1 row (page stays at dpr 1 today); (4) run tests/mobile-probe.py against the Rust dist (framing band at 360x780, 390x844, 430x932, 412x915, insets) -- covers the "portrait band past DPR 1" carry; (5) add touch-test / duel-control-test / hud rows to PORTED.md; (6) the user's real phone playtest (BEVY_PORT 6.4) |

## 3. The manual
- `tools/port/build-web.sh:30-35` copies every `duel/web/*` file but head.html into the dist unchanged (`for f in "$web"/*; do ... cp`), and lists them in sw.js `@FILES@`. So the Rust dist's manual.html IS duel/web/manual.html: sha256 `504139a7...3ade`, 110,540 B (M4B_NOTES:1371 lists it identically; `git diff lisp-freeze -- duel/web` empty). Identical to dist/duel/manual.html by construction. No built copy to diff in this checkout.
- Page contract: MODE's MANUAL -> `PS_MANUAL` page-set 1 (duel-app/src/main.rs:139), `duel manual` log (screens/mod.rs:529), verified once (M3B_NOTES:900, no 404; run.mjs then times out on manual.html, which has no GPU).
- Text describing things the Rust page lacks (as of today): the PRACTICE sections (manual lines at `練習模式 PRACTICE`, title list, MODE list, CPU/dummy tips "GUARD ALL", "COUNTER J1", the `∞` timer), MODE list "現在可玩的模式" shows PRACTICE (refused on Rust: screens row, DIVERGENCES section 2). Also `RESET LEARNING`/`LEARNING CPU` are in Rust (fq-online ported). `SETTINGS 7 items`: ported. Yamamoto is documented as "(2026-11-19 回歸，製作中)" and the manual lists four characters: Rust plays all four, so no gap.
- Lisp-only text: statements "選單由遊戲引擎自己繪製 / 對戰畫面由遊戲引擎自己繪製 (2026-11-11 起)" name the Lisp engine; true in spirit (Rust draws them), nothing player-visible wrong. No mention of Lisp/ECL/wasm/WebGPU/debug. Nothing to change unless the user wants a "NEXT on Bevy" note.
- M5 action: none for the file unless PRACTICE text/ruling changes; once PRACTICE lands the manual becomes accurate as written.

## 4. The carries (M4B_NOTES 11.3 "Carried to M5", lines 1322-1329; from M3B_NOTES 11 :1440-1480 and M4A_NOTES 12.4 :1081-1085)

| carry | doc § | Rust file:line | Lisp source | closing it needs |
|---|---|---|---|---|
| `*auto-render-scale*` | DIVERGENCES 2 row :47; M3B_NOTES:789, 839, 1406, 1468 | duel-app/src/game.rs:389 and main.rs:59 hard-code `render_scale: 1.0, pixel_lights: 8`; duel-look/src/scene.rs:26 `render_scale`; draw/frame.rs:278-283 `scene_scale` | engine/lisp/render.lisp (`*auto-render-scale*`, `*render-scale-min*` 0.7, `*frame-budget-ms*`), c/render.c r_timing (GPU frame time ladder), onehand.lisp ONEHAND-INIT (turns it on for a coarse pointer) | decide: port a GPU-time ladder in the Bevy page (needs a frame-time source, rust has none) or write it up as a ruling (Bevy owns scaling; user's phone playtest decides) |
| a real GPU failure's overlay | M3B_NOTES:1475; page-smoke row 5 (console-hook fake) | duel-app/web/index.html:79-88 (console hook regex DeviceLost / Caught rendering error / pipeline), :162 watchdog | engine/web index.html fatal overlay | needs a real lost device / OOM on hardware (headless can only fake the log line): test on the user's phone, or write up |
| portrait band past DPR 1 | M3A_NOTES:1692; M3B_NOTES:1419, 1475 | duel-look/src/draw/camera.rs (portrait camera), game.rs:196-206 insets/safe_top | debug.lisp PORTRAIT-TEST 2700-2709 (debug.lisp:600+), tests/mobile-probe.py | run mobile-probe.py (it takes `--dpr`) at DPR 2.625 / 3 on the Rust page; native draw key already equal at 1024x2216 (touch-fight-dpr) |
| the pads' frame of lag and index >= 4 | M3B_NOTES:855-880 (the pads transport), DIVERGENCES 2 row :50 | duel-app/src/bridge.rs:132-160 (`PADS_IN`, `pads_buffer`; `PF_NPAD` = 4 at duel-sim/src/pads.rs:14), index.html rAF tick copies `getGamepads()` | platform.c pf_pad_added / pf_pad_* (SDL gamepad), pwa.js | a test with a real or injected 5th pad (index >= 4 is dropped) and the one-frame lag between tick and Bevy update: add a page-smoke row with a stubbed `navigator.getGamepads` (row 2 already stubs a throw) or write up |
| a key released and pressed in one update | M4A_NOTES:1082 | duel-app/src/main.rs:102-111 (`get_just_pressed` loop then `get_just_released`: a release+press in one update arrives press-then-release, key ends UP) and game.rs `Game::key` | platform.c key queue (SDL key events in order) | reorder to event order (use Bevy's `KeyboardInput` message stream, not just_*), plus a unit test; or write it up (needs sub-frame key chatter) |
| the stamp buffer past 64 | M3B_NOTES:1519-1527 (finger stamp I1) | duel-app/src/bridge.rs:184 `TOUCH_STAMPS = 64`, :190-200 `touch_stamp` (drops the oldest when full) | platform.c:46 finger stamps / `pf_touch_push` 64-event frame queue | test 65+ touch events in one update (drop-oldest vs platform.c's overflow rule at duel-look/src/touch/mod.rs:43); small unit test or write up |
| `HwRef::Perfect` | DIVERGENCES 2 row :37; M4A_NOTES:1083 | duel-sim/src/combat.rs:89 (`enum HwRef`), :120, :240-, :813 | `*perfect-hw*` built once at load (rules/combat.lisp) | read live from knobs vs load-time snapshot differs only if a debug cmd changes knobs mid-run; port as a snapshot field or leave as DIVERGENCES (no script does it) |
| FORCE-CMD's default button | M3B_NOTES:940, 1451; M4A_NOTES:268, 1075 | duel-sim/src/debug.rs:178 `force_cmd` (routes via `fighter::try_kit_command`; presses a default button for kit commands outside its list) | debug.lisp FORCE-CMD (presses nothing for those) | matters once ICHIGO-TEST's P2-action rows port (debug.rs:345 `unported!`): make the default button NIL when porting 74000-74006 rows |
| the `musl_powf` inline | M3B_NOTES:1333-1340, M4A_NOTES:1070 | duel-sim/src/cl.rs:124 `musl_powf` (not inlined into `expt2`, y = 2.0) | musl powf (tools/port/musl-hash.c) | optional perf: `#[inline(always)]` body, ~0.3 %; reruns replay, `--live`, `--wasm`, `--cvc` after |
| a scrolled-out canvas whose tab is then hidden | M4A_NOTES:789-822 (R11) | duel-app/src/input.rs:38-46 `window_lost` (+ main.rs:72 `WindowOccluded` reader); index.html `visibilitychange` latch -> `bridge::take_went_hidden` (bridge.rs:128) | platform.c:117-118 (FOCUS_LOST / WINDOW_HIDDEN / MINIMIZED) | winit sends `Occluded` only on a change; the latch covers a hidden tab, a tab switch also blurs; only a manual real-browser test or a note remains |

### 4b. The 14 `unported!` sites (M4B_NOTES 10.4 table :1138-1149; DIVERGENCES 2 row :51 "9 sim, 5 look") in rs/ today
Sim (9):
1. duel-sim/src/debug.rs:103 `_ => "debug N"` (any command without a handler)
2. debug.rs:86 `2393` without fighters
3. debug.rs:98 `2311 / 2510-2512` without P1
4. debug.rs:345 ICHIGO-TEST's P2 action (rows 2, 4, 10)
5. duel-sim/src/yama/debug.rs:25 `unp` (87470-87479 / the 南 SA with P1 not in that form)
6. duel-sim/src/gate.rs:37 START-PAIR-GATE: no roster slot
7. duel-sim/src/combat.rs:545 float damage (`:spare`, float Reishi)
8. duel-sim/src/combat.rs:725 float damage (chip, float Reishi)
9. duel-sim/src/cpu/ichigo_ki.rs:398 `iks-mode-pick` integer weights
Look (5): duel-look/src/draw/ichigo.rs:759 (clone look without its clone), ichigo.rs:768 (echo look without its echo), duel-look/src/fx/vfx.rs:283 (kit aura fn outside DRAW-AURA), vfx.rs:284 (unknown aura kind), duel-look/src/fx/hazard.rs:63 (unknown hazard look); they bubble up through draw/mod.rs:227, 238 into `Scene.unported` (scene.rs:216).
Also remaining PRACTICE / masher / macro sites (M4B 10.2, delete with PRACTICE): flow.rs:419, 450, 513 (`practice`, `practice match-over`, `practice-step`); hisagi/debug.rs:18 `unp` (83811-83814); cpu/core_ai.rs:35 `masher-step`; kit.rs:297 the hook-table stub; the macro lib.rs:46; guards `.unported` reads (73 lines in 14 files per M4B_NOTES:1298). `grep unported!(` today = 15 call sites in duel-sim + the 5 look returns.

## 5. Performance

BEVY_PORT 6.4 (docs/bevy/BEVY_PORT.md): measure and remeasure each milestone: native sim steps/s (cvc turbo), headless-browser frame time (SwiftShader, compare before/after only), startup to the title, peak heap, index.wasm size (11.9 MB then). Targets: sim >= 3x the Lisp native (a gate); frame time, startup, wasm size reported with any loss explained (Bevy-render losses accepted, the game's own code's not); the user's Android Chrome judges feel (M0a and before switch-over).

M4B_NOTES 11.1 (final tree 85d95abd):
- native sim, both CPUs: KK/KI/II 925,366 / 822,188 / 565,101 steps/s = 6.42 / 6.89 / 7.50x (Lisp 144,144 / 119,400 / 75,380); Hisagi pairings 6.04 / 7.47 / 9.47x; Yamamoto pairings 8.96 / 8.56 / 8.95x. Gate 3x holds on all nine rows.
- wasm32 sim (node, `replay-wasm.mjs --live --bench`): KK/KI/II/HK/HI/HH/YK/YI/YY 594,929 / 523,767 / 361,355 / 578,466 / 460,253 / 337,019 / 490,770 / 408,856 / 438,506 (no Lisp wasm figure). M4A_NOTES:932-937: "the wasm32 sim lost 2-4 % against M3b's" (KK -3.6, KI -1.6, II -2.0 %, interleaved, pinned); not profiled; suspected cause M4a-R3's `Option<fn>` hook table -> `call_indirect` in wasm vs direct calls in per-kit `match` arms; native shows no loss.
- frame time (SwiftShader 1280x720, wall clock, `perf:` 2 s windows, first left out): Yamamoto fight (2028) 40.8-59.8 ms (16.7-24.5 fps); 2005 39.7-51.4; 2041 41.5-52.5. Yamamoto's awakening on (YAMA-BANKAI-CINE then the Bankai's looks): 55.2-72.4 ms; Shikai 41.1-62.7 over 72 s, no climb; "which of them costs most is not measured"; not profiled, the user's phone playtest judges it. Frozen has no comparable (its `stats:` fps measure no GPU wait).
- startup 2.62-2.72 s (frozen 2.96-3.27), to first battle frame 4.52-4.78 (frozen 4.52-5.02); startup heap 111.6-113.1 MB, gate 116.6 (frozen peak 128.0); index.wasm 40,369,902 B / gzip 10,755,398 B (frozen 11.9 MB / 3.76 MB; Artifact limit 15 MB); allocations 0 per step and per frame (draw --check 131 scenes; `live_allocs_yamamoto`, `yamamoto_frames_allocate_nothing`).

Profiling tooling that exists (none is a profiler):
| tool | what |
|---|---|
| `duel-tools replay <trace> --bench` / `--live --bench` (rs/duel-tools/src/main.rs:7-8, 85-86) | 11 timed runs of a recorded match, median steps/s (`--live`: both CPUs thinking); `tools/port/replay-gate.sh` drives it |
| `node tools/port/replay-wasm.mjs <trace> --live --bench` (needs `cargo build --release -p duel-tools --target wasm32-wasip1`) | the same under node:wasi |
| `LD_PRELOAD=build/simgate/muslm.so ecl-host --norc --load tools/port/sim-bench.lisp -- build/simgate/duel.fas <trace> [brains]` | the frozen Lisp's side |
| page: `?log` flag and the `perf:` line every 2 s (duel-app/src/page.rs:202-235: avg ms, fps, max ms, wasm memory MB, au-frames-mixed; `render-scale`, `pixel-lights`, `draws`, `tris` are CONSTANTS 1.00/0/0/0, M3A_NOTES:1698 minor) + `startup:` line; debug 2106 is a no-op there | frame time |
| `tools/port/m0a-perf.py DIST_A DIST_B` (A B B' alternating, 45 s, scene 4003 + 2106, 1280x720; wall clock; table of frame ms, max window, startup, heap, wasm size) and `tests/style-gates.py perf` (G3: 6 alternating runs, skip first 2 windows) | frozen vs Rust frame time |
| `tools/run.mjs --max-heap N`, page-smoke row 1 | startup heap gate (116.6 MB) |
| no tracy/puffin/FrameTimeDiagnostics in rs/ (grep: only `[profile.*]` in rs/Cargo.toml) | no GPU/CPU per-system profiling anywhere; M4A/M4B both say "not profiled" for the 2-4 % wasm drop, the Bankai's 55-72 ms and the 0.6-0.7 % II/HK native spread |

How frame time is measured today (the command): `node tools/run.mjs dist/rs-m4b-release --size 1280x720 --secs 25 --script S.json` (no `--fixed-dt`: wall clock; headless Chrome/SwiftShader), S.json = `[{"at":1.0,"eval":"Module._debug_cmd(2028)"}]` (or 2005 / 2041), then read the `perf: ... frame X ms avg ... max Y` lines (2 s windows, discard the first). For a frozen comparison use `m0a-perf.py` (its A side prints r_timing's 5 s windows, 2106 enables them). SwiftShader runs both sides of branches, so only before/after comparisons count (AGENTS.md).

## 6. DIVERGENCES.md open items (docs/bevy/DIVERGENCES.md)

Section 1 (Lisp bugs ported as bugs: rows are kept-bit-for-bit, "for the user to rule on after parity"):
| row | state | M5? |
|---|---|---|
| DIR-YAW vs YAW-TO (rules.lisp) | kept, replays recorded with it | no |
| HAZARD-CONNECTED write after DESTROY-ENTITY (`Match.hz_dead`) | invisible | no |
| trial.lisp `:p2-reishi` float Reishi (`cl::Num`) | trial-only | no (ties to unported float damage sites) |
| `*stun-blow-away*` NIL | user ruling DEVLOG §173 | no |
| MC-SEARCH UCB macro captures `a` (M2) | a real bug kept; AI shape | ask user after parity (BEVY_PORT 2) |
| cine DURING forms run once per drawn frame, writing sim state (M2) | real bug; page 120 Hz row 4 of page-log-check depends on it | ask user |
| stand-in brain / human device read in rollouts (M2) | real bug | ask user |
| GRIP-LEFT! %ROT-COLS! no-op (M3a) | looks bug kept | ask user (looks) |
| Hisagi HSS across form changes (M4a) | ruled 2026-11-30: awakening part played by the page under `Rulings`, off for the key (19/47 brainless and 26/48 live rows diverge when on) | done; the form-change part? re-check row text |
| MC-NEUTRAL `*mc-sure*` LOOP MAXIMIZE 0 (M4a) | real bug | ask user |
| dead branches (RUN-STEP guard, TSUKI-STEP dash, MOVE-COMMANDS kikon/f/sig/sp1/sp2 clauses, echo window :blade ...) | no behaviour | no |

Section 2 (paths no trace reaches; "fix each before the milestone that reaches it"):
| row | M5? |
|---|---|
| `ken/hooks.rs` `as_pick` `expect` on a short `:as` | no (no such kit) |
| `ichigo/clones.rs` `flag_sym` panics outside 19 flags | no |
| `HwRef::Perfect` live knobs vs load-time (:37) | carry (section 4) |
| `debug::force_form` `&&` of SET-FORM's result | no |
| `core_next_as` 16-entry stack | no |
| `components::Few` bounds (2 volumes, 4 flags, 4 presses, 16 clones/replays) | no, unless PRACTICE adds stress |
| `screens.rs` MODE's PRACTICE refusal (:41, temporary) | YES (PRACTICE removes it; also the `practice_is_refused` test) |
| menus' pointer on the page (mouse + touches; no mouse click from a touch) | touch/phone sweep: check |
| page AudioContext 48 kHz, always 2048 frames | on-device audio check only |
| debug 2704 `portrait consing` line 0 B vs 312/808 B | no |
| debug 2106 no-op (page prints `perf:` every 2 s) | note only; relevant to perf tooling |
| page audio device pulls before the bank | no |
| `*auto-render-scale*` (:47, temporary, "M5 or a ruling") | YES |
| fingers' stamps (capture listener, bridge.rs touch_stamp) | phone sweep: the 64 buffer carry |
| sw.js precache omits index.wasm | no (Artifact constraint) |
| pads' SDL joystick filters not ported (409-unit hold, focus drop, Windows hat axis 9) | pad on real hardware only |
| 14 `unported!` sites (:51) | YES partly: PRACTICE's five go with PRACTICE (M4B 10.2); the nine sim / five look unreached paths stay by ruling, but section 0 shows the `_` arm is hit by real script ints |

Section 3 (native key vs frozen wasm page): long-float `pi` in KESSA C (2.05e-7 / 1.94e-7 / 1.64e-7, accepted); ken-nozarashi-026 held pose; CL `MOD` of two singles (stamp seeds). Not M5.
Section 4 (port choices every run reaches): page console order inside one frame (LOG-MSG before combat lines); cinematic frame-0 AT forms queued after the step (M4B 7.6). Not M5, but any new page-log-check row must compare streams not interleavings.

## 7. Suggested M5 shape (from the survey, not a decision)
(a) PRACTICE (other survey). (b) Make `_` non-fatal and port the cheap Lisp ints the scripts send: 2108 (no-op), 2109 toggle-cam, 2103/2104 overlays (or no-op), 2300-2303/2307/2314 force-special, 2320/2321, 2610-2612, 2387/2388, 2820-2828, 84010/84011/84020-84093, 86100-86199, 74000-74009; 88000-88020 are frozen look knobs (no-op or fixed). (c) Phone rows: duel-touch-left, insets, a `-phone` sample, mobile-probe at DPR 1 and 3. (d) PORTED.md rows for touch-test (ported), duel-control-test (status unknown), hud-engine-test (ported), debug-ranges-test / test-math / paint-shapes-test. (e) Perf: add a per-frame profile (none exists); decide `*auto-render-scale*`; investigate the 2-4 % wasm32 (hook `call_indirect`) and the Bankai's 55-72 ms. (f) Delete the `unported!` macro and its guards once (a)+(b) leave only the nine unreached sites.
