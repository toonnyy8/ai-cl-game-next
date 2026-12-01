# M5 notes: the parity sweep

Plan: `docs/bevy/plans/2026-11-30-m5-parity-sweep.md` (rulings M5-R1..R11). Each task writes its own section (M5-R11).

## 1. The key: PRACTICE, the masher, the frozen pages' logs (Task 1)

The key is the shared `build/oracle` (a worktree's `build/oracle` and `build/simgate` link to the one real key). Files were only
added; every file pinned before keeps its bytes, but for `INDEX.json` and `draw/INDEX.json`, which gained entries and nothing else
(checked: each, its new entries removed, equals the file before, text for text; `draw/meshes.json` is byte-identical). The images
(`build/simgate/duel.fas`, `rec/`, `draw-img/` sha1 1f941ffe…) were not rebuilt: the worktree's sources were given an older mtime.

### 1.1 What was built (tools/port/oracle/)

- **record.lisp's vs driver takes timeline entries.** The brief's trial-file route cannot drive PRACTICE: TRIAL-RUN drives P1 through
  his brain, and in PRACTICE P1 is human (no brain), so `trial-core-drive` would hand TRIAL-STEP a NIL brain. A scenario entry is now
  `(:cmd N | :vs-start C1 C2 DIF SEED | :pause KEY DIR &key frames at random)`: without `:frames` the old behaviour (P1's random
  device until the battle ends: every vs trace before M5 runs as it did); with `:frames F` F frames with P1 on REC-SCRIPT-DEVICE (or
  the random device with `:random t`), the `:at` items run before their frame (`(F :cmd N)`, `(F :pause KEY DIR)`, a press
  `(F BUTTON [ticks])`, BUTTON `:j :sp :step :hoho :burst :awaken`). The scripted device keeps trace.lisp's reader contract (its held
  state changes only on a new vpad tick outside a rollout; every read writes it again), so both replayers read these traces as any vs
  trace; it restarts on P1's new vpad (a scene's new match, RESET POSITION).
- **`E pause KEY DIR`** (trace.lisp's grammar, TR-APPLY-EVENT, record.lisp's `*rec-actions*`): PAUSE-DO, the pause row's effect
  without opening the pause. The P1 AWAKEN row (what makes `aw-done` NIL) and RESET POSITION have no debug command: PAUSE-DO is their
  only caller (flow.lisp 331-342; PRACTICE-RESET's only caller). **The Rust replay (`duel-tools` `apply_event`) needs the same arm**
  (`screens::pause_do`, Task 6's port): practice-ko and practice-rollout carry `E pause` lines; the six practice-cancel traces do not.
- **gen.py**: `practice-*.lisp` scenarios are vs-driver traces under their own name; `MASHER` (cmds traces); PRACTICE traces are
  accepted on the live replay (`LIVE_ONLY`: the brainless replay removes the brains, and PRACTICE-STEP's DUMMY-PRESS! writes the
  dummy's brain every frame: it stops in STRUCTURE-SET on a NIL brain; **Task 2's brainless Rust replay meets the same dependency**);
  a partial `draw` run keeps the draw INDEX's header and stamps each new scene `recorded`; `DRAW_FAS` by its real path (below);
  `pages` (§1.4).
- **tools/port/script-sweep.py** (§1.5).

### 1.2 The sim traces (Steps 1-2)

`gen.py sim practice-kk … masher-p1-yk`: each recorded on the recorder's image, the non-perturbation run equal, replayed OK (PRACTICE
live, the masher brainless); a second recording of each in a fresh process is byte-identical (§1.6).

| trace | kind | start | steps | last tick | compared lines | P1 presses | sha1 |
|---|---|---|---|---|---|---|---|
| practice-kk | vs | 2800 ×11, 2810 2812 2813 2814 2815 ×2 | 3151 | 372 | 158 | 19 | 5e5a4f74 |
| practice-ki | vs | 2801 ×5 | 1779 | 336 | 87 | 13 | 6381da67 |
| practice-ik | vs | 2803 ×7, 2511 ×2, 2814 | 2651 | 436 | 119 | 19 | 1fee144a |
| practice-ih | vs | 2805 ×6 | 1995 | 216 | 100 | 13 | b386bafe |
| practice-hk | vs | 2806 ×6, 2810 | 2115 | 336 | 118 | 16 | 448851a5 |
| practice-hi | vs | 2807 ×5, 2809, 2810, 2811 | 2251 | 808 | 130 | 15 | bdd2528f |
| practice-ko | vs | 2803 2810 2814 2511, 2497, E pause ×3 | 482 | 155 | 19 | 9 | fc8a719f |
| practice-rollout | vs | 2804 2832, E pause :P1-AW -1 | 1301 | 1301 | 167 | 34 | fdded813 |
| masher-p1 | cmds | 81030 30000 31101 200110 | 13510 | 13210 | 22 | | 876cb763 |
| masher-p2 | cmds | 81031 30000 31101 200110 | 17795 | 17495 | 29 | | f532dc4e |
| masher-both | cmds | 81032 30000 31101 200110 | 17070 | 16770 | 28 | | 0ee56951 |
| masher-p1-yk | cmds | 81030 30000 31101 200010 | 17581 | 17281 | 29 | | eb2ca895 |

The six practice-cancel traces are tests/scripts/duel.py PRACTICE-CANCEL-SCRIPT's scenes per pair (the presses at the script's
offset + 3 frames, held 3 ticks; each scene the script's ticks + 36 frames); the script's scenes g (HK), h / h2 (IK), i / j / k and
its last 2815 (KK) sit with their pair, and practice-hi adds what no script sends: 2809 (a fresh scene in the same match) and 2810
then 2811. CANCEL lines per trace: KK 18, KI 16, IK 20 (2 on the wave: `P1 wave … CANCEL`), IH 16, HK 16, HI 17.

Expected lines against the real output:

- *"each new trace's hash lines differ from a VS CPU trace's (V0 bit 16 and V1 = -1 show PRACTICE)"*: V0 / V1 are the HUD model's
  values (webhud.lisp WEBHUD-SYNC), not in a sim trace's H or B lines. What the traces carry instead: the B line's `*timer*` is 18000 on
  every step of every PRACTICE trace (MATCH-SYSTEM runs PRACTICE-STEP, no timer) against 12,123 distinct values in cvc-kk-s1; the
  dummy's `r` returns to its row (practice-kk's P2: r1300 → r1285 → r1300 …, PRACTICE-REFILL!). V0 / V1 themselves, on the stock image
  (a side run): 2800 → V0 17 (bit 16 set), V1 -1; 2506 → V0 17, V1 -1; 2505 (VS CPU) → V0 1, V1 300. The draw scenes practice-hud /
  practice-phone key the HUD those values draw.
- *"practice-rollout must log at least one full-sim job (an A line) while `aw_done` is false: report the tick"*: met. `aw-done` is not
  in the trace; a side run of the same scenario on the recorder's image (`tools/port/oracle/aw-done-probe.lisp`, its header has the
  command line; re-run in fix round 1 with the same ticks) printed it per step: NIL from match tick 2 (the pause row,
  DRIVE FULL, P1 not awakened), full-sim jobs at ticks 134, 174 and 413 with it NIL, then **T at tick 414 with P1 not awakened in the
  live match**: a rollout of the job queued at 413 awakened him (its stand-in brain) and wrote `aw-done` T into the live `*PRACTICE*`,
  which no snapshot holds. That is the M5-R3 leak, real on the frozen image. Its effect is keyed: P1's own Mod+P at frame 700 awakens
  him (tick 702) and the row gives him no SPIRIT DRIVE (drive 0.0 in the B line; 9.5 later, from play). Variants scanned first
  (4000 frames, P1 never pressing P): 2801 leaked at 2162, 2802 at 495, 2804 at 414, 2808 at 2222, 2805 / 2807 never.
- *"`duel masher P1` / `P2` / `both` in each log, and presses with `:act :mash` in the combat log"*: the console has
  `duel masher P1` (masher-p1, masher-p1-yk), `duel masher P2` (masher-p2), both lines (masher-both); there is no "both" line, MASHER-APPLY!
  prints one per seat. The masher's presses print no combat line: they are in the A lines, `brain-act :MASH` on the masher seat
  (masher-p1 13,210 of 13,510 steps, masher-p2 17,487 of 17,795, masher-both 16,770 per side of 17,070, masher-p1-yk 17,281 of 17,581)
  and `brain-masher T` on every step.
- Names: masher-p1 / -p2 / -both on KK as the brief names them; the Yamamoto pairing is masher-p1-yk (P1 Yamamoto mashing against a
  thinking NORMAL Kenpachi).
- practice-ko: 2497's K.O. at tick 72 with two hazards alive (Ichigo's wave: H `haz 2`), `duel practice K.O. -> reset` (both rows
  restored, RESET-ROUND clears the hazards: `haz 0` at 73, no RESULTS); then the AWAKEN row to FULL, the wave again, Mod+P (IC-KESSA-CINE
  at 303) and RESET POSITION inside it at 327 with a wave alive (`haz 1`): `duel practice reset`, the fresh pair at tick 1.

### 1.3 The draw scenes (Step 3)

`gen.py draw practice-phone practice-pause practice-hud`: draw OK twice, identical (13 / 28 / 21 frames, 3.9 / 7.5 / 4.2 MB); `draw
--check` PASS (134 scenes, 28,513 frames). Fix round 1 added practice-pause-phone (below): draw OK twice, identical (26 frames,
6.8 MB), `draw --check` PASS (**135 scenes**, 28,539 frames). The key's draw set is now 135 (rs/duel-look/tests/mesh.rs's count is
the lead's to update at merge).

- practice-phone: 390x844 DPR 1, coarse, 2506 (the handheld PRACTICE screen, the ∞ tab).
- practice-pause: 2800, Esc, ArrowDown through the two-handed pause's 15 rows (flow.lisp PAUSE-KEYS: RESUME, RESET POSITION, the ten
  option rows, CHARACTER SELECT, TITLE, CAMERA; the brief's "14" is the one-handed count), ArrowRight on each option row; its log has
  the ten `duel practice <row>` lines.
- practice-pause-phone (fix round 1, the brief's "14 rows"): 390x844 DPR 1, coarse, 2506 (one-handed in portrait: its log ends
  `one-hand T`), Esc, ArrowDown through the one-handed pause's 14 rows (no CAMERA row: PAUSE-KEYS adds it only with two hands),
  ArrowRight on each of the ten option rows (the ten `duel practice <row>` lines). This is the pause Task 6 draws on the phone.
- practice-hud: 2800 + 2810 (STAND), five J: the ∞ clock and the combo from the first hit.

**The mesh ids and the image's path.** The first recording from this worktree failed gen.py's meshes check (mesh 1 ZANGETSU-LONG, the
key's KAZESHINI): draw.lisp's own note (argv's strings move the keyword symbols' addresses, so *WEAPONS*' EQ order) applies to the
image's path too, and the worktree's `build/oracle` is a symlink, whose TRUENAME allocates before the fas loads. With `DRAW_FAS` by its
real path the key's own `pause` scene re-renders byte-identical (sha1 911405b2) from this worktree, and the three scenes pass. The
failed attempt's files were removed and the two index files restored from copies (their sha1 checked).

### 1.4 The frozen pages' logs (Step 4)

`gen.py pages --jobs 6`: every `tests/scripts/duel-*.json` but the viewers' (`duel-view*`, dist/duelview: M5-R6) — 115 scripts — on
`build/oracle/frozen-dist` (index.wasm sha256 e35032a7…), each twice, shots stripped. The key keeps four streams (script-sweep.py
STREAMS): **combat** (`[tick] …` and §30's `duel trace t …`), **hash** (`duel hash t=…`), **msg** (LOG-MSG `duel …`, but the
`duel mcfull` cost line, whose milliseconds are wall clock: the first gate run differed only there) and **debug** (DEBUG-COMMAND's
LOG-MSG `debug cmd N`, its own stream: §1.5). A script is stable when its two runs' streams are equal (whole; or, if only their ends
differ, below the last tick both reached: none needed it); its `build/oracle/pages/<script>.log` holds the frozen console's lines of
the four streams in console order (1.65 MB for 111 scripts); `pages/INDEX.json` lists every script, its flags and where they came from,
both exits and wall times, stable or why not, lines per stream. The unstable ones' two logs are in `pages/unstable/`.

**Result: 111 stable, 4 unstable.** The four are the scripts whose documented run has no `--fixed-dt` (the page on the wall clock):
duel-extras (P1's step a tick apart), duel-gate (a 1100 s wall-clock gate: the matches start on different ticks), duel-perf (the
last hash line), duel-shots (its fight starts a frame apart). The three cvc scripts run on the wall clock too and were stable (each
match is seeded and starts from one command). Wall time: 188,000 s of page runs (52 h of CPU-bound SwiftShader on a machine shared
with three lanes: load 100-250 on 24 cores); the run took about 9 hours.

**Flags** (`SCRIPT_FLAGS`): a documented `run.mjs … --script tests/scripts/<name>.json` line (73 scripts; a phone script takes its
desktop twin's, the cvc scripts duel-cvc-ik's) gives `--secs`, `--fixed-dt` (absent: the wall clock, as written), `--size`,
`--mobile`; else a generator block's `--secs`, else the last step + 3 s, at `--fixed-dt 16.666667` (42 scripts). **Deviation:** the
phone and touch scripts run `--mobile --size 390x844 --dpr 1`, the rest at their documented `--size` else 640x360 (page-log-check's
sizes), not run.mjs's defaults (1280x720; a phone at DPR 3). The first attempt used the defaults: under the shared load a 330 s script
ran at about 45x real time and a phone one at 90x, past every bound (it would have taken well over a day); the page's size and DPR move
no sim state and no line these streams keep. **DPR 3 is not in this key**: the phone at DPR 3 (Review Focus 5) is covered only by
mobile-probe.py (Task 7). The line reader ignores options a documented line names in brackets or parentheses (fix round 1): the first
run read duel-yama-garb's `[--size 390x844 --mobile]` and duel-yama-s3-strike's `(+ -phone, --mobile --size 390x844)` as set, so both
ran as their phone twins; fix round 1 re-keyed the two as their desktop runs (`--secs 32` / `--secs 30 --fixed-dt 16.666667 --size
640x360`: stable, 59 / 11 combat lines), and no other script's flags moved.

### 1.5 The Rust baseline (Step 5)

`tools/port/script-sweep.py /media/8tsp/projects/ai-cl-game-next-bevy/dist/rs-m4b-release` (run in batches as the key filled, then
one compare of every collected console with `--logs`): the Rust page at the script's flags with `?stills&log&lisp` and the heap gate
116.6 MB, the same stripping, each stream compared on its own. Tick streams (fix round 1): for a script at `--fixed-dt` (both pages run
the same frames) the Rust page must reach the key's last match and last tick, else FAIL `ticks` (a stalled page, or one with no tick
line, can no longer pass on lines it never printed), and the lines are compared up to and with that tick; a wall-clock script's are
cut below the last tick both pages reached (an earlier match whole), as page-log-check cuts them. `script-sweep.py --selftest` feeds
made-up consoles (a stalled one, one with no tick line, a changed final tick) and expects each FAIL. The frozen page prints its combat log and hash lines from its first debug command (DEBUG-DISPATCH sets *COMBAT-LOG*):
the Rust page's tick lines before its first `debug N` line are dropped. A Rust page that prints `duel: stopped` is ended there (FAIL,
with the command).

**Summary (the baseline, fix round 1's rule):** `script-sweep: 0 PASS, 111 FAIL, 4 SKIP of 115; FAILs by cause (a script may count
under several): {"combat": 70, "debug": 110, "debug only": 38, "hash": 64, "msg": 66, "stopped": 71, "ticks": 70}`. (The first
baseline, cut below the lower last tick, had combat 13 / hash 10 and no `ticks`: the stopped pages' missing lines now count.)

- **71 stop** at an unported command, every one an int of the survey's §1b (count × command): 35 × 2109, 4 × 88018, 4 × 88020,
  4 × 2800, 2 × each of 88000-88003, 86105, 84081, 84010, 74000, and 84090, 84020, 83811, 2820, 2610, 2515, 2506, 2108 once (a script
  stops at its first unported command, so 2103 / 2314 / 2387 / 74001… behind it are not reached). Every `ticks`, combat and hash
  failure is in a stopped script but one (no page stalls without stopping): duel-practice (PRACTICE refused on the Rust page, M3b-R1: MODE stays, the dummy never fights).
- **The debug stream fails on 110 of 111**: the Rust page prints `debug N` (duel-app page.rs `say("debug {n}")`), never DEBUG-COMMAND's
  LOG-MSG `debug cmd N` (debug.lisp 479; rs/duel-sim/src/debug.rs carries only the comment `// log-msg: "debug cmd C"`). M5-R1 assumes
  Rust prints it. **38 scripts fail on this stream only**: they would PASS with that one line (the 3 cvc scripts, Hisagi's bankai / kin /
  ns2 / switch-routes / shikai-dswitch, duel-strings, the four mobile / touch scripts, 25 of Yamamoto's).
- **One msg difference outside §1b:** duel-flow (the menus by keyboard, HARD Hisagi vs Kenpachi): the frozen page logs
  `duel fq load 1 7 fresh matches 0 checksum 115409` (FQ-ATTACH!'s line for the HARD CPU) before `duel match seed 23200 VS-CPU HISAGI vs
  KENPACHI HARD`; the Rust page does not print it. page-log-check row 6 compares only `duel (->|match seed|probe)` lines, so it never saw
  this line.
- 4 SKIP: the unstable four (§1.4). **The §1b commands only they send are not seen by the sweep** (M5-R5's cost, made visible here):
  2113 (duel-gate), 2300-2303 and 2307 (duel-shots), 2320 and 2321 (duel-extras); duel-perf sends 4003 / 2107 only (ported).
  Their check needs another route (a host test of the handler, or a fixed-dt copy of the script).

The table: every script, its flags, the key's lines per stream and last tick, and the baseline verdict.

| script | run.mjs flags | stable | combat | hash | msg | debug | last tick | Rust baseline |
|---|---|---|---|---|---|---|---|---|
| duel-bankai | `--secs 60 --fixed-dt 16.666667 --size 640x360` | yes | 19 | 7 | 9 | 20 | 3000 | FAIL: stopped at debug 2109 |
| duel-blue-burn | `--secs 43 --fixed-dt 16.666667 --size 640x360` | yes | 10 | 11 | 5 | 13 | 1859 | FAIL: stopped at debug 2610 |
| duel-cvc-ii | `--secs 60 --size 640x360` | yes | 2483 | 32 | 8 | 2 | 19218 | FAIL: the debug stream only |
| duel-cvc-ik | `--secs 60 --size 640x360` | yes | 2233 | 27 | 8 | 2 | 16398 | FAIL: the debug stream only |
| duel-cvc-kk | `--secs 60 --size 640x360` | yes | 2072 | 26 | 8 | 2 | 15904 | FAIL: the debug stream only |
| duel-drive-switch | `--secs 60.5 --fixed-dt 16.666667 --size 640x360` | yes | 203 | 19 | 5 | 33 | 3000 | FAIL: stopped at debug 86105 |
| duel-drive-switch-phone | `--secs 22 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 34 | 4 | 5 | 6 | 600 | FAIL: stopped at debug 86105 |
| duel-extras | `--secs 50 --size 640x360` | **no**: the two frozen runs differ: combat line 2 of 23 / 22: key '[    78] P1 step' vs '[    77] P1 step'; hash line 1 of 1 / 1: key 'duel hash t=340 \| -100 0 0 -157 I | | | | |  | SKIP |
| duel-flow | `--secs 33 --fixed-dt 16.666667 --size 640x360` | yes | 0 | 0 | 16 | 0 | 0 | FAIL: tick -1; msg: line 13 of 16 / 15: key 'duel fq load 1 7 fresh matches 0 checksum 115409' vs 'duel match seed 23200 VS-CPU HISAGI vs KENPACHI HARD' |
| duel-gate | `--secs 1100 --size 640x360` | **no**: the two frozen runs differ: combat line 1 of 311734 / 314849: key '[     1] P1 step' vs '[    65] P2 move YA-N1B'; hash line 1 of 4402 / 4452: key 'duel hash t= | | | | |  | SKIP |
| duel-hisagi-bankai | `--secs 57 --fixed-dt 16.666667 --size 640x360` | yes | 312 | 6 | 125 | 68 | 1203 | FAIL: the debug stream only |
| duel-hisagi-j1-cancel | `--secs 130 --fixed-dt 16.666667 --size 640x360` | yes | 393 | 1 | 98 | 32 | 600 | FAIL: stopped at debug 83811 |
| duel-hisagi-kin | `--secs 35 --fixed-dt 16.666667 --size 640x360` | yes | 101 | 2 | 83 | 39 | 1274 | FAIL: the debug stream only |
| duel-hisagi-ns2 | `--secs 45 --fixed-dt 16.666667 --size 640x360` | yes | 2109 | 2 | 25 | 7 | 1020 | FAIL: the debug stream only |
| duel-ichigo | `--secs 100 --fixed-dt 16.666667 --size 640x360` | yes | 44 | 9 | 11 | 49 | 4800 | FAIL: stopped at debug 74000 |
| duel-ichigo-portrait | `--secs 75.64 --fixed-dt 16.666667 --size 640x360` | yes | 44 | 7 | 7 | 47 | 3600 | FAIL: stopped at debug 74000 |
| duel-j0-a08 | `--secs 42.19 --fixed-dt 16.666667 --size 640x360` | yes | 27 | 3 | 40 | 36 | 1800 | FAIL: stopped at debug 88018 |
| duel-j0-a08-phone | `--secs 42.19 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 27 | 3 | 40 | 36 | 1800 | FAIL: stopped at debug 88018 |
| duel-j0-a10 | `--secs 42.19 --fixed-dt 16.666667 --size 640x360` | yes | 27 | 3 | 40 | 36 | 1800 | FAIL: stopped at debug 88020 |
| duel-j0-a10-phone | `--secs 42.19 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 27 | 3 | 40 | 36 | 1800 | FAIL: stopped at debug 88020 |
| duel-j0b-a08 | `--secs 33.65 --fixed-dt 16.666667 --size 640x360` | yes | 19 | 1 | 40 | 31 | 150 | FAIL: stopped at debug 88018 |
| duel-j0b-a08-phone | `--secs 33.65 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 19 | 1 | 40 | 31 | 150 | FAIL: stopped at debug 88018 |
| duel-j0b-a10 | `--secs 33.65 --fixed-dt 16.666667 --size 640x360` | yes | 19 | 1 | 40 | 31 | 150 | FAIL: stopped at debug 88020 |
| duel-j0b-a10-phone | `--secs 33.65 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 19 | 1 | 40 | 31 | 150 | FAIL: stopped at debug 88020 |
| duel-ken-armburst | `--secs 15.05 --fixed-dt 16.666667 --size 640x360` | yes | 6 | 0 | 5 | 3 | 187 | FAIL: stopped at debug 84081 |
| duel-ken-bankai | `--secs 55.6 --fixed-dt 16.666667 --size 640x360` | yes | 94 | 15 | 5 | 35 | 2615 | FAIL: stopped at debug 84081 |
| duel-ken-core | `--secs 43.6 --fixed-dt 16.666667 --size 640x360` | yes | 94 | 11 | 5 | 28 | 1895 | FAIL: stopped at debug 84010 |
| duel-ken-sealed | `--secs 62.6 --fixed-dt 16.666667 --size 640x360` | yes | 169 | 17 | 5 | 38 | 3035 | FAIL: stopped at debug 84010 |
| duel-ken-shikai | `--secs 91.1 --fixed-dt 16.666667 --size 640x360` | yes | 320 | 25 | 5 | 68 | 4800 | FAIL: stopped at debug 84090 |
| duel-keys | `--secs 40 --fixed-dt 16.666667 --size 640x360` | yes | 15 | 4 | 5 | 4 | 1800 | FAIL: stopped at debug 2108 |
| duel-mobile | `--secs 48 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 24 | 1 | 29 | 22 | 0 | FAIL: the debug stream only |
| duel-mobile-insets | `--secs 49.6 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 26 | 1 | 34 | 22 | 0 | FAIL: the debug stream only |
| duel-perf | `--secs 75 --size 640x360` | **no**: the two frozen runs differ: hash line 3 of 3 / 2: key 'duel hash t=1473 \| -335 0 582 -62 MOVE BASE r1124 k9 f212 g100 w18 m0 n2 s20 x1472 p1 \| -281 0 508 252 MO | | | | |  | SKIP |
| duel-practice | `--secs 62 --fixed-dt 16.666667 --size 640x360` | yes | 43 | 7 | 39 | 10 | 154 | FAIL: tick 154; combat: line 1 of 43 / 34: key '[   144] P1 move IC-J1' vs '[     0] cine INTRO-CINE'; hash: line 1 of 7 / 5: key 'duel hash t=293 / 33 0 0 -157 IDLE BASE r1300 k9 f300 g100 w2 m0 n2 s0 p1 / 116 0 0 157 IDLE BA |
| duel-practice-cancel | `--secs 230 --fixed-dt 16.666667 --size 640x360` | yes | 684 | 0 | 169 | 49 | 111 | FAIL: stopped at debug 2800 |
| duel-practice-fs | `--secs 75 --fixed-dt 16.666667 --size 640x360` | yes | 57 | 4 | 24 | 9 | 1800 | FAIL: stopped at debug 2800 |
| duel-practice-fs-phone | `--secs 55.1 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 52 | 2 | 22 | 9 | 600 | FAIL: stopped at debug 2506 |
| duel-shikai-dswitch | `--secs 19.5 --fixed-dt 16.666667 --size 640x360` | yes | 73 | 3 | 7 | 4 | 629 | FAIL: the debug stream only |
| duel-shots | `--secs 140 --size 640x360` | **no**: the two frozen runs differ: combat line 5 of 742 / 758: key '[     0] cine INTRO-CINE' vs '[    49] P1 move IC-J1'; hash line 1 of 10 / 9: key 'duel hash t=600 | | | | |  | SKIP |
| duel-soft-flame-c0 | `--secs 40 --fixed-dt 16.666667 --size 640x360` | yes | 12 | 2 | 18 | 12 | 1200 | FAIL: stopped at debug 88000 |
| duel-soft-flame-c0-phone | `--secs 40 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 10 | 2 | 12 | 6 | 1200 | FAIL: stopped at debug 88000 |
| duel-soft-flame-c1 | `--secs 23.1 --fixed-dt 16.666667 --size 640x360` | yes | 12 | 1 | 18 | 12 | 600 | FAIL: stopped at debug 88001 |
| duel-soft-flame-c1-phone | `--secs 17 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 8 | 0 | 12 | 6 | 57 | FAIL: stopped at debug 88001 |
| duel-soft-flame-c2 | `--secs 23.1 --fixed-dt 16.666667 --size 640x360` | yes | 12 | 1 | 18 | 12 | 600 | FAIL: stopped at debug 88002 |
| duel-soft-flame-c2-phone | `--secs 17 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 8 | 0 | 12 | 6 | 57 | FAIL: stopped at debug 88002 |
| duel-soft-flame-c3 | `--secs 23.1 --fixed-dt 16.666667 --size 640x360` | yes | 12 | 1 | 18 | 12 | 600 | FAIL: stopped at debug 88003 |
| duel-soft-flame-c3-phone | `--secs 17 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 8 | 0 | 12 | 6 | 57 | FAIL: stopped at debug 88003 |
| duel-sp-break | `--secs 14.6 --fixed-dt 16.666667 --size 640x360` | yes | 5 | 0 | 6 | 3 | 90 | FAIL: stopped at debug 2800 |
| duel-sp-cues | `--secs 18.95 --fixed-dt 16.666667 --size 640x360` | yes | 20 | 0 | 14 | 8 | 118 | FAIL: stopped at debug 2800 |
| duel-stake | `--secs 15.5 --fixed-dt 16.666667 --size 640x360` | yes | 1 | 0 | 5 | 14 | 0 | FAIL: stopped at debug 2515 |
| duel-steal-cap | `--secs 110 --fixed-dt 16.666667 --size 640x360` | yes | 216 | 6 | 62 | 48 | 1200 | FAIL: stopped at debug 2820 |
| duel-strings | `--secs 40 --fixed-dt 16.666667 --size 640x360` | yes | 57 | 3 | 8 | 8 | 1200 | FAIL: the debug stream only |
| duel-sublimation | `--secs 29.1 --fixed-dt 16.666667 --size 640x360` | yes | 32 | 10 | 21 | 35 | 1200 | FAIL: stopped at debug 84020 |
| duel-switch-routes | `--secs 55.5 --fixed-dt 16.666667 --size 640x360` | yes | 185 | 15 | 203 | 99 | 2609 | FAIL: the debug stream only |
| duel-touch | `--secs 40 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 19 | 2 | 4 | 7 | 0 | FAIL: the debug stream only |
| duel-touch-left | `--secs 19 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 0 | 0 | 5 | 1 | 0 | FAIL: the debug stream only |
| duel-yama-art-a | `--secs 40 --fixed-dt 16.666667 --size 640x360` | yes | 51 | 3 | 30 | 25 | 1800 | FAIL: the debug stream only |
| duel-yama-art-a-phone | `--secs 40 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 51 | 3 | 35 | 30 | 1800 | FAIL: the debug stream only |
| duel-yama-art-b | `--secs 60 --fixed-dt 16.666667 --size 640x360` | yes | 111 | 5 | 85 | 78 | 3000 | FAIL: stopped at debug 2109 |
| duel-yama-art-b-phone | `--secs 60 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 111 | 5 | 101 | 94 | 3000 | FAIL: stopped at debug 2109 |
| duel-yama-art-c | `--secs 67.4 --fixed-dt 16.666667 --size 640x360` | yes | 219 | 5 | 92 | 86 | 3252 | FAIL: stopped at debug 2109 |
| duel-yama-art-c-phone | `--secs 68 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 219 | 5 | 104 | 98 | 3288 | FAIL: stopped at debug 2109 |
| duel-yama-art-d | `--secs 30 --fixed-dt 16.666667 --size 640x360` | yes | 58 | 2 | 19 | 14 | 1200 | FAIL: the debug stream only |
| duel-yama-art-d-phone | `--secs 30 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 54 | 2 | 21 | 16 | 1200 | FAIL: the debug stream only |
| duel-yama-as4-cut | `--secs 90 --fixed-dt 16.666667 --size 640x360` | yes | 411 | 8 | 345 | 339 | 4800 | FAIL: stopped at debug 2109 |
| duel-yama-as4-cut-phone | `--secs 90 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 411 | 8 | 359 | 353 | 4800 | FAIL: stopped at debug 2109 |
| duel-yama-bankai | `--secs 34 --fixed-dt 16.666667 --size 640x360` | yes | 73 | 2 | 25 | 20 | 1200 | FAIL: the debug stream only |
| duel-yama-bankai-phone | `--secs 34 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 69 | 2 | 26 | 21 | 1200 | FAIL: the debug stream only |
| duel-yama-blaze | `--secs 32 --fixed-dt 16.666667 --size 640x360` | yes | 22 | 2 | 16 | 11 | 1200 | FAIL: the debug stream only |
| duel-yama-core | `--secs 40 --fixed-dt 16.666667 --size 640x360` | yes | 98 | 3 | 17 | 12 | 1800 | FAIL: the debug stream only |
| duel-yama-east41 | `--secs 50 --fixed-dt 16.666667 --size 640x360` | yes | 26 | 4 | 39 | 34 | 2400 | FAIL: the debug stream only |
| duel-yama-east41-phone | `--secs 50 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 26 | 4 | 45 | 40 | 2400 | FAIL: the debug stream only |
| duel-yama-garb | `--secs 32 --fixed-dt 16.666667 --size 640x360` | yes | 59 | 2 | 20 | 15 | 1200 | FAIL: the debug stream only |
| duel-yama-garb-phone | `--secs 32 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 59 | 2 | 20 | 15 | 1200 | FAIL: the debug stream only |
| duel-yama-garb23 | `--secs 70 --fixed-dt 16.666667 --size 640x360` | yes | 89 | 6 | 93 | 74 | 3600 | FAIL: stopped at debug 2109 |
| duel-yama-garb23-phone | `--secs 70 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 89 | 6 | 105 | 86 | 3600 | FAIL: stopped at debug 2109 |
| duel-yama-j1 | `--secs 150 --fixed-dt 16.666667 --size 640x360` | yes | 219 | 14 | 147 | 140 | 8400 | FAIL: stopped at debug 2109 |
| duel-yama-j1-phone | `--secs 150 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 219 | 14 | 171 | 164 | 8400 | FAIL: stopped at debug 2109 |
| duel-yama-j3 | `--secs 40 --fixed-dt 16.666667 --size 640x360` | yes | 33 | 3 | 34 | 27 | 1800 | FAIL: stopped at debug 2109 |
| duel-yama-j3-phone | `--secs 40 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 33 | 3 | 40 | 33 | 1800 | FAIL: stopped at debug 2109 |
| duel-yama-k1 | `--secs 75 --fixed-dt 16.666667 --size 640x360` | yes | 104 | 6 | 87 | 72 | 2400 | FAIL: stopped at debug 2109 |
| duel-yama-k1-phone | `--secs 75 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 104 | 6 | 109 | 94 | 2400 | FAIL: stopped at debug 2109 |
| duel-yama-k2 | `--secs 70 --fixed-dt 16.666667 --size 640x360` | yes | 94 | 6 | 44 | 38 | 3600 | FAIL: stopped at debug 2109 |
| duel-yama-k2-phone | `--secs 70 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 94 | 6 | 56 | 50 | 3600 | FAIL: stopped at debug 2109 |
| duel-yama-k3 | `--secs 110 --fixed-dt 16.666667 --size 640x360` | yes | 175 | 10 | 58 | 52 | 6000 | FAIL: stopped at debug 2109 |
| duel-yama-k3-phone | `--secs 110 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 175 | 10 | 70 | 64 | 6000 | FAIL: stopped at debug 2109 |
| duel-yama-k4 | `--secs 50 --fixed-dt 16.666667 --size 640x360` | yes | 6 | 4 | 35 | 30 | 2400 | FAIL: the debug stream only |
| duel-yama-k4-kikon | `--secs 62 --fixed-dt 16.666667 --size 640x360` | yes | 88 | 7 | 61 | 37 | 591 | FAIL: the debug stream only |
| duel-yama-k4-phone | `--secs 50 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 6 | 4 | 38 | 33 | 2400 | FAIL: the debug stream only |
| duel-yama-k5 | `--secs 40 --fixed-dt 16.666667 --size 640x360` | yes | 57 | 3 | 27 | 21 | 1800 | FAIL: stopped at debug 2109 |
| duel-yama-k5-phone | `--secs 40 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 57 | 3 | 32 | 26 | 1800 | FAIL: stopped at debug 2109 |
| duel-yama-lean | `--secs 34 --fixed-dt 16.666667 --size 640x360` | yes | 6 | 2 | 21 | 14 | 1200 | FAIL: stopped at debug 2109 |
| duel-yama-lean-phone | `--secs 34 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 6 | 2 | 24 | 17 | 1200 | FAIL: stopped at debug 2109 |
| duel-yama-minami2 | `--secs 34 --fixed-dt 16.666667 --size 640x360` | yes | 4 | 2 | 26 | 21 | 1200 | FAIL: the debug stream only |
| duel-yama-minami2-phone | `--secs 34 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 4 | 2 | 27 | 22 | 1200 | FAIL: the debug stream only |
| duel-yama-minami2-straight | `--secs 20 --fixed-dt 16.666667 --size 640x360` | yes | 4 | 1 | 8 | 3 | 600 | FAIL: the debug stream only |
| duel-yama-nishi2 | `--secs 30 --fixed-dt 16.666667 --size 640x360` | yes | 4 | 2 | 25 | 20 | 1200 | FAIL: the debug stream only |
| duel-yama-nishi2-phone | `--secs 30 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 4 | 2 | 26 | 21 | 1200 | FAIL: the debug stream only |
| duel-yama-s1 | `--secs 330 --fixed-dt 16.666667 --size 640x360` | yes | 333 | 30 | 312 | 304 | 18428 | FAIL: stopped at debug 2109 |
| duel-yama-s1-phone | `--secs 300 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 271 | 29 | 267 | 260 | 17400 | FAIL: stopped at debug 2109 |
| duel-yama-s2 | `--secs 120 --fixed-dt 16.666667 --size 640x360` | yes | 79 | 11 | 59 | 53 | 6600 | FAIL: stopped at debug 2109 |
| duel-yama-s2-phone | `--secs 120 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 79 | 11 | 79 | 73 | 6600 | FAIL: stopped at debug 2109 |
| duel-yama-s3 | `--secs 150 --fixed-dt 16.666667 --size 640x360` | yes | 71 | 14 | 120 | 113 | 8400 | FAIL: stopped at debug 2109 |
| duel-yama-s3-phone | `--secs 150 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 71 | 14 | 156 | 149 | 8400 | FAIL: stopped at debug 2109 |
| duel-yama-s3-strike | `--secs 30 --fixed-dt 16.666667 --size 640x360` | yes | 11 | 2 | 11 | 5 | 1200 | FAIL: stopped at debug 2109 |
| duel-yama-s3-strike-phone | `--secs 30 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 11 | 2 | 13 | 7 | 1200 | FAIL: stopped at debug 2109 |
| duel-yama-s4 | `--secs 130 --fixed-dt 16.666667 --size 640x360` | yes | 97 | 12 | 122 | 115 | 7200 | FAIL: stopped at debug 2109 |
| duel-yama-s4-phone | `--secs 130 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 80 | 12 | 105 | 98 | 7200 | FAIL: stopped at debug 2109 |
| duel-yama-s5 | `--secs 100 --fixed-dt 16.666667 --size 640x360` | yes | 10 | 9 | 81 | 76 | 5400 | FAIL: the debug stream only |
| duel-yama-s5-kikon | `--secs 86 --fixed-dt 16.666667 --size 640x360` | yes | 134 | 11 | 79 | 45 | 569 | FAIL: the debug stream only |
| duel-yama-s5-phone | `--secs 100 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 10 | 9 | 87 | 82 | 5400 | FAIL: the debug stream only |
| duel-yama-sp30 | `--secs 50 --fixed-dt 16.666667 --size 640x360` | yes | 84 | 4 | 33 | 28 | 2400 | FAIL: the debug stream only |
| duel-yama-sp30b | `--secs 60 --fixed-dt 16.666667 --size 640x360` | yes | 94 | 5 | 37 | 32 | 3000 | FAIL: the debug stream only |
| duel-yama-tower-cut | `--secs 75 --fixed-dt 16.666667 --size 640x360` | yes | 177 | 6 | 106 | 99 | 3600 | FAIL: stopped at debug 2109 |
| duel-yama-tower-cut-phone | `--secs 75 --fixed-dt 16.666667 --size 390x844 --mobile --dpr 1` | yes | 177 | 6 | 122 | 115 | 3600 | FAIL: stopped at debug 2109 |

### 1.6 Files added under build/oracle

- `traces/`: practice-kk, practice-ki, practice-ik, practice-ih, practice-hk, practice-hi, practice-ko, practice-rollout, masher-p1,
  masher-p2, masher-both, masher-p1-yk (`.trace`); `INDEX.json` gained their 12 entries (the rest equal, text for text; all 115 traces'
  sha1 equal INDEX, the 103 old pins unchanged).
- `draw/`: practice-phone, practice-pause, practice-hud, practice-pause-phone (`.bin`, `.au`, `.vpad`, `.log`); `draw/INDEX.json`
  gained their 4 entries (the old 131 entries and the header equal; `total_bytes` grew); `draw/meshes.json` byte-identical (ed3d3fec).
- `pages/`: 111 `<script>.log`, `INDEX.json`, `unstable/` (8 logs); duel-yama-garb.log and duel-yama-s3-strike.log re-keyed in fix
  round 1 (desktop flags).
- Rewritten with the same bytes: `sp-costs-trials.lisp` (gen.py sim writes it on every run; d2345915). No image was rebuilt
  (simgate f1311c04, rec db81d5f8, draw-img 1f941ffe).
- Pinned in `docs/bevy/oracle-index.json` under `m5_t1` (sha256 of every new trace, draw file and page log, the pages INDEX) with the
  note `m5_t1_note`.
- Determinism: a second recording of each of the 12 traces in a fresh process is byte-identical; each draw scene ran twice, identical;
  the pages are the twice-run comparison itself.
- The image path (§1.3's finding) does not move the sim: practice-rollout (the MCTS rollouts, PRACTICE) and masher-p1, re-recorded with
  the recorder's image by its real path (not through the worktree's symlink), are byte-identical to their pins (fdded813, 876cb763).
