# M5 survey: PRACTICE + masher (read-only; frozen Lisp = tag lisp-freeze = working tree duel/)

## 1. Lisp PRACTICE

### 1.1 duel/lisp/practice.lisp (176 lines)
| line | def | does / state |
|---|---|---|
| 10 | `*dummies*` | alist :stand/:guard-all/:guard-hit/:cpu -> labels "STAND" "GUARD ALL" "GUARD AFTER HIT" "CPU" |
| 13 | `*practice-fs-levels*` | ("KEEP" "FULL" "ONE CELL" "EMPTY") |
| 16 | `*practice-aw-levels*` | ("0" :gauge 0) ("50" :gauge 50) ("FULL" :gauge 100) ("SUBLIMATION 50" :sub 50) ("SUBLIMATION FULL" :sub 100) ("DRIVE 50" :drive 50) ("DRIVE FULL" :drive 100) |
| 21 | `practice-opts` struct (conc `po-`) | fields below; `*practice*` (36) the one global record; NOT saved, survives matches/resets until page reload |
| 38 | `practice-fs-value (o)` | pure: FS row -> `*fs-max*` / `*fs-cell*` / 0f0 / NIL |
| 42 | `practice-refill (o side g state)` | pure: values (reishi konpaku gg fs awaken sub drive), each NIL = leave. Dummy: Konpaku = row always, Reishi = HP row if refill and state not in (:stun :air :down :wakeup :guard-hit). P1 with inf: Reishi row, guard gauge full (+clears guardless), fs unless in burst, awaken/sub full or drive full if awakened. FS row overrides both sides unless burst. Reads gauges-reishi-max/burst/awakened. Test-covered. |
| 64 | `practice-refill! (e state)` | writes those values into `(gauges e)` (reishi konpaku gg+guardless fs awaken sub drive) |
| 76 | `practice-aw-apply! ()` | P1's awaken/sub/drive to the AW row (`:gauge` clears sub + aw-full; `:sub`; `:drive` waits until awakened -> `po-aw-done` nil); writes `(gauges *p1*)`, `po-aw-done`; log-msg "duel practice awaken level ..." |
| 91 | `practice-hp (e)` | Reishi at the e's HP row (uses control.lisp `practice-reishi`) |
| 92 | `practice-set! (e)` | e's reishi + konpaku to its rows (index side*2, +1 konpaku) |
| 97 | `practice-dummy! ()` | P2 brain: `brain-off` = (dummy != :cpu), press-left 0, act nil |
| 102 | `dummy-starts (f g)` | what a press could start for dummy fighter F: list (press class dmin dmax len hf); reads fighter state/move/phase/queued/sf/csa/cls/contact, kit hooks (`kit-sp-start-p`, `kit-core-move`, `mv-ns-next`, `core-seg-ok-p`, `kit-sa-move`, `kit-next`) |
| 126 | `dummy-wave-threat (e o)` | soonest classed wave hazard of O to reach E (`wave-arrival`, `do-entities hazard`), min with kit `:threat` hook (ICHIGO-THREAT) -> (values frames cls) |
| 140 | `dummy-cancel-input (f pf)` | GUARD ALL core dummy: this frame's press :J/:SP/NIL from P1's move window (`next-window-lead`) + wave threat; calls `dummy-cancel-press` |
| 154 | `dummy-press! (f b)` | writes P2 brain press slots (`brain-press`, `-press-mod`, `-press-left`) for DUMMY + COUNTER options |
| 168 | `practice-step ()` | per sim frame: dummy-press!, practice-refill! P2, practice-aw-apply! if `(not po-aw-done)`, practice-refill! P1 |

Options record `practice-opts` (defaults): dummy `:stand`; counter nil (J1 on hit/block reaction end); refill t (HP REFILL AUTO); inf nil (GAUGES NORMAL); fs 0 fixnum (index in fs-levels); rows `#(100 *konpaku-max* 100 *konpaku-max*)` (P1 HP %, P1 KONPAKU, DUMMY HP %, DUMMY KONPAKU); aw 0 fixnum; aw-done t. HP steps `*practice-hp*` '(100 75 50 25 10) (control.lisp:268); konpaku via `konpaku-step`.

### 1.2 Practice-pure rules in control.lisp (not practice.lisp)
| line | def |
|---|---|
| 199 | `*dummy-guard-hold*` 60 |
| 201 | `dummy-guard-left (dummy state left)` (:guard-all 999, :guard-hit 60 in hit states else countdown, else 0) |
| 211 | `dummy-counter-now-p (state sf stun glock)` |
| 224/227 | `*dummy-cancel-lead*` 2, `*dummy-cancel-reach*` 1.0 |
| 231 | `dummy-cancel-press (hit-in gap p-cls own-cls own-left starts)` pure (uses `core-verdict`) |
| 257 | `wave-arrival (dx dz yaw step hw hl tr &optional left)` pure |
| 268-269 | `*practice-hp*`, `practice-reishi` (already in Rust: control.rs:33) |

### 1.3 Other Lisp references (grep -i practice, excluding practice.lisp)
| file:line | what |
|---|---|
| flow.lisp:24-25 | `*mode*` includes :practice; `vs-cpu-p` = vs-cpu or practice (camera, one-hand deck) |
| flow.lisp:147 | START-MATCH: `(when (eq *mode* :practice) (practice-dummy!) (practice-set! *p1*) (practice-set! *p2*))` after intro state set (Rust: flow.rs:418 unported!) |
| flow.lisp:143 | START-MATCH calls `(masher-apply!)` |
| flow.lisp:165-171 | MATCH-OVER: practice = both `practice-set!`, log "duel practice K.O. -> reset", `(reset-round *p1* *p2*)`; no results (Rust flow.rs:449 unported!) |
| flow.lisp:206-209 | MATCH-SYSTEM: `(eq *mode* :practice)` -> `(practice-step)` else timer (Rust flow.rs:512) |
| flow.lisp:212-221 | `practice-reset` (RESET POSITION): paused nil, pending, soul-breaks nil, abort-cine, clear-words, `spawn-pair :cpu2 t`, practice-dummy!, practice-set! x2, practice-aw-apply!, log "duel practice reset", begin-battle |
| flow.lisp:263 | `*mode-rows*` includes PRACTICE (Rust already) |
| flow.lisp:308-342 | `pause-keys` (practice: resume reset dummy counter refill gauges fs p1-aw p1-hp p1-kon dm-hp dm-kon + select title [+camera if two-handed]; 13-14 rows), `pause-label`, `*practice-option-keys*`, `pause-do` (writes `*practice*`; hp/kon rows `cycle`/`konpaku-step` + practice-set!; logs "duel practice <label>") |
| flow.lisp:363-365, 388 | mode pick sets `*mode*`, `*one-hand*` for vs-cpu/practice; pause row nav includes option keys with left/right |
| webui.lisp:52 | ui-put 6 = position of *mode* in (:vs-cpu :practice ...) (Rust: webui.rs:98 done) |
| webhud.lisp:134-138 | combo shown from first hit in practice (Rust webhud.rs:295 done) |
| webhud.lisp:231-236, 249-265 | pause rows strings 10+i (up to 20), V18 count; V0 bit 16 practice; V1 = -1 in practice (Rust webhud.rs:124,138 done, but `pause_keys` array is `[PauseKey;5]`, rows are 5 fixed) |
| lhud-model.lisp:13, lhud-clock.lisp, lhud-fx.lisp:59 | `hv-practice-p`, the infinity clock, combo timeout off in practice (Rust hud/model.rs, clock.rs, fx.rs done) |
| lhud-menu-data.lisp:13 | MODE row PRACTICE; SELECT title "CHOOSE THE DUMMY" (Rust menu_data.rs:230 done) |
| onehand.lisp:6,42 | one-hand effective for VS CPU / PRACTICE (Rust state.rs:209 done) |
| control.lisp:9,153,178 | settings text, `one-hand-on-p` (Rust done) |
| ichigo.lisp:628 (:threat hook ICHIGO-THREAT), 959-964 (:struck, `(eq *mode* :practice)` + KESSA), 902 | threat Rust ported (ichigo/clones.rs:407, no caller), struck branch ported (ichigo/hooks.rs:56) |
| kit.lisp:96, 642 | docs of `kit-sp-start-p` / `:threat` hook |
| gauges.lisp:82, core-ai.lisp:139, hisagi.lisp:783 | comments only |
| debug.lisp:210-218 | `lhud-scene (practice &key intro picks)`: 2505 (vs-cpu, Rust done), 2506 (practice: `*mode* :practice`, one-handed, P2 brain off) , 2495/2496 are vs-cpu |
| debug.lisp:220-236 | `practice-cancel-scene (c)` for range 2800-2815 (debug.lisp:563) |
| debug.lisp:561 | 2832 `(setf (po-dummy *practice*) :cpu) (practice-dummy!)` (range 2829-2833 at :554) |
| hisagi.lisp:1435-1444 | `hs-j1-cancel-scene (k)` for 83811-83814 (in `hisagi-debug`) |

### 1.4 Lifecycle
Start: title -> MODE row PRACTICE (`go-select`, *mode* :practice, *one-hand* if effective) -> SELECT (picks, difficulty, camera) -> START-MATCH: normal intro, `(practice-dummy!)` + `practice-set!` x2 -> BATTLE. Step: MATCH-SYSTEM calls `practice-step` every sim frame in :battle (no timer, V1 = -1). Reset: pause row RESET POSITION = `practice-reset` (no intro). K.O.: MATCH-OVER = rows restored + `reset-round`, no FINISH/RESULTS. End: pause SELECT / TITLE only. Options live in `*practice*` across all of it.

### 1.5 Debug commands in the practice path
| cmd | where | does |
|---|---|---|
| 2800-2808 (2800+3a+b, a,b in 0 Kenpachi, 1 Ichigo, 2 Hisagi) | debug.lisp:220-236, range :563 (2800-2815) | PRACTICE a vs b, dummy GUARD ALL, cinematics skipped, P1 brain off, `place` 2.2 m, log "duel practice scene ..." |
| 2809 | same | (<= c 2808) is false, `*mode*` unchanged: just `practice-dummy!` + place 2.2 (fresh scene in same match) |
| 2810-2813 | same | dummy := :stand / :guard-all / :guard-hit / :cpu (via `*dummies*` order), then place 2.2 |
| 2814 | same | place 6.0 |
| 2815 | same | toggle `po-counter`; no place |
| 2832 | debug.lisp:561 | dummy :cpu mid-fight, no reset |
| 2506 | debug.lisp:549 | lhud-scene practice t (phone ∞ tab) |
| 83811-83814 | hisagi.lisp:1435 | HS-J1-CANCEL-SCENE: Hisagi vs Kenpachi PRACTICE, k0/1 GUARD ALL at 2.2/4.5 m, k2/3 STAND at 2.2/4.5; `hs-reset`, `full-gauges!` x2, `hs-awaken-now!` |
| 2823-2827 etc. | SP scenes (duel-sp-cues / sp-break scripts run them after 2800 PRACTICE) | NOT practice-specific code; port status in Rust unknown to this survey |
Docs: DUEL_GAMEPLAY.md lines 201 (2800-2815), 244 (81030-81033), 262 (83000-83999). Note 2810..2813 label->range claim "2800-2815".

## 2. Lisp masher (duel/lisp/masher.lisp, 88 lines)
| line | def |
|---|---|
| 15 | `*masher-buttons*` ((:j .50 :quick nil) (:sp .15 :quick t) (:step .10 :step nil) (:hoho .07 :step t) (:burst .04 :awaken nil) (:awaken .04 :awaken t) (nil .10 nil nil)) |
| 20 | `*masher-sticks*` ((:toward .55 0 1) (:away .15 0 -1) (:left .10 -1 0) (:right .10 1 0) (:neutral .10 0 0)) |
| 24-25 | `*masher-hold*` (2 12), `*masher-gap*` (0 10) |
| 27 | `masher-weighted (u table)` pure cumulative pick |
| 33 | `masher-pick (u1 u2 u3 ready)` pure -> (button frames gap stick) or NIL |
| 45 | `masher-next (left draw)` pure event clock; draw called 3x per new event |
| 54 | `masher-step (e b)` brain step: `vpad-begin-step!`, `masher-next` on `(sim-rnd01)`, `ai-press b action frames :modded .. :act :mash`, `ai-press-write!`, `vpad-stick!`; reads `brain-off`, writes `brain-m-left`, `-m-stick`, `-press-left` |
| 75 | `*masher-seats*` defvar (nil) |
| 77 | `masher-apply!` : `(brain-masher b)` per seat, `m-left`/`press-left` 0, log "duel masher <side>"; called from START-MATCH (flow.lisp:143) |
| 86 | `(define-debug-range (81030 81033))`: 81030 seat (0) P1, 81031 (1) P2, 81032 (0 1) both, 81033 none; calls `masher-apply!` if `*p1*` `*p2*` exist (else only sets seats for the next START-MATCH) |
Callers: `core-brain-step` core-ai.lisp:346-348 routes `(brain-masher b)` to `masher-step` first. Brain slots `masher`/`m-left`/`m-stick`: components.lisp:228-229. Masher-aware hooks (already ported in Rust): ichigo.lisp:879, hisagi.lisp:954. Native tool: tools/simgate/strat-run.lisp:559-561 (STRAT_DIF_P<n>=masher), tools/aieval.py (old "masher" = a different, retired habit player; not masher.lisp). tuning.lisp:479,542,560 mention it in comments only. tools/port/extract/extract.lisp:395 note: knob rows positional (extracted data covers `*masher-buttons*`; check if Rust has the table).

## 3. Tests
| file | checks touching practice/masher |
|---|---|
| tests/duel-rules/practice.lisp (52 lines) | 18 `(check ` forms: practice-refill, practice-fs-value, options defaults, `*practice-fs-levels*`, rows |
| tests/duel-rules/masher.lisp (55 lines) | 19 `(check ` forms: tables sum to 1, pick edge cases (0.0 -> (:j 2 0 :toward)), `masher-next` clock |
| tests/duel-control-test.lisp:266-342 | 41 checks: dummy-guard-left, dummy-counter-now-p, dummy-cancel-press (`dc`, lines 285-336), practice-reishi (339-342). File total 116 checks. NOT in PORTED.md (no row for duel-control-test at all; only `practice_reishi` exists in Rust control.rs, no checks) |
| tests/duel-rules/lhud-menu.lisp:23 | 1: "CHOOSE THE DUMMY" (Rust done: duel-look/tests/lhud_menu.rs:45) |
| tests/duel-rules/sim.lisp:7 | loads practice.lisp in its file list (no check) |
| tests/duel-rules/sublimation.lisp:23 | comment |
| tests/duel-rules-test.lisp:14,17 | runner lists "masher" and "practice" |
PORTED.md (rs/duel-sim/tests/PORTED.md, 118 lines): grep for practice / masher / onehand / dummy finds **no row** for practice.lisp or masher.lisp (both files absent from the table; totals say "18 Lisp test files" at M4b end). They need new rows (practice 18, masher 19, control dummy part 41).

Browser scripts (tests/scripts/, generated by tests/scripts/duel.py):
| script | what |
|---|---|
| duel-practice.json (212 events; duel.py:126-186, `write("practice")`) | MODE -> PRACTICE by keyboard, J J J on STAND, GUARD ALL, GUARD AFTER HIT, GAUGES INFINITE, HP/KONPAKU rows, RESET, pause rows, P1 AWAKEN row; shots. 2107 cmd |
| duel-practice-cancel.json (356; duel.py:681-723) | debug 2800+3a+b for 6 pairs KK KI IK IH HK HI, GUARD ALL cancelling presses, 2809-2815, S5 scene h2 |
| duel-practice-fs.json / -phone.json (192; duel.py:791-820) | 2800 + 2810/2811, FLASH STEP row by keyboard, SP cost lines; phone variant starts 2506 `--mobile --size 390x844` |
| duel-hisagi-j1-cancel.json (225; duel.py:749-777) | 83811-83814, J1 then J / SP |
| duel-sp-cues.json, duel-sp-break.json | PRACTICE KK + SP scenes 2823.. / 2827 (HUD cue shots) |
| duel-view-yama-k3.json, duel-view-strips.json | contain the word practice (checked loosely; likely the 2506/practice scene or a `duel practice` log filter; verify before keying) |
| tests/scripts/duel-mobile.py, tests/style-gates.py:186-189 | style-gates uses 2505 (vs-cpu, not practice) |
Tools: tools/simgate.py:36 COMPANION regex whitelists `duel practice` lines; tools/simgate/strat-run.lisp (masher via env); tools/port/extract/extract.lisp:395 (masher knobs); tools/port/oracle/gen.py (one mention, comment). tools/aieval.py "masher" is the old habit player (unrelated).

## 4. Rust side today
| where | what now |
|---|---|
| rs/duel-sim/src/state.rs:17 | `Mode::Practice` variant exists. **No practice options struct, no dummy state anywhere in rs/** |
| screens/mod.rs:511-521 | MODE pick PRACTICE: `sfx back` + `Msg::Refused{PRACTICE,M5}` -> log `duel: PRACTICE is not ported yet (M5)`; stays on MODE (ruling M3b-R1, DIVERGENCES §2 row, "temporary") |
| screens/mod.rs:356-379 | `PauseKey` enum (Resume Restart Select Title Camera); `pause_keys(m, &mut [PauseKey;5])`, `pause_label` -> `&'static str`, `pause_do` (:380). Practice's 14 rows with dynamic labels ("DUMMY  STAND") need new keys + a String/owned label + array size 14 |
| duel-look/src/hud/webhud.rs:176-190 | pause rows: `keys=[..;5]`, `md.put_str(10+i, ..)`, V18 count; needs 14 rows; webhud.rs:124,138,295 practice flag/clock/combo already done |
| duel-look/tests/lhud.rs:83 | `pause_row(&hd,"DUMMY  STAND")` draws a pause row with the DUMMY label (look side takes arbitrary strings: layout already tested) |
| duel-sim/src/flow.rs:418-420, 449-451, 512-514 | the 3 `unported!` PRACTICE sites: start-match tail ("practice"), match-over ("practice match-over"), match-system ("practice-step") |
| duel-sim/src/flow.rs:410 | `view_behind` already counts Practice |
| duel-sim/src/debug.rs:103 | `_ => unported!(debug {c})` swallows 2800-2815, 2832, 2506, 81030-81033 (only 2505/2495 `lhud_scene(m,s,practice=false)` exist at :133) |
| hisagi/debug.rs:29 | `83811..=83814 => unp(m)` (unported) |
| cpu/core_ai.rs:34-36 | `brain.masher` true -> `unported!("masher-step")` |
| cpu/mod.rs:146,255,298,495-519 | `Brain.masher: bool`, `m_left` fields exist and are snapshotted (:298); `start_match_cpu` hard-resets masher=false, m_left=0, press_left=0 for both (MASHER-APPLY! with no seats) |
| ichigo/hooks.rs:49-56,254 | `:struck` practice+KESSA branch already ported; masher excluded from parry help (ported) |
| hisagi/hooks.rs:196-198 | tick-brain excludes masher (ported) |
| ichigo/clones.rs:407 + ichigo/mod.rs:31 | `threat` hook (ICHIGO-THREAT) ported, no caller (kit.rs:404 "no site yet") |
| control.rs:1-2,33 | `practice_reishi` ported; dummy-* rules "M5" (not here) |
| duel-tools/src/replay.rs:1388-1397 | test `snap_rollout_keeps_unported` sets `brain.masher = true` as the one in-step unported source |
| duel-app/tests/game.rs:82-96 | `unported_surfaces_on_page`: sends debug 83811, expects `g.stopped` "unported debug 83811" |
| tests: screens.rs:140-152 `practice_is_refused`; hisagi.rs:1854-1857 (83811 -> m.unported); kit.rs:168 comment |

`unported!` macro: rs/duel-sim/src/lib.rs:41-52 (`unported!(m, name)` / `(m, name, ret)`: sets `m.unported = Some(name)` if none, `return ret`). Field `Match.unported: Option<&'static str>` state.rs:114.

`unported!(` real call sites in src (22 lines incl. docs): debug.rs:86 (2393 w/o fighters), :98 (2311/2510-12 w/o P1), :103 (catch-all), :345 (ichigo-test P2 action rows 2,4,10); hisagi/debug.rs:18 (`unp` closure), yama/debug.rs:25 (`unp` closure); cpu/core_ai.rs:35 (masher-step); cpu/ichigo_ki.rs:398 (IKS integer weights); combat.rs:545, :725 (float damage); flow.rs:419, :450, :513 (PRACTICE x3); gate.rs:37 (start-pair-gate bad slot); kit.rs:297 (`unp` hook stub probe); lib.rs:48 (macro) , :80 (macro's own test). Remainder of the 49 total grep hits are doc/comments/tests.

`.unported` read lines: **173 total** over `rs/**/*.rs`. Per file (count of lines): duel-sim/src: lib 4, hazards 5, kit 1, debug 12, combat 14, cine 1, round 6, core_sim 3, gauges 3, flow 11, cpu/core_ai 3, cpu/mcts 5, cpu/mod 2, ichigo/hooks 3 (= 73 in src); duel-sim/tests: yamamoto 9, sublimation 2, kit 2, fighter 6, screens 4, mcts 2, cpu 6, look 1, hisagi 24, combat 3, ken 3, fq 1 (= 63); duel-tools/src: draw 1, replay 25, cvc 1 (= 27); duel-look: tests/hisagi_stills 2, tests/scene 1, src/draw/mod 2, src/hud/hisagi 1 (= 6); duel-app: tests/game 1, tests/alloc 2, src/game 1 (= 4). (M4B_NOTES §10.2 counts 68 "guard" lines in 14 files of duel-sim/src; `.unported` greps slightly higher.)

Hook table `stub` column (kit.rs:292-421): `hook_table!` macro rows `name "key": fn-type = stub <closure>, generic <closure>;` (~30 hooks: tick reset hit struck dmg-mult parried clash unscaled armor ok link-ok p command link-move step-dist sp-gain-mult min-reach as-pick lv kikon-worth kikon-n cancel settled threat siphon hash bind bind-damage bind-heal ...). `unp(m,e,key,v)` at kit.rs:295 records the symbol the data names, returns the generic value. `set_stub(key)` (:321) fills one field; `Hooks::stubbed(key)` (:331) builds a table with only that stub (tests/kit.rs:164 and tests/fighter.rs:62 are the only users). M4B_NOTES §10.2/§11.3: all of it is "carried to M5: delete" (macro, Match.unported, Scene.unported, Search.cut, replay exit 3 / check_unported, duel-app STOPPED line, 68 guards, stub column). Threat hook has no caller until the dummy's `dummy-wave-threat` is ported.

DIVERGENCES §2 rows relevant: line ~34 (MODE's PRACTICE refusal, temporary, M5 removes), line 51 (14 unported! sites on Lisp paths no frozen scene reaches: stay or go per M5 ruling).

## 5. Answer key
- `build/oracle` is NOT present in this checkout (ls empty); the pinned index copy is docs/bevy/oracle-index.json (commit 54d10699, lisp_freeze 395fd0b6). It has 0 entries naming practice/masher/2800/8103x/83811; draw-scenes.json, page-log-check.sh, record.lisp, trace.lisp, scenarios/*.lisp: 0 mentions (one comment each in gen.py, extract.lisp about masher knobs).
- draw-scenes.json: only 2505 (vs-cpu) based scenes; no 2506 / PRACTICE scene. No PRACTICE sim trace, no page-log row (rows 1-16 = menus, Hisagi, Yamamoto scripts).
- To key PRACTICE from the frozen Lisp:
  1. Sim traces: a scenario in `tools/port/oracle/scenarios/` (trial-file style `scr-*` or a new driver). record.lisp/trace.lisp know only `E vs-start C1 C2 DIF SEED` (VS CPU) and `E cmd N`. Needs: either an `E cmd 2800+3a+b` trial (debug 2800 starts a real PRACTICE match via START-MATCH, so a trial file that sends 2800.. + scripted P1 vpad input + 2810-2815 toggles, one trace per file, is possible with no new recorder code) and/or a new `vs-start`-like `practice-start` TR action (menu path: *mode* :practice, options). Trace format: trace.lisp header (A/E/H lines; hash line includes P1/P2 gauges, so refill/aw/FS/INF effects are keyed). Record+replay: `python3 tools/port/oracle/gen.py sim <NAME>` (merges into INDEX.json; `--a-only` for A-line-agnostic accept); Rust side: `duel-tools replay`.
  2. Masher: scenarios with `E cmd 81030/81031/81032` before a CPU match (a `cvc` or trial trace; `vs-*` driver for 81031 + human P1). The CPU draws via sim-rnd01 so a trace pins the press stream. Also strat-run.lisp STRAT_DIF_P<n>=masher env path (not debug) if the gate tools are keyed.
  3. Draw scenes: add entries to `tools/port/oracle/draw-scenes.json` (format: name, "about", cmds `[cmd | [frame,cmd]]`, frames `a | a-b | a-b/k`, viewport `[w,h,dpr]`, labels, optional "devices"/"page"/"dt"); e.g. 2506 phone ∞, 2800 + pause rows (keys via "devices"), 2814/2810-2813; record with `python3 tools/port/oracle/gen.py draw <scene>` (twice, byte-compared, writes build/oracle/draw/<scene>.bin/.au/.vpad, `--check`). The look sink's pause panel with 14 rows is only keyable this way.
  4. Page-log rows: add a row to tools/port/page-log-check.sh running tests/scripts/duel-practice.json (and -cancel, -fs, -fs-phone, duel-hisagi-j1-cancel.json 83811-83814) on both pages (existing rows 14-16 pattern: script unmodified, shots dropped; compares combat log + hash lines + `duel ...` LOG-MSG lines, which include "duel practice ..." lines and "duel masher ..."). Invoke: `ROWS="17" tools/port/page-log-check.sh [RUST_DIST] [FROZEN_DIST]` (frozen dist wasm sha256 e35032a7 required; `RUN_QUERY` adds the Rust page query).
  5. Host tests: port tests/duel-rules/practice.lisp (18), masher.lisp (19), duel-control-test.lisp:266-342 (41) -> new rows in PORTED.md (no oracle needed; pure).
- Gen check: gen.py `look` stills (83 looks-gate stills) pinned to cvc scenarios, no practice.

## 6. Size estimate (Lisp lines to port)
| piece | lines |
|---|---|
| practice.lisp | 176 (incl. long docstrings; ~110 code) |
| control.lisp dummy/wave/practice-hp rules (198-269) | ~72 (dummy-cancel-press and wave-arrival are the bulk, ~55) |
| flow.lisp practice parts (start 1 line, match-over 6, match-system 2, practice-reset 10, pause-keys/label/do/option-keys 35, screen nav 3) | ~60 |
| debug.lisp (practice-cancel-scene 17, lhud-scene's practice arm 2, 2832, ranges 3) | ~25 |
| hisagi.lisp hs-j1-cancel-scene (+case row) | ~12 |
| Rust-side look: pause list from 5 -> 14 rows with owned labels (webhud.rs, screens PauseKey); already-done look bits: clock/inf, combo, mode row, SELECT title | ~small, no new Lisp lines |
| **PRACTICE total** | **~345 Lisp lines** (~240 excluding docstrings) |
| masher.lisp | 88 (tables 12, pure 3 fns ~25, step 17, apply 9, debug range 3) + glue: core-ai.lisp:346-348, flow.lisp:143, components slots (Rust fields exist), strat-run env hook (tool, optional) |
| tests to port | practice 18 + masher 19 + control dummy 41 + 5 browser scripts as page-log rows |
Dependencies the dummy needs from existing Rust: `kit_sp_start_p`, `kit_core_move`, `mv_ns_next`, `core_seg_ok_p`, `kit_sa_move`, `core_window_class`, `next_window_lead`, `core_verdict` (exist: Task 4+ of M1), hazard iteration for waves, `threat` hook (ported, uncalled). Needs new: `PracticeOpts` on `Match` (snapshot/restore + hash-neutral), ichigo hook no change.
