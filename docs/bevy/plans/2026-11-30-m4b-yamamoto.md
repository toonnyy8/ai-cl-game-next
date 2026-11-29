# M4b Yamamoto (his sim, heat and 爆炎, the Bankai, the CPU on him, his looks, eight cinematics, the page) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Yamamoto (roster 0) plays on the Rust page in all three forms: the Shikai, 爆炎 (the blaze form) and the Bankai 殘火の太刀.
His matches' per-tick hashes, combat log, CPU decisions, draw arrays and sounds equal the frozen Lisp's. SELECT and the menus show and
start him, and his stills go to the user as Lisp | Rust sheets. After M4b no fighter is refused, and the stubbed replay mode and every
Yamamoto-only `unported!` site are gone.

**Architecture:**
- **M4b is the second half of BEVY_PORT §7's M4 row.** M4a built the per-kit hook tables (`kit::Hooks` / `kit::REGISTRY` in
  `duel-sim`, `duel_look::kits::LookHooks` / `LOOKS` in `duel-look`). Yamamoto is a new kit module plus one registry line on each side.
  No generic module names him: the tests `no_kit_arm_in_generic_modules` and `no_kit_arm_in_generic_looks` extend to `yama::`.
- **The checklist** is M4A_NOTES §12.4's "M4b" items. Each is folded into the task that touches its files; Task 11 checks the list off.
- **The key already holds most of his sim.** `build/oracle/INDEX.json` has his 21 cvc traces (YY, YK, YI, YH, KY, IY, HY, seeds 1-3)
  and four trials (`trial-yamamoto-core`, `-blaze`, `-bankai`, `-sp30`). `build/oracle/fk` has his 63 clips. His kits, moves, clips,
  bodies and 49 `*ya-*` knobs are in `rs/duel-data/data`.
  - What it lacks, and Task 1 records from the frozen Lisp:
    - the brains' A lines of the 21 cvc traces (recorded at M0, before the A lines);
    - his G2 lines;
    - HARD / EASY rows and vs-human traces with him, and M4a's carried `vs-hisagi-mirror` (M4A_NOTES §12.3);
    - every draw scene with him (none of the 95 draws him but `menus`' select-2, masked today).
- **Where the code goes** (BEVY_PORT §4; his module split by role, as Hisagi's):
  - **`duel-sim`:** `yama/` (yama.lisp: `mod.rs` with `REG`, `state.rs` YSS and the pure rules, `heat.rs` the heat and 爆炎,
    `fire.rs` the fire hazards, `bankai.rs` the marks / garb / AS4 / reach swap, `cine.rs` his cinematics' step events, `debug.rs`
    87000-87999). He has no CPU file of his own: the generic core CPU and the MCTS play him (Task 4 ports what they read of him).
  - **`duel-look`:** `draw/yama/` (yama-look.lisp, yama-vfx.lisp), `cine/yama.rs` (yama-cine.lisp), his HUD bits in `hud/yama.rs`;
    the shared looks only he reaches (auras `:hellfire` / `:garb`, stamp kinds, smears 3-5, line cuts, `hem-spring.lisp`) in their
    modules, entered through `LookHooks`.
  - **`duel-app`:** nothing kit-specific: the page changes are M3b-R1's last lift.
- **Lanes.** Three at once in separate worktrees, as M4a ran (the user asked for parallel execution). The graph and the file
  ownership per lane are in "Lanes" below. The lead merges; each lane's merged gate is named in its task.

**Tech Stack:** Rust 1.99 (edition 2024), Bevy =0.20.1 (`duel-app` only), `libm` =0.2.16. Host ECL 24.5.10, gcc -m32 and Python 3 for
the Task 1 recorder. Node + headless Chrome (`tools/run.mjs`) for the page checks. `llvm-tools` (rustup) for Task 11's coverage run.

**Spec:** `docs/bevy/BEVY_PORT.md` (§2 goals, §3 determinism / performance rules, §4 crates and hooks, §5 floats, §6 verification,
§7 the M4 row). Also read:
- `docs/bevy/M4A_NOTES.md` §1 (how the key was extended), §6.1 (the look registry), §12.3 (the mirror trace), §12.4 (the M4b list);
- `docs/bevy/plans/2026-11-29-m4a-hisagi.md` (the same work for Hisagi: this plan follows its tasks' shape);
- `docs/bevy/M1_NOTES.md` §3 (the stubbed mode, which goes in Task 3);
- `docs/bevy/DIVERGENCES.md` (§1's Hisagi row, ruled 2026-11-30; §2's two M3b-R1 rows, which close in Task 8);
- `docs/duel/DUEL_YAMA_CORE.md` (what each hook, hazard and look is for; §3 heat / 爆炎, §7.4 西's absorb, §16-§19 the Bankai's looks,
  §22-§26 the Shikai's, §30-§40 the later changes), `docs/duel/DUEL_GAMEPLAY.md` "Debug commands" (the 87000-87999 row);
- `duel/lisp/kit.lisp` lines 612-691 (every hook point and its arguments).

## Global Constraints

- **Freeze.** Lisp is frozen at tag `lisp-freeze` (395fd0b6). Never edit `duel/`, `engine/` or `tests/`, and never edit
  `tools/simgate/stubs.c`. Reading them, or loading them into a scratch image under `build/`, is fine.
- **No redesign, no look changes.** A Lisp bug is ported as a bug and listed in `docs/bevy/DIVERGENCES.md` §1 with its "to rule on"
  text. A drift is fixed in Rust, never in the key. The one exception is a ruling the user has made (M4b-R5).
- **The old key does not move.** The 85 traces' non-A lines, `cvc-tag.txt`'s 88 lines, `cvc-tag-h.txt`'s 193, the 95 draw scenes'
  `.bin` / `.au` / `.vpad` and the 83 looks stills keep their pinned hashes (`docs/bevy/oracle-index.json`). New key files go beside them.
- **Crates.**
  - `duel-sim`: no Bevy, `#![forbid(unsafe_code)]`. `duel-look` depends on `duel-sim` and `duel-data` only, the same forbid.
  - `duel-app` is the only crate with Bevy (=0.20.1). No new dependency is expected; one needs a line of reason in the task report.
- **No kit name in a generic module.** `yama::` paths appear only in his kit modules, the two registries, the debug scenes and tests.
- **Data, never retyped.** A missing value (the 24 `*ya-*` parameters not in tuning.json, a look table, the cinematics' beats) goes into
  `tools/port/extract/extract.lisp`, then a re-extraction and a new checksum pin (integer and string tables leave it unchanged). Code is
  ported by hand and names its Lisp source (`// port: duel/lisp/yama.lisp YAMA-TICK`).
- **Floats** (M1's rules): a bare literal is single-float; doubles only from `d0`, `(float x 1d0)`, double data and `pi`; CL
  contagion; every transcendental through `libm`; no `mul_add`; the CL helpers live in `duel_sim::cl`. CL `MOD` of singles in looks
  goes through `cl::mod_f32` (DIVERGENCES §3).
- **Determinism.** His sim draws only from the sim stream, his looks only from the cosmetic stream. Native and wasm32 agree bit for bit.
- **Tolerances against the key.** Sim: byte-identical. Draw arrays, sound PCM: `|a − b| ≤ 1e-5 · max(1, |b|)`; integers exact. A scene
  that needs the tolerance (not `--exact`) is written up with its cause, as cine-ic-kessa-getsuga was.
- **Hot path.** 0 heap allocations per battle step with both CPUs on, and per rendered frame in `draw_frame`, the HUD and the deck.
- **The gates stay green after every task** (the numbers at M4a's close; each task's commit message quotes the ones it ran):
  - `tools/port/replay-gate.sh`: 47 OK; `--live`: 48 OK; `--snap` 47 / 48; `--wasm` / `--wasm --live`: 47 / 48;
  - `duel-tools cvc --check $ORACLE/cvc-tag.txt`: 88 lines; `--pairs kh,hk,hi,ih,hh --check $ORACLE/cvc-tag-h.txt`: 193 lines;
  - `ORACLE=… cargo test --release --workspace`: 436 passed, 0 failed, 3 ignored;
  - `duel-tools draw --check --exact`: 94 of 95, cine-ic-kessa-getsuga at 2.05e-7;
  - `tools/port/page-smoke.sh`: 15/15; `tools/port/page-log-check.sh`: rows 1-13; `stills.py --twice`: byte-identical;
  - `cargo clippy --workspace --all-targets`: 0 warnings (also `--release`, and the four crates on wasm32).
- **Scope.** Yamamoto whole. PRACTICE (83811-83814 and any PRACTICE path) is M5; the `unported!` sites it needs stay (M4b-R7).
- **Answer key path.** `ORACLE` = `/media/8tsp/projects/ai-cl-game-next-bevy/build/oracle`.
- **Repo rules.**
  - Bounded waits only; never `pkill` / `pgrep` of any form, `-x` and `-n` included (wait on a PID).
  - Subagents never push, merge, deploy or publish, and never edit the DEVLOG or the manual.
  - Never commit `build/`, `rs/target/`, `tests/shots/`, `dist/` or `*.profraw`.
  - Commit subjects start with `Bevy port M4b:`.
  - Ignore hook lines that say CONTEXT WARNING: they report the parent session.

## Rulings made while planning (the lead's; each with its cost if wrong)

- **M4b-R1, the end state.** After M4b every roster fighter that plays in the frozen build plays on the page. M3b-R1's refusal, its
  `:back` sound and the `duel: YAMAMOTO is not ported yet (M4)` line go; DIVERGENCES §2's two rows close.
  - The cost if wrong: none to the code.
- **M4b-R2, the startup heap.** Task 1 measures it on `main`'s release dist first (M4a's close: 105.4-109.8 MB against the 113.3 MB gate).
  An implementer never raises `--max-heap`; growth is reported with the `perf:` line before and after the commit. Growth that is his
  meshes and tables: the gate becomes the measured value + 4 MB, never above 128.0 MB (M4a-R2's ceiling). Any other growth is fixed.
  - The cost if wrong: a looser gate hides a startup regression on a phone.
- **M4b-R3, the 21 cvc traces are re-recorded for their A lines, and accepted only if every other line is byte-identical** to the
  pinned trace (M4a-R5's method).
  - The cost if wrong: a difference means the recorder perturbs a Yamamoto match. Stop and write it up; no trace is replaced.
- **M4b-R4, his G2 lines go in a new file `cvc-tag-y.txt`** (debug 2102, then 2000+s; `cvc-tag.txt` and `cvc-tag-h.txt` stay as they
  are). YK is s 28 (the looks gate's `LOOKS_SEEDS`); KY, YI, IY, YH, HY and YY take the lowest s < 100 that draws each pair, found by a
  scan in the frozen image and written into gen.py.
  - The cost if wrong: a wrong s is another pairing; the RESULTS line names both fighters.
- **M4b-R5, the user's ruling of 2026-11-30 against the key** (「卍解後就清除」: Hisagi's Shikai state, 餘電 included, is cleared once he
  awakens; DIVERGENCES §1's row, ruled).
  - Built with the ruling (DEVLOG §880): `Match.rulings: duel_sim::state::Rulings`, one `bool` per ruling, all off by default (the
    frozen behaviour, which the key's tools and the tests use); the page turns them all on (`Rulings::ALL`), and `?lisp` turns them off
    for page-log-check. Every Yamamoto trace (cvc-yh-s2 awakens Hisagi during 餘電) replays with the default.
  - A ruling the user makes during M4b is one more field and one `if` at its site, with a host test of both settings; M6 deletes the
    struct with the key.
  - The cost if wrong: none to the key; the page's ruled play is proven only by host tests.
- **M4b-R6, the stubbed mode goes** when YAMA-TICK is ported (Task 3): `--stub` / `--mask` in `duel-tools replay`, `--stubbed` in
  replay-gate.sh, `Match.stubs`, `flow::stub_tick`. Nothing is left to stub.
  - The cost if wrong: none; the mode only ever ran past the two M4 kits.
- **M4b-R7, the `unported!` scaffolding.** Task 10 removes every `unported!` / `look_unported` site that only Yamamoto reached and
  rewords the texts that still say "M4". `unported!`, `Match.unported` and the sites PRACTICE needs stay for M5, listed in M4B_NOTES.
  - The cost if wrong: a later PRACTICE task keeps a macro that might have gone.
- **M4b-R8, the 95 draw scenes are not re-keyed.** His scenes are new files. `menus` is compared whole once Task 8 lifts the mask.
- **M4b-R9, his debug range.** Every 87000-87999 command the frozen `yama.lisp` handles is ported (DUEL_GAMEPLAY's row): the sim ones
  in Tasks 2-3, the look ones (87448 / 87449's consing lines, 87480's top-down camera, 87481's footprints, 87601-87699 / 87910-87999's
  cinematic holds) in Tasks 6-7. The free numbers stay no-ops as in the Lisp.
- **M4b-R10, one still scenario beyond the looks gate.** `cine-yama` (Task 9) is rendered by stills.py from both dists. It is not among
  the 83 looks stills, so `build/oracle/stills` is unchanged.
- **M4b-R11, the vs traces.** Task 1 scans, as M4A_NOTES §12.3 did, which NORMAL CPU runs full-sim jobs against a human Yamamoto
  (record.lisp's device, seed 1729, seeds 4243 and 1-3). `vs-yamamoto` takes the CPU with the most jobs (a human Yamamoto's seat played by
  the stand-in brain); `vs-cpu-yamamoto` is a human Kenpachi against a NORMAL Yamamoto. With `vs-hisagi-mirror` (the carry): three.
  - The cost if wrong: a vs trace that keys no rollout; the scan's table says which.
- **M4b-R12, lanes own files.** A lane edits only its files ("Lanes"). `debug.rs`, `kit.rs`, `kits.rs` and `M4B_NOTES.md` are shared:
  each lane adds its own function or section and nothing else there. The cost if wrong: a merge conflict, resolved by the lead.

## Review Focus

1. **A form change while his fire is live.**
   - Heat reaching 100 (爆炎 at his next neutral), 爆炎 decaying out, the awakening from 爆炎 (it ends 爆炎, DUEL_YAMA_CORE §3), a Kikon
     or round reset, each while a ring, column, dome, tower or burn of his is alive.
   - Expected: the form's `:tick` / `:reset` and his hazards leave exactly the frozen state (YSS slot by slot, the hazards' list).
   - Test `form_change_keeps_the_lisp_state` (Task 3): each case stepped next to the frozen image's dump of the same scene (a Task 1
     scene's `.log` probe lines), and `replay-gate.sh` on the four trials.
2. **A rollout while his state is live.**
   - The CPU's full-sim rollouts and `--snap` snapshot the match with heat, 爆炎's burn, marks, a garb level and his hazards alive.
   - Expected: the restore brings back every YSS slot and hazard; nothing of a rollout leaks.
   - Test: `replay-gate.sh --snap` on his rows (Tasks 2-3), and `yss_survives_a_rollout` (Task 2): snapshot, 40 steps of pressed
     buttons, restore, the B line equal.
3. **Two kits' state crossing.**
   - His fire against Hisagi's bind and sickle (YH / HY), against Ichigo's clones (YI / IY), 西's absorb against every class (core.lisp
     29), his `:kikon-n` taking Konpaku from each opponent.
   - Expected: the frozen result (the rulings off, R5).
   - Test: the 21 cvc rows brainless (Task 3) and live (Task 4), with `Rulings::default()` (R5).
4. **The human seat as Yamamoto.**
   - The phone deck with his `:deck` look (87901), heat spent and refunded by presses, the stand-in brain in his seat.
   - Expected: the same moves as the frozen page for the same device events.
   - Test: `vs-yamamoto` (`--live --inject-side 0`), and page-log-check rows 14-16 (Task 8).
5. **SELECT with nobody refused.**
   - Every pick on either side in VS CPU, CPU VS CPU and the URL's `?p1=` / `?p2=`; `?p1=` with a retired kit's name still a bad param.
   - Expected: all four start; a retired name stays `bad` (M4a's `Params::parse` fix).
   - Test `yamamoto_confirms` (Task 8) and `retired_name_is_still_bad` (Task 8), and `menus` compared whole.

---

## Lanes

```
wave 0   Task 1  the key (K)            Task 2  YSS, Shikai, heat, 爆炎 (S)     Task 5  look rows, bodies, HUD bits (L)
wave 1                                  Task 3  the Bankai, cine events (S)     Task 6  YAMA-DRAW and his VFX (L)
wave 2   Task 4  the CPU on him (C)                                             Task 7  his eight cinematics (L)
wave 3   Task 8  the page (P)           Task 9  the stills sheet (P2)
wave 4   Task 10 scaffolding out (S)
wave 5   Task 11 close
```

| Task | Needs | Lane's files (R12) |
|---|---|---|
| 1 | nothing | `tools/port/oracle/`, `docs/bevy/oracle-index.json`, `M0_NOTES.md` §4 |
| 2 | nothing; its trace rows need 1 | `rs/duel-sim/src/yama/{mod,state,heat,fire}.rs`, `hashline.rs`, `components.rs`, `state.rs`, `kit.rs`, `core_sim.rs`, `combat.rs`, `fighter/` |
| 3 | 2 | `yama/{bankai,cine,debug}.rs`, `gauges.rs`, `flow.rs`, `cine.rs`, `duel-tools/src/replay.rs`, `replay-gate.sh` |
| 4 | 3; its live gate needs 1 | `rs/duel-sim/src/cpu/`, `rs/duel-tools/src/cvc.rs` |
| 5 | nothing; its mesh step needs 1 | `rs/duel-look/src` but `draw/yama/`, `cine/yama.rs` |
| 6 | 2 and 5 merged, 1; its Bankai scenes need 3, its battle scenes 4 | `rs/duel-look/src/draw/yama/`, `fx/` |
| 7 | 3 and 6 | `rs/duel-look/src/cine/yama.rs` |
| 8 | 4, 6, 7 merged | `screens/`, `draw/fighter.rs`'s menu mask, `duel-tools/src/draw.rs`, `duel-app`, `page-*.sh`, `DIVERGENCES.md` §2 |
| 9 | 7 merged; rerun after 8 | `tools/port/stills.py` |
| 10 | 8 | every crate's `unported!` sites |
| 11 | all | docs |

Each task has a reviewer. A lane's merged gate is run by the lead after the merge and written into `M4B_NOTES.md` under that task.

---

## File structure

```
tools/port/oracle/gen.py                 Task 1: TAG_Y, the HARD / EASY rows, the three vs scenarios
tools/port/oracle/draw-scenes.json       Task 1: + his scenes
tools/port/oracle/scenarios/vs-*.lisp    Task 1: + vs-yamamoto.lisp, vs-cpu-yamamoto.lisp, vs-hisagi-mirror.lisp
rs/duel-sim/src/yama/                    Task 2: mod.rs (REG), state.rs (Yss, the pure YA-* rules), heat.rs (heat, 爆炎, burn, cancel), fire.rs (YAMA-FIRE and the hazards)
                                         Task 3: bankai.rs (marks, garb, AS4, reach swap, BK-HIT / BK-TICK, :kikon-n), cine.rs (step events), debug.rs (87000-87999's sim commands)
rs/duel-look/src/draw/yama/              Task 6: mod.rs (YAMA-DRAW, YAMA-POSE), shikai.rs, blaze.rs, bankai.rs, vfx.rs (yama-vfx.lisp), probe.rs (87448 / 87449)
rs/duel-look/src/cine/yama.rs            Task 7
rs/duel-look/src/hud/yama.rs             Task 5: YAMA-HUD-LABEL, the heat strip, YAMA-BK-TAG, the deck
rs/duel-sim/tests/yamamoto.rs            Tasks 2-3: tests/duel-rules/yamamoto.lisp's 241 checks
tools/port/replay-gate.sh                Task 3 / 4: his rows; --stubbed goes
tools/port/page-log-check.sh             Task 8: row 2 without a refusal, rows 14-16
tools/port/stills.py                     Task 9
docs/bevy/M4B_NOTES.md                   every task's findings; Task 11 closes it
```

---

### Task 1: The baseline and Yamamoto's key

**Files:**
- Modify: `tools/port/oracle/gen.py`, `tools/port/oracle/draw-scenes.json`, `docs/bevy/oracle-index.json`, `docs/bevy/M0_NOTES.md` §4
- Create: `tools/port/oracle/scenarios/vs-{yamamoto,cpu-yamamoto,hisagi-mirror}.lisp`, `docs/bevy/M4B_NOTES.md` §1

**Interfaces:**
- Produces in `build/oracle/`:
  - `traces/`: the 21 cvc traces with A lines; `cvctag-{yk,ky,yi,iy,yh,hy,yy}`; `cvc-{yk,ky,yi,iy,yh,hy,yy}-s1-hard` and
    `cvc-yk-s1-easy`; `vs-yamamoto`, `vs-cpu-yamamoto`, `vs-hisagi-mirror`. 18 new traces: INDEX holds 103.
  - `cvc-tag-y.txt`: `cvc-tag.txt`'s format, pairs `yk ky yi iy yh hy yy`.
  - `draw/`: his scenes, each with `.bin`, `.au`, `.log` and, with a human side, `.vpad`.
- Consumes: gen.py `sim` / `draw`, the recorder unchanged.

- [ ] **Step 1: The startup heap, before anything** (R2). `tools/port/build-web.sh duel-app dist/rs-m4b-base release` on `main`, then
  `tools/port/page-smoke.sh dist/rs-m4b-base` three times. Write row 1's startup heap, the title's and a 24 s fight's `perf:` memory
  into M4B_NOTES §1 beside M4a's.
  - Expected: 15/15, each under 113.3 MB. Over: stop and report.
- [ ] **Step 2: Re-record the 21** (R3): `gen.py sim cvc-yy-s1 … cvc-hy-s3`. Per trace, the new file without its `A` lines and its
  `# A fields` header is byte-identical to the pinned one (sha1 in INDEX). Write the 21 results in §1. Expected: 21 identical.
- [ ] **Step 3: The new traces.**
  - `TAG_Y` (R4): `yk` 2028, the others by the scan (a scratch Lisp under `build/`). `cvctag-<pair>` traces, their RESULTS and 600-tick
    hash lines into `cvc-tag-y.txt`.
  - `DIF_ROWS` gains the seven HARD rows and `('y', 'k', 'easy')`. For each HARD row, count the plans, jobs and `*mc-sure*` deferrals
    (M2_NOTES §11's method) and write the table in §1.
  - The R11 scan (a table in §1), then the three vs scenarios. `vs-hisagi-mirror.lisp` is M4A_NOTES §12.3's form verbatim:
    `(:seed 1729 :matches ((:vs-start :hisagi :hisagi :normal 4243)))` (expect 17,789 steps, 77 job steps).
  - Expected: `gen.py replay` and `gen.py replay --live` pass on the 39 Yamamoto traces and the mirror in the Lisp.
- [ ] **Step 4: The draw scenes** in `draw-scenes.json`, each driven by commands the frozen build has; each scene's `about` quotes the
  command's meaning from DUEL_GAMEPLAY's 87000-87999 row.
  - **quiet** (4, `0-600/5`): `quiet-87000` (+30: 3 m from Kenpachi), `quiet-87201` (vs Hisagi), `quiet-87600` (87500+100: 爆炎 at the
    next neutral), `quiet-87446` (the Bankai at once).
  - **forms** (1): `forms-yamamoto`: 87030, then 87600 (heat 100) at 80 and 87446 at 200, each keyed on 3 frames 20 apart.
  - **segments** (4, every 2nd frame of each segment plus 20): `segs-ya-shikai` (87410-87419, 87460-87465), `segs-ya-blaze` (87470-87479),
    `segs-ya-bankai` (87420-87429, 87438), `segs-ya-bk-as` (87430-87436), each from a fresh 87030.
  - **battle** (7): `battle-2028` (YK) and the six seeds of Step 3. As `battle-2041`: the intro and every cinematic played, `0-3600/10`
    plus every frame of each cinematic's window, 爆炎's first entry and the first awakening.
  - **portrait** (1): `portrait-2028` at 390x844.
  - **cinematics** (9): `cine-ya-awaken` (87440), `-higashi` / `-nishi` / `-minami` (87450-87452), `-shiranui` / `-ennetsu` /
    `-nadegiri` (87482-87484), `-blaze-shiranui` (87485), each played through plus 30 frames, every 5th; `cine-ya-tenchi` (天地灰尽:
    the scene that plays YAMA-TENCHI-CINE, found in yama.lisp's callers and written into `about`).
  - **holds** (2): `hold-ya-87650` (87450, then 87650: frame 100), `hold-ya-87930` (87451, then 87930: frame 240).
  - **looks** (3): `probe-ya` (87448 at 30, 87449 at 60, 87900 at 90: their lines in the log), `topdown-ya` (87480 then 87420),
    `footprints-ya` (87481 then 87412).
  - **deck** (2): `deck-87030`, `deck-87446` at 390x844, coarse, with 87901.
  - **hud** (1): `hud-ya`: 87030, then 87500+h for h = 0, 30, 60, 99, 100 a second apart, then 87446 and 87441-87443 (the marks).
  - **shell** (1): `select-2400` (SELECT with P1 Yamamoto, if 2400+i is SELECT with P1 roster i as 2404 is; else the frozen command
    that does it), Enter confirms, the intro skipped, 300 frames.
  - A scene the frozen image cannot drive is dropped with its reason in §1, and the count is corrected there and in Task 11.
- [ ] **Step 5:** `python3 tools/port/oracle/gen.py draw <the names>`. Expected: every scene `draw OK` twice, byte-identical; the 95 old
  scenes' files untouched (sha1 against the pins). Record sizes, times and each scene's Yamamoto mesh ids drawn in §1.
- [ ] **Step 6:** Pin the new hashes in `docs/bevy/oracle-index.json`. Commit `Bevy port M4b: Yamamoto's key (21 cvc traces re-recorded
  with A lines, their other lines unchanged; 18 new traces, cvc-tag-y.txt N lines; M draw scenes; the 95 unchanged; startup heap X MB)`.

### Task 2: YSS, the Shikai, heat and 爆炎

**Files:**
- Create: `rs/duel-sim/src/yama/{mod,state,heat,fire}.rs`, `rs/duel-sim/tests/yamamoto.rs`
- Modify: `components.rs` / `state.rs` (the `Yss` store, its snapshot and per-match reset), `hashline.rs` (YSS's slots, the `:hash`
  hook), `kit.rs` (`REGISTRY` + `&yama::REG`; `find_move`'s 7 Yamamoto names), `knobs.rs` (his knobs), `core_sim.rs` (`:sp-free`,
  西's absorb only if its generic side is missing), `combat.rs` / `fighter/` (only what a hook's generic side lacks), `debug.rs`,
  `tools/port/extract/extract.lisp` (only for a missing knob)

**Interfaces:**
- Produces:
  - `yama::state::Yss`: the Lisp's YSS component (yama.lisp 512), every slot in its order; the pure rules YA-BEARING-POINT …
    YA-AS4-KONPAKU (yama.lisp 402-494) as plain functions.
  - `yama::REG` with the base and blaze tables (yama.lisp 134 and the blaze defkit's `:inherit`): `tick` YAMA-TICK, `hit` YAMA-HIT,
    `cancel` YAMA-CANCEL, `dmg_mult` YAMA-DMG-MULT, `hash`; looks `YAMA-POSE`, `YAMA-DRAW`, `YAMA-HUD-LABEL` (bound in Task 5).
  - The fire: YAMA-FIRE, YAMA-HZ and the Shikai / 爆炎 hazards (wave, column, ring, dome, nade-split) with their moves' `:on-frame`
    hooks; the heat (YAMA-HEAT-GAIN!, -SEG-HEAT, -HEAT-BACK!), 爆炎 (YAMA-BLAZE-IN!, YA-FORM-NEXT, YA-BLAZE-DECAY), the burn.
  - `yama::debug`: 87000-87419, 87460-87479, 87490, 87500-87600, 87700-87899, 87900 (the probe line), 87901's sim side.
- Consumes: M4a's `Hooks`, `Reg`, `MoveHooks`; Task 1's traces.

- [ ] **Step 1: Failing tests.**
  - `tests/yamamoto.rs`: the Shikai's and 爆炎's checks of `tests/duel-rules/yamamoto.lisp` (241 checks in all; Task 3 ports the Bankai's),
    the same expected values.
  - `yss_survives_a_rollout` (Review Focus 2). The Yamamoto rows of PORTED.md that need only these forms (triangle, sp, core, kit loops:
    `tests/kit.rs`' `live` walks *FORMS* with his base and blaze forms).
  - Run `cargo test -p duel-sim --test yamamoto`. Expected: FAIL (no module).
- [ ] **Step 2:** Port `Yss`, the store, its snapshot and reset, the B fields and the hash. Run `duel-tools replay
  $ORACLE/traces/trial-yamamoto-core.trace`. Expected: it now stops `UNPORTED YAMA-TICK`, not `DIVERGED … H:`.
- [ ] **Step 3:** Port the functions above, each naming its source. `kit::find_move` serves his 7 names from `var/moves/` first, as
  FIND-MOVE does. Every `Params` key his hooks read is checked for an integer token (M1 T3's audit, M4A_NOTES §12.4).
- [ ] **Step 4: The gate for this task.** Brainless with `--allow-unported` and again with `--snap`: the 21 cvc, `trial-yamamoto-core`,
  `-blaze`, `-sp30`. Expected: every row `OK` or `UNPORTED` naming a Bankai symbol (YAMA-BK-TICK, YAMA-BK-HIT, YAMA-KIKON-N,
  YAMA-BANKAI-ENTER, a Bankai move's hook). No `DIVERGED`. Each row's stop step in M4B_NOTES §2: the awakening's. The two trials
  without the Bankai are `OK` whole.
- [ ] **Step 5:** Old gates (replay 47, `--live` 48, cvc 88 + 193, cargo test, clippy 0). Commit `Bevy port M4b: Yamamoto's state, heat
  and 爆炎 (YSS in the hash and B lines, his Shikai fire, N host checks; his traces run to the awakening, two trials OK)`.

### Task 3: The Bankai, his cinematics' step events, the stubbed mode out

**Files:**
- Create: `rs/duel-sim/src/yama/{bankai,cine,debug}.rs` (debug.rs grows from Task 2's)
- Modify: `yama/mod.rs` (the Bankai table in `REG`), `gauges.rs`,
  `flow.rs` (`stub_tick` goes), `cine.rs` (his eight through `Reg.cines`), `rs/duel-tools/src/replay.rs` (`--stub` / `--mask` go), `tools/port/replay-gate.sh` (`--stubbed` goes), `rs/duel-sim/tests/yamamoto.rs`, `PORTED.md`

**Interfaces:**
- Produces:
  - `REG`'s Bankai table (yama.lisp 391): `hit` YAMA-BK-HIT, `tick` YAMA-BK-TICK, `dmg_mult`, `kikon_n` YAMA-KIKON-N, `hash`, and the
    look keys it names (`:planted`, `:victim-look`, `:armored-fx`, bound in Task 6).
  - YAMA-BANKAI-ENTER (the form's `:enter`), the marks (YAMA-MARK!), the garb (YAMA-GARB-SET / -SPENT), AS4 (YAMA-AS4-START / -SPENT),
    YAMA-REACH-SWAP, the Bankai's hazards (tower, topple, shatter) and their moves' hooks.
  - `yama::cine::YaCine` (tenchi, bankai, higashi, nishi, minami, shiranui, ennetsu, nadegiri) and its step events, through `Reg.cines`.
  - `yama::debug`: the rest of R9's sim commands (87420-87447, 87450-87459's scene setup, 87438).
- Consumes: Task 2's `Yss`, fire and heat.

- [ ] **Step 1: Failing tests.** The rest of yamamoto.lisp's 241 checks; `form_change_keeps_the_lisp_state` (Review Focus 1).
  Expected: FAIL.
- [ ] **Step 2:** Port the Bankai's functions (yama.lisp 801-880), the Bankai moves' hooks and the eight cinematics' scripts.
  `E core-start`'s lower-case lookup checked on his moves (trial-yamamoto-bankai starts one: M4A_NOTES §12.4).
- [ ] **Step 3:** Remove the stubbed mode (R6).
- [ ] **Step 4:** Port the sim debug commands. Each with a log line gets a host test against a Task 1 scene's `.log` (`probe-ya`,
  `hud-ya`, `forms-yamamoto`).
- [ ] **Step 5:** `replay-gate.sh`'s default set gains the 21 cvc, the 7 `cvctag-y` and the four trials. Run it, `--snap`, `--wasm`.
  Expected: **79 OK** each (47 + 21 + 7 + 4), with `Rulings::default()` (R5).
  - `cargo test -p duel-sim --test yamamoto`: the 241 checks ported or in PORTED.md with a reason (a check that needs a look goes to
    Task 6 and is ported there: M4a's lesson, "owed by Task N" is checked at the close).
- [ ] **Step 6:** 0 allocations in the battle steps of cvc-yk-s1, cvc-yy-s1, cvc-yh-s1 brainless. Old gates, clippy 0. Commit
  `Bevy port M4b: Yamamoto's Bankai, his cinematics' step events and debug range, the stubbed mode gone
  (replay 79 OK natively, in wasm32 and with --snap; 241 host checks; 0 allocations a step)`.

### Task 4: The CPU on Yamamoto

**Files:**
- Modify: `cpu/core_ai.rs`, `cpu/mcts_lite.rs` / `mcts.rs` / `glue.rs` / `style.rs` (only what his rows reach unported: his
  `:ns-range`, `:sp-free`, his classes in the light model, an outcome table row), `cpu/mod.rs`, `rs/duel-tools/src/cvc.rs`
  (`--pairs yk,ky,yi,iy,yh,hy,yy`, R4's seeds), `tools/port/replay-gate.sh` (`--live`'s set), `rs/duel-sim/tests/{cpu,mcts,strategy}.rs`

**Interfaces:**
- Consumes: Task 3's whole kit. This lane branches off Task 3's head.

- [ ] **Step 1: Failing tests.** The deferred Yamamoto rows of `strategy.lisp` / `style-knob.lisp` / `mcts*.lisp` (PORTED.md);
  `live_first_step_matches_the_key` extended to cvc-yk-s1, cvc-ky-s1, cvc-yy-s1 (every `p*.brain-*` field of the step-301 A line).
  Expected: FAIL.
- [ ] **Step 2:** Port what the rows stop on, in MANIFEST order; each site names its Lisp source.
- [ ] **Step 3: The gate.** `--live`'s set gains the 21 cvc, the 7 `cvctag-y`, the 8 HARD / EASY rows (`--live`) and the three vs traces
  (`--live --inject-side 0`). Run `--live`, `--live --snap`, `--wasm --live`. Expected: **87 OK** each (48 + 21 + 7 + 8 + 3).
  - `duel-tools cvc --check` on `cvc-tag.txt` (88), `--pairs kh,hk,hi,ih,hh` on `cvc-tag-h.txt` (193), `--pairs yk,ky,yi,iy,yh,hy,yy`
    on `cvc-tag-y.txt` (Task 1's N). Expected: equal.
  - 0 allocations in the battle steps of the 28 Yamamoto cvc rows with both CPUs on.
- [ ] **Step 4:** Which HARD paths his rows reach (Task 1's table against the Rust run's counters) into M4B_NOTES §4. Commit
  `Bevy port M4b: the CPU on Yamamoto (--live 87 OK, cvc-tag-y N lines, the mirror trace keyed)`.

### Task 5: His look rows, bodies and HUD bits

**Files:**
- Create: `rs/duel-look/src/hud/yama.rs`
- Modify: `rs/duel-look/src/kits.rs` (his `LOOKS` rows: the symbols his three kits name), `mesh/mod.rs` (`PORTED`), `hud/plate.rs`
  (the heat strip), `hud/webhud.rs` (the meter label), `canvas.rs` (his `:deck`), `rs/duel-look/tests/{mesh,art,fk,lhud}.rs`

**Interfaces:**
- Produces: `mesh::PORTED` with `yamamoto`, `yamamoto-bare`, `yamamoto-tybw`, `skeleton`, `ryujin-jakka`, `zanka`, `ya-cane`
  (M3A_NOTES §3's list); YAMA-HUD-LABEL, the heat strip (lhud-plate.lisp's kit strip), YAMA-BK-TAG; his deck look.
- Consumes: M4a's `LookHooks`; Task 2's `Yss` readers (written against yama.lisp until Task 2 merges into the lane).

- [ ] **Step 1: The body.** `tests/mesh.rs` `meshes_match_key` covers his meshes against Task 1's scenes; port any mesh builder his
  shapes need that M3a left out (`:squash`, MB-BOX `:colors`, MB-PLANE: M3A_NOTES §3). Expected: every drawn mesh bit-equal or within
  1e-5 with its cause.
- [ ] **Step 2: Clips and reach.** `tests/fk.rs` covers his 63 clips: confirm and say so. `tests/art.rs`'s reach checks walk his three
  forms (art.lisp 59 / 99 / 100 / 413: drawn reach = hit reach ± 0.15 m).
- [ ] **Step 3: The HUD bits** (after Task 2 is in the lane). `duel-tools draw --check` on `hud-ya`, `deck-87030`, `deck-87446`,
  `--arrays hb,hk`. Expected: equal on every keyed frame.
- [ ] **Step 4:** `page-smoke.sh` on a release dist: 15/15, the startup heap against Task 1's (R2: report, never raise). Commit
  `Bevy port M4b: Yamamoto's bodies and weapons (N meshes equal), his heat strip, tags and deck; startup heap X MB`.

### Task 6: YAMA-DRAW, his VFX and the shared looks only he reaches

**Files:**
- Create: `rs/duel-look/src/draw/yama/{mod,shikai,blaze,bankai,vfx,probe}.rs`
- Modify: `kits.rs` (his `draw`, `pose`, `hit_fx`, `armored_fx`, `planted`, `victim_look` rows), `fx/stamps.rs` (kinds 17-22, 25-29;
  kind 18 in `st_ring`), `fx/vfx.rs` (the `:hellfire` / `:garb` auras, smears 3-5, the line cuts), `fx/hazard.rs` (his hazards' looks),
  `draw/hem.rs` or the module holding `hem-spring.lisp` (his haori), `scene.rs` (yama-look.lisp's 29 `defvar`s as one preallocated
  struct per side), `rs/duel-app/tests/alloc.rs`

**Interfaces:**
- Produces: `draw::yama::yama_draw` (YAMA-DRAW and its `defun`s), `yama_pose` (YAMA-POSE), his hazards' looks, 87448 / 87449's consing
  lines (the port's bytes, 0), 87480's camera and 87481's footprints.
- Consumes: Task 5's rows, Task 2-3's `Yss` and hazards, Task 1's scenes.

- [ ] **Step 1:** `duel-tools draw --check` on `quiet-87000`. Expected: FAIL, `draw UNPORTED … a kit's :draw hook`.
- [ ] **Step 2:** The Shikai's and 爆炎's draw path: `quiet-87000`, `quiet-87201`, `quiet-87600`, `segs-ya-shikai`, `segs-ya-blaze`
  `--exact`. Expected: equal on every array, sound bit for bit, 0 allocations a frame. (Lane-local: these need only Task 2.)
- [ ] **Step 3:** The Bankai's: `quiet-87446`, `forms-yamamoto`, `segs-ya-bankai`, `segs-ya-bk-as`, `probe-ya`, `topdown-ya`,
  `footprints-ya`, `hud-ya`, `deck-*`.
- [ ] **Step 4: The merged gate** (after Tasks 3 and 4 merge): the seven battle scenes and `portrait-2028` `--exact`, all arrays; a
  battle scene's cinematic windows are Task 7's (compare with `--frames` up to the first cinematic until then).
- [ ] **Step 5:** duel-app `tests/alloc.rs` `yamamoto_frames_allocate_nothing`: a Yamamoto mirror both awakened, drawn through `Game`
  for 600 frames after its warm-up. The yamamoto.lisp checks Task 3 sent here ported. Old gates. Commit `Bevy port M4b: YAMA-DRAW and his
  fire (N scenes equal, 0 allocations a frame)`.

### Task 7: His eight cinematics' looks

**Files:**
- Create: `rs/duel-look/src/cine/yama.rs`
- Modify: `rs/duel-look/src/cine/mod.rs` (his `at` / `during` through the look registry; the `:intro-weapon` `(:ya-cane 81)`),
  `rs/duel-look/src/kits.rs`

**Interfaces:**
- Produces: `cine::yama::{at, during}` for `YaCine`'s eight (yama-cine.lisp: 8 `defcine`, 22 `defun`s of looks) and the holds of
  87601-87699 / 87910-87999.
- Consumes: Task 3's `YaCine`, Task 6's looks.

- [ ] **Step 1:** `duel-tools draw --check` on the nine `cine-ya-*` scenes. Expected: FAIL (`look_unported`, a kit's cinematic).
- [ ] **Step 2:** Port the eight, one commit each is fine; after each, its scene `--exact`.
- [ ] **Step 3:** The nine cine scenes, the two holds and the seven battle scenes whole. Expected: equal on every array; each scene's
  `.au` call stream and PCM bit for bit; 0 allocations.
- [ ] **Step 4:** Old gates. Commit `Bevy port M4b: Yamamoto's eight cinematics (N scenes and the seven battle scenes whole)`.

### Task 8: Yamamoto on SELECT and the page

**Files:**
- Modify: `rs/duel-sim/src/screens/{mod,select}.rs` (`ported_p` goes or is always true), `rs/duel-look/src/draw/fighter.rs` (the menus'
  mask goes), `rs/duel-tools/src/draw.rs` (the mask goes), `rs/duel-app/src/page.rs`, `tools/port/page-log-check.sh`,
  `tools/port/page-smoke.sh`, `docs/bevy/DIVERGENCES.md` §2, `rs/duel-sim/tests/screens.rs`

- [ ] **Step 1: Failing tests.** `yamamoto_confirms` and `retired_name_is_still_bad` (Review Focus 5); `select-2400` and `menus` whole.
  Expected: FAIL (refused / masked).
- [ ] **Step 2:** SELECT starts him; the masks go. `draw --check --exact` on every scene. Expected: all `--exact` but
  cine-ic-kessa-getsuga (2.05e-7) and any scene Tasks 6-7 wrote up; `menus` compared whole.
- [ ] **Step 3: page-log-check.** Row 2 runs `?p2=yamamoto` with no refusal. New rows, each against the frozen page:
  - 14: `tests/scripts/duel-yama-core.json` and `duel-yama-blaze.json` (heat, 爆炎, the probe lines);
  - 15: `duel-yama-bankai.json` and `duel-yama-k4-kikon.json` (the Bankai, a Kikon cinematic played);
  - 16: `duel-yama-s5-kikon.json` and `duel-yama-sp30.json` (the Shikai's Kikon, SP on the gauge).
  - page-log-check runs the Rust page with `?lisp` (R5: the rulings off), as since DEVLOG §880.
  - Expected: rows 1-16 PASS. Each row's line counts into M4B_NOTES §8.
- [ ] **Step 4:** DIVERGENCES §2's two M3b-R1 rows deleted with a line in §8. page-smoke 15/15 with the startup heap (R2). Commit
  `Bevy port M4b: Yamamoto on SELECT and the page (nobody refused; every scene compared whole; page-log-check 1-16)`.

### Task 9: The stills sheet

**Files:**
- Modify: `tools/port/stills.py`

- [ ] **Step 1:** The default list gains `cvc-yk`; the `M4` notes list empties. A new scenario `cine-yama` (R10), the same script on both
  dists: for each of 87440, 87450, 87451, 87452, 87482, 87483, 87484, 87485: the command, stills 1.0 s and 2.0 s after it (16 stills).
- [ ] **Step 2:** `stills.py --twice` on a release dist. Expected: every Rust still byte-identical across the two renders; none under
  SSIM 0.98 (`menus` select-2 now among them at 0.998 or above), any exception with a known cause in M4B_NOTES §9.
- [ ] **Step 3:** Commit `Bevy port M4b: the stills sheet with Yamamoto (N stills in M scenarios, the SSIM table)`.

### Task 10: The scaffolding out

**Files:**
- Modify: every `unported!` / `look_unported` site in `rs/` (65 `.unported` reads in 14 duel-sim files and 28 `unported!(` sites in 17 at
  M4a's close), `docs/bevy/M1_NOTES.md` §3 (a closing line)

- [ ] **Step 1:** List every site with what reaches it (grep + the coverage run of Task 11's method on the 87 live rows). Each is:
  removed (only Yamamoto or the stubbed mode reached it), kept for M5 (a PRACTICE path, named), or kept as a real refusal (a retired kit:
  unreachable, `unreachable!` with its reason). The list goes into M4B_NOTES §10.
- [ ] **Step 2:** Remove the first kind, reword the texts that say "M4" (M4A_NOTES §12.4). Every gate after: replay 79 / `--live` 87
  (native, wasm32, `--snap`), cvc 88 / 193 / N, cargo test, draw, clippy 0. Commit `Bevy port M4b: the M4 scaffolding out (N sites
  removed, M kept for PRACTICE)`.

### Task 11: Close M4b

**Files:**
- Modify: `docs/bevy/M4B_NOTES.md` (the close), `docs/bevy/BEVY_PORT.md` §7 (M4 done), `docs/bevy/DIVERGENCES.md`, `docs/README.md`

- [ ] **Step 1: The numbers** (BEVY_PORT §6.4), as M4A_NOTES §12.1 with M4a's column kept: steps/s with both CPUs on for cvc-kk-s1 /
  cvc-ki-s1 / cvc-ii-s1 / cvc-hk-s1 / cvc-hi-s1 / cvc-hh-s1 against M4a's, and cvc-yk-s1 / cvc-yi-s1 / cvc-yy-s1 against the Lisp
  (`tools/port/sim-bench.lisp`; the gate is 3×); wasm32; the frame time of a Yamamoto fight (2028) beside 2005 and 2041; startup and
  heaps (R2's history); `index.gzip.wasm` (under 15 MB); 0 allocations.
- [ ] **Step 2: Coverage** over the 87 live rows, plain and `--snap 40`: `yama/`'s functions no row reaches, each with its host test or
  "none".
- [ ] **Step 3: Check off** M4A_NOTES §12.4's M4b items and every "owed by Task N" line in PORTED.md (M4a's lesson): done, carried to M5
  with a reason, or moot.
- [ ] **Step 4: Every gate on the final tree**, as a table:

| gate | expected |
|---|---|
| clippy (all targets, `--release`, four crates on wasm32) | 0 warnings |
| `replay-gate.sh` (also `--snap`, `--wasm`) | 79 OK |
| `replay-gate.sh --live` (also `--snap`, `--wasm --live`) | 87 OK |
| `cvc --check` cvc-tag / cvc-tag-h / cvc-tag-y | 88 / 193 / N lines equal |
| `cargo test --release --workspace` | 0 failed; 436 + the new; 3 ignored or fewer |
| yamamoto.lisp's 241 checks | ported, or in PORTED.md with a reason (no "owed by") |
| `draw --check --exact`, every scene | all `--exact` but cine-ic-kessa-getsuga (and any written up); 0 allocations |
| `page-smoke.sh` | 15/15 under R2's gate |
| `page-log-check.sh` | rows 1-16 PASS |
| `stills.py --twice` | every still byte-identical over two renders; none under 0.98 |

- [ ] **Step 5: The release dist** `dist/rs-m4b-release` on the final tree: the Artifact's files with bytes and sha256, `index.gzip.wasm`
  decompressing to `index.wasm` byte for byte. The lead publishes the playtest Artifact.
- [ ] **Step 6:** Commit `Bevy port M4b: close (the numbers, the carries checked off, every gate, the release dist's sha256 list)`.

---

## Questions only the user can answer

None. Yamamoto is ported as he is at the freeze. A Lisp bug found in his code goes to DIVERGENCES §1 for the user to rule on, as the
seven there; the one ruled so far (Hisagi's Shikai state, 2026-11-30) is played by the page and off for the key (`Rulings`, R5). The
user's part comes at the close: the stills (with `cine-yama`'s 16) and the playtest with all four fighters.
