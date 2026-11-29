# M4a notes: Hisagi

Plan: `docs/bevy/plans/2026-11-29-m4a-hisagi.md`. Each task writes its own section.

## 1. The baseline heap and Hisagi's answer key (Task 1)

### 1.1 The startup heap on `main`'s tree (M4a-R2)

`tools/port/build-web.sh duel-app dist/rs-m4a-base release` on bevy-m4a at 6210c335 (main plus the plan only: main's code;
`index.wasm` 39,322,053 B, `index.gzip.wasm` 10,421,865 B). Three runs of `tools/port/page-smoke.sh dist/rs-m4a-base`, each followed by
`tools/run.mjs` on the title (12 s, wall clock) and on a 24 s fight (debug 2005 at virtual 1.0 s, `--secs 25`, wall clock). The figure is
the wasm memory (`startup:` and `perf:` lines; it never shrinks).

| run | page-smoke | row 1 `startup:` | row 1's last `perf:` | the title's last `perf:` | the 24 s fight's last `perf:` |
|---|---|---|---|---|---|
| 1 | 12/13 | 106.6 MB | 106.6 MB | 106.6 MB | 106.9 MB |
| 2 | 13/13 | 106.7 MB | 106.7 MB | 106.6 MB | 106.9 MB |
| 3 | 13/13 | 106.7 MB | 106.7 MB | 106.6 MB | 106.9 MB |
| M3b (M3B_NOTES §the numbers) | 13/13 | 106.8 MB | 106.8 MB | 106.7 MB | 106.8 MB |

Every run is under page-smoke's 110 MB. Run 1's one failure was row 1, the wall-clock row (one `perf:` line in 8 s: its startup took
5.2 s at a load average of 14 while other lanes built); runs 2 and 3 passed it, and so did a rerun of row 1 alone (§1.9). The fight's
106.9 MB is also its `startup:` figure: under the wall clock the page starts at about 3 s, so the 2005 queued at virtual 1.0 s runs at
the first game frame.

### 1.2 gen.py

- **The carried faults** (M1 T14, M3b Task 1). The INDEX half of M1 T14 was already fixed in M2 Task 1 (only entries whose replay
  passed were merged), but the trace file itself was overwritten before its replay ran. A names-subset `gen.py sim` now records into
  `build/oracle/traces/.new/`, replays there, and moves a trace into `traces/` (and merges its INDEX entry) only once its replay passed;
  a failed one stays in `.new` with the pinned file and entry untouched. A scene's `<scene>.run2.*` diagnosis files are removed when the
  scene next runs to the end, and `.run2/` is removed with `rmtree` (a scene that stopped early used to leave files that made `os.rmdir`
  throw). The draw mismatch list `same` is now `differ`.
- **`--a-only`** (M4a-R5): a subset run accepts a trace only if, with its `A` lines and its `# A fields:` line removed, its sha1 is the
  INDEX pin (its `sha1_no_a` once it has one: an accepted trace's entry keeps its A-less sha1 there, so the check can be run again);
  `--a-only` with no names exits 1.
- **`TAG_H`** (M4a-R6): `{'kh': 2012, 'hk': 2041, 'hi': 2018, 'ih': 2002, 'hh': 2004}`, `cvctag-<pair>` traces started by debug 2102
  then 2000+s. Their RESULTS and hash lines go to `cvc-tag-h.txt` (a subset run rewrites only its own pairs' lines; the full run writes
  both files and still checks `cvc-tag.txt` against `tests/style-cvc-ref.txt`). INDEX gains `cvc_tag_h`.
- **`DIF_ROWS`** gains `('h','k','hard')`, `('k','h','hard')`, `('h','i','hard')`, `('i','h','hard')`, `('h','h','hard')` and
  `('h','k','easy')`.
- **The draw commands go through env `DRAW_CMDS`** (draw.lisp reads it after the fas is loaded; only the budget stays on argv). This
  is a change to the M3b recorder, which the brief expected unchanged; why: §1.6. The 61 earlier scenes were regenerated through the new
  path into a scratch key (`ORACLE_OUT=build/oracle2`, the same draw image copied): all 61 `.bin`, 61 `.au`, 56 `.vpad` and meshes.json
  are byte-identical to the pinned files (179 of 179 sha1s).
- **`draw --check`'s hb rule** now allows two quiet frames after a cinematic, not one: the HUD's boxes come back on the second step
  after a cinematic ends (frames 11380 and 11381 of battle-2012 have no hb, 11382 has). No earlier scene keyed every frame after a
  cinematic, so none ever met it; this only loosens the check.

### 1.3 The 15 cvc traces re-recorded (M4a-R5)

`gen.py sim cvc-kh-s1 … cvc-hh-s3 --a-only` on the recorder's image. Each replayed OK (plain replay in the run; the live replay in
§1.8), and each, without its A lines and `# A fields:` line, hashes to its pin: **15 of 15 identical**. Steps and last ticks are
unchanged.

| trace | steps | sha1 now (with A) | sha1 without A = the pin |
|---|---|---|---|
| cvc-kh-s1 | 25526 | 503ad907da6f | 3edbe21dc7d5 |
| cvc-kh-s2 | 24053 | 95afc40730ac | fe39ce65d933 |
| cvc-kh-s3 | 25121 | 6b9193829145 | 67c2f1e6e60b |
| cvc-ih-s1 | 15739 | 3e0c755f25ef | 224c04e43464 |
| cvc-ih-s2 | 23558 | e6fbf935cdfd | 584405fbf650 |
| cvc-ih-s3 | 20159 | e3832d991096 | fb4909896a61 |
| cvc-hk-s1 | 24675 | 610f29139416 | 7e77457141fc |
| cvc-hk-s2 | 25610 | da6975cf5e3f | c20ae4e43421 |
| cvc-hk-s3 | 24124 | fb967d2ee2c8 | f9b71a7d0b8d |
| cvc-hi-s1 | 20216 | 6b355fb5866f | bf3ec7c4d2a6 |
| cvc-hi-s2 | 23195 | 4d020b747c4b | 5c3f76d3cb3d |
| cvc-hi-s3 | 24623 | 94306e5bf54f | d96681beb177 |
| cvc-hh-s1 | 23047 | 0895784b7cd5 | 8b6044d91f94 |
| cvc-hh-s2 | 20157 | 971d90021065 | 5fc45bed6488 |
| cvc-hh-s3 | 17112 | 4c80e6d2bc07 | 1df8a8484934 |

### 1.4 The new traces

**The scan for `TAG_H`** (a scratch script on the stock image: for s in 0-99, `start-cvc s nil`, then `*picks*`): the lowest s that draws
each pair is KH 0, HK 41, HI 18, IH 2, HH 4 (and 5 IK, 6 II, 12 KH as known). KH stays 12 and HK 41 (the looks gate's seeds, R6); HI
2018, IH 2002, HH 2004. Each match's own log names the pair (`duel match seed 18 CPU-CPU HISAGI vs ICHIGO NORMAL`, …, in the battle
scenes' logs; `cvc-tag-h.txt`'s RESULTS lines name only the winner, in `tests/style-cvc-ref.txt`'s format).

`gen.py sim` on the 13 names: all recorded, all non-perturbing (the compared lines equal the plain run's), all replayed OK, merged.

| trace | start | steps | MB |
|---|---|---|---|
| cvctag-kh | 2102 2012 | 24511 | 183.4 |
| cvctag-hk | 2102 2041 | 24540 | 183.3 |
| cvctag-hi | 2102 2018 | 25262 | 198.1 |
| cvctag-ih | 2102 2002 | 23558 | 191.8 |
| cvctag-hh | 2102 2004 | 18339 | 139.7 |
| cvc-hk-s1-hard | 81022 30000 31101 200710 | 21061 | 152.3 |
| cvc-kh-s1-hard | 81022 30000 31101 200170 | 11368 | 83.2 |
| cvc-hi-s1-hard | 81022 30000 31101 200730 | 19829 | 153.7 |
| cvc-ih-s1-hard | 81022 30000 31101 200370 | 19701 | 154.4 |
| cvc-hh-s1-hard | 81022 30000 31101 200770 | 23478 | 179.5 |
| cvc-hk-s1-easy | 81020 30000 31101 200710 | 24127 | 186.6 |
| vs-hisagi | `E vs-start :HISAGI :ICHIGO :NORMAL 4243`, P1's device seed 1729 | 12679 | 75.2 |
| vs-cpu-hisagi | `E vs-start :KENPACHI :HISAGI :NORMAL 4243`, P1's device seed 1729 | 14752 | 78.8 |

`cvc-tag-h.txt`: **193 lines** (5 RESULTS, 188 hash lines): KH P1 8-0 at tick 24211, HK P2 0-2 at 24240, HI P2 2-3 at 24962, IH P2
2-7 at 23258, HH P1 8-0 at 18039. `cvc-tag.txt` is unchanged: 88 lines, equal to `tests/style-cvc-ref.txt`.

**cvctag-ih is cvc-ih-s2's match.** 2000+s with s 2 draws IH from the same seed the pairing gate's seed-2 row forces: the same 23558
steps, and with the `#` lines dropped the two traces differ only in the `S` line and one console line (`[ 0] cine INTRO-CINE`); every
T / H / B / A line is equal. It is a valid R6 line (the lowest s < 100 that draws IH), but no new sim coverage: no later task should
count it as an IH row independent of cvc-ih-s2.

The two vs traces: the human Hisagi of vs-hisagi presses 532 times and reaches the Bankai's ranged mode (`HS-R-J1` ×22, `HS-R-N1A` ×10,
the Shikai's `HS-J1` ×22, `HS-N1A` ×21, `HS-SA-KIRI` ×12, …); vs-cpu-hisagi's human Kenpachi presses 572 times. **Neither queues an
MCTS job** (table below): the NORMAL Ichigo of vs-hisagi never plays Hisagi's seat with the stand-in brain, so the brief's expectation
does not hold in this seed. vs-cpu-ichigo's rollouts against a human Kenpachi stay the only keyed stand-in brain.
- **Ruling (lead, 2026-11-29):** the stand-in brain in a human Hisagi's seat is not keyed by traces; page-log-check row 12 (Task 10) is
  its check.

### 1.5 The HARD search (M4a-R7)

Counted off the recorder's A lines (M2_NOTES §11's quantities): a plan is `*mc-plan*[5k]` going from 0 to 1 (MC-FULL-REQUEST), a job
an action-job entry that appears with n 0, a deferral `*mc-next*[k]` set to a new tick (MC-NEUTRAL's `*mc-sure*` branch: the tick + 6,
e.g. 5504 → 5510 in cvc-hi-s1-hard). At HARD each plan and each deferral follows one decoupled-UCT search (`*mc-select-by*` `:hard
:duct`). The counter gives M2's figures on cvc-ki-s1-easy (19 plans and 19 jobs by P2) and cvc-ki-s1-hard (none).

| trace | plans P1 / P2 | jobs P1 / P2 | `*mc-sure*` deferrals P1 / P2 |
|---|---|---|---|
| cvc-hk-s1-hard | 0 / 0 | 0 / 0 | 0 / 0 |
| cvc-kh-s1-hard | 0 / 0 | 0 / 0 | 0 / 0 |
| cvc-hi-s1-hard | **6** / 0 | **6** / 0 | **11** / 0 |
| cvc-ih-s1-hard | 0 / **5** | 0 / **5** | 0 / **19** |
| cvc-hh-s1-hard | 0 / **1** | 0 / **1** | **199** / **218** |
| cvc-hk-s1-easy | 0 / 0 | 0 / 0 | 0 / 0 |
| vs-hisagi (NORMAL Ichigo) | 0 / 0 | 0 / 0 | 0 / 0 |
| vs-cpu-hisagi (NORMAL Hisagi) | 0 / 0 | 0 / 0 | 0 / 0 |

The jobs carry `:HARD` (`0 1 7 :HARD 0 …`). **R7's verdict: the HARD search is reached** by a HARD Hisagi against Ichigo (HI, IH) and
in the mirror (HH): at least 6 + 11, 5 + 19 and 1 + 417 decoupled-UCT searches, the deferral path and the HARD full-sim jobs all keyed.
Against Kenpachi (HK, KH) a HARD Hisagi never searches. So the search is not carried to M4b: Task 5's HARD rows key it
(`duct_search_matches_the_lisp` and `hard_defers_on_a_thin_margin` stay as host tests besides).
- **Ruling (lead, 2026-11-29):** the HARD decoupled-UCT search is reached (HI / IH / HH): Task 5 keys it in M4a, no carry to M4b.

### 1.6 The draw scenes

`gen.py draw <the 34 names>`: every scene `draw OK` twice, byte-identical, and `draw --check` PASS on all 95 (18282 keyed frames, 670
named meshes, 20312 `.au` frames, 1188 plays). The 61 earlier scenes' `.bin` / `.au` / `.vpad` and meshes.json are untouched (179 sha1s
compared before and after) and their pins in `docs/bevy/oracle-index.json` are unchanged. The 34 hold 7385 keyed frames, 1745 MB of
`.bin`, 47 MB of `.au`, 29 `.vpad` (0.3 MB); the key is now 3497 MB.

**The mesh ids and argv.** The first run gave strips-hs-s, -bk and -r2 another startup mesh order (mesh 1 KE-BROKEN's or ZANKA's,
KAZESHINI's at 24-27), so gen.py's meshes.json merge failed. WEAPON-LOAD-STEPS walks `*weapons*`, an EQ hash table over keywords, and
an EQ table's order follows the symbols' addresses, which move with how much the boot allocated before the fas loaded: argv's strings.
Measured with no scene, only 1:2107 repeated on argv: 0, 1, 5, 20 and 40 commands gave KAZESHINI at 1, 69 gave ZANKA. The strips
carry 33-189 commands. With the commands in `DRAW_CMDS` (§1.2) every scene has the canonical order; the three strips were re-recorded
(only their `.bin` changed: the other 31 scenes' files are byte-identical between the two recorders).

| scene | frames | MB | s | Hisagi's meshes drawn (meshes.json ids) |
|---|---|---|---|---|
| `quiet-83000` | 121 | 14.8 | 11.6 | HISAGI 218-255; KAZESHINI 1-4 |
| `quiet-83001` | 121 | 14.5 | 12.7 | HISAGI 218-255; KAZESHINI 1-4 |
| `quiet-83002` | 121 | 14.7 | 13.1 | HISAGI 218-255; KAZESHINI 1-4 |
| `quiet-83010` | 121 | 32.1 | 6.8 | HISAGI-BANKAI 462-499; HS-ORB 16-17; KAZESHINI 1-4 |
| `quiet-83012` | 121 | 37.1 | 7.0 | HISAGI-BANKAI 462-499; HS-ORB 16-17; KAZESHINI 1-4 |
| `forms-hisagi` | 10 | 5.2 | 5.9 | HISAGI 218-255; HISAGI-BANKAI 462-499; HS-ORB 16-17; KAZESHINI 1-4 |
| `battle-2012` | 914 | 281.7 | 23.8 | HISAGI 218-255; HISAGI-BANKAI 462-499; HS-ORB 16-17; HS-SEALED 5-7; KAZESHINI 1-4 |
| `battle-2041` | 934 | 231.9 | 27.5 | HISAGI 218-255; HISAGI-BANKAI 462-499; HS-ORB 16-17; HS-SEALED 5-7; KAZESHINI 1-4 |
| `battle-2018` | 951 | 248.4 | 29.1 | HISAGI 218-255; HISAGI-BANKAI 462-499; HS-ORB 16-17; HS-SEALED 5-7; KAZESHINI 1-4 |
| `battle-2004` | 946 | 333.8 | 33.9 | HISAGI 218-255; HISAGI-BANKAI 462-499; HS-ORB 16-17; HS-SEALED 5-7; KAZESHINI 1-4 |
| `portrait-2041` | 61 | 14.3 | 4.2 | HISAGI 218-255; HS-SEALED 5-7; KAZESHINI 1-4 |
| `cine-hs-awaken` | 40 | 12.0 | 4.0 | HISAGI 218-255; HISAGI-BANKAI 462-499; HS-ORB 16-17; KAZESHINI 1-4 |
| `cine-hs-kare` | 43 | 4.4 | 2.8 | HISAGI 218-255; KAZESHINI 1-4 |
| `cine-hs-kosa` | 37 | 15.9 | 3.6 | HISAGI-BANKAI 462-499; HS-ORB 16-17; KAZESHINI 1-4 |
| `cine-hs-koshu` | 43 | 12.4 | 3.8 | HISAGI-BANKAI 462-499; HS-ORB 16-17; KAZESHINI 1-4 |
| `cine-hs-kubikake` | 37 | 6.4 | 7.6 | HISAGI 218-255; KAZESHINI 1-4 |
| `cine-hs-raiden` | 37 | 7.4 | 9.5 | HISAGI 218-255; KAZESHINI 1-4 |
| `cine-hs-kari` | 37 | 5.3 | 9.2 | HISAGI 218-255; KAZESHINI 1-4 |
| `cine-hs-kagi-gari` | 37 | 12.4 | 9.2 | HISAGI-BANKAI 462-499; HS-ORB 16-17; KAZESHINI 1-4 |
| `cine-hs-kusari-ame` | 37 | 14.2 | 5.5 | HISAGI-BANKAI 462-499; HS-ORB 16-17; KAZESHINI 1-4 |
| `cine-hs-kare-portrait` | 43 | 4.7 | 4.0 | HISAGI 218-255; KAZESHINI 1-4 |
| `sheet-83980` | 55 | 3.0 | 5.1 | HISAGI 218-255; KAZESHINI 1-4 |
| `sheet-83986` | 55 | 11.0 | 3.6 | HISAGI-BANKAI 462-499; HS-ORB 16-17; KAZESHINI 1-4 |
| `strips-hs-s` | 85 | 3.1 | 4.7 | HISAGI 218-255; HS-SEALED 5-7; KAZESHINI 1-4 |
| `strips-hs-bk` | 142 | 22.0 | 4.2 | HISAGI 218-255; HISAGI-BANKAI 462-499; HS-ORB 16-17; KAZESHINI 1-4 |
| `strips-hs-r2` | 52 | 11.2 | 3.2 | HISAGI-BANKAI 462-499; HS-ORB 16-17; KAZESHINI 1-4 |
| `strips-hs-kb` | 25 | 8.1 | 4.6 | HISAGI-BANKAI 462-499; HS-ORB 16-17; KAZESHINI 1-4 |
| `probe-hs` | 13 | 6.8 | 3.6 | HISAGI-BANKAI 462-499; HS-ORB 16-17; KAZESHINI 1-4 |
| `touch-menus-h` | 501 | 84.8 | 6.2 | HISAGI 218-255; KAZESHINI 1-4 |
| `touch-fight-h` | 1021 | 158.4 | 7.5 | HISAGI 218-255; KAZESHINI 1-4 |
| `select-2404` | 251 | 31.1 | 3.7 | HISAGI 218-255; HS-SEALED 5-7; KAZESHINI 1-4 |
| `deck-83000` | 120 | 19.5 | 3.6 | HISAGI 218-255; KAZESHINI 1-4 |
| `deck-83010` | 120 | 36.4 | 5.2 | HISAGI-BANKAI 462-499; HS-ORB 16-17; KAZESHINI 1-4 |
| `hud-hs` | 133 | 26.6 | 5.0 | HISAGI 218-255; HISAGI-BANKAI 462-499; HS-ORB 16-17; KAZESHINI 1-4 |

(s: the second run's wall time, with three scenes at a time.) Each command's meaning is in its scene's `about` and in
draw-scenes.json's `commands`, from DUEL_GAMEPLAY's 83000-83999 row and the handlers (hisagi.lisp HISAGI-TEST, hisagi-stills.lisp).

**Where a scene differs from the brief, and why** (accepted by the lead, 2026-11-29: strips 304 frames, deck scenes start with 2325,
hud-hs without 2447, battle cinematics every 5th frame, no bind end in the four matches):
- **battle-\***: every 5th frame of each mid-match cinematic and the 30 frames after it (as battle-2005), every frame of the first
  HS-AWAKEN-CINE and its 30 frames, and every frame from 10 before to 30 after each `BIND START`; the brief's "every frame of each
  cinematic's window" read so because the matches run to about tick 24000 with 7-10 cinematics each: every frame of all of them would
  add about 1200 frames, some 250 MB, per scene (the four are 232-334 MB now). The intro is every 10th frame (in 0-3600/10). **No bind
  ends before its match does**: no `BIND END` line in any of the four logs (the bound side stays in BANKAI-BIND to the K.O. / time-out),
  so no bind-end window is keyed. HI was chosen over IH (2018: Hisagi P1 awakens at tick 5830, binds at 9515). The frames are read off
  probe runs of each seed (`draw f` lines) and the windows are labelled in `named`.
- **strips-hs-\***: 304 keyed frames, not 300: per slot 3 (i = 2, 4, 5, each keyed the frame after its command, 2 frames apart),
  plus one frame after the closing 83964 per scene, which a scene must key for the let-go to run at all (the recorder stops at the last
  keyed frame).
- **deck-83000 / -83010**: 2325 at frame 0 first. 83000's ENSURE-BATTLE leaves `*one-hand*` NIL (only the MODE menu, 2505 / 2506 and
  2322-2325 set it from ONE-HAND-EFFECTIVE-P), so without it no deck is drawn; with it the log's `draw inputs end` reads `coarse T
  one-hand T`. Keyed 5-600/5.
- **hud-hs**: 2440-2446 only. **2447 stops the frozen image**: `simgate fatal: game-frame: unknown kit :HISAGI :KESSA` (LHUD-REVIEW
  k 7 forces P1 into Ichigo's KESSA).
- **select-2404**: three Enters (60, 100, 140: P1's confirm, P2's, START) before the intro, then Enter at 200 skips it (`duel match
  seed 2350 VS-CPU HISAGI vs ICHIGO NORMAL`); 0-500/2.
- **touch-menus-h / touch-fight-h** (R8): the scripts' own SELECT taps at 195,600. **Neither starts a Hisagi match**: SELECT stays up
  with Hisagi picked (touch-menus-h frames 124-719), and the matches are the commands' (touch-menus-h: 11060's KENPACHI vs ICHIGO, then
  74007's; touch-fight-h: 2505's ICHIGO vs KENPACHI at 360, M3b's 2505 / 2105 kept as touch-fight has them). What they key of Hisagi is
  SELECT's card and body.
- **probe-hs**: 83901 at 30 runs on the title (its five `duel hisagi look consing` lines, every count 0 B); 83902 at 60 starts its match
  and prints the `duel hisagi tip` lines.
- **sheets**: 0-270/5 (the 240-frame card, then the match).

### 1.7 His debug range: 83018, 83020, 83021 (M4a-R9)

Each run as a 600-frame scene in the draw image:
- **83018 is not a no-op**: HISAGI-TEST k 18 (`(setup :ichigo 4.0 :cpu t) (hs-awaken-now! *p1*)`, Rukia's scene with Ichigo in her
  place) starts a fresh CPU-CPU battle, `duel match seed 1 CPU-CPU HISAGI vs ICHIGO NORMAL`, P1 in the Bankai (`P1 form BANKAI`), both
  CPUs playing (P1's HS-R-N1A at tick 16, P2's IC-J1 at 26, …).
- **83020 and 83021 do nothing but log**: HISAGI-TEST falls through its `t` clause (k < 50), so the only effect is the two probe lines
  (`duel probe hisagi test 20 t 0 p1 BASE INTRO …` and `duel probe hisagi-bind test 20 …`; 21 the same); the flow stays on TITLE, no
  match starts, nothing changes.
- **Ruling (lead, 2026-11-29):** 83018, 83020 and 83021 are live commands in the frozen build: Task 4 ports all three (none keeps
  `unported!`).

### 1.8 The Lisp replays of the 28 Hisagi traces

`gen.py replay` and `gen.py replay --live` on the 15 + 13: **28 of 28 OK each** (the plain replay on the stock image, brains
detached; the live one with the brains thinking and the whole A line compared, the two vs traces on the recorder's image). Expected:
pass on the 28: met.

### 1.9 Final counts

- Traces: 85 in INDEX (72 + 13), 2.29 M steps, 10.9 GB; `cvc-tag-h.txt` 193 lines; `cvc-tag.txt` 88 lines, unchanged.
- Draw: 95 scenes (61 + 34), 18282 keyed frames, 3497 MB; meshes.json unchanged (670 meshes, sha1 ed3d3fec…).
- page-smoke row 1 alone, rerun at the end at a load average of 5.5: PASS (`startup: heap 106.7 MB`, its last `perf:` 106.7 MB).
- **The Rust gates and the bigger key.** Every Rust gate reads a fixed list of scenes / traces (replay-gate.sh's names, duel-tools'
  tests/draw.rs lists, `cvc --check $ORACLE/cvc-tag.txt`, which is unchanged), but one: duel-look's `tests/mesh.rs` `key_meshes` walks
  `$ORACLE/draw/*.bin` and asserts 61 files. With the 95 it fails (`left: 95, right: 61`, run on this key); its other assertion, one set of
  bits per mesh id over every scene, holds on the 95 (408 ids, 0 differ, checked by a scratch reader). The count is Task 6's or the lead's
  to raise to 95 (this task does not touch `rs/`); until then `cargo test --release --workspace` with this `$ORACLE` shows 1 failure.
- Pins: `docs/bevy/oracle-index.json` (the 15 with `sha1` the new file and `sha1_no_a` the old pin; the 13 new; the 34 scenes;
  `cvc_tag_h`), `docs/bevy/cvc-tag-h.txt`.

## 3. Hisagi's state and the Shikai (Task 3)

### 3.1 What is ported

- `rs/duel-sim/src/hisagi/`: `state.rs` (HSS, its 28 slots in the Lisp's order, `hs` / `hs_ref`, the pure rules of hisagi.lisp
  740-779 and §27 / §29), `chain.rs` (the sim hand, the anchor, HS-CHAIN-SEG / HS-FOE-SEG / HS-CORE-SEG), `hooks.rs` (the Shikai's kit
  hooks HS-TICK, HS-OK, HS-COMMAND, HS-HIT, HS-STRUCK, HS-RESET, HS-HASH, HS-LINK-OK, HS-CORE-DMG-MULT, HS-CLASH, HS-MIN-REACH; the
  moves' HS-THROW-OUT, HS-SICKLE-IN, HS-KAZA-START / -UP / -TICK, HS-LEAP-TICK, HS-YOSE, HS-AS1-HOP; 餘電; the cancel's unlock),
  `cine.rs` (the step events of the Shikai's three Kikon cinematics, 刈's cuts read from `*hs-kari-cuts*`), `debug.rs` (83000-83009,
  83019, 83100+k, 83200+k, 83900), `mod.rs` (`REG`, `&hisagi::REG` in `kit::REGISTRY`).
- `Match.hss` (snapshot, destroy, the per-match reset through the fighter entity). The B line prints HSS for his fighter in every line
  (the recorder's H line, written just before B, runs HS-HASH, whose `(hs e)` attaches it; every gate trace has HSS present iff the
  fighter is Hisagi). The H line calls a kit's `:hash` hook (`~@[ ~a~]`: a hook writing nothing prints nothing).
- The Bankai forms register their shared hooks (:reset, :hash, :min-reach, the ranged mode's :clash HS-CLASH) and an `unported!` entry
  for each of their own (HS-BK-TICK, HS-BK-HIT, HS-DMG-MULT, HS-STEP-DIST, HS-TIP-NOW-P, HS-SP-GAIN-MULT, HS-R-LINK-MOVE, HS-BK-CLASH);
  the Bankai moves' hooks and :seg-fns stay unresolved (`MoveCall`'s `unported!`), and HS-AWAKEN-CINE and the Bankai's five Kikon
  cinematics are not in `HsCine` yet: all Task 4's.
- Generic sides: `combat::Hw.min` (HITWIN-MIN, read by HS-KIN-MULT / HS-KIN-NOTE); `fighter::pull_opp_to` (moved from ichigo, fighter.lisp
  PULL-OPP-TO since R11); `debug::force_cmd` takes `q` / `f` with no button (FORCE-CMD's GETF), `set_field` writes `HSS-BOUND`,
  `HSS-BIND-ARM`, `HSS-UNBIND`; `duel-tools replay` applies `E hisagi-reset`; `REGISTRY`, `REG` and Ichigo's `HZ_HOOKS` are `static`.
- **`kit::find_move` returns the registry's move** (DIVERGENCES §2's row closed): `var/moves/NAME#0` when moves.json has one (a kit's
  derived copy elsewhere, or a move in no kit: Hisagi's dormant MAKI, HODOKI, MODOSHI), else the kit's own entry; a `var/<table>/` copy
  (`*hs-k1-scaled*`, Yamamoto's `var/ya-reach-copies/` and `var/ya-garb-copies/`) is never it. For the 7 Yamamoto names that had a
  `var/` entry first, the rule now gives `yamamoto/bankai/NAME`, which is the registry's object (no `var/moves` entry for them); no caller
  passes those names before M4b, so M4b's first caller is their check. Every caller today reads `ns_next` / `sa` / a hit window, equal
  in both copies of a Kenpachi move; the 22 / 20 gates are unchanged.
- `E core-start`'s lower-case key lookup on his moves: no gate row reaches one before its stop (trial-sp-kits-kenpachi's 30
  `E core-start 1 :HS-N1A` come after its step 2120), so `tests/hisagi.rs` `core_start_keys` checks it: every move of his three kits is
  found by `kit_move` under its printed key lower-cased (TR-MOVE-KEY's `:HS-…`), the same move.

### 3.2 The gate (Step 4): the 15 cvc, the 5 cvctag-h and the 5 trial traces, brainless

`NAMES="…" tools/port/replay-gate.sh --allow-unported`, and again with `--snap`: the same 25 rows both ways, no DIVERGED.

| trace | result | stop step | stop symbol (tick) |
|---|---|---|---|
| cvc-kh-s1 | UNPORTED | 9250 | HS-AWAKEN-CINE (8950) |
| cvc-kh-s2 | UNPORTED | 8434 | HS-AWAKEN-CINE (8134) |
| cvc-kh-s3 | UNPORTED | 9049 | HS-AWAKEN-CINE (8749) |
| cvc-ih-s1 | UNPORTED | 5855 | HS-AWAKEN-CINE (5555) |
| cvc-ih-s2 | UNPORTED | 10635 | HS-AWAKEN-CINE (10335) |
| cvc-ih-s3 | UNPORTED | 7475 | HS-AWAKEN-CINE (7175) |
| cvc-hk-s1 | UNPORTED | 8726 | HS-AWAKEN-CINE (8426) |
| cvc-hk-s2 | UNPORTED | 8693 | HS-AWAKEN-CINE (8393) |
| cvc-hk-s3 | UNPORTED | 9724 | HS-AWAKEN-CINE (9424) |
| cvc-hi-s1 | UNPORTED | 7031 | HS-AWAKEN-CINE (6731) |
| cvc-hi-s2 | UNPORTED | 7087 | HS-AWAKEN-CINE (6787) |
| cvc-hi-s3 | UNPORTED | 10460 | HS-AWAKEN-CINE (10160) |
| cvc-hh-s1 | UNPORTED | 8369 | HS-AWAKEN-CINE (8069) |
| cvc-hh-s2 | UNPORTED | 8802 | HS-AWAKEN-CINE (8502) |
| cvc-hh-s3 | UNPORTED | 9917 | HS-AWAKEN-CINE (9617) |
| cvctag-kh | UNPORTED | 11212 | HS-AWAKEN-CINE (10912) |
| cvctag-hk | UNPORTED | 7391 | HS-AWAKEN-CINE (7091) |
| cvctag-hi | UNPORTED | 6130 | HS-AWAKEN-CINE (5830) |
| cvctag-ih | UNPORTED | 10635 | HS-AWAKEN-CINE (10335) |
| cvctag-hh | UNPORTED | 6573 | HS-AWAKEN-CINE (6273) |
| trial-sp-kits-kenpachi | UNPORTED | 2120 | HS-BK-TICK (1) |
| trial-sp-kits-ichigo | UNPORTED | 80090 | HS-BK-TICK (1) |
| trial-sp-kits-hisagi | UNPORTED | 8320 | HS-BK-TICK (1) |
| trial-sp-costs | UNPORTED | 13800 | HS-BK-TICK (2401) |
| trial-sp-xch-r4 | UNPORTED | 1 | HS-BK-TICK (1) |

- Each cvc / cvctag row stops at the step its awakening starts the Bankai's cinematic (the trace's `P… AWAKEN` line), the Shikai whole
  before it: every Shikai Kikon cinematic played in them (HS-KARE-CINE at cvc-hk-s1 4601, HS-KARI-CINE at cvctag-hk 4646, …) replays.
- The trial rows stop at the first step a trial puts him in the Bankai (`E form 0 :BANKAI`), every Shikai trial before it OK.
- **trial-sp-xch-r4 is the Bankai, not the Shikai** (its first trial: `E form 0 :BANKAI`, P1's `HS-R-J1` against Kenpachi's Shikai
  `KE-S-AS1`), so it stops at step 1 on HS-BK-TICK; the plan's "OK whole" for it is Task 4's (the ranged mode's tick, :dmg-mult, :hit,
  :sp-gain-mult, :unscaled).

### 3.3 Deviations

- **The Shikai's three Kikon cinematics' step events are ported here** (the plan gave every cinematic's step events to Task 4): the cvc
  rows play HS-KARE-CINE / HS-KARI-CINE / HS-RAIDEN-CINE before the awakening, and their AT events move the actors (the staging's
  CINE-PLACE, 刈れ's FACE-EACH-OTHER at f84 and its three flash steps at f120-128, 刈's five cuts and its pass at f70), which show in H and
  B: without them each row would diverge in its first Kikon instead of stopping at the awakening. Their DURING forms write no sim state.
- 83003 is ported although R9 excluded it: the frozen code sets up Ichigo (`(setup :ichigo 8.0)`, hisagi.lisp 1384; the docstring's
  Yamamoto is stale). 83007 sets `(fighter-queued f) :sig`, so `Queued::Sig` and MOVE-COMMANDS' L release (fighter.lisp 804-805,
  `try_kit_command_with`: TRY-COMMAND's WITH) are ported; no live press latches `:sig` (the release is reached only by 83007). The
  rest of 83000-83999 is Task 4's / M5's. (Fix round 1, the lead's ruling.)
- HS-KAZA-TICK's `(decf (anim-time an) 1/60)` (a hold frozen while a catch holds the K) has no look event; the windmill is dormant
  under the core system (no L press), so no trace or scene reaches it.

## 4. The Bankai, his cinematics' step events, his debug range (Task 4)

### 4.1 What is ported

- `rs/duel-sim/src/hisagi/bankai.rs` (hisagi.lisp 1077-1328): HS-DIST-MULT, HS-STEP-LENGTH / HS-STEP-DIST, HS-BIND-EVEN / HS-BIND-CLASH /
  HS-BK-CLASH, HS-BIND-START! / -END!, HS-DMG-BASE / HS-DMG-MULT, HS-SP-GAIN-MULT, HS-TIP-NOW-P, HS-BK-HIT, HS-R-LINK-MOVE, HS-BK-TICK
  (with HS-TRACE-LINE, `Match.hs_trace` = `*hs-trace*`), and the moves' hooks HS-R-PUSH, HS-R-WA-PUSH, HS-R-TATAKI-PUSH, HS-R-J3-PUSH,
  HS-B-YOSE, HS-B-HOOK, HS-B-DRAG, HS-R-AME-AIM (KUSARI-AME's :tick) and the :seg-fns HS-R-LINK-SEG, HS-B-HOOK-SEG. `REG`'s ranged table
  (`*hs-r-hooks*`) and bind table (`*hs-bk-hooks*`) hold them; Task 3's `bankai_stubs` are gone. HS-BIND-CLASH reads the opponent's HSS
  without attaching one (`(hss o)`: an attached HSS would show in his B line). HS-DMG-BASE reads the window's first volume:
  `combat::Hw.vol` (HITWIN-VOLS' first) is new.
- `hisagi/cine.rs`: `HsCine` has his nine DEFCINEs (HS-AWAKEN-CINE 168 / 150, KARE, KOSA 150 / 130, KOSHU 180 / 150, KUBIKAKE 150 / 125,
  RAIDEN, KARI, KAGI-GARI 150 / 128, KUSARI-AME 150 / 128) and the step events that write sim state: KOSA's and KUSARI-AME's staging
  (7.0 m); KOSHU's staging (0.75 m), the victim faced 3.0 m off, its haul f8-29 (`(when step-p …)`: FACE-EACH-OTHER V A at HS-KG-HAUL-D)
  and f30's HS-ROUND behind him; KUBIKAKE's staging (3.4 m), the heave f58-81 (HS-KUBI-ARC: the victim's x, z and y) and f100's
  FACE-EACH-OTHER (no kit plays 首掛: Shikai's `:kikon-cines` lists 刈れ / 刈 / 綴雷電); KAGI-GARI's staging (1.4 m), the victim faced
  4.5 m off and its haul f32-50. The awakening has no sim event (its AT / DURING forms are the model's body and weapon, clips, shots,
  the grade, sounds). No DURING form of the nine writes sim state, so `cine::draw` has nothing of his and DIVERGENCES §1's DURING row
  is unchanged.
- `hisagi/debug.rs` (HISAGI-DEBUG): every HISAGI-TEST k 0-99 (10-18, 22-24, 30, 31, 40-48, 50-99 new; any other k the probe lines only:
  20, 21, 25-29, 32-39, 49 log just the two lines, as 83020 / 83021 in the frozen build; `*hs-trace*` off at every test's start),
  83300+k / 83400+k (the ranged kit's dealt / taken x: `(find-kit :hisagi :bankai)` only, as the Lisp), the switch routes 83550-83559 and
  83590-83799 (the Lisp's `(< c 83800)` branch below 83600: `(mod (- c 83600) 100)`; 83500-83549 / 83560-83589 are hisagi-stills.lisp's
  narrower strip ranges, looks), 83815 / 83816 (STEAL-SCENE-FS! / STEAL-FS-LINE, core-sim.lisp, ported here), and the fallback
  `duel hisagi: no debug command N`. Still `unported!`: 83800-83810 (HISAGI-RANGE-SCENE, cpu-hisagi-range.lisp: Task 5), 83811-83814
  (PRACTICE: M5) and hisagi-stills.lisp's still ranges (83901-83904, 83910-83978, 83980-83998: looks).
- `debug.rs` 74904 (ICHIGO-DEBUG: P1's two NS3 clones): trial-sp-costs' WAVE clone replay sends it after Hisagi's rows (step 21790);
  ported as Ichigo's function beside 74007.
- Generic: TIME-UP calls BIND-RESOLVE! on P1 (`gauges::bind_resolve`), FIGHTER-SYSTEM calls `(unless *cine* (bind-step! a :release))`
  before the guard lock; both are no-ops for every live kit (no form's data names a :bind hook, the frozen Bankai's included: §28.4
  removed §17's bookkeeping), and the Hisagi guard in flow.rs with its `bind-resolve!` stop is gone. `no_kit_arm_in_generic_modules`'
  ALLOWED loses the time-up line and the `"HS-TICK"` stub line (14 → 12). `flow::stub_tick` keeps YAMA-TICK only; `replay-gate.sh
  --stubbed` is `--stub YAMA-TICK --mask 'yss-'`.

### 4.2 The gate (Step 4)

`tools/port/replay-gate.sh` (default set: M1's 22 + the 15 cvc + the 5 cvctag-h + trial-sp-kits-kenpachi / -ichigo / -hisagi,
trial-sp-costs, trial-sp-xch-r4): **47 OK**; `--snap`: **47 OK**; `--wasm`: **47 OK**. No row needs `--allow-unported`. The old gates:
`--live` 20 OK; `duel-tools cvc --check cvc-tag.txt` 88 lines equal. `duel-tools` `hisagi_bench_allocs`: 0 allocations in the battle
steps of cvc-hk-s1 (24,480), cvc-hh-s1 (22,920) and cvc-hi-s1 (20,040) under the brainless `--bench` driver.

### 4.3 Host checks

`tests/hisagi.rs` (35 tests) now holds 193 of hisagi.lisp's 214 checks: the Bankai's 83 (`bankai_kits`, `bankai_moves`, `bind_even_pure`,
`bankai_switch_on_stand_ins`, `bankai_pointer_and_as`, `bankai_dead_zones_and_annulus`, `bankai_tip`, `bankai_links_and_volumes`,
`bankai_r_cancel`, `bankai_step_length`, `bankai_kin`, which also completes 1049 / 1051's HS-DMG-MULT halves). Not here: 18 checks of
drawn reaches, lashes, let-outs, grips, reels and clip marks (Task 7), 1007 / 1110 (the HUD's labels and tags: Task 6) and 400 (`fboundp`
of functions the Lisp removed). sim.lisp's test binder kit: 21 of its 22 checks in `tests/fighter.rs` `test_binder_kit` (its hooks put
on a stand-in kit row of the match's table; 84, REGISTER-KIT's roster check, needs a test kit in the data). Also not Lisp checks:
`form_change_clears_the_chain` (Review Focus 1), `kubikake_cine_step_events`, `bankai_cinematics`, `bankai_debug_scenes` (83010's / 83012's probe lines equal to
`quiet-83010.log` / `quiet-83012.log`), `hisagi_bench_allocs`.

Not host-tested: the mid-scene probe lines of `hud-hs.log` (test 10 at t 539, test 12 at t 599) and `forms-hisagi.log` (test 10 at
t 79, test 12 at t 159), which carry the earlier scenes' state (a stale `d`, `k 6`); only quiet-83010's / quiet-83012's t 0 lines are
compared. The lead carries them to Task 7's merged gate (`draw --check --log` of those scenes).

`form_change_clears_the_chain`'s oracle is the frozen Lisp itself: `rs/duel-sim/tests/fixtures/hisagi-oracle.lisp` loads
`build/simgate/duel.fas` (prelude.lisp's SG-INIT), runs six cases through HISAGI-DEBUG, AWAKEN!, RESET-ROUND and SIM-STEP-LEAN, and prints
every HSS slot and HS-HASH's string; the port prints the same 13 lines. What the Lisp keeps across a change is DIVERGENCES §1's new row.
The same fixture plays 首掛 (HS-KUBIKAKE-CINE) from 83000's scene and prints both actors' x y z yaw after each frame with a step event;
`kubikake_cine_step_events` prints the same 26 lines. Every other cinematic of his is played in the 47 rows (`cine HS-…` lines in the
traces: AWAKEN 26, KARE 33, KARI 6, RAIDEN 5, KOSA 12, KUSARI-AME 22, KAGI-GARI 27, KOSHU 3), so their step events are keyed by H / B.

### 4.4 Deviations

- **HISAGI-ACC-LINE is not ported.** It prints the gate's PACE counters (`*pacing*`), which no port keeps (gate.rs: the gate's log
  rows, the cups and Ichigo's lines are not ported either); no key file holds a `duel hisagi seed` line, so nothing can check it.
  PACE stays `// pace:` comments.
- Debug 74904 (Ichigo's) is ported: trial-sp-costs needs it to be OK whole.
- The new Bankai checks were written after the port (the traces drove it: the first run of his 25 rows after the hooks and cinematics
  were in gave 19 OK, 5 stopping at TIME-UP's `bind-resolve!` (cvc-kh-s3, cvc-ih-s2, cvc-hi-s3, cvctag-hi, cvctag-ih: time-ups) and
  trial-sp-costs at 74904); the RED is the test file against the base tree (`bankai` module missing: it does not compile).

## 5. Hisagi's CPU (Task 5)

### 5.1 What is ported

- **The five styles a strategy names** (`cpu/hisagi_range.rs`, `hisagi_ih.rs`, `hisagi_hk.rs`, `hisagi_own.rs`; `style::resolve`):
  HISAGI-RANGE-STYLE, HISAGI-MERGED-STYLE, HISAGI-IHR1B2A0-STYLE, HISAGI-HK-STYLE and HISAGI-OWN-STYLE.
  - Their state in `StyleState` with the recorder's encodings: HRS, HMS, HKS (`:include` HMS), HBS (`:include` HKS) and IHX, with
    nested `#HRS{…}` / `#KKS{…}` or NIL.
  - The `-p` predicates accept subtypes (`hms()` / `hks()`), each top-level style keeps the Lisp's own fresh rule, and an inner style
    (merged → range / KEN-KI, IHX → range, HK → merged, OWN → HK) runs on its sub-struct, never through `take_style`, so a :KEEP-STATE
    entry is never overwritten.
  - HISAGI-IHR1B2A1-STYLE is not ported: no strategy names it.
- **The :command hook seen by the CPU** (M2_NOTES §12's carry): `core_ai::cpu_q_move(m, e)` at the Lisp's with-E sites, CAI-NEUTRAL's
  finish, STRAT-FEATS (both sides), MC-SIDE-SETUP (both sides) and the styles. KEN-KI-STYLE's reads keep no E, as the Lisp's.
- **CAI-DSWITCH's arms** (the strategies' :DSWITCH / :DSWITCH-MAP, HR-GAP's switch, HMS-SHIKAI-SWITCH) on M2's CAI-DSWITCH.
- **Debug 83800-83810** (HISAGI-RANGE-SCENE) in `hisagi_range.rs`, dispatched from `hisagi/debug.rs`, on Task 4's HS-AWAKEN-NOW!.
- **44 style knobs** typed from tuning.json.
- **A Lisp bug ported as a bug** (DIVERGENCES §1): MC-NEUTRAL's SECOND is ECL's LOOP MAXIMIZE of nothing, 0, so a tied search defers
  under `*mc-sure*` (`mcts::mc_defer_p`). Proven in the frozen image at cvc-hh-s2 tick 5447 (all ten estimates -0.066); M2's reading
  diverged there, at cvc-hh-s3 9095 and at cvc-hh-s1-hard 3366.

### 5.2 The gate (Step 4, on the merge with Task 4)

| check | result |
|---|---|
| `replay-gate.sh --live` (20 + Hisagi's 28: 15 cvc, 5 cvctag-h, 5 HARD + HK EASY, vs-hisagi / vs-cpu-hisagi `--inject-side 0`) | 48 OK |
| `--live --snap` | 48 OK |
| `--wasm --live` | 48 OK |
| `replay-gate.sh` (the default 47) | 47 OK |
| `duel-tools cvc --check $ORACLE/cvc-tag.txt` | 88 lines equal |
| `duel-tools cvc --pairs kh,hk,hi,ih,hh --check $ORACLE/cvc-tag-h.txt` (debug 2102, then 2012 / 2041 / 2018 / 2002 / 2004) | 193 lines equal |
| `live_allocs_hisagi`: the 20 Hisagi cvc rows, both CPUs on | 0 allocations in every battle step (15,480-25,320 steps a row) |

### 5.3 The HARD paths reached (R7's table against the Rust run)

Counted in the Rust run itself (each row's commands run live, a counter at every brain step: a plan is `mc_plan[5k]` 0 → 1, a
deferral a change of `mc_next[k]`; `Search.mc_stats`' jobs and rollouts), against §1.5's table counted off the key:

| trace | plans P1 / P2 | jobs (`mc_stats[0]`) | rollouts | deferrals P1 / P2 | §1.5 (plans, jobs, deferrals) |
|---|---|---|---|---|---|
| cvc-hk-s1-hard | 0 / 0 | 0 | 0 | 0 / 0 | 0, 0, 0 |
| cvc-kh-s1-hard | 0 / 0 | 0 | 0 | 0 / 0 | 0, 0, 0 |
| cvc-hi-s1-hard | 6 / 0 | 6 | 12 | 11 / 0 | 6 / 0, 6 / 0, 11 / 0 |
| cvc-ih-s1-hard | 0 / 5 | 5 | 10 | 0 / 19 | 0 / 5, 0 / 5, 0 / 19 |
| cvc-hh-s1-hard | 0 / 1 | 1 | 2 | 199 / 218 | 0 / 1, 0 / 1, 199 / 218 |
| cvc-hk-s1-easy | 0 / 0 | 0 | 0 | 0 / 0 | 0, 0, 0 |

Equal on every row. So the HARD decoupled-UCT search (each plan and each deferral follows one: 6 + 11, 5 + 19, 1 + 417), the
`*mc-sure*` deferral (with the LOOP MAXIMIZE tie) and the HARD full-sim jobs are keyed by the live gate's A lines.
`duct_search_matches_the_lisp` and `hard_defers_on_a_thin_margin` stay as host tests besides.

### 5.4 Deviations

- `hard_defers_on_a_thin_margin`'s expectation reads SECOND as `mc_defer_p` does; `mc_sure_reads_loop_maximize_zero` is new.
- `snap_rollout_keeps_unported` (duel-tools) now cuts on the masher (`masher-step`, M5); its Hisagi stop is ported.
- `live_first_step_matches_the_key` also checks cvc-hk-s1, cvc-kh-s1 and cvc-hh-s1 by their brain fields (the judgement dump holds
  M2's 15 rows: their 30 cue checks are counted).

## 6. The look hook table, his body and his HUD bits (Task 6)

### 6.1 The look registry (M4a-R4)

`rs/duel-look/src/kits.rs`:
- **`LOOKS: &[(&str, Look)]`** is the one place a look symbol is bound to a function. `Look` has one variant per hook point (`Draw`,
  `Pose`, `HitFx`, `ArmoredFx`, `Planted`, `VictimLook`, `BodyAlpha`, `Charge`, `Deck`, `HudTag`, `MeterLabel`) plus `Aura`.
- **`LookHooks`** holds the eleven `Option<fn>` fields, the kit's `:aura` function, and an `unported` bitmask:
  - `None` with the bit clear is KIT-HOOK's NIL;
  - `None` with the bit set is a Hisagi / Yamamoto look not ported yet, and its site keeps its old `look_unported` text;
  - any other unresolved symbol fails the load. A kit's upper-case `:aura` is checked the same way; a lower-case one is VFX-AURA's
    own kind.
- **`LookTable`** is `[[LookHooks; NF]; NC]` by (Character, Form), the sim `KitTable`'s twin. It is resolved once in
  `LookTable::new`; `of(m, e)` / `get(KitId)` index it. No look site reads `kit.hooks` per frame, and DRAW-AURA's crossfade carries
  the resolved function (`fx::Aura`), not a string to look up.
- **The brief named `look_hooks(kit) -> &'static LookHooks`.** A `&'static` from a `&Kit` needs either a global cache or a per-frame
  resolve, so the table is held by `FighterLooks` and `Web` instead (Task 6 review: accepted).
- **The kits' knobs and per-side state** are `KitKnobs` / `KitState`. Kit cinematics' looks go through `cine_at` / `cine_during`.
- **`tests/kits.rs` `no_kit_arm_in_generic_looks`** fails if any of the five generic look modules (`draw/fighter.rs`, `hud/webhud.rs`,
  `canvas.rs`, `fx/feedback.rs`, `cine/mod.rs`) contains:
  - a `"KEN-`, `"ICHIGO-`, `"HS-`, `"HISAGI-`, `"YAMA-` or `"YAMAMOTO-` literal;
  - a `CineName::` kit arm;
  - a `.hooks.` read;
  - a kit module path.

### 6.2 His bodies and weapons

`mesh::PORTED` is `[("kenpachi", []), ("ichigo", []), ("hisagi", ["hs-orb"])]`. It selects:
- the bodies (`hisagi`, `hisagi-bankai`);
- the kits' weapons (`kazeshini`) and `:intro-weapon` props (`hs-sealed`);
- the weapons a character's own look draws that no kit names (`hs-orb`).

No mesh builder was needed. `meshes_match_key` over the 95 scenes:
- 453 ids in scope, 363 drawn;
- his 85 meshes all drawn; 477,900 floats, 1,216 not bit-equal, worst 1.84e-16 (near-zero long-float `pi` noise, M3A_NOTES §3).

The test reads each scene's ids through its `.log`'s `draw mesh` lines. It fails naming any scene whose image numbers the meshes
unlike meshes.json; Task 1's first strips scenes did, before they were re-recorded.

`art_lisp_reach_matches_the_art` covers his three forms:
- `*hs-strike-reach*` both ways and `*hs-grip*`, both read from tuning.json;
- 84 links.

`fk_matches_key` already covered his 139 `hs-*` clips.

### 6.3 His HUD bits

`rs/duel-look/src/hud/hisagi.rs`:
- HS-HUD-TAG and HS-BK-HUD-TAG (`HudTag`);
- HS-HUD-LABEL (`MeterLabel`);
- HS-DECK (`Deck`: the dot above the thumb, lit with the sickle in hand).

All read `Match.hss` without writing; a fighter without HSS reads the defaults. The Bankai's seals 散 / 聚 and 鎌 / 絞 need no code:
`hud/data.rs` `seals` picks `*lhud-fighters*`' "FUSHI NO KOJO RANGED" / "... BIND" rows by the plate form plus the tag (RANGED /
BIND, its " KIN" stripped). Debug 2325 (the deck scenes' setup: Ichigo vs Kenpachi 3.5 m, P1's flash step full, `*one-hand*`) is
ported in `duel-sim/src/debug.rs` `deck_scene`; 2322-2324 stay unported.
- **`hud::hisagi::tests::tags_and_deck_follow_his_state`** checks every tag on each sickle state, mode and unlock, and the dot's place
  and colour.
- **The draw key**, with `--arrays hb,hk`. Every Hisagi frame stops at M3b-R1's gate in `draw_fighter` ("a Yamamoto / Hisagi fighter's
  look"), so the comparison ran with a local, uncommitted patch to `duel-tools draw` that ignores the look's `look_unported` (the sim's
  still stops):
  - `hud-hs` frames 0-535: `draw OK hud-hs 108 [hb,hk]`, `--exact`, 0 allocations. These are the Shikai's plate, tag 風死 · IN HAND,
    the seals 投 / 刈 / 雷 and the review states 2440-2446.
  - `deck-83000`: `draw OK deck-83000 120`, `--exact`, 0 allocations (the sickle dot).
  - A mutation proves both checks: the tag as OUT gives hud-hs frame 0 hb[1440] 399.848 against 391.848; the dot's blue at 0.8 gives
    deck-83000 frame 5 hb[4992].
  - **These wait for Task 4's sim:** `hud-hs` from frame 540 (debug 83010 / 83012, the Bankai's and the bind's tags and seals), and
    `deck-83010` (debug 83010) whole.
  - **They wait for the gate's lift (Task 7) to run without the patch:** all three.

### 6.4 The startup heap (M4a-R2)

`tools/port/build-web.sh duel-app DIST release`, then the wall-clock `startup:` line of page-smoke row 1. All figures are the wasm
memory.

| tree | startup |
|---|---|
| main 6210c335 (§1.1) | 106.7 MB |
| 780fb25e (Tasks 2, 3, 6 Steps 1-3 merged) | 109.2 MB |
| b34857c3 (Task 6b) | 109.3 MB (three runs: 109.3, 109.4, 109.3) |
| b34857c3 with `PORTED` without hisagi (diagnostic build) | 106.6 MB (two runs) |

- **What grew:** the whole +2.6 MB is his 85 meshes, built at startup (Step 2). Task 6b's HUD bits add about 0.1 MB.
- **The gate:** the measurement came in under page-smoke's old 110 MB, 0.7 MB to spare. Its row 1 failed once at a load average of 40
  and passed alone.
- **The lead's ruling (M4a-R2, 109.3 + 4):** the growth is needed (his meshes), so page-smoke's limit is now 113.3 MB, passed as
  `--max-heap` to every `tools/run.mjs` run in `tools/port/page-smoke.sh`. It may never go above 128.0. run.mjs's own default stays
  110, the frozen page's.
- **page-smoke on b34857c3:** 13/13, then 12/13 at load 40 (row 1), then row 1 alone PASS.

## 7. HISAGI-DRAW (Task 7)

### 7.1 What is ported

- `rs/duel-look/src/draw/hisagi/` (hisagi-draw.lisp, every function under HISAGI-DRAW, by hand):
  - `mod.rs`: the tables (`Knobs`, read from tuning.json: the `*-V` tables as extracted, `*hs-curtain-v*` / `*hs-bundle-rest-v*`
    flattened as the Lisp does, K1's reach through `kit::find_move`), the look globals (`HsLook`), %HS-LETOUT!, HS-POSE, HS-LK! /
    HS-KB-LK! / %HS-LK-R, %HS-GEO!, HS-FLIGHT-CODES, %HS-KAZA-POINT, HISAGI-DRAW, HS-TIP-FX, and the four hisagi-cine.lisp helpers
    HISAGI-DRAW calls (HS-CINE-OF by the script's name, %HS-CINE-LOOK!, HS-KARE-CODES, %HS-FR-FROM).
  - `chain.rs`: %HS-BLACK-KITE, VFX-HS-CHAIN, %HS-CHAIN2, %HS-COIL, %HS-WRIST-COIL / %HS-WOUND, %HS-KB-WRAP, %HS-SPARKS,
    %HS-BOLT-SEG / %HS-VOLT, %HS-LO-TRAIL.
  - `shikai.rs`: %HS-POINT, %HS-PLACE!, %HS-HAWSER, %HS-DRAW, %HS-HODEN-BURST, %HS-ZAN, %HS-KIN, %HS-TSUMUJI-CUTS.
  - `bankai.rs`: HS-TIP-BAND, %HS-CAR!, %HS-REST-POLAR!, %HS-LASH-OF / %HS-LASH-TIP!, %HS-CURVE!, %HS-CUBIC-CHAIN, %HS-TRAIL,
    %HS-GLINT, %HS-WAVE-SET!, %HS-CURTAIN-DRAW, %HS-BUNDLE, %HS-TIE, %HS-BK-MASK, %HS-BK-STRIKE, %HS-GRIP-CHAIN, %HS-ORB-DRAW, %HS-CRACK,
    %HS-G-LOOK.
- `kits.rs`: `LOOKS` gains HISAGI-DRAW, HS-POSE, HS-TIP-FX; `KitKnobs.hs`, `KitState.hs`. The hook signatures carry what his hooks
  read: `DrawFn` takes a `DrawIn` (E's model mutable: TSUMUJI zeroes the blade's trail count before DRAW-FIGHTER's push; the opponent's
  joints as they stand, `(model-joints (model o))`; the mesh ids and `*toon-body*`'s feet lane for DRAW-WEAPON :kazeshini / :hs-orb),
  `PoseFn` takes the `Sides` (HS-LK!'s `(pos-of o)` is the drawn place under SLOW-DRAW). Kenpachi's and Ichigo's adapters pass the same
  values as before.
- `fx/stamps.rs`: `:tip` (30, %ST-TIP); kinds 17-22 / 25-29 are Yamamoto's (M4b) and stay not ported. `fx/shapes.rs`: +PAL-JADE+ (13).
  `fx/hazard.rs` / `fx/vfx.rs`: nothing of his (his three kits have `:aura` NIL, he spawns no hazard with a look).
- `draw/fighter.rs`: M3b-R1's Kenpachi / Ichigo gate is lifted in a match for a fighter whose body is built (Hisagi); on the menus it
  stays (Task 10's), and Yamamoto, whose body is not built, keeps `a Yamamoto / Hisagi fighter's look (M4)`.

### 7.2 State layout

hisagi-draw.lisp's 53 `defvar`s are one `HsLook` in the Lisp's layout, not one struct per side: most are single globals both fighters
share (`*hs-grip-v*` [2], the last draw's seconds, is read by whichever fighter poses next; `*hs-lo*` [0-7], written by HS-POSE, is read
by the same fighter's draw right after), and the per-side ones (`*hs-orb-v*`, `*hs-car*`, `*hs-car-clip*`, `*hs-grip-v*` [0-1]) are
side-indexed inside as in the Lisp, so a mirror reads exactly what the Lisp reads. The scratch vectors written before they are read in
every call (`*hs-v*`, `*hs-w*`, `*hs-q*`, `*hs-wd0*` …) are locals. `chain_black` / `chain_ink` persist (HISAGI-DRAW leaves
`*hs-chain-black*` at 1 after a Shikai draw, which his cinematics' looks read: Task 8). A clip's name (CLIP-NAME, his tables' key) is
his clips' addresses, sorted at load.

### 7.3 Scenes (lane-local, before Tasks 4, 5, 6b and 8 merge)

- Step 1: the three Shikai scenes first stopped on 6b's `:hud-tag`; with local stubs of 6b's four hooks (never committed) they stopped
  on `a kit's :pose hook (M4)`, as expected (the pose check runs before the draw's).
- Step 2, `--exact`, arrays fu, p, dq, fxa, fxb, ft, rng (ui / hb / hk are 6b's HUD): quiet-83000, quiet-83001, quiet-83002 equal on
  every array (largest error 0), sound 121 `.au` frames bit for bit, vpad 600 reads, 0 allocations a frame (steps and `draw_frame`).
  forms-hisagi equal on its frames 0-70 (the Shikai), then stops on Task 4's debug 83010.
- Not reachable lane-locally: the battles and portrait-2041 stop at frame 0 on `:intro-weapon` (Task 8's), deck-83000 on debug 2325,
  strips / sheets / cinematics on their 839xx commands (Task 4 / 11), quiet-83010 / -83012 on the Bankai (Task 4), select-2404's SELECT
  frames are Task 10's. Step 3 (the Bankai's draw path) is ported against the Lisp and compiles clippy-clean, unkeyed until the merged
  gate (Step 4).

### 7.4 The merged gate, part 1 (Tasks 4 and 6b merged; Task 5 not yet)

- Merge of bevy-m4a (32773957): kits.rs keeps both sides (`DrawIn` / `PoseFn` and HISAGI-DRAW / HS-POSE / HS-TIP-FX; 6b's HS-HUD-TAG /
  HS-BK-HUD-TAG / HS-HUD-LABEL / HS-DECK and the `:aura` resolved once); 6b's code needed no change for the new signatures.
- `LATER` drops `HS-` / `HISAGI-`: every look symbol of his three kits is in `LOOKS` now, so a missing one, a look `:hooks` key or an
  upper-case `:aura`, fails the load instead of being marked unported. His three forms' `:aura` is NIL (no aura function to check).
- `duel-tools draw --check --exact`, every array (fu p dq fxa fxb ui ft hb hk rng), largest error 0, sound bit for bit, 0 allocations a
  frame (steps and `draw_frame`): quiet-83000, -83001, -83002, quiet-83010 (the ranged mode: the orb, the curtain on the carousel, the
  neck bundle, 7.3 M floats), quiet-83012 (a bind: the noose and the held chain, 8.5 M floats), forms-hisagi (all 10 frames), hud-hs
  (133), deck-83000, deck-83010.
- `--log` (now also printing a command frame's `duel probe …` lines from the match log, which the run drops after the frame): hud-hs's
  six probe lines (t 0, t 539, t 599) and forms-hisagi's six (t 0, t 79, t 159) equal to the key's `.log`, line for line.
- select-2404 stops at frame 60 on SELECT's sound (Task 10's), before its match: its fight frames are not reached.
- Waiting for Task 5: the battle scenes, portrait-2041 (and Task 8's `:intro-weapon` / cinematic windows), Step 5.

### 7.5 The intro's prop (`:intro-weapon`, the lead's ruling: Task 7 takes it from Task 8)

- `cine/mod.rs` INTRO-WEAPON (cinema.lisp): the kit's `:intro-weapon` (prop frames) in hand on frames 0 .. frames - 1 of E's part of the
  intro (A from cf 0, V from cf 120), then the kit's weapon; generic, no kit named. A prop or weapon whose meshes are not built
  (Yamamoto's `ya-cane`, M4b) is still reported as not ported.
- Hisagi's `hs-sealed` (70 frames): battle-2041 (Hisagi P1), battle-2012 (P2), battle-2018, battle-2004 and portrait-2041 equal on every array `--exact` over frames
  0-300 (the intro whole), 0 allocations; the run stops at frame 301 on `style HISAGI-OWN-STYLE` (his CPU, Task 5).

### 7.6 The merged gate, part 2 (Task 5 merged): the battles and Step 5

- **Up to his first own cinematic**, `--exact`, every array, sound bit for bit, 0 allocations: battle-2004 (frames 0-4541: 361 keyed,
  16.7 M floats), battle-2012 (0-7507: 361), battle-2018 (0-6129: 404, Ichigo's IC-HEAVY-KIKON-CINE window 3251-3461 included),
  battle-2041 (0-4945: 361), and portrait-2041 whole (61 frames, 0-1800). The keyed battle frames there are the intro and the Shikai
  fight (every 10th frame to 3600, CPU vs CPU with his CPU); no drift was found in draw/hisagi/.
- **Past his first own cinematic nothing compares yet**: `duel-tools draw --skip A-B` (new, repeatable: those keyed frames replayed, not
  compared) over each HS-KARE / HS-KARI / HS-AWAKEN / HS-KAGI-GARI / HS-KUSARI-AME window still fails on the first keyed frame after
  it (battle-2004 4722, -2012 7688, -2018 6298, -2041 5096): the sound's pitch jitter and voice ids (`id 9280` against the key's 9763:
  the window's ~480 sound ids the key played) and the camera / fx state differ, because the windows' looks (AT / DURING sounds,
  shots, effects) are Task 8's. So the Bankai in a match (the lashes, the bundle, the noose on a hit) and HS-TIP-FX's `:tip` / `:hs-tip`
  are first keyed after Task 8; the Bankai idle / bind looks are keyed by quiet-83010 / -83012, deck-83010 and hud-hs (§7.4).
- The full runs' "allocs 4-5" before a window's mismatch are the tool's own: the failing frame's `format!` of the mismatch message
  (traced with a backtrace on the counting allocator, not committed); every frame before it, 0.
- Step 5: duel-app `tests/alloc.rs` `hisagi_frames_allocate_nothing`: debug 83015 (a Hisagi mirror, CPU vs CPU, both awakened)
  through `Game::frame` + `copy_frame`, 600 frames after a 300-frame warm-up: 0 allocations.
- A Kenpachi vs Hisagi match no longer stops (his intro, draw and CPU all ported), so duel-app `tests/game.rs`
  `unported_surfaces_on_page` and `tools/port/page-log-check.sh` row 2 take Yamamoto (`?p2=yamamoto`, M4b) as the pick that stops:
  `stopped: unported a kit's :intro-weapon or weapon whose meshes are not built (Yamamoto's cane: M4b)`, logged once, the page draws on.
- Old gates: draw --exact 60 of 61 (cine-ic-kessa-getsuga 2.05e-7), 0 allocations; page-smoke 13/13 (startup heap 105.4-109.7 MB
  across its rows, under the 113.3 gate); page-log-check rows 1-9; cargo test --release --workspace 416 / 0 / 3; clippy 0 (also
  --release, wasm32).

## 8. His nine cinematics' looks (Task 8)

### 8.1 What is ported

- `rs/duel-look/src/cine/hisagi.rs` (hisagi-cine.lisp, by hand): the AT and `(when step-p …)` look forms of his nine DEFCINEs
  (`hisagi_at`) and their DURINGs in script order (`hisagi_during`), and every look they call: HS-SHOT, HS-TOP-SHOT, HS-LANE-SHOT, the
  orbits and tilts, HS-RAIDEN-TRACK; %HS-AW-WHIRL, %HS-AW-WIND, %HS-COIL-RUN, HS-AW-COIL, HS-AW-GATHER, HS-KOSHU-RAIN; HS-CINE-INK /
  -FIST / -BLADE / -BOLT / -COIL / -SPARKS / -SMOKE, HS-KUBI-LOOK, HS-RAIDEN-LOOK; %HS-KARI-CUTS / -FLICK; %HS-KG-MARKS / -SLASHES /
  -FLICK; the 鎖雨 looks (%HS-KA-ORB!, -SEG, -CURTAIN, -WIND, -SPLIT, -STRAND!, -ON!, -SKY, -MARKS, -LAST, HS-KA-LOOK, HS-KA-LASHES) and
  the 降鎖 looks (%HS-KS-HELIX, -END!, -COIL, -ROPE, -CRACK, HS-KS-LOOK, HS-LANE-AT). The forms that move an actor stay
  `duel_sim::hisagi::cine` (Task 4); `kits.rs`'s two `CineName::Hisagi` shims now dispatch here.
- `rs/duel-sim/src/hisagi/cine_stills.rs` (hisagi-stills.lisp HISAGI-CINE-SCENE, HISAGI-CINE-DEBUG, HS-RANGED-CINE-CONS): debug
  83965-83978 and 83995-83998, ahead of the stills' `unp` arm in the hisagi dispatch (the registry's narrower ranges win).
  `*hs-cine-k*` is `Match.hs_cine_k`; `*hs-cine-beats*`, `*hs-ka-hits*`, `*hs-kari-cuts*` are read from tuning.json (all three were
  extracted already: no re-extraction, the checksum pin unchanged).
- Generic pieces (cinema.lisp): SILHOUETTE-BLACK / UNSILHOUETTE (`CineLooks.silhouette`, `Model.sil`, MODEL-TINT read through
  `Model::tint_rgb` at its four sites: the body, the ghost, Hisagi's DRAW-WEAPON, the cinematic blade), and CINE-END's UNSILHOUETTE.

### 8.2 What the Lisp's order needed

- **START-GHOST before HS-ROUND.** 刈れ (f120 / 124 / 128) and 刈's cuts make the afterimage at his place, then flash-step him. The
  sim's HS-ROUND runs before the look forms (R9), so the look keeps his place and facing after each step's forms (`KitState.hs_cine`)
  and the ghost smears about those.
- **`*hs-oc*`** (the orb drawn last, either side's: HS-AW-GATHER and HS-KOSHU-RAIN read it) is `HsLook.oc`, set in %HS-ORB-DRAW
  (`draw/hisagi/bankai.rs`, one line: Task 7's file). The ranged Kikons read `*hs-orb-v*` of A's side, as the Lisp.
- **The pen leaks on purpose.** HS-KUBI-LOOK / HS-RAIDEN-LOOK leave `*hs-chain-black*` at 1; the others reset it.
- **83995 / 83996's 120 calls draw.** HS-RANGED-CINE-CONS runs 鎖雨's / 降鎖's looks 120 times inside the command's frame, after
  BEGIN-FRAME reset the streams, so the key's frame 0 alpha stream is full (147420 of 147456 floats). The sim queues
  `LookEvent::CineConsing`; DRAW-FRAME replays the calls right after `out.begin()` (the camera and fx clock as they stood). The consing
  line is the sim's clog with every count 0 (the port allocates nothing; the key's line is 0 too).

### 8.3 A port fix found by the battles: CL MOD of singles

battle-2004 frame 4642 (刈れ's slam, cf 100) drew another ink splash: IMPACT-SPLASH's seed `(mod (* 13.7 x) 50.0)` at x -0.31547165.
`cl::mod_f32_x87` computed `(p - floorf(p)) * y`, which equals the x87 libecl's `p*n - q*n` rounded once only where `p - q` is exact
in a single; for -1 < p < 0 it is not (1 - |p| needs more bits): 45.678036 against the key's 45.67804. It now forms both products and
their difference in a double and rounds once: exact for |x/y| >= ~1/32; below that a double rounding (53 bits, then 24) that matches
the x87's (64, then 24) except on a midpoint (odds ~2^-29; the Task 8 review's correction, reworded at Task 12). Every earlier scene is unchanged (where `p - q` was exact the two agree);
the test `mod_f32_both_libecls_on_the_stamp_seed` gains this seed. The wasm form (DIVERGENCES §3) is untouched.

### 8.4 Results (`duel-tools draw --check --exact`, every array, largest error 0, 0 allocations a frame)

- The ten scenes whole: cine-hs-awaken, -kare, -kosa, -koshu, -kubikake, -raiden, -kari, -kagi-gari, -kusari-ame, -kare-portrait (the
  portrait framing and the letterbox): every keyed frame, every `.au` frame's calls and PCM bit for bit. Test `hisagi_cines_match`.
- The battles' cinematic windows (`--frames`, run from frame 0), 18 of 18 equal with their sound: battle-2012 刈れ 7508-7718 and the
  awakening 11212-11410; battle-2041 刈 4946-5126, the awakening 7391-7589, 鉤刈 16076-16256 and 20116-20296; battle-2018 the awakening
  6130-6328, 鉤刈 16972-17152, 23382-23562, 23992-24172; battle-2004 (the mirror: the silhouetted Hisagi, the second orb) 刈れ 4542-4752
  and 5557-5767, both awakenings 6573-6771 and 8309-8507, 鎖雨 11695-11875, 鉤刈 15324-15504, 17612-17792, 18039-18219.
- The four battle scenes whole on this branch (lane base + this task): battle-2012 914 keyed frames, battle-2041 934, battle-2018 951,
  battle-2004 946, every array `--exact`, largest error 0, sound 63 / 88 / 105 / 122 plays bit for bit, 0 allocations in 24541 /
  24570 / 25292 / 18369 frames. To re-run after Task 7's battle fixes merge (no test added here: Task 7's battle test owns them).
- Not run: sheet-83980 / -83986 stop at frame 0 on Task 9's 83980 / 83986.
- `duel-sim/tests/hisagi.rs` `bankai_debug_scenes`: 83970 left its "another lane's" list (it is this task's: 83966 plays 刈れ, 83972
  holds it at 64, 83976 lets go).
- `duel-app/tests/game.rs` `unported_surfaces_on_page` (Kenpachi vs Hisagi must stop on an unported look) fails with this task's cinematic dispatch turned
  off too (the base commit itself was not built): with Task 7's HISAGI-DRAW nothing of Hisagi stops a match any more.
  It needs Yamamoto's pick (M4b) or retiring; for the lead.

## 9. His still commands and probes (Task 9)

### 9.1 What is ported

- `rs/duel-sim/src/hisagi/stills.rs` (hisagi-stills.lisp, the sim half): HISAGI-ART-DEBUG (83901's restore and its five `duel hisagi
  look consing` lines, the port's 0 B; 83902's scene and the writes that stay; HISAGI-ZAN-SCENE 83903 / 83904), HISAGI-STRIP (83910-83964,
  83500-83549, 83560-83589) with HS-STRIP-FRAMES (CL ROUND, half to even, on the rationals) and HS-STRIP-POSE, HISAGI-LOOK-SCENE
  (83980-83985), HISAGI-BANKAI-LOOK (83986-83994). Dispatched by exact range in HISAGI-DEBUG (the narrower ranges win, as the
  registry orders them; after the merge with Task 8, HISAGI-DEBUG lists the exact ranges, so no arm order matters). The cinematics'
  stills (83965-83978, 83995-83998) are Task 8's (`cine_stills`).
- `Match.hs_stills`: the defvars `*hs-strip-tab*` / `-k*` / `-fv*`, `*hs-look-k*`, `*hs-bk-look-k*` (they outlive a command; not hashed).
- `HsCine` gains HS-STRIP-CINE (240, hold 0), HS-LOOK-CINE and HS-BK-LOOK-CINE (240, hold 60); the strip's frame 0 runs HS-STRIP-POSE.
- `rs/duel-look/src/cine/hisagi_stills.rs`: the three stills' AT 0 (the white card, the shot, the lens; the sheets' clip), wired in
  `kits::cine_at` by a guarded arm before `Hisagi(_)`.
- `rs/duel-look/src/draw/hisagi/probe.rs`: 83901's and 83902's measuring calls (the Lisp's rows, on a copy of the match: P1 posed by the
  FK of the clip at the frame for 83902, then HS-POSE and HISAGI-DRAW), and 83902's 63 `duel hisagi tip` lines, computed.
- Tables: every one is in tuning.json already (`*hs-strips*`, `*hs-bk-strips*`, `*hs-r2-strips*`, `*hs-kb-strips*`, `*hs-tip-moves*`,
  the shots, `*hs-cine-beats*`): extract.lisp and the checksum are unchanged.

### 9.2 Generic pieces (no kit named)

- `LookEvent::Weapon` (`(setf (model-weapon …))`: HS-STRIP-POSE's sealed sword) and `LookEvent::KitProbe { who, code }` (a kit debug
  command's look half; `kits::probe` resolves it).
- **A debug command's draws are its frame's.** RUN-FRAME runs the commands after BEGIN-FRAME, so 83902's 330 measuring draws are in
  probe-hs frame 60's arrays (fxa 147420 of the stream's 147456: the frame's own shapes past the cap are dropped). The probe draws into
  `Scene.pre_out`; `draw_frame` takes it right after `out.begin()` (`FrameOut::adopt`: the streams and the queue swapped in, the light
  candidates copied, the dropped count added; no allocation in `draw_frame`; the probe reserves 1024 more queue records).
- `Scene.lines`: a kit probe's lines (formatted on the look side), printed after `msgs` by the page and by `draw --log`, which also
  prints a command frame's `duel hisagi …` match-log lines.

### 9.3 Results (`draw --check --exact`, every array, 0 allocations a frame, sound bit for bit)

| scene | frames | result |
|---|---|---|
| strips-hs-s | 85 | equal, largest error 0 |
| strips-hs-bk | 142 | equal, largest error 0 |
| strips-hs-r2 | 52 | equal, largest error 0 |
| strips-hs-kb | 25 | equal, largest error 0 |
| sheet-83980 | 55 | equal, largest error 0 |
| sheet-83986 | 55 | equal, largest error 0 |
| probe-hs | 13 | equal, largest error 0 (frame 60 with the 330 measuring draws) |

The 304 strip frames needed no draw-path fix in draw/hisagi/. `tip_lines_match_key`: the 63 tip lines equal to probe-hs.log's, every
number as printed; `consing_lines_match_key`: the five consing lines (0 B; the key's are 0 too).
The commands no scene keys (the strips' views 1 and 2 and 83964, the intro / bind / UNWIND / wrapped slots, 83903 / 83904, every sheet
shot and match scene 83980-83994, 83901 on a Hisagi P1 in both forms, the portrait weapon close-ups) run through the frame and the draw
without a panic or an unported path: duel-look tests/hisagi_stills.rs.

### 9.4 Deviations

- 83901's look half reads the live HSS as the command left it, so a `kin` T before the command reads NIL in its rows before §29's
  (the Lisp restores it to NIL only at the end). Only probe-hs sends 83901, on the title, where P1 is Ichigo and HISAGI-DRAW draws
  nothing.
- 83902's hook rows place the victim through `pi` as a double (the native image's long-float): no keyed value moved.

## 10. Hisagi on SELECT and on the page (Task 10)

### 10.1 M3b-R1 lifted for Hisagi (M4a-R1: Yamamoto still refused)

- `screens::ported` gains Hisagi: SELECT takes his confirm (`:confirm`, his intro clip, no log line) and START-MATCH plays him; a
  confirm on Yamamoto still plays `:back`, stays and logs `duel: YAMAMOTO is not ported yet (M4)` once (the `(M4)` kept, R1).
- `draw/fighter.rs`: the menus' mask is Yamamoto's only (his body is not built: in a match his look stops the page as before, now
  worded `a Yamamoto fighter's look (M4b)`); Hisagi is drawn on all five menu screens.
- `duel-tools draw`: the mask names Yamamoto's kits only, applies on all five menu screens (TITLE, MODE, SETTINGS, CONTROLS, SELECT:
  Task 9b's minor; it was SELECT only), and his one contiguous FX run per stream is checked as whole triangles (27 floats: three
  vertices of the fx stride 9; M3b Task 5's minor): the run starts on a triangle at or before the longest common prefix's end, its
  length is a multiple of 27, the longest common suffix covers the rest. `menus` now masks 552 dq records on 12 frames (12,960
  fxa / fxb / ft floats), Yamamoto's frames only; its Hisagi frames (M3b masked 1,116 records on 24 frames) are compared whole.
- Tests (TDD): duel-sim `tests/screens.rs` `hisagi_confirms_yamamoto_refused` (Review Focus 5: VS CPU, P1 confirms Hisagi, the CPU's
  cursor cycles to Yamamoto and is refused, Esc with his card up back to P1's pick, then Hisagi vs Kenpachi starts and plays 600
  frames; CPU VS CPU, Yamamoto refused as CPU 1 and as CPU 2, Esc from the first page with his card up to MODE, 60 frames with him
  on the plaza) and `results_scene_hisagi_starts` (was `results_scene_hisagi_refused`: 2404's confirm taken, P2, difficulty, Intro):
  both RED at the base (`select_phase` 0 after the confirm), GREEN after. `unported_pick_is_refused` now cycles to Yamamoto. duel-app
  `tests/game.rs` `yamamoto_on_the_plaza_after_select_is_not_a_stop` (was Hisagi's: Hisagi's card, then Yamamoto's, Esc to MODE and
  TITLE). duel-tools `tests/draw.rs` `hisagi_select_scenes_match`.
- Scenes, `draw --check --exact`, every array, every vpad read, 0 allocations: `select-2404` (251 frames, 360 vpad reads, 16 plays),
  `touch-menus-h` (501, 719), `touch-fight-h` (1021, 1680), nothing masked. Before: select-2404 stopped at frame 60 (`:back` against the
  key's `:confirm`), touch-menus-h at 246, touch-fight-h at 250.

### 10.2 Two generic debug commands Hisagi's scripts send

duel-hisagi-bankai.json sends debug 2510-2512 (debug.lisp: P1's SP pointer 1-3) and 2311 (FORCE-SPECIAL 11: `*cine-hold*` off, both
awakening gauges full); neither was ported, so page-log-check row 10 stopped the Rust page at tick 149 (`unported debug 2511`). Ported
in `debug.rs` (`hisagi_script_helpers`; test `awaken_full_and_pointer_commands`).

### 10.3 M4a-R11: a canvas scrolled out of view is no focus loss

`input::window_lost(focused, occluded, page_hidden)`: an `Occluded(true)` counts only when `bridge::page_hidden()` (web-sys
`document.visibilityState == "hidden"`, the features `Document` and `VisibilityState` added to duel-app's web-sys: no new crate;
natively true, a desktop window's occlusion is a real hide), asked only when an occlusion came. Native test
`scrolled_out_canvas_is_not_a_focus_loss` (a thumb held in a one-handed fight, an occlusion with the page visible: no pause, the thumb
held, the match runs on; a blur still a loss) beside `occlusion_is_a_focus_loss`.

**In headless Chrome** (page-smoke row 14): the page made scrollable with a 4000 px spacer under the canvas and scrolled to 3000 px
(canvas bottom at -2640 px, `visibilityState` "visible"). Chrome's IntersectionObserver reports it (a probe observer on the canvas logged
`[true, false]`), and winit sends `Occluded(true)`: with a CPU vs CPU fight (2005) nothing showed (a focus loss pauses only a fight with
a human in it), so the row runs 2501 (a human Kenpachi). On Task 7's dist (before the ruling) the row **fails**: the match tick held at
61 (paused); after, it runs on 180 ticks (89 -> 269, frames done 142 -> 322). So the row is a real check, not only the native test.

**Fix round 1 (the review's I1): a hide without a blur.** A hidden tab runs no rAF, so no Bevy update: the hide's `Occluded(true)` (and
the show's `Occluded(false)`) reach the game at the first update after the page is visible again, when `page_hidden()` is false, so the
R11 rule above dropped it and the page no longer paused on return, where the frozen page does (SDL queues WINDOW_HIDDEN, platform.c:117).
Now index.html's `visibilitychange` listener latches the hide (`bridge::page_went_hidden`, an `AtomicBool`); each update reads and clears
it (`take_went_hidden`), and `window_lost(focused, occluded, went_hidden, page_hidden)` counts it as a loss whatever the messages say. An
occlusion with the page visible the whole time (nothing latched) is still no loss. `drive` and the tests go through `Game::window_events`.
Tests: `hidden_then_shown_is_a_focus_loss` (latched, shown, the update reads `[true, false]` with the page visible: paused, the thumb
released; the latch alone is a loss; the read clears it), `scrolled_out_canvas_is_not_a_focus_loss` (now through `window_events`: with the
pre-R11 rule it would pause), `occlusion_is_a_focus_loss`. **Headless Chrome cannot hide its only page**, so page-smoke row 15 hides it
in the page: `document.visibilityState` / `hidden` redefined to "hidden", a `visibilitychange` dispatched, then "visible" and a second
one, in one script step (no update between, the hidden tab's case), in a human fight (2501): the match tick stands (the pause) and the
frames go on (59 -> 59, frames done 143 -> 323). On the dist before the latch (rs-t10c) the row fails: the tick ran on, 89 -> 269.
Fix round 1's gates: page-smoke 15/15 (startup heap 105.4-109.7 MB), page-log-check rows 1-13 PASS, cargo test 429 / 0 / 3, clippy 0
(also --release, wasm32).

Known edge (not fixed; **carried to M5**, the lead's ruling): winit's web backend may send `Occluded` only on a change of its combined state, so a canvas
already scrolled out whose tab is then hidden may get no second `Occluded(true)`; a tab switch blurs the window too, which still opens
the pause.

### 10.4 page-log-check

- Row 2 runs `?p2=yamamoto`, its run / log / shot named `yamamoto`; the Rust page runs under `--max-heap 113.3` (M4a-R2), the frozen
  page under run.mjs's default 110.
- The compared streams gain Hisagi's lines: §30's per-tick `duel trace t N` lines go into the tick stream (cut by tick with the combat
  and hash lines: both are made in the step, in order), the `duel probe ...` lines into the LOG-MSG stream (a command's, whole).
- Rows 6-8 play the scripts' Hisagi picks as written (flow's KeyD at 10.6 s, the taps at 195,600, mobile's 195,451). Flow keeps its
  2106 at 1.0 s (the frozen page's combat log switch) and its check now wants `VS-CPU HISAGI vs KENPACHI HARD`; duel-touch keeps the
  touch scenes' 2505 / 2105 at 11.9 / 11.92 s (**not "unmodified"**: as written its taps leave SELECT up with Hisagi picked on both
  pages and no match starts, 0 combat lines, as M4A_NOTES §1.6 found for touch-fight-h; the 2505 is its fight, not a moved pick;
  accepted by the lead).
- Rows 10-13 run Hisagi's scripts unmodified (their shots dropped); row 12 is generated (83048 at 1.0 s, 2105 at 1.2 s, row 9's 7 key
  rounds, 60 s). Each row's minimum counts are the frozen run's.
- **Row 12 checks no rollout** (Review Focus 4): natively (duel-app `tests/game.rs` `row_12_human_hisagi_runs_no_rollout`, the page
  row's script through `Game`) the NORMAL Ichigo makes no MCTS decision in the 60 s: no job, no rollout, no `*mc-sure*` deferral
  (`*mc-next*` stays 0), though MC-NEUTRAL's guard passes (idle or running, 0.7-4.4 m, under `*mc-far*` 7.0, not awakening). The same
  holds with 83000, 83001, 83002, 83010, 83011, 83012 and 83017 in place of 83048 (vs-hisagi, §1.4, is the same). So the row keys a
  human Hisagi's play against a thinking NORMAL Ichigo on both pages (399 combat, 5 hash, 2877 trace lines equal) but the stand-in
  brain in his seat is still unchecked by any key; the test pins the zero so a change that starts rollouts there shows. **Carried to
  Task 12** (the lead's ruling): a time-boxed check whether the frozen build ever runs a rollout against a human Hisagi (HARD, say).
- **83901's lines and the page** (Task 9's review): 83901's `duel hisagi look consing` lines go to `m.log`, which the Rust page prints
  only with `?log` (the frozen page prints every LOG-MSG line); 83902's tip lines print. No page row sends 83901 / 83902 (no script
  in tests/scripts does): row 10's 118 probe lines are 83900's (`duel probe hisagi probe` / `hisagi-bind probe`, 40 each) and the
  83000+k scenes' (`… test`, 19 each), all in `m.log` on both pages and equal under `?log`. So it does not matter for any row; the
  general point (a probe line made in the sim reaches the default page's console only with `?log`) is the page's `?log` rule.

### 10.5 Results

page-log-check on dist/rs-t10b against the frozen dist, every row PASS (frozen lines = Rust lines in every row; "below tick" is the cut):

| row | script | compared | LOG-MSG (probe) |
|---|---|---|---|
| 1 | 2005, 60 s | 410 combat, 5 hash below 3212 | 4 |
| 2 | `?p2=yamamoto` | stopped once (`:intro-weapon … Yamamoto's cane: M4b`), frames done 232 -> 352 | |
| 3 | keyboard VS CPU 36 s | 268 combat (7 P1), 3 hash below 2099 | 4 |
| 4 | 120 Hz Kikon | 2 combat, 1 hash below 1200 | 4 |
| 5 | saved data | 35 `soulduel.*` items equal; J 0 / K 3 P1 moves; CAMERA BEHIND | |
| 6 | duel-flow (Hisagi picked) | 15 combat below 107 | 14 (`VS-CPU HISAGI vs KENPACHI HARD`) |
| 7 | duel-mobile (Hisagi taps) | 22 combat, 1 hash | 15 |
| 8 | duel-touch (+2505 / 2105) | 131 combat (14 P1), 4 hash below 1664 | 6 |
| 9 | keyboard VS CPU 60 s | 382 combat (14 P1), 5 hash below 3535 | 4 |
| 10 | duel-hisagi-bankai | 310 combat (57 P1), 6 hash below 1203 | 126 (118) |
| 11 | duel-hisagi-kin; duel-hisagi-ns2 | 99 combat (18 P1), 2 hash below 1274; 86 combat, 1 hash, 1332 trace below 330 | 82 (78); 24 (14) |
| 12 | 83048 + 2105 + key rounds, 60 s | 399 combat (20 P1), 5 hash, 2877 trace below 3539 | 6 (2) |
| 13 | duel-switch-routes; duel-shikai-dswitch | 185 combat (44 P1), 14 hash below 2609; 53 combat, 2 hash below 474 | 202 (198); 4 |

- page-smoke 14/14 (startup heap 105.4-109.7 MB across the rows, under the 113.3 gate; row 14 above).
- `duel-tools draw --check --exact` on the 95 scenes: 74 PASS (the 61 old: 60 `--exact`, cine-ic-kessa-getsuga 2.05e-7; and select-2404,
  touch-menus-h, touch-fight-h, quiet-83000 / -83001 / -83002 / -83010 / -83012, forms-hisagi, hud-hs, deck-83000 / -83010,
  portrait-2041), 0 allocations. Waiting for Task 8: battle-2004 / -2012 / -2018 / -2041 (first keyed frame after his first own
  cinematic: 4542, 7508, 6130, 4946, as §7.6) and the ten cine-hs-* (their 83965-83978 / 83995-83998 commands). Waiting for Task 9:
  probe-hs (83901), sheet-83980 / -83986, strips-hs-s / -bk / -r2 / -kb (83910 / 83500 / 83560 / 83580).
- cargo test --release --workspace 421 / 0 / 3; clippy 0 (also --release, the four crates on wasm32).
- **After merging Tasks 8 and 9** (bevy-m4a a2711663, merge c5c7b26e): `draw --check --exact` **95 of 95** (94 `--exact`,
  cine-ic-kessa-getsuga 2.05e-7), 0 allocations in every scene; the 21 that waited (the four battles whole, the ten cine-hs-*, probe-hs,
  the sheets, the strips) pass. page-log-check rows 1-13 PASS with the same counts as the table; page-smoke 14/14 (startup heap
  105.4-109.7 MB); cargo test --release --workspace 428 / 0 / 3; clippy 0 (also --release, wasm32).
## 11. The stills sheet with Hisagi (Task 11)

- `tools/port/stills.py`: the default list is twelve scenarios (menus, cvc-ii, cvc-ik, cvc-kh, cvc-hk, cine-ken, cine-ko, cine-ichigo, fx-a,
  mobile, `cine-hisagi`, `sheet-hisagi`); only `cvc-yk` stays skipped (M4b); the `M4` note keeps `("menus", "select-2")`. The two new
  scenarios (M4a-R10) are defined in stills.py (`hisagi_scenarios()`), the same script on both dists: `cine-hisagi` = 83965, 83966,
  83996, 83968, 83969, 83977, 83978, 83997, 83995, each with stills 1.0 s and 2.0 s after it (18), then 83976; `sheet-hisagi` =
  83980-83994, a still 1.0 s after each (15). A scenario's stale `NAME-*.png` in its output directory is removed before rendering; every
  still under 0.98 prints `UNDER 0.98`; the Rust dist runs with `--max-heap 113.3` (M4a-R2).
- Run: `ORACLE=<main>/build/oracle python3 tools/port/stills.py --rust dist/rs-m4a-t11 --twice --jobs 4` (release dist from
  `tools/port/build-web.sh duel-app dist/rs-m4a-t11 release`), 822 s. **109 stills in 12 scenarios; every Rust still byte-identical across the
  two renders.** Sheets and `stills.tsv` in `build/port/stills/`.
- SSIM: the 15 `sheet-hisagi` stills 0.9987-0.9994, the 18 `cine-hisagi` 0.9997-1.0000, cvc-kh 0.9986-0.9999, cvc-hk 0.9976-0.9996 (lowest
  w0-0), every earlier scenario as in M3b (0.9986-1.0000).
- Rerun after Task 10 merged (bevy-m4a 11ece549 into this branch, release dist rebuilt, 516 s): 109 stills in 12 scenarios, all byte-identical
  across the two renders. Under 0.98 only `menus` select-2 (0.9645, Yamamoto, M4b). `menus` select-1 is 1.0000 and the four mobile
  Hisagi stills 1.0000 (intro, neutral) and 0.9999 (close, paused); the other mobile stills 0.9998-1.0000. (Before Task 10: select-1
  0.9748, mobile intro 0.9243, neutral 0.6777, close 0.5136, paused 0.5392: Hisagi was not on SELECT.)
