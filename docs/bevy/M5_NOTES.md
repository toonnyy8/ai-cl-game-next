# M5 notes: the parity sweep (one § per task, ruling M5-R11)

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
- DIVERGENCES §1 has the row, "for the user to rule on". Task 1's `practice-rollout` trace shows the leak in the frozen run (the row;
  a live-only row, §1.5).

**A Lisp error inside a step, found while porting.**
- DUMMY-STARTS can return `(NIL)`: an AS segment with no startable next segment, or an NA / SA that touched P1 with no startable next
  J link.
- DUMMY-CANCEL-PRESS's DESTRUCTURING-BIND on that NIL errors (checked on the host ECL) whenever his hit is coming and the dummy's own
  window does not cover it.
- The port stops there with `unported!` naming it (`practice::cancel_press`). DIVERGENCES §1 has the row. Task 9 decides how a step
  halts (M5-R4 assumed none was known). (Since Task 9 it halts the game with ECL's text, `practice::NIL_START`: §9.4.)

**P2 without a brain writes nothing** (`dummy_apply`, `dummy_press`).
- In the Lisp, PRACTICE-DUMMY! with no P2 brain is an error.
- But a brainless replay detaches the brains, as replay.lisp's RP-DETACH does, and the trace's vpad already holds what the brain would
  write. The port cannot tell that case from the title's or VS PLAYER's P2.
- So the title's 2809-2815 / 2832 write the option and nothing else. DIVERGENCES §2 has the row; it needs the lead's yes (M5-R2).
  (Since Task 9 only the replay tool's detached mode writes nothing; the page halts with `practice::NO_BRAIN`, as the Lisp: §9.4.)

**Added after Task 1's traces landed** in the shared ORACLE:
- debug 2497 (MATCH-OVER on P1's side, which practice-ko sends; one arm, Task 4's table takes it).
- The trace event `E pause KEY DIR`: `trace.rs`'s E_ACTIONS and one `replay.rs` arm.
- `practice::option_do` (PAUSE-DO's ten option rows, with the `duel practice <label>` line), which Task 6's `pause_do` can call.

**Tests** (`rs/duel-sim/tests/practice.rs`, 12):
- the 18 practice.lisp checks and the 41 of duel-control-test.lisp 267-343 (the survey's "266-342" was off by one; PORTED.md has
  both rows);
- `debug_scene_2803`, `debug_scene_on_the_title`, `option_labels`;
- `practice_opts_outlive_a_rollout`;
- `practice_ko_resets`, built from the Lisp (the `practice-ko` trace, keyed by Task 1, replays OK live, with `--snap` and in wasm32);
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

## 3. The masher (Task 3)

**Ported** (each function names its Lisp source with a `// port:` comment):

- `rs/duel-sim/src/cpu/masher.rs` holds masher.lisp whole:
  - `*masher-buttons*` / `*masher-sticks*` / `*masher-hold*` / `*masher-gap*` read off tuning.json where used (already extracted: no
    extraction change). A row's name maps to its keyword (`:TOWARD`, `:QUICK`, ...) by a fixed list, since the A line prints them;
    a name not in it is `unreachable!`.
  - MASHER-WEIGHTED (single-float accumulation, strict `<`, the last row past rounding), MASHER-PICK (`(* u2 nh ng)` left to right in
    single-float, then FLOOR, then MIN 120), MASHER-NEXT (U1, U2, U3 drawn in argument order), MASHER-STEP and MASHER-APPLY!.
  - The debug range 81030-81033 (`masher::debug`, a row of `debug::ranges::RANGES`); `PENDING_TASK3` is gone.
- `cpu/core_ai.rs`: CORE-BRAIN-STEP's first line routes a masher brain to `masher::step`, which does its own VPAD-BEGIN-STEP! and
  reader call, as the Lisp's MASHER-STEP (the replayer's and the rollouts' reads stay where the Lisp has them).
- `cpu/mod.rs`: `start_match_cpu` (START-MATCH after the strategies and FQ-ATTACH!) calls `masher::apply`. flow.rs needs no change.
- `state.rs`: `Match.masher_seats: [bool; 2]` (`*masher-seats*`, by FIGHTER-SIDE). A plain field, in the snapshot: only START-MATCH and
  the debug handler read it, between steps, and no rollout writes it, so sharing it (as `Match.practice`) would change nothing. The
  brains' `masher` flags are in the snapshot in both languages.
- The log line `duel masher P1|P2` is a LOG-MSG, not a combat line: it goes through the looks as `screens::Msg::Masher(side)` (a
  `m.log` push is read by the replay as combat log and diverged every masher row at step 0). One variant in `screens/mod.rs`.

**Found on the way** (outside the lane's files; each is a drift fix a gate required):

- **mcts-lite.lisp `*mc-recs*`** (`cpu/mcts_lite.rs` `McRecs`, `Match.mc_recs`, `cpu/mcts.rs`'s four MC-MOVE-REC calls). MC-MOVE-REC
  caches by the move alone; the record's class code is the first call's kit's. masher-p1-yk's live row diverged at tick 5599: the
  Yamamoto masher's Mod+P took him into his Bankai mid-string, the Kenpachi CPU's snap (14 steps late) still held YA-J2 of his base
  kit, and the port, building the record per call in the Bankai kit (KIT-CLASS NIL), deferred its search where the key queued a job
  (mc-plan[5] 1 vs 0). Ported as the Lisp's cache: one preallocated cell per move id, outside the snapshot, shared by every clone.
  The key's traces each run in a fresh ECL process (gen.py `record` per job), as each replay starts from `Match::new`. DIVERGENCES §1
  row, for the user to rule on. Host test `mc_recs_first_call_wins` ports mcts.lisp line 11 (16 / 16).
- **HOHO-RESUME's log name** (`fighter/moves.rs`): the move name for its `HOHO -> ` combat line was built (`to_uppercase`) before
  `clog!`, with the log off too: one allocation per Hoho resume. `masher_step_allocates_nothing` found it (the masher's Mod+Space
  resumes often; no gate trace's battle step had reached it with the log off). Now inside the macro.

**Tests** (`rs/duel-sim/tests/masher.rs`):

- masher.lisp's 19 checks: `masher_lisp_tables` (5, 7, 9, 10, 12, 15), `masher_lisp_pick_distribution` (24, 26, 30-32),
  `masher_lisp_pick_ends` (34-36, 38), `masher_lisp_event_clock` (52-55, the Lisp test's own LCG).
- `masher_seats` (81030-81033 at START-MATCH, the line before the seed line, mid-match applied at once, none without fighters),
  `masher_plays`, `masher_step_allocates_nothing` (seven matches with a masher seat, below), and duel-tools `live_allocs_masher`.
- Failing first: the 6 Lisp-check and seat tests failed against a stub (`masher_step_allocates_nothing` passed there, the stub never
  seating a masher); with the port, 7 of 7.
- duel-tools `snap_rollout_keeps_unported` is `#[ignore = "Task 9 deletes it with the macro"]`: its one in-step `unported!` source
  was the masher. duel-app's page stop test sends 74011 since Task 4, so it needs no change.

**Task 1's masher traces** (seed 1, the pairing gate's one match; `replay-gate.sh` with `NAMES`):

| trace | seats | brainless / `--snap` / `--wasm` | `--live` / `--live --snap` / `--wasm --live` |
|---|---|---|---|
| masher-p1 (KK) | 81030 | OK 13,510 ticks | OK |
| masher-p2 (KK) | 81031 | OK 17,795 | OK |
| masher-both (KK) | 81032 | OK 17,070 | OK |
| masher-p1-yk (YK) | 81030 | OK 17,581 | OK (with `*mc-recs*`) |

**Gates** (this lane's tree, on f7a767f5 + the test-only fix of the next commit; load average 180-200):

| gate | result |
|---|---|
| `replay-gate.sh` plain / `--snap` / `--wasm` | 79 / 79 / 79 OK; the four masher rows 4 / 4 / 4 OK (`NAMES`) |
| `--live` / `--live --snap` / `--wasm --live` | 87 / 87 / 87 OK; the four masher rows 4 / 4 / 4 OK |
| `duel-tools cvc --check` cvc-tag / -h / -y | 88 / 193 / 224 lines equal |
| `ORACLE=… cargo test --release --workspace` | 510 passed, 0 failed, 4 ignored (503 + 7 masher + `mc_recs_first_call_wins`; `snap_rollout_keeps_unported` newly ignored); + `live_allocs_masher` added after: 511 |
| `cargo clippy --workspace --all-targets`, `--release`, the four crates on wasm32 (build-web.sh's RUSTFLAGS) | 0 warnings each |
| 0 B / step | `masher_step_allocates_nothing`: 0 in 7 matches to their end or 20,000 steps (a Kenpachi masher vs an EASY / NORMAL Ichigo, 24 / 38 rollouts, and a HARD Kenpachi; both seats; an Ichigo, a Hisagi, a Yamamoto masher vs a NORMAL Kenpachi, 254 rollouts in the last; every P1 masher awakened); duel-tools `live_allocs_masher`: 0 over the four masher traces (13,200 / 17,520 / 16,800 / 17,280 battle steps, masher-p1-yk 127 decisions, 254 rollouts); `live_allocs*`, `practice_step_allocates_nothing` still 0 |

Not run (a duel-sim change with no look or page file touched): `draw --check`, page-smoke, page-log-check, stills.

## 4. The debug registry and the sim-side commands (Task 4)

### 4.1 The registry as data (M5-R1)

- **The data was already there.** `rs/duel-data/data/debug_ranges.json` (underscore, not the plan's `debug-ranges.json`) has been an
  extracted data file since M0 (cf8eb3ec, `extract.lisp` X-DEBUG-RANGES: every `engine::*debug-ranges*` row after load, `[lo, hi,
  handler-symbol-or-null]`, 90 rows), inside the float checksum and loaded as `Data.debug_ranges`. A re-extraction from the frozen image
  (`build/simgate/duel.fas` of lisp-freeze, `extract.lisp all` into a scratch directory) gives every data file byte-identical, so no data
  file, pin or checksum changed.
- **`duel_sim::debug::ranges`**: `RANGES` (71 sim rows, low then high, each `Range { lo, hi, f }` with the handler it ports), `LOOK_RANGES`
  (17 rows whose handler is all look) and `PENDING_TASK3` (81030-81033, the masher; `PENDING_TASK2`'s 2800-2815 moved into `RANGES` at fix round 1's merge of Task 2):
  the lead moves the two pending rows into `RANGES` at those merges and deletes the lists. (Done: at the close `RANGES` has 75 sim rows,
  `LOOK_RANGES` 15, together the extracted 90; no pending list is left.) `find` is DEBUG-RANGE-FIND over all four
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
| 2110-2113, 2114-2117, 2125-2139, 2140-2149, 2150-2199 | gate.lisp START-GATE (2114+ also `*combat-log*` / `*gate-log*` t) | new: `scenes::start_gate` (HASH-LOG's `*gate-log*` pace line since the final review: `gate::pace_line`, §11.7) |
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

## 7. Page carries and the render scale (Task 7)

### 7.1 The render-scale ladder (M5-R7)

- **What.** `duel_app::page::RenderLadder` is render.c r_timing's quality half (engine/c/render.c 393-433), with its statics as fields
  in their C types (`t_prev`, `t_first`, `t_win`, `t_up`, `t_lock` f64; `backoff`, `win_sum` f32; `win_n`, `ok_wins`, `level` int) and
  its float ops in its order. `page::quality(level)` is render.lisp END-FRAME's ladder: level 0..5 = render scale 1.0 / 0.9 / 0.8 / 0.7
  with 8 per-pixel lights, then 0.7 with 3 and with 1.
- **Its signal.** `drive` (main.rs) calls `frame(coarse, now_ms())` once per update that ran a frame (the update draws its last frame),
  after the draw, so the level applies to the next frame, as END-FRAME sets `*render-scale*` / `*pixel-lights*` after `r_frame`. The
  time is `performance.now()`, emscripten_get_now's. `auto` is `TouchDeck.page.coarse`, which ONEHAND-INIT's `*coarse*` reads (page get
  0) and which turns `*auto-render-scale*` on (onehand.lisp 160). Off, the level is 0, as r_timing returns 0. The next update's
  `SceneInputs` carry the level's scale and lights (draw/frame.rs `fill_post` and `u[71]` already read them; gpu.rs `prepare` rebuilds
  the targets when `p[4]` / `p[5]` change).
- **Signature.** The brief names `frame(dt_ms, t_ms)`. The port takes `t_ms` alone and derives dt as r_timing does
  (`(float)(t - r_t_prev)`), so the two cannot disagree.
- **The two constants.** `*frame-budget-ms*` 18 and `*render-scale-min*` 0.7 are engine defvars, not in the extracted tuning, and
  nothing in the game sets them: `page::FRAME_BUDGET_MS` and `RENDER_SCALE_MIN`, with `// port:` lines.
- **The `perf:` line.** Its format and 2 s window stay. Its constant fields now report real values: `render-scale` and `pixel-lights`
  from the ladder's level (8 at level 0, the input value, as r_timing prints it, not the toon shader's 2), `draws` and `tris` from the
  last drawn frame (render/frame.rs `draw_queue` sums records and `count / 3` per record, as r_draw_queue and `r_tris` do; atomics
  beside `DONE`, `render::draw_counts`). The ladder is one `Resource`: `drive` walks it, `perf` reads its level (fix round 1: no
  second copy of the level).
- **Catch-up.** Under `?stills` the first ready update runs several title frames and the ladder sees one frame. Under `--fixed-dt` each
  refresh is 16.67 ms, under the 18 ms budget, so the ladder never moves there, on either page.

Test `page::tests::ladder_matches_r_timing`, each change worked out by hand in the test's comments:

| sequence | changes (t ms, level) |
|---|---|
| steady 30 ms from t 100 | (1120, 1) (2140, 2) (3160, 3) (4180, 4) (5200, 5), then level 5 holds (MAXLEVEL) |
| steady 15 ms from t 100000 | none |
| oscillation from t 100: 30 x 34, 15 x 670, 30 x 34, 15 x 1340 | (1120, 1) (11170, 0) (12190, 1) (32290, 0): the first step down locks to 11120 (r_t_up starts at 0), the up comes at the first good window past it (ok_wins counts on while locked); the second, 1020 ms after an up, locks 20 s |
| oscillation from t 100000: 30 x 34, 15 x 201, 30 x 34, 15 x 670 | (101020, 1) (104035, 0) (105055, 1) (115105, 0): no lock on the first step, a 10 s lock on the second |
| steady 21 ms with a 300 ms stall, from t 100000 | none: the stall is left out of the average (21), counted it would be 28.97 and step down at 101014 |
| auto off, steady 30 ms | 0 throughout |
| 250 ms frames (20) / 249 ms frames (5) from t 100000 (fix round 1) | none (each a stall: no counted frame) / (101245, 1) |
| steady 30 ms from t 0 (fix round 1) | (1050, 1) (2070, 2) (3090, 3) (4110, 4) (5130, 5): the call at 0 is no start, the clock starts at 30 |

`page::tests::ladder_quality`: levels 0..5 as the singles 1.0 0.9 0.8 0.7 0.7 0.7 (bit for bit) and 8 8 8 8 3 1 lights.

On the page: a wall-clock run (`run.mjs dist/rs-m5-t7 --mobile --size 390x844 --secs 30`, debug 2028 at 1 s:
Yamamoto's fight, SwiftShader at DPR 3 on a machine at load ~100+, so 250-400 ms frames, most of them left out as stalls) steps down as
r_timing would: its `perf:` lines read `render-scale 0.80 pixel-lights 8`, then `0.70 pixel-lights 8`, then `0.70 pixel-lights 1`
(draws 101-103, tris 16212-16532). Stepping back up needs frames under 18 ms, which SwiftShader never gives; the host test covers it.
Under `--fixed-dt` (every page check) the `perf:` lines stay `render-scale 1.00 pixel-lights 8` with the coarse pointer on (the
mobile-probe runs, the stills' `mobile`).

### 7.2 Key order

`drive` reads Bevy's `KeyboardInput` messages in order (`input::key_events`: a down that is not a repeat, an up; platform.c
`SDL_EVENT_KEY_DOWN` with `!e.key.repeat`, `SDL_EVENT_KEY_UP`), not `just_pressed` then `just_released`. A held key released and pressed
again in one update now ends down with its press (it ended up). Test `input::tests::release_then_press_in_one_update_ends_down`
(also pressed-then-released: a press, not down; and a repeat is no press). Bevy's own release of every key on a focus loss
(`KeyboardFocusLost`) is not a `KeyboardInput` message; `Game::window_events` releases them (platform.c's FOCUS_LOST), as before.

### 7.3 Small carries

- **The stamps past 64.** bridge.rs `TouchStamps::push` follows pf_touch_push's room rule: full, a move is dropped and anything else
  overwrites the last entry (it dropped the oldest). Test `bridge::tests::touch_stamps_past_64_follow_platform_c`: 65 events (a start,
  63 moves, then a 65th move dropped and a 65th end over the 64th entry); the oldest stamp is kept. Fix round 1 (the review's I1): the
  buffer is a per-update queue as pf_pump's is (`pf_ntev = 0` each frame): `drive` empties it after the update's `TouchInput` loop
  (`bridge::clear_touch_stamps`), so a stamp winit never delivers leaves with its update instead of filling the 64 entries for good
  (the old drop-oldest flushed such stamps; the room rule alone would not). Test `a_stale_stamp_leaves_with_its_update`.
- **The pads.** Measured on rs-m4b-release and the frozen page with a stubbed `navigator.getGamepads` returning five standard pads
  (W3C 0-4):
  - The frozen page (with `gamepadconnected` dispatched for each, which SDL's emscripten joystick needs) logs `gamepad 0` .. `gamepad 3`
    and no `gamepad 4`: pf_pad_added finds no free slot. The Rust page copies indices 0-3 (index.html's tick). Pad 4's A on the title
    does nothing on either page; pad 0's opens MODE on both.
  - The frame of lag: none. The rAF callbacks run `tick` (index.html) before `real` (winit's) in every refresh
    (`tick,real,tick,real,...`, a wrapped requestAnimationFrame), so the frame reads the copy made in its own refresh. The stub's first
    read of pad 0's press and the `duel -> MODE` line carry the same virtual time (4000.000). Each callback re-registers in its own run, so the
    order, once `tick` is first, holds; that winit's first request comes after index.html's (which follows `init()` in the same task)
    is what the run shows, not something this task proved from winit's source. The frozen page samples inside its frame (SDL_PumpEvents).
  - page-smoke row 16 pins both: one `duel ->` line after the stub, MODE, at pad 0's read time.
  - Gap, written up, not fixed: SDL slots pads by connection order, so with W3C index 3 empty and a pad at index 4 the frozen page opens
    it (slot 3); the Rust page never copies index 4. Closing it needs index.html to copy more indices and `Pads::pump` to slot any
    index (duel-sim pads.rs, outside this lane). Reached only by a fifth pad left after a lower one is unplugged.
- **`HwRef::Perfect`.** fighter.lisp's `*PERFECT-HW*` is a DEFPARAMETER built at load. `Match::new` now builds it once from the
  loaded knobs (`combat::perfect_hw`, `Match.perfect_hw`, beside `mirror_rim` in state.rs: one field, listed in `match_clone!`) and
  `hw_of(Perfect)` returns it: no lookup or panic path in the step (fix round 1; the first cut read the data's tuning at each hit), and
  never the match's live `knobs`. Test `combat::tests::perfect_hw_is_a_load_time_snapshot`: the knobs written to 999 / 99 /
  9 through `Arc::make_mut` leave the window at 60 / 36 / 8. No trace writes these knobs, so the gates do not move.

### 7.4 Write-ups

- **A real GPU failure's overlay.** index.html shows the overlay on the log lines Bevy / wgpu print when rendering stops (`Caught
  DeviceLost error`, `Caught rendering error`, `Quitting the application`, `render: pipeline N failed`) and on a wasm trap. page-smoke
  row 5 logs those lines through the page's console; headless Chrome cannot lose a real device (Bevy makes its own, out of the page's
  reach). What stays unchecked is that a real loss prints one of those lines. **The user's phone check:** with the game running, switch
  to other heavy apps until Android kills the GPU process, or turn the screen off for a minute, then come back: the page shows "The game
  stopped: ... Reload to continue." (since Task 9's merge the running page's overlay reads "THE GAME STOPPED / … — reload to try again.", the frozen veil) (or keeps playing), never a black or frozen canvas.
- **A scrolled-out canvas whose tab is then hidden.** winit sends `Occluded` only on a change, so a canvas scrolled out of view
  (`Occluded(true)`, ignored while the page is visible: M4a-R11) sends nothing when the tab is then hidden. index.html's
  `visibilitychange` latch (`bridge::page_went_hidden`, read by `take_went_hidden` at the next update) does not depend on winit, so the
  hide still reaches the game as platform.c's WINDOW_HIDDEN (page-smoke row 15 drives the hide, row 14 the scroll). What stays is a
  manual check in a real browser. **The user's phone check:** in a fight against the CPU, scroll the page (if it scrolls) or switch to
  another app and back: the fight is paused on return.
- **mobile-probe.py at DPR 1 and 3.** `tests/mobile-probe.py` reads no `--dpr` (it takes DIST only and runs run.mjs's `--mobile`, whose
  default is DPR 3). The script lacks the flag; DPR 1 ran from a scratch copy with only `"--dpr", "1"` added to its run.mjs call (and
  its log directory moved to build/p2-dpr1).
  - **DPR 1: ALL PASS** (every size and the insets: CvC framing 83/83 = 100 %, every set shot inside the band, text floor met).
  - **DPR 3: 23 FAIL (a finding).** Every size's CvC framing fails (0-7 %), and most set shots. The game sees a 390x844 *physical* window
    at density 3 (`duel frame 390x844 (css 130x281)`), where the frozen page sees 1170x2532 (`platform: 1170x2532 px (density 3.00)`):
    the boxes are laid out for a 130 x 281 CSS screen. The cause is the page's surface, not the game: winit sizes the canvas from
    `ResizeObserver`'s `devicePixelContentBoxSize`, and headless Chrome 158 under run.mjs's `Emulation.setDeviceMetricsOverride` reports
    it as 390 at `devicePixelRatio` 3 (probed: `devicePixelContentBoxSize` 390, `contentRect` 390, `canvas.width` 390, dpr 3), so the
    backing store and Bevy's `physical_width` stay in CSS px while `scale_factor` is 3. SDL (the frozen page) multiplies the CSS size by
    `devicePixelRatio` itself. The draw key's DPR scenes (touch-fight-dpr at 1024x2216, DPR 2.625) are exact natively, so the game's
    portrait camera and deck are right when the surface is. Whether a real phone's Chrome reports `devicePixelContentBoxSize` in device
    pixels (the spec says it does) is not provable headless. Not fixed here: a fix would size the surface by `clientWidth x
    devicePixelRatio` against winit's own observer (Bevy's window plumbing), and the headless case may be the emulator's alone.
    Checked after: rs-m4b-release shows the same 390 backing store at dpr 3 (the failure predates this task), and the frozen page's own
    `#canvas` gets `devicePixelContentBoxSize` 390 too under the same emulation (its backing store is 1170x2532 only because SDL sizes
    it from CSS px x dpr): the emulator reports CSS px for every element, so this is an emulator artifact unless a real phone does the
    same; the phone check decides.
    **The user's phone check:** on the phone, 6 s after load the console line `page: canvas WxH css CxD dpr R` must show W = C x R
    (e.g. 1080x2340 for 360x780 at 3); visibly, the thumb deck and the HUD at their usual size and the picture sharp, not a third of
    the size or blurred.

### 7.5 Rows to close elsewhere (for the lead)

DIVERGENCES.md is not in this lane. Suggested edits:
- §2 `*auto-render-scale*` row: closed by M5 Task 7 (the ladder on r_timing's signal, M5-R7; this section).
- §2 `HwRef::Perfect` row: closed (a load-time read, §7.3).
- §2 the fingers' stamps row: add that the stamp buffer's overflow follows pf_touch_push (§7.3).
- §2 the pads row: add the index-4 gap of §7.3 (SDL slots by connection order).
- §2 (or §4) a new row, the ladder's catch-up: `?stills`' first update runs several title frames, and the ladder sees one frame with
  the summed dt where END-FRAME calls r_timing per frame (the extra frames' dt about 0). Harmless today: one frame under 250 ms cannot
  lift a 1 s window past 22.5 ms (about 21.7 at most), and under `--fixed-dt` the ladder never moves.

### 7.6 Gates

Run on bevy-m5-t7 (a9735474 + this section's docs), the release dist `dist/rs-m5-t7` from `tools/port/build-web.sh duel-app
dist/rs-m5-t7 release` (index.wasm 40,371,334 B, index.gzip.wasm 10,756,856 B), on a machine shared with three other lanes (load
86-220 throughout).

| gate | expected | result |
|---|---|---|
| `tools/port/replay-gate.sh` (also `--snap`, `--wasm`) | 79 OK | 79 / 79 / 79 OK |
| `replay-gate.sh --live` (also `--snap`, `--wasm --live`) | 87 OK | 87 / 87 / 87 OK |
| `duel-tools cvc --check` cvc-tag / -h / -y | 88 / 193 / 224 lines | 88 / 193 / 224 lines equal |
| `ORACLE=… cargo test --release --workspace --no-fail-fast` | 475 + the new, 0 failed, 3 ignored | 479 passed, 1 failed, 3 ignored: the five new tests pass; the failure is duel-look `meshes_match_key`'s count (134 scenes against its 131), the shared key having gained Task 1's `practice-hud` / `-phone` / `-pause` while this ran: not this lane's |
| `duel-tools draw --check --exact`, the 131 pinned scenes (Task 1's three new ones left out) | 128 exact + the known three | 128 exact; battle-2001 (fxa 1.86e-9), battle-2025 (2.98e-8), cine-ic-kessa-getsuga (3.73e-9) at the first frame over 0, as before; sound equal and `allocs 0` / `draw_frame allocs 0` in all 131 |
| `cargo clippy --workspace --all-targets` (also `--release`; the four crates on wasm32 with build-web.sh's RUSTFLAGS) | 0 | 0 / 0 / 0 |
| `tools/port/page-smoke.sh dist/rs-m5-t7` | 16/16 | 15/16: rows 2-16 PASS (row 16 new); row 1 (the 8 s wall clock) FAIL, three times (the last at load 139), as on rs-m4b-release beside it: no `perf:` line in 8 s at load 160+ (the frozen page did not reach its GPU device in 10 s either); its header says row 1 fails above a load of about 27. Row 2's last `perf:` line shows the real fields: `render-scale 1.00 pixel-lights 8 \| draws 145 tris 18600` |
| `tools/port/page-log-check.sh dist/rs-m5-t7 $ORACLE/frozen-dist` | rows 1-16 PASS | rows 1-16 PASS (row 3 / 9 the keyboard through the new key order; 7 / 8 the touches through the new stamp rule) |
| `stills.py --rust dist/rs-m5-t7 --twice --jobs 4` | byte-identical twice, none under 0.98 | 132 stills in 14 scenarios, every Rust still byte-identical over the two renders; none under 0.98, minimum SSIM 0.9976 (cvc-hk w0-0, as at M4b) |
| `tests/mobile-probe.py` | PASS at DPR 1 and 3 | DPR 1 ALL PASS (scratch copy, see §7.4); DPR 3 23 FAIL, the surface's size under headless emulation (§7.4) |


## 8. Performance, measured first (Task 8, M5-R8)

Measured on a machine shared with other lanes. Every timing below gives its load (`/proc/loadavg`, 1 min). Native and wasm32 runs are
pinned (`taskset`). The page runs are wall clock, headless SwiftShader 1280x720, with each state interleaved through the run. No figure
comes from a single run.

### 8.1 The Bankai split (Step 1)

**Native, the game's own frame** (`duel-tools draw` with `DRAW_TIME`, built `--features frame-timing`; the feature turns on duel-look's
`mark!` timers in `draw_frame`, `src/timing.rs`, and is off in every gate and shipped build). It times the loop's calls over key frame
windows, the key comparison excluded. battle-2028 (YK seed 28): the Shikai fight 300-3812, YAMA-BANKAI-CINE 4557-4695, the Bankai fight
4726-7430; battle-2005 300-7124. Two sessions of three rounds each, 2028 and 2005 alternating, load 23-33 (no quiet window came), ms per
frame:

| window | sim (`flow::frame`) | `draw_frame` mean (median / p95) | of it: stage / fighters / hazards / cine / fx / HUD | records, toon-fx vertices |
|---|---|---|---|---|
| 2028 Shikai | 0.003-0.006 | 0.049-0.077 (0.046-0.073 / 0.075-0.127) | 0.009-0.014 / 0.007-0.010 / 0.002-0.003 / 0 / 0.004-0.007 / 0.026-0.042 | 120, 2,072 |
| 2028 Bankai cinematic | 0.003-0.007 | 0.065-0.108 | 0.002-0.003 / 0.016-0.028 / 0.012-0.018 / 0.002-0.004 / 0.007-0.012 / 0.025-0.040 | 78, 3,717 |
| 2028 Bankai fight | 0.005-0.006 | 0.064-0.074 (0.064-0.073 / 0.090-0.114) | 0.011-0.012 / 0.015-0.017 / 0 / 0 / 0.005-0.006 / 0.033-0.038 | 113, 3,047 |
| 2005 | 0.003-0.006 | 0.041-0.079 (0.041-0.076 / 0.055-0.120) | 0.009-0.019 / 0.005-0.009 / 0 / 0 / 0.004-0.007 / 0.023-0.043 | 145, 1,833 |

The deck (`after_steps`, `end_frame`) costs 0.0001 ms, and `frame_end` less. These are desktop scenes (one-hand NIL), so the figure
says nothing about drawing the thumb deck. The Bankai's draw list costs what the Shikai's and 2005's
do: about 0.07 ms. Its fighters' part is about twice as large (his Bankai body), the HUD the same. What grows is what the frame hands
the GPU: about 47 % more toon-fx (flame) vertices than the Shikai, 66 % more than 2005. Every frame of all three windows takes the
flame-layer path (`p[24] < 1` with toon fx), 2005 included.

**Page** (`dist/rs-t8-probe`: build-web.sh's release steps with `--features pass-probe`, a scratch copy of the script; the feature is
not in `dist/rs-t8`). `render/probe.rs`, behind the feature: at every 2 s `perf:` window the page switches to the next pass state.
The states are none, sky, opaque, transparent, fx, flame, bloom, ui-hud, all; `off(bit)` in `frame.rs` skips that group's draws. Before
each `perf:` line the page prints `probe: tick T off STATE game G ms copy C ms encode E ms`, where G is `Game::frame`'s wasm time (the
sim and the draw list), C is the copy pass (the CPU half and the queue writes), and E is `duel_frame`'s encoding. Without the feature,
`off` is an `#[inline(always)]` false and the timers do not exist. `strings dist/rs-t8/index.wasm | grep -c 'probe: tick'` gives 0.
Two runs, each a 190 s 2028 (debug 2028 at 1 s) and a 70 s 2005: run 1 at load 3.3 → 16, run 2 at 11.6 → 17. Render scale stayed 1.00,
pixel-lights 8, throughout. Each state's figure is the median of its windows (3-6 per state and segment, from 4-6 cycles). The change
against "none" is the cost of that group:

| segment | none (all on) | sky | opaque | transparent | fx | flame layer | bloom | UI + HUD | all off (composite, Bevy, vsync) | game / copy / encode (wasm) |
|---|---|---|---|---|---|---|---|---|---|---|
| 2028 Shikai, run 1 / 2 | 61.1 / 63.4 | +0.3 / −0.2 | −21.7 / −21.5 | −1.3 / −1.7 | −9.1 / −6.8 | −7.5 / −10.3 | −6.6 / −6.9 | +4.8 / +2.1 | 17.1 / 17.4 | 0.28 / 0.09 / 0.11 |
| 2028 Bankai, run 1 / 2 | 65.3 / 72.0 | +2.5 / −1.5 | −16.5 / −27.5 | −2.8 / +4.9 | −10.6 / −14.8 | −11.8 / −15.1 | −0.9 / −1.5 | +5.1 / −2.0 | 17.6 / 17.7 | 0.29 / 0.10 / 0.10 |
| 2005, run 1 / 2 | 59.3 / 61.2 | −3.3 / −0.7 | −18.6 / −19.9 | +1.8 / +3.9 | −7.5 / −5.7 | −8.0 / −7.9 | −2.4 / −5.1 | −2.6 / +0.8 | 17.3 / 17.3 | 0.27 / 0.10 / 0.10 |

(fx = the toon / alpha / additive fx batches in every pass; flame = the flame layer's passes B and C whole, so it overlaps fx.)

- **The game code that was timed is under 1 % of the measured frame.** On the page:
  - `Game::frame` (both CPUs, the sim and the draw list) costs 0.25-0.30 ms;
  - the copy costs 0.07-0.13 ms;
  - the encoding costs 0.05-0.12 ms.

  That is about 0.5 ms of a 59-72 ms SwiftShader frame, and about 3 % of a 16.7 ms (60 Hz) frame on this desktop's wasm. A slower phone
  CPU scales it up: on a phone CPU about 3x slower, 0.5 ms is about 9 % of a 16.7 ms frame (the phone check judges it). Not timed: the audio mixer's callback, and Bevy's extract and prepare beyond the copy. With every pass skipped the
  frame falls to 17.1-17.7 ms: the refresh plus Bevy and the composite. No timed game-code cost reaches Step 4's 5 % of the measured
  frame, so nothing is fixed (M5-R8); the phone is the playtest's to judge.
- **The rest is SwiftShader rasterising the frozen look's passes.** The opaque records cost 17-28 ms, the fx 6-15 ms, and the flame
  layer (one extra MSAA pass plus a full-screen composite) 8-15 ms. The bloom costs 1-7 ms; sky, transparent and UI / HUD sit inside
  the window-to-window spread (±5 ms).
- **The Bankai's extra 4-9 ms** (65-72 against 61-63 for the Shikai, 59-61 for 2005) is the fx and the flame layer. Their groups cost
  about 4 ms more in the Bankai than in the Shikai (−10.6 / −14.8 and −11.8 / −15.1 against −9.1 / −6.8 and −7.5 / −10.3), matching its
  47 % more flame vertices. That is the look's own fill on a CPU rasteriser. It is render.c's pass structure (r_frame's layer path) and
  the frozen fx, so it is not changed (no look changes). A phone's GPU fills these passes in hardware; the user's phone check judges.
- portrait-2028 (390x844) stops at frame 1800, before the awakening, so the key has no Bankai phone scene to time natively.

### 8.2 wasm32 against native, one experiment (Step 2)

`perf` is not available: `kernel.perf_event_paranoid` is 4 and there is no valgrind. Instead, call counts came from a coverage build
(`-C instrument-coverage`, its own target dir, `replay --live cvc-kk-s1`, `llvm-cov export`'s function counts). In KK only Kenpachi's
table makes indirect hook calls: over the match (18,133 steps, rollouts included) `dmg_mult` 414, `hit` 204, `bk_tick` 196, `armor` 153,
`lv` 101, `link_ok` 70, `as_pick` 51. That is about 1,200 `call_indirect`s, under 0.07 a step. At a few ns each this is about 0.02 % of
the match, far below the 2-4 %. MoveCall / SegCall hooks add under 100 more.

The experiment: the hottest hook, `dmg_mult`, called directly for Kenpachi in `combat.rs`, not through `hooks_of`. Before / after
wasm32-wasip1 and native binaries ran alternately, pinned to one core, six rounds of `--live --bench` (each the median of 11 runs),
load 3.3-3.6:

| trace | wasm32 before → after (each side's spread) | native before → after (spread) |
|---|---|---|
| cvc-kk-s1 | 527,958 → 522,327 (−1.1 %; 5.0 % / 4.5 %) | 844,841 → 848,327 (+0.4 %; 3.7 % / 2.6 %) |
| cvc-ki-s1 | 469,169 → 465,025 (−0.9 %; 4.2 % / 2.9 %) | 750,402 → 740,904 (−1.3 %; 4.8 % / 4.0 %) |

No win beyond the spread, so the change was dropped (never committed). The hook-call hypothesis (M4A_NOTES §12.1) does not hold: the
counts rule it out. The 2-4 % stays unexplained and unprofiled, and the 3× gate is native's and holds.

### 8.3 `musl_powf` (Step 3)

`#[inline(always)]` (a2653f8e). It is bit-exact by construction: Rust never contracts or fast-maths a float expression. The replay,
`--live`, `--wasm` and cvc gates below ran after it.

### 8.4 The respawn's allocations (the lead's carry from §6)

- **Rollouts after a respawn: fixed**, 3 allocations → 0.
- **The respawn call itself: not fixed**, 37 (RESET POSITION) / 40 (RESTART) allocations, 34 of them `Vpad::duel` (below).
- For the lead to rule on: does the frame that runs RESET POSITION fall under the per-rendered-frame 0 B rule? The fix would live in the
  shared `flow.rs` `spawn_pair`, which START-MATCH runs in every replay, so it is not made in this lane.

`mcts::rollout_start` kept the last stand-in brain only while the snapshot still held the scratch's own fighter handles. After a new
pair (RESET POSITION, RESTART, START-MATCH) the handles are new, so the next rollout boxed a new `Brain` and grew its reserves: 3
allocations. Now the brain to keep is chosen by slot, the same pairing `Store::clone_from` uses (`snap.ents.at(f.slot())`), so a
respawn's new handles in the same slots keep it (2b6f8b96). Which brain is kept changes, not what a rollout plays: a kept brain is
`Brain::reset`, as before. A slot whose new fighter has a brain still keeps the box `clone_from` reuses.

- Test: duel-sim `tests/practice.rs` `respawn_rollouts_allocate_nothing`. The DUMMY CPU searches against a human P1, then RESET POSITION
  (`practice::reset`) and RESTART (`flow::start_match`), each followed by 3000 steps.
  - Base: 3 allocations after the RESET POSITION. (RESTART's base count was never measured: on the base the RESET POSITION assertion
    fails first; the fix covers both.)
  - Now: 0 after each (50 and 30 rollouts).
- **The respawn call itself still allocates**, outside every battle step (a pause row's action):
  - RESET POSITION 37, RESTART 40.
  - 34 of RESET POSITION's 37 are the two `Vpad::duel` built in `spawn_fighter` (17 each); the rest are the CPU seat's new `Brain` and
    its `jstarts` reserve.
  - Making the call itself 0 B would mean reusing the old pilots' vpads and brains through `spawn_pair`. That is not done here: it is
    for the lead to rule on.

### 8.5 Gates

Run on this lane's final tree, the release dist `dist/rs-t8` from `tools/port/build-web.sh duel-app dist/rs-t8 release` (index.wasm
40,531,491 B, index.gzip.wasm 10,816,888 B, no probe string), load 6-44.

| gate | result |
|---|---|
| `ORACLE=… cargo test --workspace --release --no-fail-fast` | 525 passed, 0 failed, 4 ignored (524 + `respawn_rollouts_allocate_nothing`; the 4th ignored is ecs.rs's doc example). `tests/practice.rs` was rerun after the clippy fix: 13 passed |
| `cargo clippy --workspace --all-targets --release -D warnings`; the workspace but duel-tools on wasm32 (build-web.sh's RUSTFLAGS) | 0 / 0. Also clean with the dev features on: duel-tools `--features frame-timing`, duel-app on wasm32 `--features pass-probe` |
| `replay-gate.sh` / `--snap` / `--wasm` | 83 / 83 / 83 OK |
| `--live` / `--live --snap` / `--wasm --live` | 99 / 99 / 99 OK |
| `duel-tools cvc --check` cvc-tag / -h / -y | 88 / 193 / 224 lines equal |
| `duel-tools draw --check`, all 135 scenes | 132 exact; battle-2001, battle-2025, cine-ic-kessa-getsuga within the tolerance (fxa 1.9e-7, 1.6e-7, 2.1e-7); `allocs 0` and `draw_frame allocs 0` in all 135 |
| `page-smoke.sh dist/rs-t8` | 14 of 16. Row 1 (wall 8 s) PASS. Rows 2 and 12 FAIL on their `grep -qx 'debug 2005'`: the page prints `debug cmd 2005` since a279626e (§4.7, the sim's `Msg::DebugCmd`), and page-smoke.sh still expects the old line. Their other checks, verified in the row logs: no `DeviceLost` / `Caught rendering error` / `engine fatal:`, no `duel: stopped`, row 2's `[eval] "stubbed"`, 1,006 frames done (≥ 900) and the game counter +891 (≥ 800); row 12's `duel -> TITLE`, one frame at the first ready update, 172 → 352 frames done (≥ +150). run.mjs's exit code is not logged. Not this lane's: the script needs `debug cmd 2005` |
| `page-log-check.sh dist/rs-t8` | rows 1-18 PASS |

### 8.6 Edits outside the lane (M5-R10)

Each edit is the smallest the measurement needed. Every one but the carry is inert without its feature (off by default): the timers and
probe code are behind the feature, while the `pass` constants module (render/mod.rs) and frame.rs's restructured conditionals, `bloom_on`
included, compile in every build with `off` a constant false (the close's wording, Task 8's review Minor 1).

- `duel-sim/src/cpu/mcts.rs` `rollout_start`: the lead's carry (§8.4).
- duel-look:
  - `src/lib.rs`: the `mark!` macro and `pub mod timing` behind `frame-timing`.
  - `src/draw/mod.rs`: `timing::start` and eight `mark!` lines.
  - `Cargo.toml`: the feature.
  - **Merge note:** `mark!(2)` and `mark!(3)` sit right after `draw_scene`'s `sc.unported.get_or_insert(u)` lines, which Task 9 deletes.
    Expect a conflict there: keep the marks, drop the guards.
- duel-tools: `src/draw.rs` (the `Clock` laps and `Windows` around the loop's calls), `src/main.rs` (`mod frame_time`), `Cargo.toml`.
- duel-app, Task 7's lane:
  - `src/main.rs`: `Game::frame`'s timer and the tick.
  - `src/page.rs`: the `probe:` line before `perf:`.
  - `src/render/mod.rs`: `pass` bits and `off`.
  - `src/render/frame.rs`: an `off()` guard per pass group, and the encode timer.
  - `src/render/copy.rs`: the copy timer.
  - `Cargo.toml`: the feature.

## 9. The `unported!` scaffolding out (Task 9, M5-R4)

### 9.1 What left

- duel-sim: the `unported!` macro (lib.rs) and its test, `Match.unported` (its slot in `match_clone!` now `brains_detached`, 9.4),
  `Search.cut` / `cut_rollouts`, every `.unported` guard (the 68 lines of M4B_NOTES §10.2 and the rest: combat.rs's `bail!` macro and
  its 13 uses, hazards / gauges / round / core_sim / ichigo hooks / core_ai / brain_system / flow / practice), and the hook table's
  `stub` column (`unp`, `sym_of`, `set_stub`, `Hooks::stubbed`). The wrappers that only carried a guard's "go on" bit return nothing:
  `MoveCall::call`, `gauges::set_form`, `core_sim::core_snap_lv`, `fighter::moves::run_on_frame`, `round::kikon_worth` (an `i64`, no
  `Option`); their callers lost their early returns. `debug::force_form` ignores SET-FORM's result as FORCE-FORM does (DIVERGENCES §2's
  `force_form` row gone).
- duel-look: `Scene.unported`, the `Option<&'static str>` channel of `HzLookFn` (the 29 hazard looks), `hazard_draw`, `vfx_aura`, `aura`,
  `draw_aura`, `fighter_auras`, `draw_fighter`: all return `()`.
- duel-tools: `Outcome::Unported` (replay's exit 3 for it; exit 3 stays for a refused flag), `check_unported`, `check_cut`,
  `snaps_unported` (the `snap:` line is `N rollouts of 40 sim steps`), draw's exit 3 (a halt is `draw HALT <scene> frame <f>: game-frame:
  …`, exit 1), cvc's `unported` error text (`game-frame: …`), `snap_rollout_keeps_unported` (deleted with the macro, the lead's
  decision 4). `replay-gate.sh` lost `--allow-unported` and its UNPORTED / SNAP-UNP / CPU-UNP rows (a halt is a DIVERGED row).
- duel-app: the STOPPED line (`stop_text`, `text`) and `duel: stopped: unported …`; 9.5.

`grep -rn unported rs` prints three history comments (kit.rs's probe doc, ichigo_ki.rs's IKS test doc, duel-app's game.rs test doc).

### 9.2 Every site and how it ended

M4B_NOTES §10.4's 14 (9 sim, 5 look) and §10.2's kept-for-M5 sites:

| site | end | where |
|---|---|---|
| debug.rs `_ => "debug N"` | (d) silent, the registry (M5-R1) | Task 4 |
| debug.rs 2393 without fighters, 2311 / 2510-2512 without P1 | (a) `Match.halt` | Task 4 |
| debug.rs ICHIGO-TEST's P2 action | ported / past its rows (a) | Task 4 |
| yama/debug.rs 87470-87479 out of form | (a) | Task 4 |
| gate.rs START-PAIR-GATE without a roster slot | (a) | Task 4 |
| combat.rs float damage, `:spare` under a float Reishi | **(c), the brief's (b) ruled out** (9.3): `KitTable::new` refuses a `:spare` window, `unreachable!(FLOAT_DMG)` | this task |
| combat.rs float damage, chip under a float Reishi | the same (a `:chip` rate refused) | this task |
| cpu/ichigo_ki.rs IKS integer weights | (b) ported: `acc += (w as f64 / sum as f64) as f32` (ECL's `ecl_to_float` of the ratio: number.d `ratio_to_double`, then the cast; plus.d CASE_SINGLE_FLOAT_RATIO), test `mode_pick_integer_weights` | this task |
| vfx.rs VFX-AURA's unknown kind | **the Lisp's no-op** (9.3): VFX-AURA's catch-all funcalls a kind only when `fboundp`, no keyword is | this task |
| vfx.rs a kit aura function through VFX-AURA | (c) `unreachable!`: `LookTable::new` binds every upper-case `:aura`, draw/fighter.rs's `aura` calls it | this task |
| fx/hazard.rs an unknown hazard look | (c) `LookTable::new` checks every move's upper-case `:look` against `kits::hz_look`; duel-look tests/kits.rs `every_hazard_look_resolves` scans duel-sim's `Sym("…-LOOK")` / `Sym("…-WAVE")` literals (17); `unreachable!` | this task |
| draw/ichigo.rs ICHIGO-CLONE-LOOK / -ECHO-LOOK without their data | (c) `unreachable!` naming ichigo/clones.rs's spawns (each look spawned with its ICC / ICE) | this task |
| flow.rs PRACTICE (3 sites), hisagi/debug.rs 83811-83814 | ported | Tasks 2, 6 |
| cpu/core_ai.rs `masher-step` | ported | Task 3 |
| practice.rs DUMMY-CANCEL-PRESS on a NIL start | (a) inside a step (9.4) | this task |
| kit.rs the `stub` column | removed; its two tests now probe (9.6) | this task |

### 9.3 Rulings made here (for the lead's review)

- **Float damage is (c), not (b).** A float damage needs a float Reishi (only a trial's `set` event writes one) *and* a `:spare` window or
  a `:chip` rate (APPLY-HIT's MIN, CHIP-DAMAGE, against Reishi - 1). All 539 hit windows of moves.json have `chip` null and no flag list
  holds `spare` (the flags: ranged 113, no-close 70, ender 20, breaker 4, ranged-ward 2, stance 2, guard-crush 2, through 1, keep-bind
  1); the windows built in code (the clones' and echoes' copies of data windows, Yamamoto's fires, the delayed hits, the perfect Hoho's,
  hashline's) have `chip: None` and no `:spare`. So no trial can reach it either, and the full `Num` port (dealt, grey, combo-dmg,
  taken, `Event::Hit`, `DelayHit`, the bind-damage hook, the gains) would be hot-path code for data no kit has. `KitTable::new` panics on
  such a window with `combat::FLOAT_DMG`'s text, the two float arms are `unreachable!` naming it, the integer `:spare` and chip code stays
  as ported. Test `float_damage_windows_refused_at_load` (the data is clean; a `:chip` 0.5 or a `spare` flag on KE-Z-J1 is refused).
  DIVERGENCES §1's trial row says so.
- **VFX-AURA's unknown kind draws nothing**, as the Lisp (not a load check): `(t (when (and kind (fboundp kind)) (funcall …)))`.
- **Decision 1 supersedes M5-R4's "no guard runs inside a step"**: DUMMY-CANCEL-PRESS's error is the one known Lisp error in a step, and
  it must unwind the step at its point (9.4): four `m.halt` checks in flow.rs, one per level, plus one after each rollout.
- **halt_surfaces_on_page uses 2809, not 2393.** On the title 2393 does not halt (the title has its pair, so `sides` finds both; the
  Lisp's 2393 does not error there either). 2809 on the title is PRACTICE-DUMMY! on the title's brainless P2: the Lisp's error, and the
  page side of decision 2.
- **Halt texts.** The two new ones are ECL's own, as SHOW-FATAL prints them (`~a: ~a`, characters outside 32-126 removed, so the
  newline of the type error goes and leaves "is  NILwhich"), checked on the host ECL against the native image `build/simgate/duel.fas`
  (built 2026-11-22 22:58 from 94605492; practice.lisp, control.lisp, components.lisp, combat.lisp, gauges.lisp, rules.lisp,
  cpu-ki-ichigo.lisp differ from lisp-freeze only by a comment): `practice::NIL_START` "Too few arguments supplied to a inlined lambda
  form." and `practice::NO_BRAIN` "In function STRUCTURE-SET, the value of the first argument is  NILwhich is not of the expected type
  BRAIN". Task 4's halts keep their descriptive texts (their ECL messages were not probed); the overlay prefixes `game-frame: ` to
  every one.

### 9.4 The halt inside a step, and the brainless flag (decisions 1, 2)

- `practice::dummy_press` on DUMMY-STARTS' NIL entry sets `m.halt = NIL_START` and returns. The step unwinds as the Lisp error does:
  PRACTICE-STEP stops (no refill, no AWAKEN row), `sim_systems` skips CORE-XCH-STEP, `sim_core` skips GOD-UPDATE / PROBE-UPDATE,
  `sim_step` skips FQ-MATCH-END's apply, FEEDBACK-SYSTEM (`look.step`: the step's EMITs are never drawn), HASH-LOG's step end and
  MC-FULL-STEP, `advance_sim` runs no more steps, and `frame` still applies the immediate calls already queued (`look.frame`: what the
  Lisp did at once before the error, its LOG-MSG lines among them) and returns false.
- Rollouts: WITH-ROLLOUT, MC-FULL-ROLL and STRAT-ROLL bind no handler (rollout.lisp, cpu-mcts.lisp, strategy-glue.lisp: no
  `handler-case`, `ignore-errors` or `unwind-protect`), so an error in a rollout reaches RUN-FRAME. `sim_rollout` / `mc_full_rollout`
  stop on the scratch's halt, `rollout_end` copies it onto the live match (`&mut m.halt`), and MC-FULL-STEP / STRAT-FULL-STEP return
  at once. `replay --snap`'s rollout keeps a halt on the restored match.
- `Match.brains_detached` (not Lisp's) is set by the replay tool's RP-DETACH (`Replayer::detach`, `--bench`'s step end). P2 without a
  brain at PRACTICE-DUMMY! / DUMMY-PRESS!: detached, nothing written (the trace's vpad holds the press); live (the page; debug 2809-2815
  / 2832 on the title or in VS PLAYER; 2800-2808 and 83811-83814 start a match first, which spawns the brain) the Lisp's error, `NO_BRAIN`. The handlers stop after it (2809-2815's place and
  scene line, the pause row's label line). DIVERGENCES §2's row now covers only the tool's mode.

### 9.5 The page's halt frame (decision 3)

A debug handler's halt also runs the sink's `frame_begin` at dt 0 before `frame` returns (the review fix, 24b3cba0): last frame's
sounds and lines go, the handler's queued calls (its `debug cmd N` line) apply, and no screen effect advances.


`Game::frame`: when `flow::frame` returns false, `stopped` takes `m.halt`, the frame skips `deck.after_steps`, `draw_frame` and
`frame_end` (the frozen page presents nothing after the error: OUT keeps the last frame drawn, which the page keeps showing); the page's
driver (main.rs) prints the frame's lines (DEBUG-COMMAND's `debug cmd N` first, as LOG-MSG printed it before the error), then
`bridge::engine_fatal(fatal_text(why))` calls index.html's `fatal` (now also `globalThis.engineFatal`): the console's `engine
fatal: game-frame: …` line and the overlay "THE GAME STOPPED / game-frame: … — reload to try again." (the frozen shell's veil text, engine/web/shell.html, set at the merge on the review's Minor 1; natively the same line on stdout).
The frozen page prints `SOUL DUEL stopped: game-frame: …` (console.error) and its veil "THE GAME STOPPED / game-frame: … — reload to try
again."; the Rust overlay keeps its own wording, as for its other fatal paths. page-smoke.sh, page-log-check.sh and script-sweep.py read
`game-frame:` / `engine fatal: game-frame:` where they read `duel: stopped`.

### 9.6 Tests (RED on the base 8f3ca5ed, then GREEN)

RED was run in a scratch worktree of 8f3ca5ed with the new tests copied in and only the constants / field they name added (no
behaviour): each failed there, each passes here.

| test | RED on the base | GREEN |
|---|---|---|
| duel-app `halt_surfaces_on_page` (replaces `unported_surfaces_on_page`) | "the halted frame draws nothing" (the old frame drew, then the STOPPED line) | ok |
| duel-sim tests/practice.rs `nil_start_halts_the_step` (Kenpachi's dummy in KE-Z-J5's recovery after a hit, Ichigo's IC-N1A 6 frames off) | `(None, 4)` vs `(Some("Too few arguments …"), 4)` (the base stopped with `unported!`) | ok |
| tests/practice.rs `debug_scene_on_the_title` (both flag settings; 2812 on the title, DUMMY-PRESS! with P2's brain gone) | no halt on the title | ok |
| tests/kit.rs `float_damage_windows_refused_at_load` | "refused at load" (no panic) | ok |
| cpu/ichigo_ki.rs `mode_pick_integer_weights` (2 3 5 7 0, the ECL sums' bits) | :generic (the `unported!` stop) | ok |
| duel-look tests/kits.rs `every_hazard_look_resolves` | (new check, passes on the base) | ok |
| duel-tools replay.rs `halt_fails_the_run` (replaces `cut_rollout_fails_the_run`) | (the API is new) | ok |

Rewritten without the stub column: tests/kit.rs `absent_hook_is_the_generic_rule`'s third run is a test-local probe per key (a hook
that counts its calls in a thread-local and answers the generic rule; the run must equal the generic one and count a call); tests/fighter.rs
`awaken_command_without_p` puts a :p that takes the press on Ichigo's row and sees TRY-COMMAND answer T. `live_first_step_matches_the_key`
stops its loop on its own clone instead of `m.unported`.

### 9.7 Gates

Sim gates on 24b3cba0 (the release binaries of that tree; the last commit changes only duel-app's main.rs / game.rs print order on
a halt and page-smoke.sh); page checks on `dist/rs-t9` (`tools/port/build-web.sh duel-app dist/rs-t9 release`), machine load 33-45.

| gate | expected | result |
|---|---|---|
| `ORACLE=… cargo test --workspace --release --no-fail-fast` | all pass | 527 passed, 0 failed, 3 ignored |
| `cargo clippy --workspace --all-targets --release -D warnings`; duel-app / -look / -sim / -data on wasm32 | 0 | 0 / 0 |
| `tools/port/replay-gate.sh` / `--snap` / `--wasm` | 83 OK | 83 / 83 / 83 OK |
| `--live` / `--live --snap` / `--wasm --live` | 99 OK | 99 / 99 / 99 OK |
| `duel-tools cvc --check` cvc-tag / -h / -y | 88 / 193 / 224 lines | 88 / 193 / 224 lines equal |
| `duel-tools draw --check --exact`, all 135 scenes | 132 exact + the known three | 132 exact; battle-2001 (fxa 1.86e-9), battle-2025 (2.98e-8), cine-ic-kessa-getsuga (3.73e-9); 0 allocations in all 135 (frame and `draw_frame`) |
| `tools/port/page-log-check.sh dist/rs-t9` | rows 1-18 | 18 PASS (the 24b3cba0 dist: no halt in any row, so the print-order change does not reach them) |
| `script-sweep.py dist/rs-t9 --only duel-practice duel-practice-fs duel-sp-cues duel-touch-left` | PASS | 4 PASS (the 24b3cba0 dist) |
| `tools/port/page-smoke.sh dist/rs-t9` | rows 2-16 (row 1 load-bound) | 16/16 PASS (row 1 too) on the final dist |
| the halt on the page (run.mjs, 2809 at 3 s on the title) | `debug cmd 2809`, then `engine fatal: game-frame: …`, the overlay | `debug cmd 2809`, then `engine fatal: game-frame: In function STRUCTURE-SET, …`; the overlay "The game stopped: game-frame: …. Reload to continue." shown (final dist) |

page-smoke rows 2 and 12 read `debug 2005`, the page's old line; DEBUG-COMMAND's `debug cmd 2005` replaced it in Task 4 (a279626e), so
both rows failed on the base too. They now read `debug cmd 2005`.

## 10. The sweep, the stills, the host-test audit (Task 10)

### 10.1 The sweep (Step 1, carry 1)

`script-sweep.py dist/rs-t10 --jobs 10` on the release dist of the merged tree (bevy-m5 5c41bac8; `tools/port/build-web.sh duel-app
dist/rs-t10 release`; the later commits change tests, tools and docs only, no page file). Host load 140-215 for the whole run (24 cores:
this sweep, the stills and the other page gates at once).

**First pass: 105 PASS, 6 FAIL, 4 SKIP (the unstable four, §10.2) of 115**; FAILs by cause: ticks 4, hash 5, combat 2, msg 1. Every
other stable script PASSES (the 38 that failed on the debug stream alone at Task 1's baseline, the 71 that stopped at an unported
command, duel-practice-cancel and duel-hisagi-j1-cancel included). The six:
- **duel-flow** (carry 1's known line): msg line 13, the frozen `duel fq load 1 7 fresh matches 0 checksum 115409` missing. FQ-TABLE's
  LOG-MSG line was a comment in cpu/fq.rs. **Fixed** (6b35789e): `Msg::FqLoad`, logged by FQ-ATTACH! through the look queue before
  START-MATCH's seed line, as flow.lisp 142 / 149 order them; `fq_table_load` returns the line, `fq_table` keeps its signature;
  `tests/fq.rs` `fq_load_line` checks the vs-learn key's `duel fq load 3 1 fresh matches 0 checksum 179296`. **PASS** on the rebuilt
  dist `dist/rs-t10b`.
- **duel-yama-s1-phone, -j1-phone, -s3-phone, -s4-phone** (ticks): every line equal up to the script's last step (`=== END`), then the
  Rust run ends a few virtual seconds later, short of the key's last tick (6000 / 4302 / 4200 / 2589 of 17400 / 8400 / 8400 / 7200):
  run.mjs exits 0 by its own main path (`waitUntil(secs)` returned: no TIMEOUT line, no signal), but only when several pages run at
  once. Alone they match the key whole: s1-phone PASSED in the second pool run (6 jobs) while j1 / s3 / s4 failed there again at the
  same ticks; `script-sweep.py --only … --jobs 1` (one page at a time): **3 PASS** (j1-phone 8400, s3-phone 8400, s4-phone 7200, on `dist/rs-t10b`); s4-phone by `ss.run` alone and by run.mjs by hand
  (twice, with and without a late eval): 7200, every stream equal. **The frozen page did not end early under the same pooled harness**
  (Task 1 recorded these four in a parallel pool at load 100-250, twice each, exits 0 / 0, stable), so the Rust page is the variable:
  cause not found. For the lead: treat it as a possible page issue (the page after its last scripted input under load, against
  run.mjs's virtual clock hold); `--jobs 1` is a workaround, not a diagnosis.
- **duel-ichigo-portrait** (combat, hash): a real gap, on the page shell. The script was keyed at 640x360 (its documented size is in
  a comment, not a run line) and taps at CSS (350, 400), below the 360 px viewport. After those taps the Rust page stops reading the
  keyboard: J never presses (no `P1 move IC-J1` at 108; P1 stays at -110), while the frozen page plays on. Minimal repro: take
  tests/scripts/duel-ichigo-portrait.json, keep the steps at or before 16.0 s, drop the shots, add `Module._debug_cmd(2107)` at 16.5,
  and run `RUN_QUERY='?stills&log&lisp' node tools/run.mjs DIST --secs 17 --fixed-dt 16.666667 --size 640x360 --max-heap 116.6
  --script FILE` (the frozen dist without RUN_QUERY / --max-heap): with the taps the Rust page misses J; with the touch steps removed it
  plays J at 108; with the taps' `y` set to 300 (inside the viewport) it plays J at 108 too. The sim never sees a focus loss (the pause does not
  open; the hash moves on): the key events stop reaching the page. Likely winit's web keyboard listeners (on the canvas) after a
  pointer event outside it; the frozen page's SDL listens on the window. duel-app's lane (Task 7's files, rs/duel-app/web/index.html or
  the winit setup): for the lead. A phone never taps outside its viewport; a desktop with a touch screen could.

**Final: 110 of the 111 stable scripts PASS (four of them only at `--jobs 1`: duel-flow's fix and the phone scripts above), 1 FAIL (duel-ichigo-portrait, above), 4 SKIP.** The 105 first-pass PASSes ran on
`dist/rs-t10`, before the fq fix; the fix adds a line only where FQ-ATTACH! makes a cell (VS CPU, HARD, a human, LEARNING CPU on), and no
other script's key holds a `duel fq load` line (each would have failed the first pass on its msg stream as duel-flow did), and no other key starts a VS CPU HARD match (`grep -l 'VS-CPU .* HARD' pages/*.log`: duel-flow only), so the Rust page cannot attach where the Lisp does not in any other script: they stand.

### 10.2 The unstable four (carry 2)

duel-extras, duel-gate, duel-perf and duel-shots run on the wall clock by their documented run lines (tests/scripts/duel.py, no
`--fixed-dt`): their commands and key presses land on different ticks run to run, so their combat / hash streams cannot be keyed
(pages/INDEX.json's reasons: extras' P1 step one tick apart, gate's matches started on different ticks, perf's last hash line, shots'
fight a frame apart). Re-keying them at `--fixed-dt` would move them off their documented flags and rewrite pinned entries: not done.
They stay unstable by construction. Read instead (not a gate; /media/8tsp/projects/ai-cl-game-next-bevy-t10/build/t10-unstable4.txt, the consoles in build/t10-unstable4/ there): each run on the Rust page, its LOG-MSG and
`debug cmd` streams against both frozen runs (a prefix rule):
- duel-extras, duel-perf: msg and debug prefix-equal to both frozen runs (13 / 11, 5 / 5 msg lines).
- duel-shots: debug prefix-equal (24 / 24); msg differs at line 3 (`duel -> MODE` vs the match line): the Rust page's startup took
  16.2 s at load ~200, past the script's Enter at 9.0 s, so the key press fell on the boot (the frozen runs disagree here too: MODE in
  one, SELECT in the other). Wall clock, not the port.
- **duel-gate: a real gap.** The match lines agree (`duel -> RESULTS winner P1 konpaku 4-3 ticks 24331 secs 405.5`, then the next
  START-MATCH), but the Rust page prints none of GATE-UPDATE's LOG-MSG rows: `duel gate row seed … ko …`, `duel evo seed …`, the
  per-pairing summary `duel gate A B: n matches …`, and the pacing lines `duel cups` / `duel ichigo` / `duel hisagi` (gate.lisp 147-152,
  CUP-ACC-LINE, ICHIGO-ACC-LINE, HISAGI-ACC-LINE). rs/duel-sim/src/gate.rs leaves them out on purpose ("debug output the sim never reads
  (not ported)", with `*blow-aways*` in combat.rs), and no DIVERGENCES row says so. They are the research tools' output on the page
  (strategy-eval / aieval read them from the native sim, which the port does not replace). For the lead: port them (the row and the evo
  line need MATCH-PLAY-TICKS, the final forms, `*blow-aways*` (a counter in combat.rs) and MATCH-FRAMES-LEFT; the pacing lines need the
  cup / Ichigo / Hisagi accumulators: an estimated 150-250 lines over gate.rs, combat.rs and the kits), or rule them out with a
  DIVERGENCES §2 row.

### 10.3 The two PRACTICE scripts (carry 3)

duel-practice-cancel and duel-hisagi-j1-cancel are keyed: Task 1 recorded both (pages/INDEX.json, stable, `recorded 2026-12-01 at
febf00e1`; sha1 f03910a4 / 73dfc911, pinned under oracle-index.json `m5_t1.pages`). §6's "no key yet" line was written from an older
INDEX. Both PASS in this sweep (ticks 111 and 600).

### 10.4 The §1b ints the sweep does not exercise (carry 4)

Each is reached by a Rust test that runs the command:
- 2300-2303: `debug::scenes` `force_special_other_k` (FORCE-SPECIAL's k 0-3 do nothing: the hash line unchanged, no halt; the frozen
  page prints only `debug cmd N` for them, pages/unstable/duel-shots.run*.log).
- 2307: `force_special_other_k` (Ichigo's Hoho out of Kenpachi's K at 2.4 m, P2 at frame 9).
- 2320: `mash_probe` (PROBE-MASH and PROBE-UPDATE, the probe's end, the rollout's leak).
- 2321: `burst_scenes` (BLUE out of Kenpachi's J2).
- 2113: **new**, `start_gate_2113`: P 3 = every pairing but the retired's (10 pairings x 2 seeds, YY seed 1 first, 19 left), turbo, and
  the START-MATCH line `duel match seed 1 CPU-CPU YAMAMOTO vs YAMAMOTO NORMAL`, the frozen page's (duel-gate.run*.log). Its gate rows:
  §10.2.

### 10.5 Task 5's scratch draw scenes, keyed (carry 5)

Appended to `tools/port/oracle/draw-scenes.json` (the scene list lives there; the carry named `scenarios/draw.lisp`, which does not
exist), with their ten commands' notes: t5-hitboxes (2004, 2103, 2104), t5-softflame (88001, 88014, 84000), t5-cards (2500, 2509, 2518,
2509), t5-nodraw (2500, 2121, 2120, 2123, 2122; its old note named 2507, which it never sent: fixed). `gen.py draw t5-hitboxes
t5-softflame t5-cards t5-nodraw` from the draw image's real path (Task 1's DRAW_FAS), with the worktree's sources given an old mtime and
the lead's `build/simgate/{duel.fas,muslm.so}` copied in, so nothing was rebuilt: draw-img/duel.fas 1f941ffe before and after. Each scene
drawn twice, identical (21, 11, 10 and 7 frames); `draw check` PASS on 139 scenes. The old key: meshes.json byte-identical (ed3d3fec);
draw/INDEX.json gained the four scenes, the ten command notes and total_bytes only (dropping them re-dumps it to the old file, byte for
byte); `sha256sum -c oracle-before.sha256`: only INDEX.json (Task 1's) and draw/INDEX.json fail, both additions. Pinned under
oracle-index.json `m5_t10`.
Rust (`duel-tools draw --check --exact`, dq included now that the mesh ids are the key's): t5-softflame, t5-cards and t5-nodraw exact
(t5-nodraw's dq: 4,128 floats, 129 records over its 7 frames); t5-hitboxes within the tolerance (fxb[541] at frame 320: 7.45e-9 relative,
one ulp; Task 5's 1.81e-7 is the largest error over the scene, the same drift as battle-2001 / 2025, §5.4); 0 allocations in all four.
`rs/duel-look/tests/mesh.rs` 135 -> 139.

### 10.6 The stills (Step 2, carry 6)

`tools/port/stills.py` gains `practice` (640x360: 2800, the fight with the clock's ∞, Esc's pause panel, two hands: 15 rows, then the
cursor on row 4) and `practice-phone` (390x844 `--mobile --dpr 1`: 2506 one-handed in portrait, the ∞ tab after hd-write's 0.9 s, the
tab tapped at CSS 68 96, the one-handed pause: 14 rows), both in DEFAULT. `stills.py --twice --rust dist/rs-t10`: **137 stills in 16
scenarios (132 + 5), byte-identical twice, min SSIM 0.9976, none under 0.98**; the five practice stills 0.9994 (fight), 0.9999,
0.9999, 0.9998 (tab), 0.9999 (paused). Output in build/t10-stills (not the shared build/port).

### 10.7 The PORTED audit (Step 3, carry 7)

rs/duel-sim/tests/PORTED.md now has a row for every `tests/*.lisp` and `tests/duel-rules/*.lisp` file (31 with checks, plus
duel-view.lisp and duel-rules-test.lisp with none): **2,223 checks, 2,078 ported** (2,080 before fix round 2: debug-ranges-test 28-29 moved to deferred), each other one with its reason. New ports:
- duel-control-test 41 -> 110: `tests/control.rs` (5 tests: the vpad's buffer / consume / hold, `*commands*`' priority and modifier
  combos, the stick and STICK-TOWARD-STRAFE, P1's / P2's device read through the bindings equal to injection, CONTROLS' rebinds and
  codes (BIND-FROM-CODE made `pub` in settings.rs for it), the flush, SETTINGS' rows and pages, ONE-HAND-ON-P, UP-FLICK-HOHO-P, the
  Konpaku at stake), duel-look `tests/touch.rs` `control_lisp_touch` (the up-flick through the recogniser into the vpad, RV-BUTTONS on
  爆's chip), webhud.rs `control_lisp_bind_labels`. Partial 5 (KEY-PROMPT's :chain / :burst / :kikon texts, which no frozen caller
  reads; `(bind-label nil)`), not ported 1 (155: RESET-BINDINGS is `Bindings::defaults` itself).
- test-math 19 of 42: camera.rs `test_math_lisp` (euler axes and composite, inverse, translation, TRS order, look-at, perspective,
  ANGLE-WRAP, HYPOT); the rest has no twin (no vector library, macro expansions, type errors).
- debug-ranges-test 12 of 16 (14 before fix round 2): its refusal rules noted on ranges.rs' two tests, lo <= hi now asserted; 28-29 (the add path's acceptance) and the reload / inline-body checks are the
  Lisp registry's load mechanics.
- Rows for the files already ported elsewhere: touch-test 95 / 95, hud-engine-test 74 / 74, paint-shapes-test 9 / 9, lhud-geom 58 / 58,
  lhud-charset 5 / 5, lhud-menu 51 / 51; and unit-names 3 / 0 (rustc refuses a duplicate item), engine-check 73 / 0 (the ECL engine's own
  browser checks, dist/echeck).

### 10.8 Gates (carry 8 included)

Sim gates on the final tree (6b35789e; release binaries); page gates on `dist/rs-t10` (bevy-m5's page code, 5c41bac8) and, after the
fq fix, `dist/rs-t10b` (6b35789e). Host load 100-215 most of the run (this task's own pages), 18-34 for the last page-smoke.

| gate | expected | result |
|---|---|---|
| `ORACLE=… cargo test --release --workspace --no-fail-fast` | 528 + the new | **538 passed, 0 failed, 3 ignored** (+10: control.rs 5, touch.rs `control_lisp_touch`, webhud `control_lisp_bind_labels`, camera `test_math_lisp`, scenes `start_gate_2113`, fq `fq_load_line`) |
| `cargo clippy --workspace --all-targets --release -- -D warnings`; wasm32 (`--target wasm32-unknown-unknown`, the workspace but duel-tools); the features `duel-look/frame-timing,duel-tools/frame-timing,duel-app/pass-probe` | 0 | 0 / 0 / 0 |
| `tools/port/replay-gate.sh` / `--snap` / `--wasm` | 83 OK | 83 / 83 / 83 OK |
| `--live` / `--live --snap` / `--wasm --live` | 99 OK | 99 / 99 / 99 OK |
| `duel-tools cvc --pairs … --check` cvc-tag / -h / -y | 88 / 193 / 224 lines | 88 / 193 / 224 lines equal |
| `duel-tools draw --check FILE --exact`, every `$ORACLE/draw/*.bin` (on 24ccaeb2; the fq fix touches no draw array) | 139 scenes | **135 exact**; battle-2001 (fxa 1.86e-9), battle-2025 (2.98e-8), cine-ic-kessa-getsuga (3.73e-9), t5-hitboxes (fxb 7.45e-9) within the tolerance; 0 allocations in all 139 |
| `page-smoke.sh` | 16/16 | 16/16 on `dist/rs-t10` (load 6.2-9.0, row 1 included) and on `dist/rs-t10b` (load 18-34, row 1 included) |
| `page-log-check.sh` | rows 1-18 | 18 PASS on `dist/rs-t10`; row 6 (duel-flow) again on `dist/rs-t10b`: PASS |
| `stills.py --twice` | byte-identical | 137 stills in 16 scenarios, byte-identical twice, min SSIM 0.9976 (`dist/rs-t10`; no look changed after) |
| `script-sweep.py --selftest`; the sweep | OK; every stable script | OK; 110 of 111 PASS, duel-ichigo-portrait written up (§10.1) |
| old key | unchanged | `sha256sum -c oracle-before.sha256`: only INDEX.json and draw/INDEX.json differ, both additions (§10.5) |

The sweep's consoles: /media/8tsp/projects/ai-cl-game-next-bevy-t10/build/script-sweep/run.0kdiqh0y (the first pass),
run.12l3z9p9 (the six on rs-t10b), the latest run.* (the three at `--jobs 1`).

### 10.9 Edits outside the lane (M5-R10)

Task 10's files are stills.py, PORTED.md and the ports of the unported host checks; also touched, each the smallest the work needed:
- duel-sim: `settings.rs` (`bind_from_code` made `pub` for control.rs), `debug/ranges.rs` (test notes, lo <= hi), `debug/scenes.rs`
  (`start_gate_2113`), `cpu/fq.rs` and `screens/mod.rs` (the fq load line, `Msg::FqLoad`), `tests/fq.rs`;
- duel-look: `hud/webhud.rs` (a test), `draw/camera.rs` (a test module), `tests/touch.rs` (a test), `tests/mesh.rs` (the scene count);
- tools/port/oracle/draw-scenes.json and docs/bevy/oracle-index.json (Task 1's lane: four scenes appended, `m5_t10` added).

### 10.10 Fix round 1 (the lead's rulings on §10's three concerns)

**1. duel-ichigo-portrait: the keyboard after a pointer outside the canvas (fixed, a44c750b).**
- Cause, measured (run.mjs evals of `document.activeElement` around the taps): before the taps the canvas holds the focus and takes the
  J keydown; a tap at CSS (350, 400), below the 640x360 viewport, moves the focus to the body, and every later keydown targets the body.
  winit's web keyboard listeners sit on the canvas (winit 0.30.13 web_sys/canvas.rs `keydown` / `keyup` / `blur` / `focus`); SDL's
  emscripten keyboard listens on the window, so the frozen page plays on.
- Fix (rs/duel-app/web/index.html): a window capture listener for the canvas `blur` while `document.hasFocus()`: it never reaches winit
  (so no `WindowFocused(false)`, which the page reads as FOCUS_LOST: keys released, a battle's pause) and the canvas takes the focus back
  (`focus({ preventScroll: true })`). A blur with the document's own focus gone (a tab switch, another window) passes: the real
  FOCUS_LOST, as SDL's.
- Pinned: page-smoke row 17 (an idle fight, two taps at (350, 400), J at 3.5 s: a `P1 move` line, the canvas still focused). FAIL on
  `dist/rs-t10b` (no P1 move, focus on the body), PASS with the fix. duel-ichigo-portrait itself: PASS in the full sweep on `dist/rs-t10d` (tick 3600), and in the sweep pool's composition FAIL on the old page, PASS on the final one.

**2. duel-gate: GATE-UPDATE's LOG-MSG rows ported (e15220f1).**
- gate.rs: the gate row and the evo line (gate.lisp 147-152), CUP-ACC-LINE, ICHIGO-ACC-LINE, HISAGI-ACC-LINE (in that order, after the
  row) and the per-pairing summary; `*blow-aways*` (`Match.blow_aways`, combat.rs's blow-away site, a sim-state.lisp root so in the
  snapshot), `*pacing*` / PACE (`gate::pace`, its 38 sites in ichigo/ and hisagi/, IC-KEY's parts as `PaceKey`), `*cup-acc*` /
  CUP-ACC-STEP (HASH-LOG's place in `flow::sim_step`). `*pacing*` and `*cup-acc*` are no snapshot roots in the Lisp and a rollout writes
  neither (WITH-ROLLOUT binds `*pacing-log*` NIL, SIM-STEP-LEAN runs no HASH-LOG): they live in `Match.pacing` (`PacingCell`, a shared
  pointer as `practice::Shared`), each side's keys reserved once (256), so a gate's step allocates nothing (the cvc traces run with
  `*pacing-log*` on: `live_allocs` still 0). The rows are formatted once a match at GATE-UPDATE (between frames) into the cell and
  logged through the look queue as `Msg::GateLine(i)`, in order with START-MATCH's seed line; the page prints the cell's line in the
  message's place.
- Proof (exact): `rs/duel-sim/tests/gate.rs` against `tests/fixtures/gate-rows-2113.txt`, the frozen native image's rows
  (tools/simgate/run.lisp on build/simgate/duel.fas with musl's libm, commands 31102 2113: 2 seeds of the ten live pairings, 20
  matches, both CPUs thinking): the same commands through `flow::frame_headless`, **80 rows equal** (20 gate rows, 20 evo lines, 10 cups
  lines, 10 ichigo lines, 10 hisagi lines; the summary's ten lines with their `~,0f` lengths). On the page (`dist/rs-t10d`, duel-gate's
  own script, wall clock): the msg and debug streams prefix-equal to both frozen runs (599 LOG-MSG lines, 66 gate rows with their evo / cups / ichigo lines, before the wall-clock run ended at load ~250; build/t10-gate-page.txt).
- No DIVERGENCES row is needed: the rows are the Lisp's. gate.rs's and the kits' "not ported" notes are gone.

**3. The four Yamamoto phone scripts' early end in a pool (time-boxed: written up, open).**
- What an affected run looks like (§10.1's consoles): every line equal up to the script's last step, then one or two `perf:` lines
  (the page prints one every 2 s of page time) and the run's end with exit 0, its game thousands of ticks short (s4-phone: ends at tick
  2589 of 7200, 13 min of wall time where a passing run takes 21-34 min). run.mjs ends only by its main path here (`waitUntil(secs)`
  returned: no TIMEOUT line, no signal, no `engine fatal`), so the page's virtual clock reached `--secs` while the game ran no frames:
  rAF callbacks moving the clock (index.html's own per-frame tick, the pads and the frame counter, is a rAF user too) with no Bevy update
  behind them.
- What I measured, with a diagnostic copy of run.mjs (scratch: prints, when the final hold is reached, the page's `_raf_frames()` against
  `_frames_done()`, and the CDP socket's and Chrome's ends):
  - 6 s4-phone runs at once (load ~30): all 12 hash lines (to tick 7200), raf 7799 vs 7790-7792 game frames, ~1305 s each;
  - 12 at once, 6 on the page before the focus fix and 6 after (load ~155): all 12 pass, raf 7799 vs 7789-7791, ~2050 s each;
  - the sweep's second pool itself (s1 / j1 / s3 / s4-phone, ichigo-portrait, flow), once on the page before the fix and once on the
    final page, side by side (load ~250): all four phone scripts PASS on both pages (raf 17999 / 8999 / 8999 / 7799 against game frames 17990-17991 / 8988-8990 / 8989-8992 / 7790-7791), and duel-ichigo-portrait FAILS on the old page (J missed) and PASSES on the final one (the focus fix, confirmed under that load).
- It reproduces only inside script-sweep.py's own pools: 4 of 4 and 3 of 4 on the pages before the focus fix, and 1 of 4 (s1-phone,
  at tick 6000, the same signature) in the final sweep on `dist/rs-t10d`, so the focus fix is not its cure; in my own pools (26 runs
  of these scripts, 6 to 12 pages at once, load 30-260, through the same run.mjs logic plus the diagnostics) and one at a time it never
  fails. In the affected runs the `perf:` lines stop with the ticks: page.rs prints one every 2 s of page time from a Bevy `Update`
  system, so Bevy's updates themselves stopped while run.mjs's clock (index.html's rAF tick also moves it) ran on to `--secs`. Leads,
  not checked: winit 0.30's web runner sends `Occluded` from the page's visibility and its IntersectionObserver (event_loop/runner.rs
  380-404), and whether Bevy's winit loop then stops updating a window it believes occluded under the phone's emulation in a loaded pool
  is open (page-smoke row 14 proves a canvas scrolled away keeps the match running on the desktop size); or the browser's rAF delivery
  to winit's own callback stalling while index.html's keeps running. Why these four: they have the longest idle tails of the phone scripts (no step after the
  last for 68 / 66 / 77 / 193 s of page time; s2-phone's 64 s and k3-phone's 52 s come next and passed), and their desktop twins, with
  the same tails at 640x360, never failed: a phone page's clock that runs without game frames shows where nothing more is sent. The cause
  of the missing game frames is not found. For the lead: an open item. A cheap guard for the sweep: compare
  `Module._raf_frames()` with `Module._frames_done()` at the end of a fixed-dt run and fail the run, not the script, on a gap.

**Fix round 1's gates** (sim gates on e15220f1's release binaries; page gates on `dist/rs-t10d`, built from e15220f1; host load
130-260 for most of them, from this round's own pages):

| gate | result |
|---|---|
| `ORACLE=… cargo test --release --workspace --no-fail-fast` | 539 passed, 0 failed, 3 ignored (+1: `tests/gate.rs`) |
| clippy `-D warnings`: native, wasm32, the features | 0 / 0 / 0 |
| replay-gate plain / `--snap` / `--wasm` | 83 / 83 / 83 OK |
| `--live` / `--live --snap` / `--wasm --live` | 99 / 99 / 99 OK |
| cvc | 88 / 193 / 224 lines equal |
| draw `--check --exact`, 139 scenes | 135 exact + the 4 within the tolerance (battle-2001, battle-2025, cine-ic-kessa-getsuga, t5-hitboxes); 0 allocations |
| `script-sweep.py dist/rs-t10d --jobs 8` | **110 PASS, 1 FAIL, 4 SKIP**: the FAIL is duel-yama-s1-phone's early end (item 3), which PASSES alone (`--only … --jobs 1`, tick 17400); duel-ichigo-portrait and duel-flow PASS |
| `page-log-check.sh dist/rs-t10d` | rows 1-18 PASS |
| `page-smoke.sh dist/rs-t10d` | **17/17** (row 17 new; row 1 included, load 9-14) |
| `stills.py --twice --rust dist/rs-t10d` | 137 stills byte-identical twice, min SSIM 0.9976 |

### 10.11 Fix round 2 (the review's I1, M1-M6)

- **I1:** page-smoke row 8 stubs `document.hasFocus` false before its canvas blur (run.mjs's focus emulation keeps it true, and the
  round-1 guard swallowed the blur, so the row passed whatever winit's unfocused mode did). New row 18 pins the guard's other half: a
  human fight (2501), the stub and a canvas blur: FOCUS_LOST, the battle's pause, the tick holds (59 -> 59). With the guard's
  `!document.hasFocus()` dropped (a scratch copy of the dist) row 18 FAILS (89 -> 269).
- **M2:** gate.lisp prints each row by LOG-MSG as GATE-UPDATE runs, so a debug command's GATE-UPDATE (START-GATE, START-PAIR-GATE) and
  the frame's own both print, in that order. The rows buffer was cleared per `gate_update` call, so the frame's call could overwrite a
  command's rows (their `GateLine(i)` then printed another text); it is now cleared once a frame, at the top of `flow::frame` before the
  commands.
- **M3:** `Msg::text(&Match)` resolves `GateLine`; the page, `duel-tools draw --log` and the tests' collectors print through it
  (`Display` keeps a placeholder that names it).
- **M4:** `gate_results`' doc; `CUPS_RESET` one const. **M5:** debug-ranges-test 28-29 deferred (no add path): 2,078 ported.
  **M6:** `fq_table` folded into `fq_table_load` (one entry, which logs). **M1:** §10.10's fixture counts.
- Gates (dist/rs-t10f, built from 07d15a0b; b9caa2e0 changes a test import only): tests 539 passed, 0 failed, 3 ignored; clippy 0 (native, wasm32, features); replay
  83 / 83 / 83 OK (plain, `--snap`, `--wasm`), 99 / 99 / 99 OK (`--live`, `--live --snap`, `--wasm --live`); cvc 88 / 193 / 224; draw 135 of
  139 exact + the 4 within the tolerance, 0 allocations; page-smoke 18/18 (row 1 included, load 4-11); page-log-check rows 1-18; full sweep
  108 PASS, 3 FAIL, 4 SKIP: the FAILs are s1 / j1 / s3-phone's early end in the pool (item 3 of §10.10), each PASS alone (`--only …
  --jobs 1`, ticks 17400 / 8400 / 8400); duel-gate on the page: its msg stream equal to the frozen run2's whole (1,287 LOG-MSG lines, 138
  gate rows) and prefix-equal to run1's.

## 11. Closing M5 (Task 11, 2026-12-02)

On bevy-m5-t11, cut from bevy-m5 at 2a1d168a (Tasks 1-10 merged). Code: the close's minors only (44ce1d81: `Dummy` beside control.lisp's
rules, GATE-UPDATE's halt applying the frame's queued calls, the waiting-level alloc test, comments); the rest is docs (this section,
§2 / §3 / §4.1 / §8's stale lines, BEVY_PORT §7, DIVERGENCES §1 / §2, docs/README.md).

**Result.** M5's automated gates pass (§11.4); the milestone's other half, the user's playtest v8 and phone check (§11.6, BEVY_PORT §7's
M5 gate), is the lead's to close. PRACTICE plays on the page whole (the dummy, its options, the pause's rows, RESET POSITION, a K.O.'s reset), with
its options outside the snapshot as the Lisp's (M5-R3, a §1 row); the masher plays (81030-81033); every claimed debug range has its Lisp
behaviour through the registry as data (75 sim rows + 15 look rows = the 90 extracted, M5-R1 / R2, the consing probes the lead's
exception); the frozen pages' 111 stable script logs are key artifacts and the Rust page matches them (M5-R5, the sweep); the
render-scale ladder runs on r_timing's own signal (M5-R7); the game's own frame cost was measured first and is under 1 % of the
SwiftShader frame (M5-R8); the `unported!` scaffolding is gone, each Lisp error a halt with the frozen page's fatal overlay (M5-R4). The
art and VFX viewers are not ported (M5-R6: an M6 item). The open item is the Yamamoto phone scripts' early end inside script-sweep's
pools (each passes alone: DIVERGENCES §2, carried to M6).

### 11.1 The numbers (BEVY_PORT §6.4; M4B_NOTES §11.1's table, M4b's column kept)

Measured on the final tree's binaries (duel-tools from 44ce1d81; the release dist `dist/rs-m5-release` from 44ce1d81), one session,
2026-12-02 05:30-05:47, the machine quiet (load average 1.3-3.1 for the sim, 5-12 for the page rows). The frozen Lisp's steps/s are
M4B_NOTES §11.1's (the frozen build does not change; not rerun this session), so each × ratio spans two sessions; the head / base ratios
are one session's. M4b's binary is duel-tools built
from 6c8cefc9 (`main`, M4b's final code) in its own target dir, run alternately with the head, both pinned to one core (`taskset -c 5`),
three rounds of `--live --bench` (each the median of 11 runs; the table gives the median round).

| measure | frozen Lisp | Rust release, M5's final tree | M4b's close (M4B_NOTES §11.1) |
|---|---|---|---|
| native sim with both CPUs on, steps/s, cvc-kk-s1 / cvc-ki-s1 / cvc-ii-s1 | 144,144 / 119,400 / 75,380 | 913,955 / 794,770 / 554,716 (**6.34 / 6.66 / 7.36×**); M4b's binary in the same session 922,553 / 823,157 / 565,499: head / base **0.991 / 0.966 / 0.981** | 925,366 / 822,188 / 565,101 (6.42 / 6.89 / 7.50×) |
| native sim, Hisagi's pairings, cvc-hk-s1 / cvc-hi-s1 / cvc-hh-s1 | 144,746 / 97,789 / 54,396 | 839,351 / 697,833 / 498,584 (**5.80 / 7.14 / 9.17×**); M4b's binary 874,069 / 729,546 / 511,597: head / base **0.960 / 0.957 / 0.975** | 874,656 / 730,363 / 515,016 (6.04 / 7.47 / 9.47×) |
| native sim, Yamamoto's pairings, cvc-yk-s1 / cvc-yi-s1 / cvc-yy-s1 | 88,969 / 80,703 / 79,220 | 809,887 / 695,973 / 719,220 (**9.10 / 8.62 / 9.08×**; the gate is 3×); M4b's binary 795,696 / 693,137 / 709,051: head / base **1.018 / 1.004 / 1.014**; CPU rollouts a second 17,000-17,600 / 17,300 / 17,200 against the Lisp's 1,932 / 2,008 / 1,891 | 796,771 / 691,173 / 709,082 (8.96 / 8.56 / 8.95×) |
| native sim, the masher (M5), masher-p1 / masher-p1-yk | (not run: the 3× gate is measured on the cvc rows) | 1,201,978 / 1,026,295 (masher-p1-yk's NORMAL Kenpachi: 14,800 rollouts a second) | (none) |
| PRACTICE's step | (none) | not a steps/s figure: `--bench` takes cmds traces only, and the practice traces are pause / script traces with a human P1 injected. Its allocations are below (0) | (none) |
| wasm32 sim (node, `replay-wasm.mjs --live --bench`), steps/s, KK / KI / II / HK / HI / HH / YK / YI / YY | (none) | 569,255 / 508,148 / 358,006 / 550,858 / 454,049 / 329,136 / 504,335 / 418,655 / 448,165 (one process each, the median of 11 runs, pinned, load 3.1; against M4b's table −4.3 / −3.0 / −0.9 / −4.8 / −1.3 / −2.3 / +2.8 / +2.4 / +2.2 %: native's pattern, below) | 594,929 / 523,767 / 361,355 / 578,466 / 460,253 / 337,019 / 490,770 / 408,856 / 438,506 |
| headless frame time, SwiftShader 1280x720, wall clock (`perf:` windows of 2 s, the first left out; debug at 1.0 s, 26 s) | `stats:` fps, not comparable (M3A_NOTES §11) | a Yamamoto fight (2028, YK seed 28) 40.8-60.9 ms (16.4-24.5 fps); 2005 41.9-52.3 ms (19.1-23.9 fps); load 9-12; render-scale 1.00, pixel-lights 8 throughout (the desktop: the ladder is off without a coarse pointer); draws 103-128 / 121-162, tris 16,532-18,500 / 17,940-18,972 (the `perf:` line's real fields since Task 7) | 2028 40.8-59.8 ms, 2005 39.7-51.4 ms |
| startup: the `startup:` line, s after navigation (640x360, wall clock, 3 runs each, interleaved, load 5-9) | 2.70, 2.95, 2.89 | 2.71, 2.53, 2.63 | frozen 2.96-3.27, Rust 2.62-2.72 |
| startup to the first battle frame (Enter every 0.25 s from 0.5 s, `duel -> BATTLE`) | 4.52, 4.76, 4.51 | 4.51, 4.25, 4.52 | frozen 4.52-5.02, Rust 4.52-4.78 |
| startup heap / peak heap (the wasm memory) | 128.0 MB peak | startup 112.6-112.8 MB (the three startup runs); 113.2 MB through each 26 s fight above (the gate 116.6 MB, M4b-R2) | 111.6-113.1 MB |
| `index.wasm` / `index.gzip.wasm` | 11,899,490 / 3,761,550 B | 40,563,457 / 10,827,336 B (under the Artifact's 15 MB) | 40,369,902 / 10,755,398 B |
| allocations a step and a frame | (Lisp conses) | 0: `draw --check` in all 139 scenes (§11.4); the battle steps with both CPUs on (`live_allocs*`), PRACTICE's step against GUARD ALL and the DUMMY CPU and with a DRIVE level waiting (`practice_step_allocates_nothing`: 0 / 0 / 0, the waiting pass with one rollout while it waits), the rollouts after a respawn (`respawn_rollouts_allocate_nothing`), the masher (`masher_step_allocates_nothing`), the page loop's frames (duel-app tests/alloc.rs, the 14 pause rows included), in `cargo test` | 0 |

- **Task 10 costs 3-6 % on the K / I / H pairings natively** (bisected: 5c41bac8 → head; the pacing port is the likely part, not profiled). A third binary, bevy-m5 before Task 10 (5c41bac8), alternated
  with the head and M4b's over KK / KI / HK / HI / HH (two rounds, load 1.3, build/bench-t9.log): before Task 10 1.0-2.4 % *faster* than
  M4b's (946,234 / 833,039 / 889,593 / 747,605 / 523,040), the head 3.3-6.4 % below it. Task 10 ported GATE-UPDATE's rows with their
  inputs, the likely cost: `*pacing*`'s PACE at 38 sites and CUP-ACC-STEP at HASH-LOG's place, which run every step of a cvc match (START-CVC turns
  `*pacing-log*` on). The frozen Lisp's numbers include the same work, so the ratios stand; Yamamoto's pairings, where the rollouts
  dominate, are unchanged. Not profiled further: the 3× gate holds on all nine rows, the least HK at 5.80×.
- **wasm32** follows the same pattern against M4b's table (one session apart, so within ±3 % of session spread as well); the 2-4 % gap
  between wasm32 and native that M4a found stays unexplained (§8.2): carried to M6.
- **The page** is where M4b left it: startup within the grain (the Rust `startup:` line 0.1-0.4 s earlier), the battle frame at the
  same 0.25 s beat, the frame time on SwiftShader the same within the window spread (§8.1 split it: under 1 % is the game's code).
- **The wasm** grew 0.19 MB (gzip 0.07 MB) since M4b: PRACTICE, the masher, the debug handlers, the gate rows. The startup heap grew
  0.1 MB.

### 11.2 Coverage (Step 2; M4B_NOTES §11.2's method)

duel-tools built with `-C instrument-coverage` in its own target dir (from 44ce1d81, deleted after), run over the 99 live rows
(replay-gate.sh `--live`'s set and flags: `--inject-side 0` on the vs and practice rows) once plainly and once with `--snap 40`, the 83
brainless rows and the 139 draw scenes (`draw --check`, the four known tolerance scenes without `--exact`): **all 420 runs exit 0**;
merged with `llvm-profdata`, read from `llvm-cov export`. A function is named by the `fn` on the line its first region starts (a closure
by its enclosing `fn` or, in a table, by its row). The page scripts (the sweep, page-log-check, page-smoke) run the wasm in Chrome and
are outside this count, so a debug command only a script sends shows as unreached here.

**M5's new code** (the files M5 added or grew most), reached / functions:

| file | reached | never reached, and what else runs it |
|---|---|---|
| duel-sim `practice.rs` | 32 / 34 | `brainless` (the page's P2-without-a-brain halt, `NO_BRAIN`: tests/practice.rs `debug_scene_on_the_title`, duel-app `halt_surfaces_on_page`); `Display for PMsg` (the practice lines' text: the page and `draw --log` print them; the native runs log none) |
| duel-sim `control.rs` | 17 / 19 | `Dummy::key` (the label lookup by key: `option_labels`); `konpaku_at_stake` (control.lisp KONPAKU-AT-STAKE, a pure helper no sim path calls; ported with its Lisp checks in tests/practice.rs) |
| duel-sim `cpu/masher.rs` | 12 / 12 | — |
| duel-sim `debug/ranges.rs` | 24 / 39 | 14 table rows no keyed native run sends: 2125-2199 START-GATE (`start_gate_pairings`), 2200-2299 FORCE-CINE (the page scripts' cinematics), 2300-2399 FORCE-SPECIAL (`force_special_scenes`), 2320 PROBE-MASH, 2321 FORCE-BURST, 2400 `*god*`, 2610-2612, 2823-2826, 23000 (scenes.rs's tests), 2507 left-handed (duel-look `debug_looks`), 2600-2699 and 22000 the knob rows (one-line writes; the registry test resolves them); and `find` (`dispatch` calls `find_row` directly; `find` is the registry test `narrowest_range_wins`' entry) |
| duel-sim `debug/scenes.rs` | 12 / 24 | the scene builders of the rows above, `halt` (below) and `Default` |
| duel-sim `debug/mod.rs` | 28 / 30 | `force_cmd`, `set_kit_x` (`ichigo_test_actions`, the kit-factor commands' tests) |
| duel-sim `gate.rs` | 18 / 20 | `PacingCell::line` and its `Default` (the page's printer of `Msg::GateLine`; `tests/gate.rs` reads the rows: 80 equal to the frozen native gate) |
| duel-sim `ichigo/debug.rs` / `ken/debug.rs` / `hisagi/debug.rs` / `yama/debug.rs` | 7 / 12, 3 / 5, 6 / 13, 4 / 5 | the kits' debug commands no native run sends (Ichigo's A/B gate, poses and preview scenes; Kenpachi's 11000+ and Bankai test; Hisagi's route switch, steal and J1-cancel scenes; one Yamamoto closure): their kits' tests (`tests/hisagi.rs`, `tests/yamamoto.rs` `debug_scenes_match_the_key`, `ichigo_test_actions`) and the page scripts |
| duel-look `draw/debug.rs` / `cine/ichigo.rs` / `hud/cards.rs` / `draw/consing.rs` | 6 / 9, 34 / 37, 6 / 6, 0 / 2 | Kenpachi's and Ichigo's probe lines (`debug_looks`), Ichigo's flame preview scenes (debug 86xxx previews), the consing no-ops (DIVERGENCES §2: the lead's exception) |
| duel-sim `flow.rs` | 33 / 39 | `NoInput`'s trait defaults and the page's `stamp_ns` (duel-app) |

**Every `Match.halt` site** (M5-R4 a and Task 9's step halt). No keyed run halts: a halt is a DIVERGED row in replay-gate.sh, and all
420 runs above exit 0 (the draw scenes' commands included). So no site is reached by a keyed scene, as M5-R4 expected; each is reached by
a host test or by none:

| site | reached by |
|---|---|
| `debug::scenes::halt` / `sides` (2393, 2516, 2820-2822, 2823-2826, 2827-2828, 2830, 74900-74909, 84010 / 84011, 86120 without fighters; 2314 without P2) | `debug_2393_places_or_refuses` (2393 without fighters); the others share `sides`, untested one by one |
| 2311 / 2510-2512 / 84000-84099 without P1 | none (the title has its pair; only a match-less `Match::new` lacks P1) |
| 2833 without P2's brain; 2809-2815 / 2832 `NO_BRAIN` | `debug_scene_on_the_title` (both ways), duel-app `halt_surfaces_on_page` (2809 on the title: the page's fatal overlay) |
| ICHIGO-TEST past its rows | `ichigo_test_actions` (74011) |
| YAMA-DEBUG's segment out of form | none (every key scene sends its segment in form: `debug_scenes_match_the_key`) |
| GATE-UPDATE's retired pairing; START-PAIR-GATE past the roster | `start_gate_pairings` (2129, 2143: the halting frame's gate rows applied, 44ce1d81); the roster case none |
| DUMMY-CANCEL-PRESS's NIL start, inside a step (`NIL_START`) | `nil_start_halts_the_step` (the step unwinds; a frame's later steps never run) |
| a rollout's halt copied onto the live match (`rollout_end`, MC-FULL-STEP / STRAT-FULL-STEP) | none reaches it with a real error (no Lisp error is known in a rollout but the NIL start, which needs the PRACTICE dummy's press inside a rollout); `replay --snap`'s path is the same code |

### 11.3 The carries, checked off (Step 3)

Checked against the code at 44ce1d81 (grep), not copied from the ledger.

**M4B_NOTES §11.3's "Carried to M5" list:**

| carry | outcome |
|---|---|
| PRACTICE and 83811-83814 | done: Task 2 (practice.lisp whole, control.lisp's dummy rules, flow's three sites), Task 6 (MODE's PRACTICE, the pause's rows, page-log-check rows 17-18), the eight practice traces live (replay-gate `--live`) |
| the `unported!` macro, `Match.unported`, the guards, the hook table's `stub` column | done: Task 9 (no `unported!` macro, `.unported` field or guard left in `rs/`; the word survives only in history notes: six doc comments and script headers saying what was there "until M5") |
| the masher | done: Task 3 (masher.lisp 19 / 19, the four masher traces brainless and live) |
| the 14 `unported!` sites on Lisp paths no frozen scene reaches | done: Task 9 (each a halt, a port or a load-checked `unreachable!`: M5_NOTES §9.2, DIVERGENCES §2) |
| `*auto-render-scale*` | done: Task 7 (§7.1; DIVERGENCES §2's row closed) |
| a real GPU failure's overlay | written up (§7.4): headless Chrome cannot lose a device; **the user's phone check** (§11.6) |
| the portrait band past DPR 1 | written up (§7.4): mobile-probe DPR 3 fails under headless emulation, the surface's size; a DIVERGENCES §2 row; **the user's phone check** |
| the pads' frame of lag and index >= 4 | done: Task 7 (no lag, page-smoke row 16); index 4 carried to M6, a DIVERGENCES §2 row (a fifth pad after a lower one is unplugged: index.html and `Pads::pump` would both change) |
| a key released and pressed in one update | done: Task 7 (§7.2, `release_then_press_in_one_update_ends_down`) |
| the stamp buffer past 64 | done: Task 7 (§7.3; DIVERGENCES §2's stamps row says so) |
| `HwRef::Perfect` | done: Task 7 (§7.3; the row closed) |
| FORCE-CMD's default button | done: already closed (Task 4, §4.5) |
| the `musl_powf` inline | done: Task 8 (§8.3) |
| a scrolled-out canvas whose tab is then hidden | written up (§7.4; page-smoke rows 14-15); **the user's phone check** |
| M1_NOTES §10's tidiness list, the M3a / M3b / M4a minors, art.rs's three doc comments' line ranges | below |

**M5's own deferred minors (Tasks 1-10):**

| minor | outcome |
|---|---|
| Task 2: stale "pending Task 1" in §2 | done (44ce1d81): the two sentences give Task 1's results; §2's `unported!` and brainless-P2 paragraphs point at §9.4 |
| Task 2: control.rs <-> practice.rs mutual import | done (44ce1d81): `Dummy` moved into control.rs beside the dummy rules that read it (control.lisp's DUMMY-GUARD-LEFT takes the keyword); practice.rs re-exports it, so every `practice::Dummy` user is unchanged and control.rs imports nothing of practice |
| Task 3: masher.lisp line citations off by 2 after line 15 | done (44ce1d81): tests/masher.rs, PORTED.md and §3 cite 24, 26, 30-32 and 34-36, 38 |
| Task 3: the masher reads tuning.json's tables per step, not `Knobs` | **carried to M6**: it allocates nothing (`masher_step_allocates_nothing`) and costs a few map lookups per event; moving four tables into `Knobs` touches the sim's knob loader at the close for polish, not parity. M6 rewrites the tools around `rs/` and can take it with the knob-name link (M1 §10) |
| Task 3: "a derived form's move [is] its own" | done (44ce1d81): "one id per EQ move object" in `McRecs`' doc and DIVERGENCES §1's row |
| Task 4: stale §4.1 ("two pending rows") | done (this close): §4.1 says the lists are gone (75 sim rows + 15 look rows = the extracted 90) |
| Task 4: DIVERGENCES §2's unported-sites row ("gate command on a retired slot") rewritten to the halt behaviour | done by Task 9 (cc3c9919 replaced the row; the retired slot's halt is §4.3 and the new halt-texts row); the close lists it in §2's "Closed in M5" line |
| Task 6: the waiting level's rollout count in the alloc test | done (44ce1d81): the pass counts rollouts in steps that began with the level waiting and asserts one or more: counted pass (0 allocations, 57 waiting steps, 32 rollouts, **1 while waiting**: the one that sets the latch, M5-R3's leak), warm-up (0, 527, 48, 13). The bar is met by one rollout, as the leak ends the wait at the first awakening rollout |
| Task 6: row 18's hash floor | done (44ce1d81): a comment in page-log-check.sh (the frozen count is floor and ceiling; the cut files' diff still fails a missed or extra line) |
| Task 6: webhud's `.min(20)` | done (44ce1d81): a comment (the Lisp's `below 20`, PAUSE_MAX 15 never reaches it) |
| Task 7: DIVERGENCES rows from §7.5 | done (this close): `*auto-render-scale*` and `HwRef::Perfect` closed, the stamps row and the pads row (index 4) extended, the ladder's catch-up a new §2 row; the DPR 3 surface a new §2 row |
| Task 8: §8.6 "behind a feature" | done (this close): "inert without its feature" with the always-compiled parts named |
| Task 8: RESTART's base count | done (this close): §8.4 says it was never measured |
| Task 8: the phone's ~9 % | done (this close): §8.1 |
| Task 8: DRAW_TIME stops the run at the last window | done (44ce1d81): frame_time.rs's header |
| Task 8: wasm32's 2-4 % against native | **carried to M6**, unexplained: §8.2's one experiment ruled out the hook calls; the 3x gate is native's and holds (§11.1). M6's performance work keeps the feature-gated probes for it |
| Task 9 Minor 2: Task 4's descriptive halt texts | done (this close): a DIVERGENCES §2 row lists every text against ECL's |
| Task 9 Minor 4: GATE-UPDATE's halt skipped `look.frame` | **fixed** (44ce1d81), not a row: since Task 10 the gate rows are logged through the look queue (`Msg::GateLine`), so the finished match's rows queued before START-CVC's error were dropped on the halting frame, where the Lisp's LOG-MSG printed them before the error. `flow::frame` now applies the queued calls on that halt as on the other two. `start_gate_pairings` (2143: HY, HK, then HR halts) asserts the halting frame's 3 gate rows (the HK match's row and its evo / cups lines) applied and none left queued: (0, 3) left queued before the fix, (3, 0) after |
| Task 10: the phone early-end open item | **carried to M6**: a DIVERGENCES §2 "open" row with the evidence and the suggested guard (`_raf_frames()` against `_frames_done()` at a fixed-dt run's end, failing the run, not the script) |

**M1_NOTES §10's tidiness list** (checked in the code):

| item | outcome |
|---|---|
| `ken/mod.rs:80` `panic!` -> `unreachable!` | done (no `panic!` in ken/mod.rs) |
| M4a Task 2's cine.rs `_ =>` panic for a forgotten generic arm | done (no `_ => panic` / `_ => unreachable` arm in cine.rs) |
| the perf: line's constant pixel-lights / draws / tris (M3a's final review) | done: Task 7 (real values, §7.1) |
| `rules.rs` generic over `combat::Queue` (Queue still in combat.rs:39); `Str`'s PRIN1 escapes; the hazard owner's NIL arm; `Store::insert` without an alive check; `bits_line` / `hash64` allocating (hashline.rs:392, outside the step); `f_min` / `f_max` ±0 vectors; the test-vector file's header, parser place and missing rows; the knob list's compile-time link; no `tests/systems.rs`; `stun_weight(&str)` (rules.rs:780); the replayer's B-before-H order, turbo stop and injector seat; duel-tools main.rs's `#[allow(dead_code)]` (line 22); the machine-specific oracle fallback; `replay-gate.sh` on bash < 4.4; the port-computed expectations of two tests; hazards.rs's double state write; `nth_as`'s `expect` (DIVERGENCES §2); the oracle pin's commit field; simlib's shared `.tmp` | **carried to M6**, all still true: none changes a result or a gate (each is a name, a place or a test's form), and M6's switch-over rewrites the tools, gates and docs around `rs/` (BEVY_PORT §7), the natural place for them |
| M3a's final review: `SlowDraw.now` never cleared (draw/slow.rs:16); scene.rs:19's CSS pixels | **carried to M6**: still true, looks-only, no stills change |
| the ledger's M3a minors (86110's hold frame, `anim_crossfade_blends`, the Nomi body / Oni's glows, `LookQueue::push`, draw's INDEX unwraps, `Kind::of_hit`, AURA-CAP-UPDATE and `*no-draw*`, `kit.face`, SLOW-DRAW's prose proofs, `hint_on`) and gen.py's remaining ones (INDEX `-dirty`, the settings line, `f[10]`) | **carried to M6**: untouched by M5's lanes; the oracle tools retire with the key at M6 |
| M3b's deferred minors (Tasks 3-9b, the RNG chase: M3B_NOTES §11), stills.py without a logic test, the idle scenes' shared hashes, page code 1's paths, the match-end vpad read | **carried to M6**: untouched by M5's lanes (Task 10 changed stills.py's scenarios only) |
| M4a's own (Task 3's 83007 test driving `move_commands`; Task 5's `mc_defer_p` recomputing BEST (mcts.rs:222); Task 6's two `LookTable`s; Task 1's touch-*-h frames on disk; Task 8's per-frame JSON tuning lookups; Task 9's dealloc in `adopt`'s swap branch; Task 10's process-global latch static; Task 11's three cosmetic minors) | **carried to M6**: still true, none a result |
| art.rs's three doc comments quoting stale art.lisp line ranges (M4b) | **carried to M6**: PORTED.md gives the frozen file's lines |

### 11.4 The gates (Step 4; the final tree 44ce1d81, release dist `dist/rs-m5-release`)

Every row run on this tree in this session by one script (`build/gates.sh m5c dist/rs-m5-release`, a copy of the lead's with its log
directory moved and the dist built once beforehand; logs `build/gates/m5c-*.log` in the worktree). The CPU rows ran at load 1-20, the
page rows at 15-100 (other work on the machine from about 06:50). Every key check runs with `Match.rulings` at its default (off: the
frozen Lisp); the page plays `Rulings::ALL`, and page-log-check's and the sweep's Rust side run `?lisp` (off).

**Rerun after the final review's fix pass (§11.7, 2ae84b43; `build/gates-fix.sh fix dist/rs-m5-release`, logs `build/gates/fix-*.log`):** the
tests (541 passed, 0 failed, 3 ignored: the two new tests), clippy 0 / 0 / 0, replay 83 / 83 / 83 and 99 / 99 / 99, cvc 88 / 193 / 224,
draw 135 of 139 exact + the same 4 within the tolerance with 0 allocations, the release dist rebuilt (§11.5), page-smoke 18/18 and
page-log-check rows 1-18 on it. The sweep, the stills, mobile-probe and PORTED were not rerun: the fixes touch the console's lines
only (no sim state of a keyed run, no pixel), and the rows below give their results on 44ce1d81's build.

| gate | expected (task-11-carries.md) | result |
|---|---|---|
| `ORACLE=… cargo test --workspace --release --no-fail-fast` | 539 passed, 0 failed, 3 ignored | **539 passed, 0 failed, 3 ignored** (m5c-test.log; the close changed two tests and added none); **541 / 0 / 3** after §11.7 (fix-test.log) |
| `cargo clippy -D warnings`: `--workspace --all-targets --release`; the workspace on wasm32; `--all-targets` with `duel-look/frame-timing,duel-tools/frame-timing,duel-app/pass-probe` | 0 / 0 / 0 | **0 / 0 / 0** (m5c-clippy.log) |
| `#![forbid(unsafe_code)]` in duel-sim / duel-look / duel-data | present, builds | present (each lib.rs), builds |
| `tools/port/replay-gate.sh` / `--snap` / `--wasm` | 83 OK | **83 / 83 / 83 OK** (m5c-replay.log) |
| `--live` / `--live --snap` / `--wasm --live` | 99 OK | **99 / 99 / 99 OK** |
| `duel-tools cvc --check` cvc-tag / `--pairs kh,hk,hi,ih,hh` cvc-tag-h / `--pairs yk,ky,yi,iy,yh,hy,yy` cvc-tag-y | 88 / 193 / 224 lines | **88 / 193 / 224 lines equal** (m5c-cvc.log) |
| `duel-tools draw --check --exact`, every scene | 135 exact + 4 within the tolerance; 0 allocations | **139 scenes: 135 `--exact`**; battle-2001 fxa 1.94e-7, battle-2025 fxa 1.64e-7, cine-ic-kessa-getsuga fxa 2.05e-7, t5-hitboxes fxb 1.81e-7 within the tolerance (the full runs without `--exact`, m5c-drawtol.log; the `--exact` runs stop at the first frame over 0: 1.86e-9 for battle-2001); sound bit for bit and `allocs 0` / `draw_frame allocs 0` in all 139 (m5c-draw.log) |
| `tools/port/page-smoke.sh` | 18/18 (heap gate 116.6 MB) | **18/18**, row 1 (the 8 s wall clock) included (m5c-smoke.log) |
| `tools/port/page-log-check.sh` | rows 1-18 PASS | **rows 1-18 PASS** (m5c-plc.log) |
| `tools/port/script-sweep.py --jobs 8` | 111 stable PASS but the known phone early ends | **108 PASS, 3 FAIL, 4 SKIP of 115** (m5c-sweep.log, load 70-100): the SKIPs are the four unstable scripts (no key, §10.2); the FAILs are duel-yama-s1 / j1 / s3-phone's early end inside the pool (hash lines end at tick 6000 / 4302 / 4200 of 17400 / 8400 / 8400: §10.10 item 3), each **PASS alone** (`--only duel-yama-s1-phone duel-yama-j1-phone duel-yama-s3-phone --jobs 1`: ticks 17400 / 8400 / 8400, m5c-sweep-alone.log, load 13-70): **111 of 111 stable scripts pass**, the pool's early end the open item (DIVERGENCES §2, M6) |
| `stills.py --rust dist/rs-m5-release --twice --jobs 4` | 137 byte-identical twice, none under 0.98 | **137 stills in 16 scenarios, every Rust still byte-identical over the two renders; none under 0.98**, minimum SSIM 0.9976 (cvc-hk w0-0, as at M4b), both sides rendered fresh into `build/stills-m5` (m5c-stills.log) |
| `tests/mobile-probe.py` (run.mjs's `--mobile`, DPR 3) | fails under headless emulation (§7.4) | **23 FAIL**, the same 23 as Task 7's (every size's CvC framing and most set shots: the canvas's backing store at DPR 3 under emulation, DIVERGENCES §2's new row); DPR 1 was ALL PASS at Task 7 and nothing in the page's surface code changed since (m5c-mprobe.log); the phone check decides |
| PORTED.md | no "owed by" | **2,223 checks, 2,078 ported**, 145 deferred, partial or not ported with their reasons (Task 10's audit; the close changed only masher.lisp's line citations) |

### 11.5 The release dist (Step 5; not published: the lead publishes the Artifact, playtest v8)

`tools/port/build-web.sh duel-app dist/rs-m5-release release`, rebuilt on 2ae84b43 (§11.7's fixes; first built on 44ce1d81). `index.gzip.wasm` is
10,828,929 B (under the Artifact's 15 MB) and **decompresses to `index.wasm` byte for byte** (`gzip -dc index.gzip.wasm | cmp - index.wasm`:
equal; index.wasm 40,566,779 B, sha256 `efc5abb813d382524833b3b97cf1b1224d8d3dc0215e89240e59bb771e2795a9`, not published). sw.js's `FILES`
names index.gzip.wasm and not index.wasm (M3B_NOTES §8's ruling). manual.html is duel/web/manual.html unchanged (sha256 504139a7…, M5-R9);
its MODES and PRACTICE sections were re-read against the page: PRACTICE's ten rows, their values and defaults are the ones the page's pause
shows (the labels come from the extracted tables, and page-log-check rows 17-18 print the frozen page's `duel practice <label>` lines);
no other section describes anything an M5 lane changed. page-smoke and page-log-check of §11.4 ran on this rebuilt dist; the sweep, the stills
and mobile-probe on 44ce1d81's. The files the Artifact publishes (also `build/rs-m5-release.sha256` in the worktree, every file):

| file | bytes | sha256 |
|---|---|---|
| index.html | 14,306 | `fa57f0bfacb1c43794a17227ed07bc0b1f579e0e4cae376188521c18c2ee4e30` |
| index.js | 114,677 | `c4347c91905d2ebe8381275d5f2ea959cf8997960f319fc6932f5ffbd3a75964` |
| index.gzip.wasm | 10,828,929 | `9506469df8320f529a829a08e05588511c686514a701b157e10ecd57933e5a82` |
| pwa.js | 9,715 | `45bd19341866be4d8a5b0bf9ab29e7130b72d0d5fe5b67c99117e5cf66baa7ce` |
| sw.js | 1,888 | `d9eaaa0395410ba3717d8b76cbdb7215730be822930d8d7638000ca27c3213d7` |
| manifest.webmanifest | 584 | `fd1ac6e20cd7ce95f71fde3643e7c030a4a986e2e9396da97b3298d50b395b97` |
| apple-touch-icon.png | 15,112 | `01977fb64663b2a5b3fef847aa997d4669af9370d8113f7f10f6c1adfec53951` |
| icon-192.png | 17,704 | `350d602b8bcb3424b2ff512531323e87ddf64f6322cc8164631a5f087aec3c03` |
| icon-512.png | 50,036 | `a8e1c62508da2f00a381b26543de679f2f93b6dd699b481a57b5958972630e20` |
| icon-maskable-512.png | 38,385 | `f27a8839077d0126a924b67c77dc3b19c366f7910bc32e074a239872707e6c50` |
| manual.html | 110,540 | `504139a7f6f06adda3c9d98b66ae8194ab65bf3e06852739a7deb876ea3c4ade` |

### 11.6 For the user

BEVY_PORT §2: a Lisp bug is ported as a bug and the user rules on it after parity. Parity is reached at M5's close, so every
DIVERGENCES §1 row is put here as a question. "Keep" leaves the Lisp's behaviour on the page; "fix" adds one `Match.rulings` field (off
for every key check, on for the page, as the HSS ruling of 2026-11-30); M6 deletes the struct with the key, so a fix becomes the only
behaviour after the switch-over. The recommendation is first.

**The Lisp bugs and quirks (DIVERGENCES §1, 14 rows; rows 9 and 13 already ruled, 12 questions):**

1. **PRACTICE's P1 AWAKEN at a DRIVE level never reaches P1 when the DUMMY CPU is searching** (`*practice*` outside the snapshot, M5-R3;
   the practice-rollout trace shows it in the frozen game). A CPU rollout in which P1 awakens sets the latch, so the live P1 never gets
   his DRIVE level until the row is chosen again.
   (a) **fix: the latch follows the live P1 only** (recommended: a player-visible wrong result of a menu option); (b) keep.
2. **PRACTICE can stop the game** (DUMMY-STARTS' NIL entry): the GUARD ALL dummy (GUARD AFTER HIT never reaches it) at the end of a string that touched P1, with
   P1's hit coming, errors and the page shows the fatal overlay (`game-frame: Too few arguments …`).
   (a) **fix: the dummy just does not cancel there and play goes on** (recommended: a crash, no trace changes); (b) keep.
3. **A NORMAL CPU's MCTS scores the opponent's reply from the wrong row** (MC-SEARCH's UCB macro captures `a`).
   (a) **keep** (recommended until a playtest says the fixed search plays better: the current CPU is the one the user tuned against);
   (b) fix: the intended search (the play of every match where a NORMAL / EASY CPU searches changes; judge by a playtest).
4. **A Kikon cinematic's draw pass moves the fighters, so the frame rate changes the sim** (Kenpachi's KR / ZH / Z-1 / S-1 / S-2
   cinematics: a victim's leftover facing after the cinematic; on a 120 / 144 Hz screen the match differs from 60 Hz).
   (a) **fix: the draw pass writes only looks** (recommended: the same inputs then give the same match on any screen; the only visible
   change is the victim's facing after the cinematic); (b) keep.
5. **A CPU searching against a human reads the human's held keys inside its rollouts** (the stand-in brain; the phone's pending touch
   pulses too).
   (a) **keep** (recommended unless the playtest finds the VS CPU opponent odd); (b) fix: the stand-in plays the human's seat from its
   own presses only (the CPU's choices change where the human holds a key while it searches).
6. **A tied search defers** (MC-NEUTRAL's `*mc-sure*` reads an empty LOOP MAXIMIZE as 0): a NORMAL Hisagi mirror hands the step to the
   generic CPU when all ten estimates tie.
   (a) **keep** (recommended: rare, and the generic CPU's choice is reasonable); (b) fix: no deferral on a tie (the full-sim job decides).
7. **The CPU's move-record cache keeps a move's first class** (`*mc-recs*`): right after the opponent's form change the CPU scores his
   old-form move by the class it first saw.
   (a) **keep** (recommended: a few steps after a form change, invisible in play); (b) fix: the record built in the kit asked for.
8. **The two-handed grip's arm rotations are a no-op** (GRIP-LEFT!'s %ROT-COLS!): the left arm's meshes sit at the IK points but are not
   turned toward them, in every two-handed clip. A look only.
   (a) **keep** (recommended: every clip was authored and reviewed with the current look); (b) fix: the rotations applied (the left
   arm then follows the grip; a look change the user judges from stills).
9. **Hisagi's Shikai state at the awakening:** **already ruled** (the user, 2026-11-30: 「卍解後就清除」; DEVLOG §880): the page clears it.
   Left as the Lisp: the slots no reader uses and HS-RESET's leftovers (invisible). No question.
10. **DIR-YAW and YAW-TO differ in the last bit** (two yaw functions). (a) **keep** (recommended: the Lisp's docstring keeps it for the
    seeded replays; invisible); (b) one function (every replay re-recorded).
11. **A hit hazard's struct is written after it is destroyed** (HAZARD-CONNECTED). (a) **keep** (recommended: nothing reads it); (b)
    drop the write.
12. **A trial's Reishi can become a float** (`:p2-reishi`, the trial runner's, never a real match). (a) **keep** (recommended: tool
    only); (b) integer Reishi in trials (M6 retires the trial runner with the key anyway).
13. **The hidden stun never blows anyone away** (`*stun-blow-away*` NIL): **already ruled** (the user's own decision, DEVLOG §173). No
    question.
14. **Dead branches** (RUN-STEP's guard branch, old K / L / SP1 command clauses, Hisagi's sickle hooks no move names). (a) **keep as
    they are** (recommended: no behaviour); (b) delete them at M6 with the Lisp.

**The phone check** (the user's Android + Chrome, BEVY_PORT §6.4: before the switch-over), on the release dist of §11.5:

1. **The picture's size at the phone's pixel ratio** (§7.4; headless emulation fails mobile-probe at DPR 3, §11.4): 6 s after load
   the console line `page: canvas WxH css CxD dpr R` shows W = C × R (e.g. 1080x2340 for 360x780 at 3); the thumb deck and the HUD at
   their usual size, the picture sharp, not a third of the size or blurred.
2. **The render-scale ladder** (M5-R7): in Yamamoto's Bankai (the heaviest fight), if frames run slow the picture drops resolution
   step by step (the `perf:` line's `render-scale` 0.9 / 0.8 / 0.7, then fewer lights) and comes back after a calmer stretch; the feel
   decides whether the frozen page's ladder suits the Rust page.
3. **The frame rate in a long fight**, Yamamoto's Bankai included: the game's own code is about 0.5 ms a frame on the desktop's wasm,
   so about 9 % of a 60 Hz frame on a phone CPU 3× slower (§8.1); hitches or a falling frame rate are what to report.
4. **A long idle fight keeps running** (the open item, DIVERGENCES §2): leave a fight against the CPU idle for a minute or two with the
   screen on; the CPUs keep playing and the timer runs.
5. **A real GPU loss** (§7.4): switch to heavy apps until Android kills the GPU process, or turn the screen off for a minute, then come
   back: the page shows "THE GAME STOPPED … reload to try again." or keeps playing, never a black or frozen canvas.
6. **Leaving and coming back** (§7.4): in a fight against the CPU, scroll the page or switch apps and back: the fight is paused.
7. **The touches** (DIVERGENCES §2's stamps row): taps, press-taps and flicks feel as on the frozen page (a browser that coalesces
   moves gives the flick its intermediate points at one time).
8. **PRACTICE on the phone** (Task 6): the ∞ tab, the pause rows, the FLASH STEP row, RESET POSITION, and the dummy's options (the §1
   rows 1-2 above are reachable here).
9. **Sound** on a 44.1 kHz device (DIVERGENCES §2's AudioContext row): the browser resamples the 48 kHz stream; nothing should crackle.

### 11.7 The final review's fixes (2026-12-02; final-review.md I1, I2, M3)

- **I1, every LOG-MSG line on the default page.**
  - The frozen page prints every LOG-MSG line; only a rollout mutes them (`*log-mute*`). The Rust page without `?log` cleared
    `Match.log` at each frame's end, which dropped every sim writer's LOG-MSG line with the combat lines. That included
    `duel match knobs: …`, `duel gate: no pairing …`, 2107's hash line and the kits' debug lines.
  - Now `Game::frame` sets `Match.clog_mute = !?log`: CLOG writes nothing, `Match.log` is no longer cleared, and main.rs prints
    whatever is left in it.
  - `?log` pages print exactly what they printed before: the same lines, in the same order.
  - The combat lines and HASH-LOG's 600-tick hash line still print only under `?log` (DIVERGENCES §4's new `?log` row; the console
    order row amended).
  - Test `log_msg_lines_reach_the_page_without_the_log_flag` (duel-app `game.rs`): 2650, 2005, then 2107 through `Game::frame` with
    the flag off. RED 0 knobs lines against 1; GREEN.
- **I2, 2114-2117's pace line.**
  - Ported at HASH-LOG's place (`gate::pace_line` after the step end, under `Match.gate_log`). The flag is set by 2114-2117 and
    cleared by START-GATE / START-PAIR-GATE; rollouts run the lean step, which has no HASH-LOG.
  - Test `pace_lines_match_the_frozen_gate_log` (duel-sim `tests/gate.rs`): 31101 2116 (one KENPACHI vs KENPACHI match) against the
    frozen native image's 294 `pace t=` lines (`tests/fixtures/gate-pace-2116.txt`). RED 0 against 294 with the call removed; GREEN,
    every line equal.
  - Every claimed debug range now has its Lisp behaviour, but the consing probes (DIVERGENCES §2).
- **M3.** Only the GUARD ALL dummy reaches DUMMY-STARTS' NIL entry: DUMMY-PRESS! calls DUMMY-CANCEL-INPUT only under
  `(eq dummy :guard-all)`. DIVERGENCES §1's row and §11.6's question 2 now say so.

