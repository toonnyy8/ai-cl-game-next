# M4b notes: Yamamoto

Plan: `docs/bevy/plans/2026-11-30-m4b-yamamoto.md`. Each task writes its own section.

## 1. The baseline heap and Yamamoto's answer key (Task 1)

The key is the shared `build/oracle` (written with `ORACLE_OUT` set to its absolute path from the lane's worktree). The worktree's
stock image `build/simgate/` is a copy of the main worktree's (same sources, `lisp-freeze`); the recorder (`rec/`) and draw
(`draw-img/`) images are the key's own, not rebuilt (the draw INDEX's `image_sha1` 1f941ffe… is unchanged).

### 1.1 The startup heap on `main`'s tree (M4b-R2)

`tools/port/build-web.sh duel-app dist/rs-m4b-base release` on bevy-m4b-t1 at 9ba4d278 (main: the plan only), a cold build in the
lane's own `rs/target`: `index.wasm` 39,903,677 B. Three runs of `tools/port/page-smoke.sh dist/rs-m4b-base`, each followed by
`tools/run.mjs` on the title (12 s, wall clock) and on a 24 s fight (debug 2005 at virtual 1.0 s, `--secs 25`, wall clock); the figure
is the wasm memory (`startup:` and `perf:` lines).

| run | page-smoke | row 1 `startup:` | row 1's last `perf:` | the title's last `perf:` | the 24 s fight's last `perf:` |
|---|---|---|---|---|---|
| 1 | 15/15 | 109.2 MB | 109.2 MB | 109.4 MB | 109.8 MB |
| 2 | 15/15 | 109.2 MB | 109.2 MB | 109.4 MB | 109.8 MB |
| 3 | 15/15 | 109.3 MB | 109.3 MB | 109.3 MB | 109.8 MB |
| M4a's close (M4A_NOTES §12) | 15/15 | | | | 105.4-109.8 MB |

Every run is under page-smoke's 113.3 MB gate (M4a-R2). Expected: 15/15, each under 113.3 MB: met.

### 1.2 gen.py

- **`TAG_Y`** (M4b-R4): `{'yk': 2028, 'ky': 2047, 'yi': 2001, 'iy': 2025, 'yh': 2016, 'hy': 2003, 'yy': 2011}`, `cvctag-<pair>` traces
  started by debug 2102 then 2000+s, their RESULTS and 600-tick hash lines into `cvc-tag-y.txt` (`TAG_FILES` gains it: a subset run
  rewrites only its own pairs' lines, the full run writes all three files; INDEX gains `cvc_tag_y`).
- **`DIF_ROWS`** gains `('y','k','hard')`, `('k','y','hard')`, `('y','i','hard')`, `('i','y','hard')`, `('y','h','hard')`,
  `('h','y','hard')`, `('y','y','hard')` and `('y','k','easy')`.
- The recorder, the replayer and draw.lisp are unchanged.

### 1.3 The 21 cvc traces re-recorded (M4b-R3)

`gen.py sim cvc-yy-s1 … cvc-hy-s3 --a-only` on the recorder's image. Each replayed OK and each, without its A lines and `# A fields:`
line, hashes to its pin: **21 of 21 identical**. Steps and last ticks are unchanged.

| trace | steps | sha1 now (with A) | sha1 without A = the pin |
|---|---|---|---|
| cvc-yy-s1 | 24631 | d6731d73c8f2 | 25c57265b80d |
| cvc-yy-s2 | 23774 | 66570095dc0c | 516da0e9dbfa |
| cvc-yy-s3 | 24684 | 1bf523518a11 | 8904dad2bb66 |
| cvc-yk-s1 | 24864 | 1696c3910623 | 9aeda1a21d31 |
| cvc-yk-s2 | 25101 | 8421bcc258c3 | 69a0c7e5e2db |
| cvc-yk-s3 | 23453 | 0b91f356f819 | ebf6f4d20a78 |
| cvc-yi-s1 | 19368 | 00d56c85c228 | 584f88f39d2d |
| cvc-yi-s2 | 22292 | cd4bbb750518 | 67cb05358461 |
| cvc-yi-s3 | 21058 | 02ebdd13a70f | 2b572efa9898 |
| cvc-yh-s1 | 15622 | fef07ed43a65 | 71639d9e28cf |
| cvc-yh-s2 | 17026 | 0317773c4853 | 9b791612ac29 |
| cvc-yh-s3 | 22991 | 11c2653cfb4e | 7623cfda7eb7 |
| cvc-ky-s1 | 24828 | 24dfdeda28f8 | 5f97f96f6e64 |
| cvc-ky-s2 | 21165 | 4ed6fd1f189a | 3ef5f275e90d |
| cvc-ky-s3 | 15340 | 6354c5c93d77 | 0b4287c73180 |
| cvc-iy-s1 | 22101 | 07a454b9e009 | 87e4123aa74e |
| cvc-iy-s2 | 23565 | a1ecb8b22595 | 152585a4e03a |
| cvc-iy-s3 | 16076 | 33e70b8fdaca | 1b86f34eef8e |
| cvc-hy-s1 | 23875 | 05d11b731db2 | 1f3c5d739108 |
| cvc-hy-s2 | 22789 | ff1780f24e28 | 5e7a5753ecb9 |
| cvc-hy-s3 | 16795 | 033dbedc3d4b | 8a1d0fbd6f20 |

### 1.4 The new traces

**The scan for `TAG_Y`** (`build/m4b-t1/scan.lisp` on the stock image: for s in 0-99, `start-cvc s nil`, then `*picks*`; the same
100 lines as M4a's scan): the lowest s that draws each pair is YI 1, HY 3, YY 11, YH 16, IY 25, KY 47 (and YK 28 as known, the looks
gate's LOOKS_SEEDS). Each match's log names the pair (`duel match seed 47 CPU-CPU KENPACHI vs YAMAMOTO NORMAL`, … in the battle
scenes' logs).

**Two of them are pairing-gate matches.** As cvctag-ih was cvc-ih-s2's (M4A_NOTES §1.4), **cvctag-yi is cvc-yi-s1's match and
cvctag-hy is cvc-hy-s3's**: the same steps (19368, 16795), and with the `#` and `S` lines dropped the traces differ only in one console
line (`[ 0] cine INTRO-CINE`); every T / H / B / A line is equal. Valid R4 lines, but no new sim coverage: no later task should count
them as YI / HY rows independent of those two.

**The R11 scan** (`build/m4b-t1/scan-vs.lisp`: record.lisp's `REC-VS-DEVICE` and `REC-RUN-VS` read out of record.lisp and run plain on
the recorder's image, then `*mc-full-stats*`): a human Yamamoto (device seed 1729) against each NORMAL CPU, match seeds 4243 and 1-3;
full-sim jobs (each two rollouts, each playing the human's seat with the stand-in brain) and steps:

| CPU (P2) | 4243 | 1 | 2 | 3 | sum |
|---|---|---|---|---|---|
| Kenpachi | **172** (23,823 steps) | 109 | 120 | 84 | 485 |
| Ichigo | 103 | 103 | 137 | 125 | 468 |
| Hisagi | 51 | 113 | 121 | 117 | 402 |
| Yamamoto | 147 | 140 | 132 | 125 | 544 |
| controls: human Kenpachi vs NORMAL Yamamoto, 4243 | 176 (24,751 steps) | | | | |
| controls: human Hisagi vs NORMAL Hisagi, 4243 | 77 (17,789 steps: M4A_NOTES §12.3's figures) | | | | |

Unlike a human Hisagi (M4A_NOTES §12.3: only a CPU Hisagi searched), **every NORMAL CPU runs full-sim jobs against a human Yamamoto**.
`vs-yamamoto` takes the one with the most jobs at the scenario's seed 4243, **Kenpachi (172)**; summed over the four seeds the mirror has
more (544), so a `vs-yamamoto-mirror` would be the choice if the lead reads R11 as the sum (one more trace; the counts above are its
evidence).

`gen.py sim` on the 18 names: all recorded, all non-perturbing (the compared lines equal the plain run's), all replayed OK, merged.

| trace | start | steps | MB |
|---|---|---|---|
| cvctag-yk | 2102 2028 | 20075 | 143.2 |
| cvctag-ky | 2102 2047 | 18628 | 129.5 |
| cvctag-yi | 2102 2001 | 19368 | 145.1 |
| cvctag-iy | 2102 2025 | 23406 | 181.6 |
| cvctag-yh | 2102 2016 | 12368 | 89.4 |
| cvctag-hy | 2102 2003 | 16795 | 117.9 |
| cvctag-yy | 2102 2011 | 24718 | 179.6 |
| cvc-yk-s1-hard | 81022 30000 31101 200010 | 18233 | 119.7 |
| cvc-ky-s1-hard | 81022 30000 31101 200100 | 19848 | 129.2 |
| cvc-yi-s1-hard | 81022 30000 31101 200030 | 24068 | 187.3 |
| cvc-iy-s1-hard | 81022 30000 31101 200300 | 24024 | 189.2 |
| cvc-yh-s1-hard | 81022 30000 31101 200070 | 22206 | 158.8 |
| cvc-hy-s1-hard | 81022 30000 31101 200700 | 20177 | 141.4 |
| cvc-yy-s1-hard | 81022 30000 31101 200000 | 25080 | 181.6 |
| cvc-yk-s1-easy | 81020 30000 31101 200010 | 23252 | 165.0 |
| vs-yamamoto | `E vs-start :YAMAMOTO :KENPACHI :NORMAL 4243`, P1's device seed 1729 | 23823 | 129.4 |
| vs-cpu-yamamoto | `E vs-start :KENPACHI :YAMAMOTO :NORMAL 4243`, P1's device seed 1729 | 24751 | 134.2 |
| vs-hisagi-mirror | `E vs-start :HISAGI :HISAGI :NORMAL 4243`, P1's device seed 1729 (M4A_NOTES §12.3's form verbatim) | 17789 | 98.5 |

`cvc-tag-y.txt`: **224 lines** (7 RESULTS, 217 hash lines): YK P2 0-4 at tick 19775, KY P1 1-0 at 18328, YI P2 0-3 at 19068, IY P1 5-0
at 23106, YH P2 0-9 at 12068, HY P1 7-0 at 16495, YY P1 1-1 at 24418. `cvc-tag.txt` (88 lines) and `cvc-tag-h.txt` (193) are unchanged.

The vs traces' humans press 971 (vs-yamamoto), 995 (vs-cpu-yamamoto) and 721 (vs-hisagi-mirror) times.

### 1.5 The HARD rows (M2_NOTES §11's counts, M4A_NOTES §1.5's counter)

Counted off the recorder's A lines: a plan is `*mc-plan*[5k]` going from 0 to 1, a job an action-job entry that appears with n 0, a
deferral `*mc-next*[k]` set to a new tick (MC-NEUTRAL's `*mc-sure*` branch). The counter gives M4a's figures on cvc-hi-s1-hard (6 / 6 /
11 for P1) and M2's on cvc-ki-s1-easy (19 plans and jobs by P2).

| trace | plans P1 / P2 | jobs P1 / P2 | `*mc-sure*` deferrals P1 / P2 |
|---|---|---|---|
| cvc-yk-s1-hard | 2 / 6 | 2 / 6 | 197 / 261 |
| cvc-ky-s1-hard | 6 / 2 | 6 / 2 | 338 / 205 |
| cvc-yi-s1-hard | 8 / 0 | 8 / 0 | 489 / 0 |
| cvc-iy-s1-hard | 0 / 9 | 0 / 9 | 0 / 645 |
| cvc-yh-s1-hard | 10 / 13 | 10 / 13 | 396 / 315 |
| cvc-hy-s1-hard | 11 / 2 | 11 / 2 | 345 / 304 |
| cvc-yy-s1-hard | 1 / 2 | 1 / 2 | 592 / 526 |
| cvc-yk-s1-easy | 97 / 109 | 97 / 109 | 0 / 0 |
| vs-yamamoto (NORMAL Kenpachi) | 0 / 172 | 0 / 172 | 0 / 0 |
| vs-cpu-yamamoto (NORMAL Yamamoto) | 0 / 176 | 0 / 176 | 0 / 1 |
| vs-hisagi-mirror (NORMAL Hisagi) | 0 / 77 | 0 / 77 | 0 / 0 |

A HARD Yamamoto searches in every pairing, and so does each HARD opponent against him (a HARD Kenpachi too: 6 + 261 in YK, 6 + 338 in
KY; against Hisagi he never searched, M4A_NOTES §1.5). The HARD decoupled-UCT search, the deferral path and the HARD jobs are keyed
by all seven rows.

**爆炎 in the key.** A natural 爆炎 entry (`GOKUEN: the entry pose`) and its decay out (`GOKUEN over`) are in five of the 39 traces:
cvc-yy-s2, cvc-yk-s1, cvc-yi-s3, cvc-ky-s1-hard (one each) and cvc-yk-s1-hard (two), and in trial-yamamoto-blaze (two entries, one
`over`). No match trace enters 爆炎 and then awakens from it (each entry has its `over`); only the trial file and the debug scenes reach
that.

### 1.6 The draw scenes

`gen.py draw <the 35 names>`: every scene `draw OK` twice, byte-identical, and `draw --check` PASS on all 130 (27950 keyed frames, 670
named meshes, 29980 `.au` frames, 1830 plays). The 95 earlier scenes' `.bin` / `.au` / `.vpad` and meshes.json are untouched (276 sha1s
compared before and after, and every pin in `docs/bevy/oracle-index.json` checked against the files on disk); **meshes.json is
unchanged** (670 meshes, sha1 ed3d3fec…: every scene makes all 670 at startup, `draw: 670 meshes made`, none lazily). The 35 hold 9668
keyed frames, 2480 MB of `.bin`, 62 MB of `.au`, 26 `.vpad` (0.3 MB); the key is now 6040 MB.

| scene | frames | MB | s | Yamamoto's meshes drawn (meshes.json ids) |
|---|---|---|---|---|
| `quiet-87000` | 121 | 16.1 | 5.4 | RYUJIN-JAKKA 12-15; YAMAMOTO 31-45,50-75 |
| `quiet-87201` | 121 | 16.0 | 5.6 | RYUJIN-JAKKA 12-15; YAMAMOTO 31-45,50-75 |
| `quiet-87600` | 121 | 22.9 | 3.3 | RYUJIN-JAKKA 12-15; YAMAMOTO 31-45,50-75; YAMAMOTO-BARE 256-257,260-261,264-267,272-285,288-289,292-293,296-297,300-303,306-307,310-324 |
| `quiet-87446` | 121 | 19.1 | 7.9 | YAMAMOTO-TYBW 325-326,329-332,335-339,344-371; ZANKA 20-23 |
| `forms-yamamoto` | 10 | 4.6 | 6.9 | RYUJIN-JAKKA 12-15; YAMAMOTO 31-45,50-75; YAMAMOTO-BARE 256-257,260-261,264-267,272-283,288-289,292-293,296-297,300-303,306-307,310-324; YAMAMOTO-TYBW 325-326,329-332,335-339,344-371; ZANKA 20-23 |
| `segs-ya-shikai` | 587 | 82.5 | 9.0 | RYUJIN-JAKKA 12-15; YAMAMOTO 31-47,50-75 |
| `segs-ya-blaze` | 399 | 73.5 | 9.7 | RYUJIN-JAKKA 12-15; YAMAMOTO-BARE 256-257,260-261,264-267,272-285,288-289,292-293,296-297,300-303,306-307,310-324 |
| `segs-ya-bankai` | 389 | 154.2 | 10.7 | YAMAMOTO-TYBW 325-326,329-332,335-341,344-371; ZANKA 20-23 |
| `segs-ya-bk-as` | 225 | 95.4 | 10.1 | YAMAMOTO-TYBW 325-326,329-332,335-341,344-371; ZANKA 20-23 |
| `battle-2028` | 901 | 241.9 | 43.2 | RYUJIN-JAKKA 12-15; YA-CANE 18-19; YAMAMOTO 31-75; YAMAMOTO-TYBW 325-326,329-332,335-371; ZANKA 20-23 |
| `battle-2047` | 1034 | 281.8 | 42.8 | RYUJIN-JAKKA 12-15; YA-CANE 18-19; YAMAMOTO 31-75; YAMAMOTO-TYBW 325-326,329-332,335-371; ZANKA 20-23 |
| `battle-2001` | 915 | 232.5 | 45.2 | RYUJIN-JAKKA 12-15; YA-CANE 18-19; YAMAMOTO 31-75; YAMAMOTO-TYBW 325-326,329-332,335-371; ZANKA 20-23 |
| `battle-2025` | 833 | 218.4 | 61.5 | RYUJIN-JAKKA 12-15; YA-CANE 18-19; YAMAMOTO 31-75; YAMAMOTO-TYBW 325-326,329-332,335-371; ZANKA 20-23 |
| `battle-2016` | 782 | 194.6 | 31.3 | RYUJIN-JAKKA 12-15; YA-CANE 18-19; YAMAMOTO 31-75; YAMAMOTO-TYBW 325-326,328-332,334-371; ZANKA 20-23 |
| `battle-2003` | 880 | 213.5 | 42.5 | RYUJIN-JAKKA 12-15; YA-CANE 18-19; YAMAMOTO 31-75; YAMAMOTO-TYBW 325-326,329-332,335-371; ZANKA 20-23 |
| `battle-2011` | 918 | 258.7 | 57.9 | RYUJIN-JAKKA 12-15; YA-CANE 18-19; YAMAMOTO 31-75; YAMAMOTO-TYBW 325-326,328-332,334-371; ZANKA 20-23 |
| `portrait-2028` | 61 | 13.2 | 9.9 | RYUJIN-JAKKA 12-15; YA-CANE 18-19; YAMAMOTO 31-75 |
| `cine-ya-awaken` | 34 | 11.0 | 7.9 | RYUJIN-JAKKA 12-15; YAMAMOTO-TYBW 325-326,329-332,335-341,344-371; ZANKA 20-23 |
| `cine-ya-higashi` | 40 | 15.7 | 7.3 | YAMAMOTO-TYBW 325-326,329-332,335-341,344-371; ZANKA 20-23 |
| `cine-ya-nishi` | 61 | 22.0 | 9.0 | YAMAMOTO-TYBW 325-326,329-332,335-341,344-371; ZANKA 20-23 |
| `cine-ya-minami` | 67 | 46.1 | 9.6 | YAMAMOTO-TYBW 325-326,329-332,335-341,344-371; ZANKA 20-23 |
| `cine-ya-shiranui` | 41 | 12.1 | 7.3 | RYUJIN-JAKKA 12-15; YAMAMOTO 31-47,50-75 |
| `cine-ya-ennetsu` | 44 | 18.7 | 7.2 | RYUJIN-JAKKA 12-15; YAMAMOTO 31-47,50-75 |
| `cine-ya-nadegiri` | 38 | 9.7 | 6.6 | RYUJIN-JAKKA 12-15; YAMAMOTO 31-45,50-75 |
| `cine-ya-blaze-shiranui` | 41 | 15.6 | 9.1 | RYUJIN-JAKKA 12-15; YAMAMOTO-BARE 256-257,260-261,264-267,272-285,288-289,292-293,296-297,300-303,306-307,310-324 |
| `cine-ya-tenchi` | 55 | 16.2 | 9.5 | YAMAMOTO-TYBW 325-326,329-332,335-341,344-371; ZANKA 20-23 |
| `hold-ya-87650` | 37 | 18.1 | 8.4 | YAMAMOTO-TYBW 325-326,329-332,335-338,340-341,344-371; ZANKA 20-23 |
| `hold-ya-87930` | 65 | 27.7 | 9.2 | YAMAMOTO-TYBW 325-326,329-332,335-338,340-341,344-371; ZANKA 20-23 |
| `probe-ya` | 13 | 4.7 | 6.6 | (none: on the title) |
| `topdown-ya` | 51 | 16.5 | 6.9 | YAMAMOTO-TYBW 325-326,329-332,335-341,344-371; ZANKA 20-23 |
| `footprints-ya` | 51 | 7.8 | 8.2 | RYUJIN-JAKKA 12-15; YAMAMOTO 31-47,50-75 |
| `deck-87030` | 120 | 21.2 | 9.0 | RYUJIN-JAKKA 12-15; YAMAMOTO 31-45,50-75 |
| `deck-87446` | 120 | 23.9 | 9.0 | YAMAMOTO-TYBW 325-326,329-332,335-339,344-371; ZANKA 20-23 |
| `hud-ya` | 121 | 23.5 | 8.2 | RYUJIN-JAKKA 12-15; YAMAMOTO 31-45,50-75; YAMAMOTO-BARE 256-257,260-261,264-267,272-285,288-289,292-293,296-297,300-303,306-307,310-324; YAMAMOTO-TYBW 325-326,329-332,335-339,344-371; ZANKA 20-23 |
| `select-ya` | 251 | 30.6 | 7.9 | RYUJIN-JAKKA 12-15; YA-CANE 18-19; YAMAMOTO 31-45,50-75 |

(s: the second run's wall time, three scenes at a time.) The scene count is the brief's: 4 + 1 + 4 + 7 + 1 + 9 + 2 + 3 + 2 + 1 + 1 = 35;
none was dropped. Each command's meaning is in its scene's `about` and in draw-scenes.json's `commands`, quoted from DUEL_GAMEPLAY's
87000-87999 row (yama.lisp YAMA-DEBUG). How each scene was built, where it differs from the brief, and why:
- **quiet-87000** is 87030 (87000+k, k 30: 3 m from Kenpachi; the brief's name kept). quiet-87600 and quiet-87446 start from 87030 (87600
  and 87446 act on an existing battle); quiet-87600's log shows the entry (`[ 1] P1 GOKUEN: the entry pose, invulnerable 24 f`).
- **forms-yamamoto**: 87030 at 0, 87600 at 80 (爆炎 at the next neutral: `[ 80] P1 form BLAZE`), 87446 at 200; frames 0, 30-70/20,
  110-150/20, 230-270/20.
- **segs-ya-\***: per segment a block at frame F: 87030 (PLACE clears the hazards and fx; ENSURE-BATTLE keeps the match and the form),
  the form's command, then the segment's; keyed F to F + length + 20 every 2nd frame, the next block 10 frames later. The lengths (frames
  until P1 is back in :idle / :run) were measured in the stock image by `build/m4b-t1/seglen.lisp` and are in each scene's `named`:
  31-98 frames. segs-ya-bankai and -bk-as add 87446 to each block. **segs-ya-blaze** issues 87030 + 87600 at frame 0 (the entry pose done
  by frame 25), then 87030 + 87600 + the segment per block: 87470+i takes the move from P1's current kit, so P1 must already be in 爆炎,
  and 87600 refills the heat that decays over the scene (the form stays BLAZE through all ten). Every block's log line names the move
  the brief lists (YA-N1A … YA-AS3C, YA-B-N1A … YA-B-SA, YA-E-N1A … YA-E-SA3, YA-E-AS1 … YA-E-AS4).
- **battle-\***: as battle-2041: every 10th frame of 0-3600 (the intro is 0-299), every 5th frame of each cinematic and the 30 frames
  after it (the closing KO-CINE / TIME-CINE too), every frame of the first YAMA-BANKAI-CINE and its 30; the windows are read off probe
  runs of each seed and labelled in `named`. **No 爆炎 entry in any of the seven matches**, so none is keyed: no `GOKUEN: the entry pose`
  line in any log; the highest heat reached is 40 (2028), 60 (2047), 60 (2001), 42 (2025), 70 (2016), 24 (2003) and 62 (2011), and each
  awakening (ZANKA NO TACHI) sets it to 0. 爆炎 is keyed by quiet-87600, forms-yamamoto, segs-ya-blaze, cine-ya-blaze-shiranui and hud-ya
  in the draw key, and by the five traces of §1.5 in the sim key.
- **cine-ya-\***: each played through plus 30 frames, every 5th. cine-ya-awaken is 87030 then 87440 (AWAKEN! needs a battle; the
  kit's `:cine` yama-bankai-cine, len 138). The others run from their own command (YAMA-CINE-AT sets the battle up); each log shows its
  cinematic from frame 0 to its length.
- **cine-ya-tenchi (Ruling P2 does not hold as ruled).** 87446 87441 87442 87443 87436 alone, from the title, stops the frozen image
  (exit 3, no `draw:` line: there is no battle); with 87030 first, AS4 whiffs at 3 m (`[ 48] P1 AS4 spent`, no hit) and nothing plays.
  YAMA-TENCHI-CINE is ya-e-as4's `:cine`, which SETTLE-SOULS (round.lisp 65) plays only for a confirmed Kikon: the hold must be kept from
  the segment's start to its hit (CORE-HOLD-STEP clears FIGHTER-SP-HELD on a let-go). The real path: **87020 (2 m), 87446, 87441-87443,
  87436 at frame 0 with the J key held 0-150**: `[ 10] P1 YA-E-AS4 -> P2 HIT 200`, `[ 10] P1 KIKON FOLLOW-UP on P2`, `[ 71] P1 KIKON on
  P2: -5 konpaku`, `[ 71] cine YAMA-TENCHI-CINE` (frames 71-238), keyed 0-270/5. A probe of the same commands without the hold hits at
  tick 10 and plays nothing (`[ 50] P1 AS4 spent`). In the matches it plays in battle-2047 (KY, frame 17109).
- **hold-ya-87650 / -87930**: 87450 / 87451 at 0, the hold command at 1; the logs show the cinematic held from frame 100 / 240 (`cf`
  stays, held 1), keyed 0-180/5 and 0-320/5.
- **probe-ya** runs on the title (as probe-hs): its `yama look consing (10 draws, B): …` and `yama shikai consing …` lines (every count
  0 B) and three `duel probe yamamoto` lines are in the log. **topdown-ya** / **footprints-ya**: 87030 (+ 87446 for the Bankai), the
  toggle at 1, the segment at 10, 0-100/2.
- **deck-87030 / -87446**: 390x844, coarse (page 0=1), 87901 at 1 sets `*one-hand*` (the log's `draw inputs end … coarse T one-hand T`);
  no 2325 needed (M4a's deck scenes needed it because 83000 has no such command). 5-600/5.
- **hud-ya**: 1280x720; 87030, 87500 / 87530 / 87560 / 87599 / 87600 at 60 … 300 (爆炎 at 300), 87446 at 360, 87441-87443 at 420 / 480 /
  540; 0-600/5.
- **select-ya (Ruling P1)**: no frozen command puts P1 Yamamoto on SELECT (2401+k is the RESULTS review; k 3 is SELECT with P1 Hisagi).
  2404, then ArrowRight at 40 (SELECT-UPDATE cycles P1's pick through PLAYABLE-ROSTER, YAMAMOTO KENPACHI ICHIGO HISAGI: HISAGI ->
  YAMAMOTO), then select-2404's Enters at 60 / 100 / 140 / 200: `duel match seed 2350 VS-CPU YAMAMOTO vs ICHIGO NORMAL`; 0-500/2.

### 1.7 The Lisp replays of the 39 traces

`gen.py replay` and `gen.py replay --live` on the 21 + 18 (the 38 Yamamoto traces and vs-hisagi-mirror): **39 of 39 OK each** (the
plain replay on the stock image, brains detached; the live one with the brains thinking and the whole A line compared, the three vs
traces on the recorder's image). Expected: pass on the 39 Yamamoto traces and the mirror: met.

### 1.8 Final counts

- Traces: 103 in INDEX (85 + 18), 2.67 M steps, 15.6 GB; `cvc-tag-y.txt` 224 lines; `cvc-tag.txt` 88 and `cvc-tag-h.txt` 193, unchanged.
- Draw: 130 scenes (95 + 35), 27950 keyed frames, 6040 MB; meshes.json unchanged.
- **The Rust gates and the bigger key.** duel-look's `tests/mesh.rs` `key_meshes` walks `$ORACLE/draw/*.bin` and asserts 95 files: with
  the 130 it should fail (as M4A_NOTES §1.9 found at 61 -> 95; read from the assert, the test not run here). Its other checks should
  hold (meshes.json is unchanged, so every scene's log still names every mesh once). The count is the lead's or Task 5 / 6's to raise to
  130 (this task does not touch `rs/`); until then `cargo test --release --workspace` on this `$ORACLE` is expected to show 1 failure. Every other Rust gate reads fixed lists (replay-gate.sh's names,
  `duel-tools` tests/draw.rs's scene lists, the cvc-tag files by name).
- Pins: `docs/bevy/oracle-index.json` (the 21 with `sha1` the new file and `sha1_no_a` the old pin; the 18 new; the 35 scenes;
  `cvc_tag_y`), `docs/bevy/cvc-tag-y.txt` (a copy, as M4a pinned `cvc-tag-h.txt`).

## 2. YSS, the Shikai, heat and 爆炎 (Task 2)

### 2.1 What is ported

- `rs/duel-sim/src/yama/`:
  - `state.rs`: YSS (`Yss`, its 9 slots in the Lisp's order; `ys` attaches as YS does, `yss` reads without attaching) and the pure rules
    of yama.lisp 402-494 (YA-BEARING-POINT … YA-AS4-KONPAKU) and YA-TOPPLE-DIR (767).
  - `heat.rs`: YAMA-SEG-X, YAMA-DMG-MULT (every branch: the hazard's frozen :x, AS4's marks, 東's garb), YAMA-NS-START, YAMA-PART,
    YAMA-HEAT-GAIN!, YAMA-HIT, YAMA-CANCEL, YAMA-SEG-HEAT, YAMA-HEAT-BACK!, YAMA-BURN!, YAMA-FREE-P, YAMA-TICK, YAMA-BLAZE-IN!.
  - `fire.rs`: YAMA-FIRE-HW, YAMA-FIRE, YAMA-HZ (:step and :touches, the topple's :ya-fall line included), YAMA-WAVE-FIRE,
    YAMA-COLUMN-FIRE, YAMA-LIVE-HZ, YAMA-RING-AT / -FIRE / -SNAP, YAMA-DOME-FIRE, YAMA-NADE-SPLIT.
  - `cine.rs`: the step events of the Shikai's three Kikon cinematics (YAMA-SHIRANUI-CINE, YAMA-ENNETSU-CINE, YAMA-NADEGIRI-CINE; 爆炎
    plays the same three): CINE-PLACE at f0 (6 / 3 / 2 m) and 撫斬's YAMA-TURN-BACK at f44. Every other AT form and every DURING is a look.
  - `debug.rs`: 87000-87419, 87460-87479, 87490, 87500-87600, 87700-87899, 87900 (YAMA-PROBE-LINE), 87901's sim side; the Bankai's,
    the looks' and the cinematics' numbers stop `unported!`; any other number logs "no debug command" as the Lisp; every command ends
    with the probe line (its YS attaches P1's YSS).
  - `mod.rs`: `REG` (in `kit::REGISTRY`): the base and blaze tables (YAMA-TICK, YAMA-HIT, YAMA-CANCEL, YAMA-DMG-MULT); the Bankai's table
    with YAMA-DMG-MULT and `unported!` entries for YAMA-BK-TICK, YAMA-BK-HIT, YAMA-KIKON-N; the 7 move hooks; `YAMA-HZ`; the 6 look
    symbols his :hooks name. YAMA-BANKAI-ENTER and the Bankai moves' hooks stay unresolved (Task 3).
- `Match.yss` (snapshot by `match_clone!`, cleared by `destroy`, so a new match's fighter starts without one). The B line prints YSS's
  9 slots when attached, `:ABSENT` otherwise: he has **no :hash hook** (`kits.json` names none for any of his forms; the Lisp H line
  prints nothing of his), so YSS appears at the first YS (an NS segment's frame 0, a gain / refund / burn attempt, a fire, the probe
  line), not every step as Hisagi's HSS does.
- `HzData::Ya(YaData)`: his fire's plist, one shape per spawner in the Lisp's key order (`Fire` `(:hot :x :heat :mark :garb)` plus the
  topple's `(:level :tower-garb)`; `Wave` `(:hot :x :heat :track :mark)`), Copy (no allocation at a spawn). `HazardKind` gains
  `YA-COL`, `YA-RING`, `YA-DOME`, `YA-FALL`. `look::Event::Hellfire` (YAMA-BLAZE-IN!'s `(emit :hellfire e)`).
- Generic sides: AHEAD and MOVE-PARAM moved to `fighter/` (fighter.lisp's; ichigo re-exports them, as `pull_opp_to`); `knobs.rs` his 18
  knobs (all in tuning.json: no extraction needed); `debug.rs` routes 87000-87999.
- `:sp-free` (爆炎's free NS / AS) and the cancel hook's site were already generic (core_sim.rs CORE-START!, CORE-CANCEL-HOOK!): nothing to add.

### 2.2 FIND-MOVE's 7 names

The frozen image answers `(eq (find-move n) (kit-move (find-kit :yamamoto :bankai) n))` T for all 7 names with a `var/` copy (E-J2,
E-J3, E-J4, E-AS1, E-AS2, E-AS2B and E-N1C; base reaches 1.59 / 1.71 / 1.52 / 1.60 / 1.60 / 2.00 / 4.50), and the entry pose's
FIND-MOVE is 爆炎's own. `kit::find_move` already gives `yamamoto/bankai/NAME` (M4a Task 3's rule): checked by
`tests/yamamoto.rs` `find_move_his_names`. YA-REACH-COPY's level 1 / 2 are `var/ya-reach-copies/NAME#0` / `#1`.

### 2.3 Params audit (M1 T3, M4A_NOTES §12.4's carry)

Every :params key his hooks read, over every Yamamoto move of moves.json: the f32 fields (`speed width range kb track near far radius`)
hold float tokens only, the integer fields (`dmg delay life hits ring-dmg stun mark garb level dmg-2 steal-fs sp-cost`) integers only. No
integer token in a float field.

### 2.4 The gate (Step 4): his 34 rows, brainless, also `--snap`

`NAMES="<every cvc-*y* / cvc-y* / *yamamoto* trace>" tools/port/replay-gate.sh --allow-unported`, and again with `--snap`: the same 34
rows both ways, no DIVERGED, no SNAP-UNP. Task 1 had already added the HARD / EASY rows and the two vs traces to the key: they are in.
Each stop is the step his awakening runs SET-FORM's :enter-hook (the trace's `P… AWAKEN` / `ZANKA NO TACHI` lines at that tick).

| trace | result | stop step (tick) |
|---|---|---|
| cvc-hy-s1 / -s2 / -s3 | UNPORTED YAMA-BANKAI-ENTER | 6604 (6304) / 6188 (5888) / 7136 (6836) |
| cvc-hy-s1-hard | UNPORTED YAMA-BANKAI-ENTER | 10108 (9808) |
| cvc-iy-s1 / -s2 / -s3 | UNPORTED YAMA-BANKAI-ENTER | 10125 (9825) / 6995 (6695) / 6325 (6025) |
| cvc-iy-s1-hard | UNPORTED YAMA-BANKAI-ENTER | 9782 (9482) |
| cvc-ky-s1 / -s2 / -s3 | UNPORTED YAMA-BANKAI-ENTER | 6515 (6215) / 8616 (8316) / 6430 (6130) |
| cvc-ky-s1-hard | UNPORTED YAMA-BANKAI-ENTER | 7309 (7009) |
| cvc-yh-s1 / -s2 / -s3 | UNPORTED YAMA-BANKAI-ENTER | 10802 (10502) / 6562 (6262) / 7219 (6919) |
| cvc-yh-s1-hard | UNPORTED YAMA-BANKAI-ENTER | 6862 (6562) |
| cvc-yi-s1 / -s2 / -s3 | UNPORTED YAMA-BANKAI-ENTER | 9921 (9621) / 8468 (8168) / 12141 (11841) |
| cvc-yi-s1-hard | UNPORTED YAMA-BANKAI-ENTER | 6231 (5931) |
| cvc-yk-s1 / -s2 / -s3 | UNPORTED YAMA-BANKAI-ENTER | 7648 (7348) / 5802 (5502) / 8410 (8110) |
| cvc-yk-s1-easy / -hard | UNPORTED YAMA-BANKAI-ENTER | 7145 (6845) / 4973 (4673) |
| cvc-yy-s1 / -s2 / -s3 | UNPORTED YAMA-BANKAI-ENTER | 9150 (8850) / 10005 (9705) / 7563 (7263) |
| cvc-yy-s1-hard | UNPORTED YAMA-BANKAI-ENTER | 9124 (8824) |
| vs-yamamoto / vs-cpu-yamamoto | UNPORTED YAMA-BANKAI-ENTER | 6624 (6324) / 8753 (8453) |
| cvctag-hy / -iy / -ky / -yh / -yi / -yk / -yy (Task 1's, recorded while this task ran: the full 103-row run below) | UNPORTED YAMA-BANKAI-ENTER | 7136 / 8563 / 7057 / 6462 / 9921 / 4557 / 7186 |
| trial-yamamoto-core | **OK** | 3049 ticks |
| trial-yamamoto-blaze | **OK** | 3199 ticks |
| trial-yamamoto-sp30 | UNPORTED YAMA-BANKAI-ENTER | 1 (0: its first trial's `E form 0 :BANKAI`) |
| trial-yamamoto-bankai | UNPORTED YAMA-BANKAI-ENTER | 1 (1) |

Before this task every one of them stopped at its first Yamamoto step (YAMA-TICK at step 301, YAMA-NS-START / YAMA-TICK /
YAMA-BANKAI-ENTER at step 1). Every trace of the key brainless with `--allow-unported` (85 before, 103 after Task 1's additions): every
row without him is OK both times (vs-hisagi-mirror, new, OK), his 40 stop at YAMA-BANKAI-ENTER, his two trials are OK; no DIVERGED.

### 2.5 Deviations

- **The Shikai's three Kikon cinematics' step events are ported here** (the lanes give `yama/cine.rs` to Task 3), as M4a Task 3 did for
  Hisagi's: without them 20 of the 30 match rows stop at YAMA-SHIRANUI-CINE / -ENNETSU-CINE / -NADEGIRI-CINE before the awakening, and
  trial-yamamoto-core at its NADEGIRI Kikon (step 1809). `CineName::Yama(YaCine)` is the one new line in `cine.rs`; duel-look's
  `kits.rs` takes it with two no-op arms (`// look:` Task 7).
- **The replay's E-line comparison now keeps the combat log lines only** (`duel-tools/src/replay.rs`, RP-DRIVE's
  `(remove-if-not #'tr-log-p …)`, which the port had left out): his trials send `E cmd 87411` … and every 87xxx command prints a
  `duel probe yamamoto` log-msg line, which the recorder never keeps as an e line. No earlier trace sent a command that prints one.
- `look::Event::Hellfire` makes duel-look's FEEDBACK-SYSTEM match one arm longer: a no-op arm in `fx/feedback.rs` (`// look:` Task 6).
- `tests/fighter.rs` `awaken_command_without_p` tested the stub path of a kit not registered with Yamamoto's; every live kit is
  registered now, so it uses a copy of his Shikai under the retired Rukia's name (the same path, the same `unported!`).
- The core.lisp checks over `*FORMS*` (86, 137, 259 / 260 / 658) now walk his Shikai and 爆炎 too (the plan's "his base and blaze
  forms"), though the frozen `*FORMS*` never listed him: 86 and 137 hold on his data; 658 needs his kit exempt from the :kikon move,
  as Kenpachi's is (he has no O rush).

### 2.6 Gates (Step 5)

| gate | result |
|---|---|
| `tools/port/replay-gate.sh` (also `--snap`) | 47 OK / 47 OK |
| `tools/port/replay-gate.sh --live` (also `--snap`) | 48 OK / 48 OK |
| `duel-tools cvc --check $ORACLE/cvc-tag.txt` | 88 lines equal |
| `duel-tools cvc --pairs kh,hk,hi,ih,hh --check $ORACLE/cvc-tag-h.txt` | 193 lines equal |
| `duel-tools draw --check --exact`, the 95 pinned scenes | 94 exact, cine-ic-kessa-getsuga's fxa 3.73e-9 (the same with `main`'s binary); 0 allocations |
| `tools/port/replay-gate.sh --wasm` / `--wasm --live` | 47 OK / 48 OK |
| `ORACLE=… cargo test --release --workspace --no-fail-fast` | 444 passed, 1 failed, 3 ignored: the failure is duel-look `tests/mesh.rs` `meshes_match_key`'s file count (130 scenes in `$ORACLE/draw` since Task 1's new scenes, against its 95), independent of this code; new: `tests/yamamoto.rs` 8, `replay.rs` `yamamoto_bench_allocs` (0 allocations up to the awakening in cvc-yk-s1, -yy-s1, -yh-s1) |
| `cargo clippy --workspace --all-targets` (also `--release`; duel-sim / -data / -look / -app on wasm32 with build-web.sh's RUSTFLAGS) | 0 warnings |

## 5. His look rows, bodies and HUD bits (Task 5)

### 5.1 His bodies and weapons

`mesh::PORTED` gains `("yamamoto", [])` and `("skeleton", [])`:
- the bodies `yamamoto`, `yamamoto-bare`, `yamamoto-tybw` (the name or `yamamoto-…`);
- `skeleton`, 南's dead: a look body with no kit, so it is a row of its own (its weapon list stays empty: that list goes through
  `d.weapons`);
- `ryujin-jakka`, `zanka` (his kits' `:weapon`) and `ya-cane` (their `:intro-weapon`) come in through the kits, as Hisagi's did.

Every id of the registry is now built: 670 of 670 (453 before, + 217). No mesh builder was needed: none of his four bodies has a
`:squash`, an MB-BOX `:colors` or an MB-PLANE.

`meshes_match_key` over the 130 scenes (Task 1's 35 landed at 03:54 while this ran; `files.len()` 95 -> 130):
- 558 drawn (363 + 195 of his 217), 1,818,882 floats, 11,325 not bit-equal, worst 3.92e-14 (`*ST-FLOOR*`, unchanged from M3a; none of
  his is worse). Every group of his is drawn by some scene: the four bodies' parts, extras and hulls, `ryujin-jakka`, `zanka`,
  `ya-cane`. 112 ids undrawn (90 before + 22 of his), checked by vertex count only.
- Before Task 1's scenes, the 95 old ones drew 45 of his (`menus`: the `yamamoto` body and `ryujin-jakka` on SELECT), all within the
  tolerance.
- If Task 1 re-records its scenes, the lead reruns `cargo test -p duel-look --test mesh` after the merge (the counts 130 / 558).

### 5.2 Clips and reach

- `fk_matches_key` already walks every clip of clips.json: 400 files, his 63 `ya-*` among them with the forms `yamamoto/base`,
  `/blaze` and `/bankai`, bit-exact (largest error 0). No code.
- **The brief's art.lisp lines 59 / 99 / 100 / 413 never walk him:** core.lisp's `*FORMS*` (line 10) has no Yamamoto. Line 59 already
  takes every body (the thinnest hurt radius without the skeleton). art.lisp checks him in its own block, lines 107-345. Adding him to
  the Rust `FORMS` would check what the Lisp never does, so the block is ported instead (`tests/art.rs`):
  - `art_lisp_yamamoto_bankai_reach`: the Bankai's 14 named moves (J1-J4, NS1a-c, AS1, NS2c, AS2 / AS2b with the hand, AS4, SA, the NS
    strike), ±0.15 m, ONE-SIDED `ya-e-n1a`, `-n1c`, `-n2c`, `-as2b`;
  - `art_lisp_yamamoto_shikai_blaze_reach`: every move of `:base` (15) and `:blaze` (19) with a window and a clip, in name order,
    TSUKABI with the pommel (z 0.285), IKKOTSU with the fist, ONE-SIDED the NS3c / AS3c / SA of both;
  - `art_lisp_yamamoto_plants`: `*YA-PLANTS*`' 8 grip checks (0.03 m and 0.01 m off, ≤ 0.1).
  - Each reach row is also held to the frozen run's printed art and edge (its `~,2f`, ±0.0051 m): a scratch host image
    (the runner's loads, then only `tests/duel-rules/core.lisp` and `art.lisp`: 1380 checks, 0 fails) printed the tables the test
    carries.
- **Not ported here** (each needs a look constant or function the looks port; owner: Task 6 unless the lead says otherwise):
  - 西's flame edge (lines 146-163: YA-FLAME-OUT!, `*YA-REACH-MOVES*` copies, `*YA-CHARGE-REACH*`);
  - the cast checks (Bankai 11, Shikai 20, 爆炎 4) and the stance-3 loop (FK only, but long predicate tables: cheap to add with the
    clip-frame checks);
  - NSc's cut and the head top (the tower's `+YA-CONE-*+` / `+YA-TOWER-*+` constants, YA-TOWER-HEIGHT);
  - the clip-frame checks of E-J4 / AS4 and the Shikai / 爆炎 lists, the link jumps, the 45° root-turn check;
  - the source walk (no look writes heat or a hazard's data: a Lisp-source check, no Rust twin) and the constants block (lines
    376-413: the look constants against the sim's).

### 5.3 His HUD bits

`rs/duel-look/src/hud/yama.rs`:
- **YAMA-HUD-LABEL** (`MeterLabel`, row in `kits::LOOKS`): HEAT in the Shikai, GOKUEN in 爆炎. WEBHUD-TAG gives it as the tag, and
  LHUD-KIT-KIND reads it as the kit strip's kind 4 / 5. The Bankai's meter (ZANKA, max 1) has no label: the Bankai shows no strip.
- **YAMA-BK-TAG** (`HudTag`, row in `kits::LOOKS` since fix round 2, after Task 2's merge): `bk_tag(m, e)` reads `m.yss.get(e)` (the
  Lisp's `yss`, never `ys`: no YSS is made) and `bk_tag_of(marks)` picks `*ya-bk-tags*` verbatim; marks 0 or no YSS is "" (the hook's
  NIL: WEBHUD-TAG does not fall through to the meter's name). The symbol no longer reaches `LATER`'s unported bit.
- **The heat strip** (lhud-plate.lisp LHUD-HEAT) is `Hud::heat` in plate.rs, reached from `Hud::kit` for kinds 4 / 5. It serves both the
  plate and the phone deck's strip (deck.rs already gates on kinds 2-5). It reads only the model (`hv(o+15)`, `o+16`, `o+21`), so it
  needs no Yss. The `unported` text "Yamamoto's heat strip" is gone.
- **His deck look**: none of his three kits names a `:deck` hook, so canvas.rs needs nothing. His look on the phone deck is the kit
  strip (LHUD-HEAT) and the marks by the pointer (LHUD-MARKS-AT, already ported in M3b), both through the shared deck code.
- `hud::yama::tests`: the label by form, every marks value's tag and what the HUD reads back from it (yamamoto.lisp 144, 536-540's tag
  values), and yamamoto.lisp 603-610 (the Bankai's seals 東 西 南, the Shikai's 火 城 撫, LHUD-MARKS, the kinds, the tag line without
  marks). Task 3 can list those yamamoto.lisp lines as ported here.

### 5.4 The draw key (Step 3)

Not run: blocked by the other lanes, as planned.
- `hud-ya`, `deck-87030`, `deck-87446` landed in `$ORACLE/draw` at 03:54. `duel-tools draw --check … --arrays hb,hk` on each stops
  `draw UNPORTED <scene> frame 0: debug 87030` (Yamamoto's scene setup, Task 2 / 3's sim command).
- The replay needs Yamamoto's sim (Task 2: YAMA-TICK; Task 3: the Bankai's marks for `deck-87446` and hud-ya's Bankai
  frames), and every Yamamoto frame stops at the YAMA-DRAW `look_unported` gate (Task 6). M4a ran its HUD check with a local,
  uncommitted patch to `duel-tools draw` ignoring the look's `look_unported` (M4A_NOTES §6.3); the same applies here.
- So the full scenes are not replayed yet (the strip alone is keyed: below). The check, after Tasks 1-3 (and Task 6's gate lift, or the local patch):
  `duel-tools draw --check $ORACLE/draw/hud-ya --arrays hb,hk` and the same on `deck-87030`, `deck-87446`; a mutation (the strip's
  tick colour, the bar's fill) should move `hb`.

**Fix round 1 (the review's Important 2): the strip against the key without the sim.** `rs/duel-look/tests/heat.rs`
`heat_strip_matches_key` draws `Hud::kit` alone (made `pub` for it) at P1's desktop plate lane, and requires the records to be a
contiguous run of `hud-ya`'s keyed `hb`, within the tolerance.
- The lane: LHUD-PLATE's top, name row, bar and souls' row at 1280 x 720, dpr 1.
- The paint state the plate leaves before the strip: PAINT-RESET, then LHUD-BAR's stripes switched off. PAINT-PATTERN-OFF! keeps their
  width and origin, which every later vertex carries in its unused pattern lanes: the first try differed only there.
- The frame's heat, the drain's floor and the UI clock are searched, and the heats the scene sets are asserted. Each frame matched:
  | frame | kind | heat | floats | tier |
  |---|---|---|---|---|
  | 115 | 4 | 0 | 960 | the empty bar |
  | 175 / 235 / 295 | 4 | 30 / 60 / 99 | 1,152 | a partial fill and the ticks |
  | 300 | 4 | 100 | 1,152 | the full bar pulsing white (clock 301 frames) |
  | 305 / 325 | 5 | 100 | 1,248 | 爆炎 white-hot, full |
  | 330 / 355 | 5 | 99 / 95 | 1,248 | 爆炎 draining, -2%/s |
- Then each strip draws again with 0 heap allocations (a counting allocator, the test alone in its binary).
- Two mutations fail it: the ticks' colour (frame 115) and 爆炎's mix 0.5 + 0.4k (frame 305).
- **Still unkeyed:** the drain's floor (MIN 1 pulsing: the scene never holds the Reishi at 1) and the mirrored strip (P2, or the phone
  deck's left hand). They wait for the full replay of `hud-ya` / `deck-87030` / `deck-87446` above.

**Fix round 2 (after Task 2's merge): the scenes replayed for the HUD.** `duel-tools draw --check … --arrays hb,hk --exact`, with a
local, uncommitted patch to `duel-tools draw` that ignores the look's `a Yamamoto fighter's look (M4b)` gate (YAMA-DRAW is Task 6's;
the sim still stops as before), as M4a did:
- `hud-ya` frames 0-355: `draw OK hud-ya 72 [hb,hk]`, largest error 0, 0 allocations in 350 frames, `draw_frame` 0 in 355. Frame 360
  stops at `debug 87446` (the Bankai: Task 3), so its Bankai tag and marks frames (420-600) wait.
- `deck-87030` whole: `draw OK deck-87030 120 [hb,hk]`, largest error 0, 0 allocations in 599 frames.
- `deck-87446` stops at frame 0 on `debug 87446` (Task 3).
- Every array (no `--arrays`): both stop at the first keyed frame on `dq` (57 records, key 103): his body, undrawn behind the gate
  (Task 6).
- Without the patch, all three stop at frame 0 on the gate.

### 5.5 The startup heap (M4b-R2)

`tools/port/build-web.sh duel-app dist/rs-m4b-t5 release`, then `tools/run.mjs DIST --max-heap 200 --secs 8` (measurement only) on this
dist and on Task 1's `main` dist (`dist/rs-m4b-base` in the t1 worktree), one after the other at a load of about 18:

| tree | startup |
|---|---|
| main 9ba4d278 (Task 1's base dist) | 109.3 MB |
| this lane (Task 5) | 112.6 MB (twice: the measurement and page-smoke row 1) |

- **What grew:** +3.3 MB, his 217 meshes built at startup (the only startup change of this lane; the HUD bits are code).
- **page-smoke** (`tools/port/page-smoke.sh dist/rs-m4b-t5`, the gate unchanged at 113.3 MB): all 15 rows pass.
- **0.7 MB is left under the gate.** Task 6's per-side look state and Task 7's cinematics will likely cross it: by M4b-R2 the lead may set
  it to the measured value + 4 MB (meshes and tables), never above 128.0. Not raised here.

### 5.6 Gates run on this lane

- `ORACLE=… cargo test --release --workspace --no-fail-fast`: 441 passed, 0 failed, 3 ignored (436 + `hud::yama`'s 2 + art.rs' 3). The
  m0a spike embeds `build/port/capture/frames.bin`: a fresh worktree needs it (linked here from the main worktree's `build/`).
- `cargo clippy --workspace --all-targets` (and `--release`; duel-app / -look / -sim / -data on wasm32 with build-web.sh's RUSTFLAGS): 0.
- `duel-tools draw --check --exact` over the 95 old scenes: 94 exact, cine-ic-kessa-getsuga's known float (frame 110 fxa, 3.7e-9: within
  the tolerance, as before).
- `tools/port/page-smoke.sh dist/rs-m4b-t5`: all 15 rows (§5.5).
- Not run (this lane touches no sim file): replay-gate, cvc, page-log-check, stills.

## 3. The Bankai, his cinematics' step events, the stubbed mode gone (Task 3)

### 3.1 What is ported

- `rs/duel-sim/src/yama/bankai.rs` (yama.lisp 801-875): YAMA-BANKAI-ENTER (the Bankai's :enter-hook, through `Reg.move_hooks` as every
  form hook), YAMA-MARK!, YAMA-BK-HIT, YAMA-REACH-SWAP, YAMA-BK-TICK, YAMA-GARB-SET / -SPENT, YAMA-AS4-START / -SPENT, YAMA-KIKON-N.
- `yama/fire.rs` (742-798): YAMA-TOWER-SPOT, YAMA-TOWER-FIRE (rise or climb: a climb rewrites the standing tower's life and data in
  place), YAMA-TOPPLE-FIRE (the tower destroyed before the fall spawns, as the Lisp), YAMA-SHATTER-FIRE (its heap's look defaults to
  level 1, garb 0 when no tower stands).
- `yama/state.rs`: `garb_copy` (`*ya-garb-copies*`) and `copy_p` beside `reach_copy`.
- `yama/mod.rs`: the Bankai's table is real (`bk_tick`, `bk_hit`, `kikon_n`, `heat::dmg_mult`); `MOVE_HOOKS` gains YAMA-BANKAI-ENTER and
  the five Bankai move hooks; the looks it names (`:planted`, `:victim-look`, `:armored-fx`, `:hud-tag`) were already in `LOOKS`.
- `yama/cine.rs`: the five Bankai-side cinematics join the Shikai's three (len / hold from their DEFCINEs, as Task 2's and M4a's tables).
  Their step events, in script order:
  - YAMA-TENCHI-CINE f0: FACE-EACH-OTHER at 2.4 m (no CINE-SAVE: CINE-END gives nothing back, as the Lisp).
  - YAMA-BANKAI-CINE: none (its two weapon swaps are the model's).
  - YAMA-HIGASHI-CINE f0: CINE-PLACE 2.2.
  - YAMA-NISHI-CINE: f0 CINE-PLACE 1.4; f53-64 YAMA-NISHI-LEAP (the victim's x, y, z); f66-215 YAMA-NISHI-WALK (both along one line taken at
    the frame's start, YAMA-NISHI-WALKED / -BACKED; its YAMA-NISHI-TRACK camera is a look); f216 YAMA-NISHI-PASS (FACE-EACH-OTHER at -2.0,
    both yaws + 3.1415927).
  - YAMA-MINAMI-CINE: f0 CINE-PLACE 5.0; every step frame %YA-SINK writes the victim's root height (`*ya-sea*`, the victim's body's hurt
    height taken at f0, is read off his body each frame: the same body for the whole cinematic); f130 his yaw + π; past f130
    YAMA-MINAMI-WALK. Every DURING of the five is a look (none writes a transform or a fighter), so `Reg.cines.draw` stays a no-op.
- `yama/debug.rs`: 87420-87436 (a Bankai segment / AS segment on its own, KM's P1-kit-else-FIND-MOVE), 87437 (the :armored event), 87438,
  87440, 87441-87443, 87445, 87446, 87447 (the `duel yamamoto switch` line), 87456 / 87457, YAMA-CINE-AT for 87450-87452 **and 87482-87487**
  (the same function; R9's look list does not name them), and the cinematic holds 87601-87699 / 87910-87999 (`Cine.hold`, a sim write:
  R9 listed them with the looks; ported here since they are one line in this file). YAMA-CINE-AT's STAMPS-CLEAR is a look:
  `LookEvent::KitProbe { who: Yamamoto, code }` at its place (duel-look `kits::probe` takes it with a no-op arm for Tasks 6-7), and its
  `(setf *words* nil)` is `LookEvent::ClearWords` (CLEAR-WORDS is exactly that setf). 87448 / 87449 / 87480 / 87481 (the looks' consing
  lines, the camera, the footprints) still stop `unported!` (Tasks 6-7). `probe_line` copies the two YSS slots it prints (no clone).
- Knobs: `*ya-tower-stand*`, `*ya-tower-ahead*` (both already in tuning.json: no extraction).

### 3.2 Decisions

- **The tower's data has its own shape**: `YaData::Tower { level, garb, h }` (`(:level :garb :h)`) and the shatter's look
  `YaData::Heap { level, garb }`, each hashed in the Lisp's key order. Their `hot()` / `heat()` are the GETF defaults (0), `x()` is
  `(or … 1.0)`, `set_heat` and `mark()` find no key (so YAMA-HEAT-BACK!'s loop over his hazards skips a tower, as `(getf data :heat)` NIL
  does). `components.rs` / `hashline.rs` are Task 2's lane (merged, closed).
- **YAMA-REACH-SWAP is O(1) a step and allocation-free**: each live Bankai step tests the move in play against the copy it would become
  (`copy_p`: two `strip_prefix` on its id); only when it is not that copy yet (the first step of a reach move under a charge, of NS1c under
  the garb) is the copy looked up (`copy_of`, a scan of the moves: once a move, `ponytail:` noted). `yamamoto_bench_allocs` proves 0 B.
- **YSS attach timing**: YAMA-BK-TICK's three calls attach YSS every live Bankai step (the B line shows it from the awakening on, as the
  Lisp's); YAMA-BANKAI-ENTER's YS is inside its CLOG, whose arguments the Lisp evaluates only while `*combat-log*` is on: the port does the
  same (`if m.log_on`). The rows replay with the log on and the bench with it off; both pass.
- **`E core-start`'s lower-case lookup (M4A_NOTES §12.4's carry)**: moot for his moves, as it was for Hisagi's: trial-yamamoto-bankai's only
  two `E core-start` lines start P2's `:KE-Z-AS1` and `:IC-AS2B` (no trace starts one of his moves that way); the row replays OK.
- No DIVERGENCES entry: no Lisp quirk found in these functions or scripts.

### 3.3 The stubbed mode is gone (M4b-R6)

`flow::stub_tick` and its section, `Match.stubs` (and its `match_clone!` entry), the `:tick` stub's call of it (kit.rs: the stub is the plain
`unported!` again), `duel-tools replay`'s `--stub` / `--mask` (`Opts`, `USAGE`, `parse_args`, the OK (stubbed …) outcome, `run()`'s two
arguments, `masked`, the mask parameters of `compare` / `b_diff`, the `mask_prefixes_and_keeps` test; `live_flags_parse` keeps the two
spellings among its refused flags), and replay-gate.sh's `--stubbed` and OK-MASKED. Nothing in `rs/` or `tools/` names them now.

### 3.4 Tests

- `tests/yamamoto.rs`: yamamoto.lisp's Bankai checks, 114 of 290-652 (`bankai_data`, `bankai_reach_and_garb`, `bankai_marks_and_as4`,
  `bankai_tower`, `bankai_looks_data`); the other 9 there (536 / 538 / 540's YAMA-BK-TAG values, 604-610's Lisp HUD) and 144 are Task 5's
  duel-look tests. 231 of 241 in duel-sim (PORTED.md).
- `form_change_keeps_the_lisp_state` (Review Focus 1) and `debug_scenes_match_the_key` (Step 4): 21 of Task 1's scenes stepped headless
  (`flow::frame_headless`, the raw clock their key ran on, J held over cine-ya-tenchi's frames 0-150), every probe line and combat-log line
  equal to the key's `.log`: forms-yamamoto (heat 100 into 爆炎 at his next neutral, the Bankai from 爆炎: heat 84.0 -> 0), quiet-87600,
  hud-ya, segs-ya-bankai (南's tower raised, climbed, toppled, shattered), cine-ya-tenchi (AS4 off three marks: -5 Konpaku), quiet-87000 /
  -87201 / -87446, segs-ya-shikai / -blaze / -bk-as, cine-ya-awaken / -higashi / -nishi / -minami / -shiranui / -ennetsu / -nadegiri /
  -blaze-shiranui, hold-ya-87650 / -87930 (433 lines: 153 + 280). No scene changes form with a hazard of his alive (each block's 87030
  clears them first).
- Review Focus 1's cases in the 32 replay rows (counted from the key's log and B lines; a hazard of his = a `:YA-` kind or his wave's
  `(:HOT,9999` data in that step's B line):

  | case | events | rows |
  |---|---|---|
  | heat 100 into 爆炎 (GOKUEN: the entry pose) | 5 | 4 |
  | 爆炎 decaying out (GOKUEN over) | 4 | 4 |
  | the awakening with heat > 0 (ZANKA NO TACHI: heat > 0) | 11 | 10 |
  | the awakening with a hazard of his alive | 2 | 2 |
  | a Kikon / Soul Break with a hazard of his alive | 77 | 26 |
  | the awakening out of 爆炎 (AWAKEN! while in it) | **0** | 0 |

  The awakening out of 爆炎 is **uncovered** by a replay row (Task 1: no battle seed enters 爆炎 before he awakens); its :enter-hook from
  爆炎 is forms-yamamoto's 87446 (SET-FORM, the same hook, heat 84.0 -> 0), with no hazard alive. All eight cinematics play in the key's
  traces (TENCHI 4, BANKAI 39, HIGASHI 23, NISHI 18, MINAMI 9, SHIRANUI 20, ENNETSU 4, NADEGIRI 2 traces), every step bit for bit.
- `duel-tools` `yamamoto_bench_allocs`: the whole match now (it stopped at the awakening).

### 3.5 Gates

| gate | result |
|---|---|
| `tools/port/replay-gate.sh` (the default set: 47 + his 21 cvc, 7 cvctag-y, 4 trials) | **79 OK** |
| `replay-gate.sh --snap` | 79 OK (no SNAP-UNP) |
| `replay-gate.sh --wasm` | 79 OK |
| `replay-gate.sh --live` / `--live --snap` / `--wasm --live` | 48 / 48 / 48 OK (his live rows are Task 4's) |
| `duel-tools cvc --check $ORACLE/cvc-tag.txt` / `--pairs kh,hk,hi,ih,hh --check cvc-tag-h.txt` | 88 / 193 lines equal |
| `duel-tools draw --check --exact`, the 95 pinned scenes | 94 exact, cine-ic-kessa-getsuga's fxa 3.73e-9 (as before); 0 allocations in each. His 35: 34 stop `draw UNPORTED` at frame 0 (a meter :label, Task 5's), select-ya runs (fu 8.97e-2: his menu mask, Task 8's) |
| `ORACLE=… cargo test --release --workspace --no-fail-fast` | 450 passed, 1 failed, 3 ignored: the failure is duel-look `tests/mesh.rs` `meshes_match_key` (130 scenes in the key, it asserts 95: Task 5 fixes it); +7 in `tests/yamamoto.rs`, −1 `mask_prefixes_and_keeps` |
| `yamamoto_bench_allocs` | 0 allocations in 24720 / 24480 / 15480 battle steps (cvc-yk-s1 / -yy-s1 / -yh-s1, the whole match) |
| `cargo clippy --workspace --all-targets` (also `--release`; duel-sim / -data / -look / -app on wasm32-unknown-unknown with build-web.sh's RUSTFLAGS) | 0 warnings |

Not run: page-smoke, page-log-check, stills.py (no duel-app or page file changed; duel-look's one edit is a no-op match arm).

### 3.6 Files outside the lane

- `components.rs`, `hashline.rs`, `knobs.rs` (Task 2's lane, merged): the two `YaData` variants, their B-line encoding, two knobs.
- `kit.rs` (shared): the `:tick` stub's stubbed-mode call removed (R6 requires it); `state.rs`: `Match.stubs` removed (R6).
- `tests/kit.rs`: `no_kit_arm_in_generic_modules`' ALLOWED loses flow.rs's `"YAMA-TICK" => {` line (it went with `stub_tick`).
- duel-look `kits.rs` (shared): the `Character::Yamamoto` no-op arm of `probe` (YAMA-CINE-AT's STAMPS-CLEAR, Tasks 6-7).
- The brief's `gauges.rs` and `cine.rs` needed nothing: the Bankai's :enter-hook runs through SET-FORM's resolved form hooks and his
  cinematics through `Reg.cines`, as Task 2 built them.
- The worktree's `build/port/capture` is a symlink to the main worktree's (ignored: `spikes/m0a` includes `frames.bin` at compile time).

## 4. The CPU on Yamamoto (Task 4)

### 4.1 What is ported: nothing in the CPU

The generic core CPU and the MCTS already play him: before any edit in this lane, a `--live` sample of 12 of his rows (cvc-yk-s1,
cvc-ky-s1, cvc-yy-s1, cvc-yi-s1, cvc-iy-s1, cvc-yh-s1, cvc-hy-s1, cvc-yk-s1-hard, cvc-yk-s1-easy, vs-yamamoto, vs-cpu-yamamoto,
vs-hisagi-mirror) replayed OK, every A line equal. Why nothing was left:
- What the CPU reads of his kit is data, ported with it: his `:core :ns-range` (CAI-NEUTRAL's ranged band, core-ai.lisp 284 →
  `core_ai.rs` 595; STRAT-FEATS' `:wave`, strategy-glue.lisp 35 → `glue.rs` 80) and `:sp-free` (KIT-SP-START-P, kit.lisp 556 → `kit.rs`
  94, which the CPU's SP checks call), and his moves' classes in the light model (MC-MOVE-REC, from the move data).
- **No strategy, style or style knob names him** (`tables.json`'s `strat_lookup` has no row with YAMAMOTO on either side;
  `cpu/mod.rs` `strat_lookup_reads_the_hard_row` asserts one case). So in all seven pairings both sides play the core CPU with no Q
  selector and no style, and his opponents' styles (KEN-KI, Ichigo's, Hisagi's five) never run against him. The strategy layer, the
  styles and the light model's outcome tables needed no Yamamoto row.
- The HARD paths (the decoupled-UCT search, the `*mc-sure*` deferral with M4a's LOOP MAXIMIZE tie, the full-sim jobs whose rollouts run
  his heat, fire and Bankai on the scratch match) were ported in M2 / M4a; Tasks 2-3 made his sim whole, so the rollouts run whole.

What this lane added is the gate's wiring and its proofs:
- `rs/duel-tools/src/cvc.rs`: `--pairs` gains `yk,ky,yi,iy,yh,hy,yy` (debug 2102, then 2000 + 28 / 47 / 1 / 25 / 16 / 3 / 11: M4b-R4,
  §1.4's scan), printed in cvc-tag-y.txt's order.
- `tools/port/replay-gate.sh`: `--live`'s set gains his 39: the 21 cvc, the 7 cvctag-y, the 7 HARD rows and cvc-yk-s1-easy (`--live`),
  vs-yamamoto, vs-cpu-yamamoto and vs-hisagi-mirror (`--live --inject-side 0`).
- `rs/duel-tools/src/replay.rs` (Task 3's lane, merged; the brief names its test): the live replayer counts the HARD paths it reaches
  (`RunResult.hard`, below); `live_first_step_matches_the_key` gains cvc-yk-s1, cvc-ky-s1 and cvc-yy-s1 (every `p*.brain-*` field of
  step 301; checked by their A fields only, as M4a's three Hisagi rows: with no strategy there is no judgement to rebuild, and the
  judgement dump holds M2's 15 rows), 21 rows; `live_allocs_yamamoto`; `live_hard_paths_yamamoto`.

### 4.2 Step 1 (the expected RED)

- **The deferred Lisp rows: none.** strategy.lisp, style-knob.lisp, mcts.lisp, xch-ai.lisp and fuzzy.lisp hold no Yamamoto check
  (`grep -ci yama`: 0 in each); PORTED.md's rows are unchanged and its Task 4 paragraph says so.
- **`live_first_step_matches_the_key` on the three rows**: it did not fail on their A fields; its first run panicked at the cue rebuild
  (`b.strat.unwrap()`: a Yamamoto pairing has no strategy), so the A-field-only skip moved ahead of the rebuild. It then passed.
- **The one real RED**: `duel-tools cvc --pairs yk,ky,yi,iy,yh,hy,yy --check $ORACLE/cvc-tag-y.txt` → `cvc: bad argument "--pairs"
  "yk,ky,yi,iy,yh,hy,yy"`, exit 2, before the cvc.rs edit.

### 4.3 The HARD paths his rows reach (Task 1's table against the Rust run's counters)

Counted in the Rust run itself by the live replayer, as the gate runs each row (`--live`, the vs traces' human `--inject-side 0`): a plan
is `mc_plan[5k]` 0 → 1 between two step ends, a deferral a change of `mc_next[k]` (MC-NEUTRAL's `*mc-sure*` branch is its only write),
jobs and rollouts are `Search.mc_stats[0]` / `[1]`. `live_hard_paths_yamamoto` asserts every cell.

| trace | plans P1 / P2 | jobs | rollouts | deferrals P1 / P2 | §1.5 (plans, jobs, deferrals) |
|---|---|---|---|---|---|
| cvc-yk-s1-hard | 2 / 6 | 8 | 16 | 197 / 261 | 2 / 6, 2 / 6, 197 / 261 |
| cvc-ky-s1-hard | 6 / 2 | 8 | 16 | 338 / 205 | 6 / 2, 6 / 2, 338 / 205 |
| cvc-yi-s1-hard | 8 / 0 | 8 | 16 | 489 / 0 | 8 / 0, 8 / 0, 489 / 0 |
| cvc-iy-s1-hard | 0 / 9 | 9 | 18 | 0 / 645 | 0 / 9, 0 / 9, 0 / 645 |
| cvc-yh-s1-hard | 10 / 13 | 23 | 46 | 396 / 315 | 10 / 13, 10 / 13, 396 / 315 |
| cvc-hy-s1-hard | 11 / 2 | 13 | 26 | 345 / 304 | 11 / 2, 11 / 2, 345 / 304 |
| cvc-yy-s1-hard | 1 / 2 | 3 | 6 | 592 / 526 | 1 / 2, 1 / 2, 592 / 526 |
| cvc-yk-s1-easy | 97 / 109 | 206 | 412 | 0 / 0 | 97 / 109, 97 / 109, 0 / 0 |
| vs-yamamoto (NORMAL Kenpachi) | 0 / 172 | 172 | 344 | 0 / 0 | 0 / 172, 0 / 172, 0 / 0 |
| vs-cpu-yamamoto (NORMAL Yamamoto) | 0 / 176 | 176 | 352 | 0 / 1 | 0 / 176, 0 / 176, 0 / 1 |
| vs-hisagi-mirror (NORMAL Hisagi) | 0 / 77 | 77 | 154 | 0 / 0 | 0 / 77, 0 / 77, 0 / 0 |

Equal on every row. So a HARD Yamamoto's decoupled-UCT search and its deferrals (every pairing), each HARD opponent's against him, the
HARD and EASY full-sim jobs, a NORMAL Kenpachi's jobs against a human Yamamoto (the stand-in brain in his seat inside the rollouts), a
NORMAL Yamamoto's jobs and its one deferral against a human Kenpachi, and the Hisagi mirror's 77 are keyed by the live gate's A lines.

### 4.4 The gate (Step 3)

| check | result |
|---|---|
| `replay-gate.sh --live` (48 + his 39) | **87 OK** |
| `replay-gate.sh --live --snap` | 87 OK (no SNAP-UNP, no CPU-UNP) |
| `replay-gate.sh --wasm --live` | 87 OK |
| `replay-gate.sh` (the default set) | 79 OK |
| `duel-tools cvc --check $ORACLE/cvc-tag.txt` | 88 lines equal |
| `duel-tools cvc --pairs kh,hk,hi,ih,hh --check $ORACLE/cvc-tag-h.txt` | 193 lines equal |
| `duel-tools cvc --pairs yk,ky,yi,iy,yh,hy,yy --check $ORACLE/cvc-tag-y.txt` | **224 lines equal** |
| `live_allocs_yamamoto`: the 21 cvc + 7 cvctag-y, both CPUs on | 0 allocations in every battle step (12,120-24,840 steps a row; 210-325 jobs, two rollouts each) |
| `live_hard_paths_yamamoto` | the 11 rows of §4.3 equal |
| `ORACLE=… cargo test --release --workspace --no-fail-fast` | 460 passed, 0 failed, 3 ignored (+2: `live_allocs_yamamoto`, `live_hard_paths_yamamoto`) |
| `cargo clippy --workspace --all-targets` (also `--release`; duel-sim / -data / -look / -app on wasm32-unknown-unknown with build-web.sh's RUSTFLAGS) | 0 warnings |

Every check runs with `Match.rulings` at its default (off: the frozen Lisp; `Match::new`'s, untouched). Not run (no look, page or app
file changed): draw, page-smoke, page-log-check, stills.

### 4.5 Files outside the lane

- `rs/duel-tools/src/replay.rs` (Task 3's, merged): the brief's `live_first_step_matches_the_key` lives there; the live replayer's HARD
  counter (`Replayer.hard`, `RunResult.hard`: four counters at each step end, live only) and the two new tests beside M4a's.
- `rs/duel-sim/tests/PORTED.md`: Task 4's paragraph (no row changed).
- No file under `rs/duel-sim/src/cpu/` changed, and no DIVERGENCES entry: no Lisp quirk met.

## 6. YAMA-DRAW, his fire and the looks only he reaches (Task 6)

### 6.1 What is ported

- `rs/duel-look/src/draw/yama/` (yama-art.lisp YAMA-POSE / YAMA-DRAW and yama-look.lisp, by hand):
  - `mod.rs`: the tables (`Knobs`: `*ya-scars*` as YA-SCAR-V's floats (its half-lengths through the double `(/ pi 180)`, rounded once),
    `*ya-ash-tints*` / `-flash*` / `-joints*`, `*ya-plants*`, `*ya-reach-moves*`, `*ya-charge-reach*`, `*ya-garb-sizes*`, `*ya-dead-cap*`,
    `*ya-s5-cines*`, all read from tuning.json; the clips the looks compare by address; the skeleton's and his three bodies'
    proportions), the look globals (`YaLook`, §6.2), the shared macros (%YA-K, %YA-HF, %YA-CORE, %YA-UP, YA-HEAT-TIER, %YA-TONGUE,
    %YA-SEG, YA-HZ-TIER), the hooks YAMA-POSE, YAMA-DRAW, YAMA-PLANTED, YAMA-ARMORED-FX, YAMA-VICTIM-LOOK, the garb's trailing spring
    (YAMA-LEAN-STEP / -DRAW / -USE), YA-SK-TIER, YA-STANCE-TIER, YAMA-S5-CINE-P, and his hazards' look dispatch (`hz_look`).
  - `shikai.rs`: YAMA-BLADE-FIRE, %YA-POMMEL-FIRE, YAMA-STANCE-FIRE, YAMA-SK-CODE / -MOVES, the hazard looks YAMA-SPIRAL-, -LANCE-,
    -COLUMN-, -TORNADO-, -RING-, -DOME-LOOK, %YA-PILLAR, %YA-WAVE-LINE; yama.lisp YAMA-FOOTPRINTS (87481) with engine DRAW-CIRCLE.
  - `blaze.rs`: YAMA-SCAR-GLOW, YAMA-ENNETSU-LOOK, YAMA-RING-CLOSE, YAMA-BLAZE-IN-LOOK, %YA-FIST-FIRE.
  - `bankai.rs`: YA-DEAD (and %YA-PLACE!), %YA-CRACK-STAR, %YA-GARB-TONGUES, YAMA-HANDS- / -SWARM- / -TOWER- / -TOPPLE- / -SHATTER- /
    -AS3B- / -PILE-LOOK, %YA-CLIMBER, %YA-CONE-DRAW, %YA-TOWER-ASH / -BREAK-FX / -CUT-FX, YAMA-GARB-K / -AT, YA-GARB(-DRAW), %YA-FLARE,
    YAMA-TEAR, %YA-TEAR-DUST, YAMA-BK-CODE / -MOVES, 天地灰尽's YA-ASH-LEVEL, YA-AS4-AGE, YAMA-AS4-NOTE / -BAND / -CINDERS / -SPLIT /
    -LOOK, YA-CUT-K / -SPLIT, YAMA-TENCHI-SPLIT (for Task 7), YAMA-STANCE-LOOK, YA-FLAME-OUT!, YA-WEST-ARC / -RING, YAMA-WEST-FLAME,
    %YA-BLADE-BURN, %YA-SMOKE.
  - `vfx.rs` (yama-vfx.lisp's calls): VFX-GARB-BLOCK, VFX-SCORCH, VFX-BURNOUT, VFX-ASH-BURST.
- `draw/hem.rs`: hem-spring.lisp moved out of `draw/ichigo.rs` (Ichigo's cloak at 32 x side of `ic.look`, his haori at 16 x side of
  `YaLook.hem`, off in the Bankai). The 95 old scenes are unchanged by the move (§6.4).
- `fx/vfx.rs`: %BRUSH-AURA's ALL and SHEAR (`brush_aura_x`), GARB-TILT-ANGLE, %GARB-AURA (its trailing lean and WITH-GARB-TILT's flat
  wings), VFX-AURA's :hellfire and :garb, the Bankai's :heat drawing nothing (VFX-AURA's catch-all funcalls only an fbound symbol; a
  keyword never is), VFX-SMEAR's looks 3-5.
- `fx/stamps.rs`: kinds 17, 20-22, 25-29 (%ST-SLIT, -WISPS, -CONE, -BOOM, -GARB-GUARD, -SCORCH, -FLARE, -GUTTER, -NADE) and kind 18
  in %ST-RING; %STAR / %FLASH at any point (`star_at`, `flash_at`) and %ST-BOOM's drawing (`boom`, YAMA-DOME-LOOK's detonation).
- `fx/shapes.rs`: %AWAY-FROM-EYE, %NEAR-CAM, FLOW-PH at a rate. `fx/feedback.rs`: FEEDBACK-SYSTEM's :hellfire (generic: a FIRE
  shockwave, the shake, a scorch). `fx/hazard.rs`: his looks through `draw::yama::hz_look`, as Ichigo's go through `draw::ichigo`.
- `kits.rs`: `LOOKS` gains YAMA-DRAW, YAMA-POSE, YAMA-PLANTED, YAMA-ARMORED-FX, YAMA-VICTIM-LOOK; `LATER` is empty (every look symbol
  of every kit is bound: a missing one fails the load). `DrawIn` gains what YAMA-DRAW reads besides the frame (`*cine-time-scale*`,
  `*aura-off*`, `*grade-cut*`, the window's size); `PlantedFn` / `VictimLookFn` take the kits' knobs (and state) their tables live in.
  His kits name no `:hit-fx` (kits.json): there is no YAMA hit-fx row to bind.
- `draw/fighter.rs` (a lane crossing, as M4a Task 7's 5a9dda8e): M3b-R1's gate now only keeps a fighter not yet on SELECT off the menu
  screens; in a match every built body draws. Task 8 lifts the menu half.

### 6.2 State layout

yama-look.lisp's / yama-art.lisp's globals are one `YaLook` in `KitState` (M4A_NOTES §7.2's way, not one struct per side as the brief
worded it): `*ya-hem*`, `*ya-lean*`, `*ya-as4-hit*`, `*ya-as4-at*` are side-indexed inside; `*ya-dead-n*` (reset by whichever fighter's
YAMA-DRAW runs last), `*ya-garb-args*` (written by the last YAMA-LEAN-USE), `*ya-rdt*` (his cinematics read it) and `*ya-footprints*`
are shared by both fighters, so a mirror reads exactly what the Lisp reads. The scratch vectors written before they are read
(`*ya-tip*`, `*ya-base*`, `*ya-cone*`, `*ya-dead-at*`, `*ya-dead-pose*` / `-jm*`, `*ya-arc-**`, `*ya-garb-p*`, `*ya-sc0*` / `1*`,
`*ya-cut-scr*`) are locals.

### 6.3 Scenes (Step 2, lane-local)

Step 1: all five scenes first stopped at M3b-R1's gate in `draw_fighter` (`a Yamamoto fighter's look (M4b)`), before any hook; the
brief's `a kit's :draw hook` text was the gate's next message.

`duel-tools draw --check --exact`, every array, sound bit for bit, 0 allocations a frame (steps and `draw_frame`):

| scene | keyed frames | result |
|---|---|---|
| quiet-87000 | 121 | equal, largest error 0, 3.58 M floats |
| quiet-87201 | 121 | equal, largest error 0 |
| quiet-87600 | 121 | equal, largest error 0 (爆炎's entry, the hellfire aura, the scars) |
| segs-ya-shikai | 587 | equal, largest error 0, 20.2 M floats, 10 plays |
| segs-ya-blaze | 399 | equal, largest error 0, 17.9 M floats |
| deck-87030 (Task 5's carry) | 120 | equal on every array (dq included: his body drawn) |
| hud-ya frames 0-355 (Task 5's carry) | 72 | equal on every array; frame 360 stops at debug 87446 (Task 3) |
| portrait-2028 | 61 (0-1800) | equal, largest error 0, 7 plays (the intro's cane, then the Shikai's fight) |

No draw-path fix was needed after the first port.

### 6.4 The Bankai's scenes (Step 3, after Task 3's merge)

Task 3's `LookEvent::KitProbe` of Yamamoto is filled (`draw/yama/probe.rs`): YAMA-CINE-AT's STAMPS-CLEAR (87450-87452, 87482-87487),
YAMA-TOPDOWN-CAM (87480: a CINE-CAM shot, toggled), the footprints' toggle (87481); `yama/debug.rs`'s 87480 / 87481 arm now sends
that event instead of `unported!` (one arm in Task 3's file). Tower / heap hazards' :level / :garb are read from Task 3's
`YaData::Tower` / `Heap`: the first run of segs-ya-bankai differed at frame 595 (fu[73], a light's height: NS3b's tower climbing to
level 2 read as level 1) until they were.

| scene | keyed frames | result |
|---|---|---|
| quiet-87446 | 121 | equal, largest error 0 (西's garb as the form aura, East's smoke) |
| forms-yamamoto | 10 | equal (Shikai, 爆炎, Bankai) |
| segs-ya-bankai | 389 | equal, largest error 0, 38.1 M floats (the lance, 東's tear and dust, the flares, the tower, its climb, cut and topple, the hands, the swarm, AS4's burn / band / split / cinders, the shatter) |
| segs-ya-bk-as | 225 | equal, largest error 0, 23.4 M floats (AS1's notch, the grab and throw with the planted blade, 西's flame arc and ring, AS3b's ring of the dead, the pile) |
| topdown-ya | 51 | equal (87480's camera) |
| footprints-ya | 51 | equal (87481's outlines) |
| hud-ya (whole, Task 5's carry) | 121 | equal on every array (the Bankai's tag and marks frames 420-600 included) |
| deck-87446 (Task 5's carry) | 120 | equal on every array |

Every one: sound bit for bit, 0 allocations a frame (steps and `draw_frame`).

**Waiting:** probe-ya stops at debug 87448 / 87449 (the consing probes): each row runs a look 20 times (10 warm-up, 10 measured),
rewinding only the draw queue and the fx streams, so the cosmetic stream, the particles and the lights it leaves are in the key; and
both probes also run the Kikon cinematics' looks (YAMA-HIGASHI- / -NISHI- / -MINAMI-LOOK, YAMA-SHIRANUI- / -ENNETSU- /
-NADEGIRI-CINE-LOOK), which are Task 7's. The cine-ya-* and hold-ya-* scenes are Task 7's.

### 6.5 The battles (Step 4, after Task 4's merge)

`duel-tools draw --check --exact`, every array, `--frames` from 0 to the frame before each scene's first Yamamoto cinematic (the
other kits' cinematics before it included: KEN-Z-KIKON2 in 2028, IC-HEAVY-KIKON / IC-KIKON in 2025, HS-KARE x3 in 2016, HS-KARE in 2003):

| scene | frames | stops before | keyed frames | result |
|---|---|---|---|---|
| battle-2028 (YK) | 0-4556 | YAMA-BANKAI-CINE 4557 | 409 | equal, largest error 0, 34 plays |
| battle-2047 (KY) | 0-3601 | YAMA-SHIRANUI-CINE 3602 | 361 | equal, 25 plays |
| battle-2001 (YI) | 0-919 | YAMA-SHIRANUI-CINE 920 | 92 | equal, 6 plays |
| battle-2025 (IY) | 0-8562 | YAMA-BANKAI-CINE 8563 | 404 | equal, 27 plays |
| battle-2016 (YH) | 0-6461 | YAMA-BANKAI-CINE 6462 | 469 | equal, 42 plays |
| battle-2003 (HY) | 0-7135 | YAMA-BANKAI-CINE 7136 | 404 | equal, 21 plays |
| battle-2011 (YY) | 0-5484 | YAMA-SHIRANUI-CINE 5485 | 361 | equal, 19 plays |
| portrait-2028 | 0-1800 (whole) | - | 61 | equal, 7 plays |

0 allocations a frame in every run. No fix was needed in the draw path. Run whole, battle-2028 differs at 4557 on the awakening's
sound (YAMA-BANKAI-CINE's AT forms: Task 7's), as expected. After each scene's first Yamamoto cinematic nothing is keyed until Task 7.

### 6.6 Step 5: `yamamoto_frames_allocate_nothing`

duel-app `tests/alloc.rs`: debug 2011 (battle-2011's CPU-vs-CPU mirror; cvctag-yy's 2102 2011 runs headless in turbo, so not that),
both fighters put into the Bankai at frame 310 as debug 87446 does for P1, drawn through `Game::frame` + `copy_frame` for 600 frames
after a 300-frame warm-up from there: 0 allocations, both in the Bankai all 600 frames, the toon batch at most 15 174 floats.

### 6.7 Gates run on this lane

- `duel-tools draw --check --exact` over the 95 old scenes: 94 exact, cine-ic-kessa-getsuga at 3.73e-9 (frame 110 fxa, as before).
- `cargo clippy --workspace --all-targets` (also `--release`; duel-app / -look / -sim / -data on wasm32 with build-web.sh's RUSTFLAGS): 0.
- `ORACLE=… cargo test --release --workspace --no-fail-fast`: 460 passed, 1 failed (below), 3 ignored.
- The startup heap (M4b-R2): `tools/port/build-web.sh duel-app dist/rs-m4b-t6 release`, then `tools/port/page-smoke.sh dist/rs-m4b-t6`:
  15/15 under the 116.6 MB gate; row 1's last `perf:` line `wasm memory 113.1 MB` (Task 5's lane: 112.6 MB; +0.5 MB, his look
  tables and proportions).
- **Two red checks, one cause: an unported Yamamoto pick no longer stops the page.** duel-app `tests/game.rs`
  `unported_surfaces_on_page` (Kenpachi vs Yamamoto never stops in 3600 frames) and `tools/port/page-log-check.sh` row 2
  (`?p2=yamamoto: stopped once with its reason`) both used Yamamoto as the pick the port had not got (M4A_NOTES §7.6 / §8.4); with his
  draw ported nothing stops (his cinematics' looks, Task 7's, are no-ops, not stops). For the lead / Task 8 (the page lane): retire both
  or point them at a PRACTICE path. page-log-check's other 12 rows pass (dist/rs-m4b-t6, the frozen dist of build/oracle).
- Not ported, unreachable by any keyed path: yama-vfx.lisp's wrappers no live code calls (VFX-BLADE-EMBERS, -FIREBALL, -FIRE-CONE,
  -KYOKU-SLIT, -NISHI, -PARRY-UP, -GARB-FLARE, -SKELETON-DUST, -NADEGIRI); their stamps (17-22, 27, 29) and the old line cuts (:enjo
  :kyoku :south :kyokko, only debug 2328's consing rows, not ported) are ported but unkeyed. VFX-TENCHI-SLASH (UI) is Task 7's.

### 6.8 Fix round 1 (the review's Important 1, the lead's Important 2)

**The look constants (Global Constraint "data, never retyped").** yama-look.lisp's defconstants that copy a sim number are read from the
data in `draw::yama::Knobs` (no extraction needed: every source is in tuning.json / moves.json already, the checksum unchanged):

| constant | the port reads | art.lisp's check (now `tests/art.rs` `art_lisp_yamamoto_look_constants`) |
|---|---|---|
| +YA-WAVE-HALF+ 0.5 (spiral, lance, tornado, footprints) | `*wave-box*`'s second | = it |
| +YA-SPIRAL-SPEED+ 14 / +YA-TORNADO-SPEED+ 10 | NS1a's / NS1c's :speed | = both forms' :speed |
| +YA-DOME-NEAR+ 0 / -FAR+ 3, +YA-ARENA-IN+ 14.5 (YAMA-RING-CLOSE) | 爆炎 NS2b's :near / :far, `*arena-radius*` - 0.5 | = them |
| +YA-RING-BAND+ 0.25 (the ring, the ring closing, footprints) | `*ya-ring-band*` | = it |
| +YA-COL-DELAY+ 13 (the column's tell) | NS1b's :delay | = both forms' |
| +YA-FIRE-H+ 2.4 (the column, ENNETSU) | `*ya-fire-h*` | = it |
| +YA-TOWER-AHEAD+ / -H+ / -L2+, +YA-GARB-S1+ / S2+ | `*ya-tower-ahead*`, `*ya-tower-h*`, `*ya-tower-l2*`, `*ya-garb-size*` | = them; %YA-TOWER-HGT = the sim's YA-TOWER-HEIGHT (NSc's cut test) |
| +YA-TOWER-RAISE2+ 114 | `*ya-tower-stand*` + NSb's (total - S) | = 114 |
| YA-STANCE-TIER's cap 25 | `*ya-heat-ns*` | = 25 |

The look's own literals (the Lisp writes them in the look code, no sim number exists) stay and are pinned by the same tests: the cone's
+YA-CONE-R1/R2+ / -SC1/SC2+ (art.lisp's x0.75 relations), +YA-TOWER-CUT+ 11 (NSc's cut by FK, `art_lisp_yamamoto_nsc_cut`), +YA-GARB-H+
1.815 (1.1 x his hurt height, to 1e-6), YA-HEAT-TIER's 24.99 / 0.001 (the tier list 0 1 2 2 2), YAMA-SK-MOVES' reaches 2.4 / 3.2 / 1.6
(= the moves' :reach). The others have no sim counterpart and art.lisp checks none: +YA-AS4-LIFE+ 66, +YA-BAND-AHEAD+ 1.9, +YA-CUT-SLIDE+ /
-OPEN+ / -TILT+, and the looks' inline literals (heights, widths, seeds).

**art.lisp's Yamamoto look checks** (Task 5's carry, M4B_NOTES §5.2), in `rs/duel-look/tests/art.rs`, with the Lisp's predicates:
`art_lisp_yamamoto_flame_edge` (lines 146-163: 西's flame edge over the 13 charged swings, ±0.15 m), `_bankai_casts` (164-187, 11 rows),
`_nsc_cut` (188-208, both levels), `_head_top` (209-215, 0.03 m), `_as4_frames_and_links` (216-231), `_shikai_casts_and_clips` (293-342:
the Shikai's 20 casts, stance 3's loop, 19 + 5 clip-frame checks, 爆炎 NS2b / ENNETSU's casts and link), `_root_turns` (343-348, 45 deg),
`_look_constants` (376-413). The source walk (349-374) has no Rust twin: a look takes `&Match`, so it cannot write heat, YSS or a hazard.

**His hazard looks through the registry.** `kits::LOOKS` gains `Look::HzLook(HzLookFn)` rows for every kit's hazard look (Kenpachi's 3,
Ichigo's 10, Yamamoto's 15) and `kits::hz_look(sym)`; HAZARD-DRAW (`fx/hazard.rs`) calls only that, and `HzBodies` moved from
draw/ichigo.rs to fx/hazard.rs. The kit functions are in their modules (`draw::ken::hz_*`, `draw::ichigo::hz_*`, `draw::yama::hz_*`;
Kenpachi's and Ichigo's drawings stay in fx/hazard.rs, called from there). `tests/kits.rs` `no_kit_arm_in_generic_looks` now covers
fx/hazard.rs (a `crate::draw::yama::` line appended to it makes the test fail: checked, reverted).

Fix round 1's runs: `cargo test -p duel-look --test art --test kits` 20 + 1 passed (8 new); the 15 Yamamoto scenes whole and the seven
battle prefixes `--exact` again equal, 0 allocations; the 95 old scenes 94 exact (cine-ic-kessa-getsuga 3.73e-9, as before); `cargo test
--release --workspace` 468 passed, 1 failed (`unported_surfaces_on_page`, §6.7), 3 ignored; clippy 0 (also --release, the four crates on
wasm32).

## 7. His eight cinematics' looks and the consing probes (Task 7)

### 7.1 What is ported

- `rs/duel-look/src/cine/yama.rs` (yama-cine.lisp, by hand): the AT and step-mode look forms of his eight DEFCINEs (`yama_at`) and
  their DURINGs in script order (`yama_during`), wired in `kits::cine_at` / `cine_during` (`CineName::Yama`). Every look they call:
  YAMA-HIGASHI-LOOK; YAMA-NISHI-WALKED / -GARB-K / -LEAN / -LOOK, YAMA-VICTIM-ATTACK, YAMA-WEAPON-KEEP / -ASH, YAMA-NISHI-WIDE / -TRACK
  / -FALL; %YA-SKULL, %YA-BONE-HAND, %YA-WIGHT, YAMA-MINAMI-SEA / -WEB / -LOOK / -TOP; %YA-CPILLAR, %YA-SIGHT-BLOCKS, YAMA-S5-BLADE,
  YAMA-SHIRANUI-LOOK, YAMA-ENNETSU-CINE-LOOK, YAMA-NADEGIRI-CINE-LOOK; yama-vfx.lisp VFX-TENCHI-SLASH (UI space) and vfx.lisp
  VFX-AWAKEN-BURST's :bankai / :bankai-burst (only his scripts call them, so they live here). The forms that move an actor stay Task 3's
  `duel_sim::yama::cine`.
- `rs/duel-look/src/draw/yama/probe.rs`: yama-look.lisp YAMA-LOOK-CONSING (87448) and YAMA-SHIKAI-CONSING (87449) on stand-in hazards,
  P1's fighter put in a move on a copy of the match (tower-cut / -lean, west-flame), stand-in anims and a trail: %YA-CONS-PER runs each
  row 20 times and rewinds only the draw queue and the three fx streams, so the cosmetic stream, the particles, the lights, his look
  globals (`*ya-lean*`, `*ya-garb-args*`, `*ya-ct*` ...) and the screen split they leave are kept, as the key holds them; the rows that only
  read (the tier readers, PLANTED, YAMA-VICTIM-LOOK, YAMA-S5-CINE-P) draw nothing and are left out. Their draws go into `Scene.pre_out`;
  the two consing lines (every count 0) and 87448's `yama garb` line are `Scene.lines`, equal to the key's. The sim arm (`yama/debug.rs`,
  Task 3's file, one arm) now sends `LookEvent::KitProbe` for 87448 / 87449 instead of stopping.
- State: `YaCineLook` in `KitState` (`*ya-ct*`, `*ya-cb*`, `*ya-cw*` (initialised 1.0 / 0.25 as the Lisp) and his place after the last
  step's look forms); `cine::yama::Knobs` in `KitKnobs` (the weapon / hand joints and 南's fifteen holds on the victim). `*ya-sea*` is the
  sim's (Task 3); `*ya-web*` is written before it is read in one call: a local.

### 7.2 What the Lisp's order and state needed

- **`*ya-ct*` / `*ya-cb*` / `*ya-cw*` outlive a call.** 焱熱地獄's floor line reads `*ya-ct*` whether or not YAMA-S5-BLADE drew the blade
  that frame; 西's f40 writes the victim's hand there in step mode and keeps the weapon's length in `*ya-cw*` for f40-52's draw; 南's
  bone hands write it too. Kept as globals (not Task 6's locals rule).
- **南's f296 cracks read his place before that frame's step of his walk** (the AT form sits before the step-p walk in the script; the
  sim's walk runs first, R9): his x z kept after every step's look forms (`a_at`), as M4a kept Hisagi's for START-GHOST. Every other
  position-reading AT form comes after its frame's sim form in script order.
- **Raw CINE-CAM keeps the subject** (東 f62, 西 f222: %KEEP-SUBJECT still acts on f216's subject); only YAMA-NISHI-WIDE / -TRACK and
  YAMA-MINAMI-TOP clear `*cine-close*` / `*cine-subject*`.
- **The brush caption's direction mark** (天地灰尽 北, 東, 西, 南): `Bcap.mark` and DRAW-BCAP's white-framed black box (canvas.rs), its
  1.15 cells in N, the column below it, the slice exit's middle on N - 1.15.
- **YAMA-TEAR's stations**: Task 6's scratch held 16 a side; 東's Kikon asks 18 (bankai.rs, one line).
- **The probe's P1 is not in his body on the title**: YAMA-WEST-FLAME's arc takes BODY-PROPS of whatever P1 wears; the row calls
  YA-WEST-ARC with the fighter looks' proportions table (Task 6's `west_flame` keeps his three). `(svref *ya-garb-copies* 1)` is the
  level-2 copy.

### 7.3 Results (`duel-tools draw --check --exact`, every array; the release binary of 19f474ba)

Step 1 (before): the eleven cine / hold scenes differed at frame 0 (the AT-0 forms were no-ops: the sound calls, the grade, the lights;
cine-ya-tenchi at 75), probe-ya stopped `draw UNPORTED … debug 87448`.

| scene | keyed frames | result |
|---|---|---|
| cine-ya-awaken / -tenchi / -higashi / -nishi / -minami | 34 / 55 / 40 / 61 / 67 | equal, largest error 0, sound bit for bit (4 / 5 / 3 / 6 / 14 plays) |
| cine-ya-shiranui / -blaze-shiranui / -ennetsu / -nadegiri | 41 / 41 / 44 / 38 | equal, largest error 0, sound bit for bit |
| hold-ya-87650 / -87930 | 37 / 65 | equal, largest error 0 |
| probe-ya | 13 | equal on every array (the RNG state each frame included), its three log lines equal to the key's |
| battle-2028 / -2047 / -2003 / -2011 (whole) | 901 / 1034 / 880 / 918 | equal, largest error 0, 71 / 88 / 85 / 64 plays |
| battle-2001 / -2025 (whole) | 915 / 833 | equal under the tolerance (**accepted by the lead, fix round 1**): fxa 1.94e-7 / 1.64e-7 from frame 17873 / 23186, **Ichigo's KESSA C** (VFX-IC-C-CUT's long-float `pi`, the same vertex row as cine-ic-kessa-getsuga's: IC-K-J1 at key tick 15996 / the C at 21658), not a Yamamoto look |
| battle-2016 (whole) | 782 | first run: equal under the tolerance, fu 3.24e-6, ft 1.37e-7 from frame 9072 (below); **fix round 1: equal, largest error 0** (§7.6) |

Every run: 0 allocations a frame (steps and `draw_frame`). Test `yamamoto_cines_match` (duel-tools tests/draw.rs) holds the twelve.

**battle-2016's drift was not in these looks** (fixed in fix round 1, §7.6): frame 9072 is HS-AWAKEN-CINE's frame 0 (Hisagi awakening on a Bankai
Yamamoto, key tick 8094). The camera's view-proj differs by one ULP in its translation only (fu[12], [14], [15]), and the camera-facing
ribbons drawn after it (YAMA-DRAW's East smoke: ft) follow; the difference then rides the camera's smoothing to 3.24e-6. Cause, measured:
Hisagi stands at the arena's edge, and **a sim form later in the same step nudges his place by one ULP after START-CINE** ([13.923922
4.522614] at START-CINE, [13.923921 4.5226135] when the queued frame-0 AT forms run, R9's `LookEvent::CineAt`); the Lisp runs the AT-0
forms inside START-CINE and reads the earlier place (HS-AWAKEN's SHOT-ON, %KEEP-SUBJECT). The fix belongs to the shared frame-0 queue
(the event carries the actors' places at START-CINE). Verified by an uncommitted
experiment: `CineAt` carrying a's and v's pos / yaw from START-CINE and the frame-0 AT forms run on a match with those places makes
battle-2016 equal whole, every array `--exact` (the patch, which clones the match per cinematic start and so is not the shipping form:
`.superpowers/sdd/2026-11-30-m4b-yamamoto/task-7-cineat-experiment.patch`).

### 7.4 Old gates on this branch

- `duel-tools draw --check --exact` over all 130 scenes (19f474ba): 125 exact; the 95 old ones 94 exact, cine-ic-kessa-getsuga 3.73e-9 (as before); his 35:
  31 exact, battle-2001 / -2025 / -2016 as above, select-ya at frame 60 (his menu mask: Task 8's).
- `tools/port/replay-gate.sh`: 79 OK; `duel-tools cvc --check cvc-tag.txt` 88 lines, `--pairs kh,hk,hi,ih,hh --check cvc-tag-h.txt` 193
  lines equal (the sim's only change is the 87448 / 87449 arm).
- `ORACLE=… cargo test --release --workspace --no-fail-fast`: 469 passed, 1 failed (`unported_surfaces_on_page`, §6.7, Task 8's), 3
  ignored (+1 `yamamoto_cines_match`).
- `cargo clippy --workspace --all-targets` (also `--release`; duel-sim / -data / -look / -app on wasm32 with build-web.sh's RUSTFLAGS): 0.
- `tools/port/build-web.sh duel-app dist/rs-m4b-t7 release`, `page-smoke.sh dist/rs-m4b-t7`: 15/15 (a first run alongside the workspace
  tests failed row 1, the wall-clock one; idle it passes); row 1's `perf:` line `wasm memory 113.1 MB` (Task 6: 113.1 MB; no growth, under
  the 116.6 MB gate). `page-log-check.sh dist/rs-m4b-t7 …/frozen-dist`: 12 of 13, row 2 the known one (§6.7, Task 8's).

### 7.5 Files outside the lane

- `canvas.rs` (the caption's mark), `draw/yama/bankai.rs` (visibility of seven helpers; YAMA-TEAR's 18 stations), `draw/fighter.rs`
  (DRAW-PLANTED-WEAPON's visibility), `draw/yama/probe.rs` (the probes: the plan's file, handed over by Task 6), `duel-sim/src/yama/debug.rs`
  (one arm), `duel-tools/tests/draw.rs` (one test). `kits.rs`: his two cinematic arms and the two `ya_cine` fields.
- Merged `bevy-m4b` (Task 6's fix round, 80231e0e) mid-task: no conflict; his looks use Task 6's `draw::yama::Knobs` where they read
  knobs (the garb's height); the cinematics' numbers are yama-cine.lisp's literals.

### 7.6 Fix round 1 (the lead's rulings)

- **battle-2016, fixed** (0349fcc5): `LookEvent::CineAt` carries the two actors' places (x y z yaw, `[[f32; 4]; 2]`) as START-CINE left
  them; duel-look's `Scene::calls_pass` (the immediate-call pass of `apply_calls` and `LookSink::step`) swaps them into the two transforms
  for the frame-0 `cine_at` call and swaps the step's places back after it, bit for bit. The frame-0 look forms read the actors only
  through `pos_of` / `yaw_of` (and `hazards::body_of`'s height, unchanged by a step) plus the models (look state), so the place and the
  yaw are all that is carried. No copy of the match, no allocation (battle-2016: 0 allocations in 12398 frames, steps and `draw_frame`).
  The cause, as commented there: the Lisp runs the AT forms inside START-CINE, before the step's later sim forms (Hisagi clamped at the
  arena's edge moved a float after it). `LookSink`'s contract now names this one write.
- **battle-2001 / -2025 accepted within the tolerance** (the lead): Ichigo's KESSA C (VFX-IC-C-CUT's long-float `pi`), as
  cine-ic-kessa-getsuga; fxa at most 1.94e-7 / 1.64e-7.
- **Review Minor 1**: `yamamoto_battles_match` (duel-tools tests/draw.rs): battle-2028, -2047, -2003, -2011, -2016 whole, every array
  `--exact`, 0 allocations.
- Merged `bevy-m4b` (Task 8, 4e70211d) first: M4B_NOTES' two appended sections kept (§7, §8).
- Gates (0349fcc5): `cargo test --release --workspace --no-fail-fast` 474 passed, 0 failed, 3 ignored; clippy 0 (native, `--release`,
  the four crates on wasm32); `replay-gate.sh` 79 OK, `--live` 87 OK; cvc 88 / 193 / 224 lines equal; the 130-scene draw sweep `--exact`
  127 exact (all but battle-2001, -2025 and cine-ic-kessa-getsuga); `page-smoke.sh dist/rs-m4b-t7` 15/15, `wasm memory 113.1 MB`.

## 8. Yamamoto on SELECT and on the page (Task 8)

### 8.1 M3b-R1 lifted for Yamamoto (M4b-R1: nobody refused)

- `screens::ported` is gone: SELECT-UPDATE takes every confirm (`:confirm`, the kit's intro clip, no log line) and START-MATCH plays
  him. `Msg::Refused` stays for PRACTICE only (`duel: PRACTICE is not ported yet (M5)`, M4b-R7).
- `draw/fighter.rs`: the menus' mask is gone; Yamamoto is drawn on all five menu screens. `duel-tools draw`: the mesh mask, the
  one-run FX comparison (`floats_but_one_run`, `FX_TRI`, `menu_screen`) and the `masked` line are gone: every scene is compared whole.
- DIVERGENCES §2: the menus' draw row deleted; the SELECT / PRACTICE row cut to PRACTICE's refusal (still M5's: deleting the row
  whole would drop a divergence that stays).
- Tests (TDD): duel-sim `tests/screens.rs` `yamamoto_confirms` (was `hisagi_confirms_yamamoto_refused`; Review Focus 5: VS CPU P1
  Yamamoto vs Kenpachi, Hisagi vs a CPU Yamamoto, the CPU VS CPU mirror, VS PLAYER Ichigo vs Yamamoto, each confirm `:confirm` with
  no refusal, each match through its intro and 600 battle frames; and his card reached by LEFT): RED at the base (`["back"], 1`
  against `["confirm"], 0` at P1's confirm), GREEN after. `unported_pick_is_refused` became `practice_is_refused` (PRACTICE only).
  duel-app `page.rs` `retired_name_is_still_bad` (split out of `params`: `?p1=rukia` & co. bad, `?p1=yamamoto&p2=yama`,
  `?p1=yama&p2=hisagi`, `?p1=ichigo&p2=yamamoto` start with nothing bad): **green at the base by design** (M4a's `Params::parse` fix
  already did both halves); it pins the behaviour. duel-tools `tests/draw.rs` `yamamoto_select_scenes_match` (select-ya, menus; every
  array and vpad read): RED at the base (select-ya `draw MISMATCH … frame 60 sound calls` slot 42 against the key's 41, `:back`
  against `:confirm`; menus passed only with 552 dq records and 12,960 FX floats masked on 12 frames).
- duel-app `tests/game.rs`: `unported_surfaces_on_page` retargeted to PRACTICE's path, reachable from the page by `Module._debug_cmd`:
  debug 83811 (HS-J1-CANCEL-SCENE, M5) stops at frame 1 with `unported debug 83811`, drawn, kept for 10 frames. The plaza test's
  comment now says he is drawn there.

### 8.2 Debug 2101 (`*konpaku-start*`)

duel-yama-k4-kikon and duel-yama-s5-kikon send debug 2101 (debug.lisp: `(setf *konpaku-start* 2)`, read by START-MATCH, flow.lisp 145;
a defvar no match resets). Unported, it would stop the Rust page. Ported: `Match.konpaku_start: Option<i64>` (None: `*konpaku-max*`),
set by 2101 in `debug.rs`, read in `flow::start_match`. **Outside this lane's files** (state.rs is Task 2's, flow.rs Task 3's; both
merged, no running lane touches them): three lines, for the lead to accept. Host test `debug_2101_konpaku_start` (the running match
keeps its Konpaku, the next START-MATCH gives both 2). On the page, k4-kikon's last block (87200 after 2101) starts the match at 2.

### 8.3 page-log-check

- Row 2 runs `?p2=yamamoto` on the Rust page (the frozen page has no URL start): `duel match seed 150 VS-CPU KENPACHI vs YAMAMOTO
  NORMAL`, 0 `duel: stopped` / `not ported yet` lines, clean, frames done 471 at 8 s and 591 at 10 s. PASS.
- Rows 14-16: Yamamoto's scripts unmodified (their shots dropped), both pages (the Rust one with `?stills&log&lisp`), compared as rows
  10-13; each row's minimums are the frozen run's (combat, hash and probe counts). First run (dist/rs-m4b-t8, before Task 7):

| row | script | frozen = rust lines, compared below tick | LOG-MSG (probe) | result |
|---|---|---|---|---|
| 14 | duel-yama-core | 95 combat (18 P1), 2 hash below 1449 | 16 (12) | equal |
| 14 | duel-yama-blaze | 18 combat (4 P1), 1 hash below 655 | 15 (11) | equal |
| 15 | duel-yama-bankai | 72 combat (14 P1), 1 hash below 1123 | 24 (20) | equal |
| 15 | duel-yama-k4-kikon | 88 combat (13 P1), 6 hash below 591 | 60 (32) | equal |
| 16 | duel-yama-s5-kikon | 134 combat (20 P1), 10 hash below 569 | 78 (38) | equal |
| 16 | duel-yama-sp30 | 82 combat (20 P1), 2 hash below 1531 | frozen 32 (28), rust 31 | **stops: `unported debug 87448`** |

- sp30's last block sends 87448 / 87449 (the consing probes), which also run the Kikon cinematics' looks: Task 7's (§6.4 "Waiting").
  Every line before it is equal. Rows 15 and 16 play Kikon cinematics (4 in k4-kikon, 6 in s5-kikon); their sim lines are already
  equal, but they are rerun after Task 7's merge as the lead ruled.

### 8.4 The draw key, all 130 scenes `--exact`

110 PASS. The 20 others: cine-ic-kessa-getsuga (fxa 3.73e-9 at frame 110 `--exact`, as before: within the tolerance); probe-ya
(`UNPORTED debug 87448`); cine-ya-* (9) and hold-ya-87650 / -87930 (their cinematics' looks, from frame 0 or the cinematic's first);
battle-2001 / -2003 / -2011 / -2016 / -2025 / -2028 / -2047 (each at its first Yamamoto cinematic's sound: 920, 7136, 5485, 6462, 8563,
4557, 3602, as §6.5). All of them Task 7's. select-ya, menus, select-2404, touch-menus-h, touch-fight-h: every array whole.

**select-ya allocates twice** (`allocs 2 in 490 frames`, at frame 233, battle tick 33): the NORMAL Ichigo's first full-sim rollout
against a human Yamamoto (`cpu::mcts::rollout_start`) makes the stand-in brain: `Brain::with_vecs`' arm vector (22,528 B) and its
`Box<Brain>` (6,504 B), once per `Search` (later rollouts reuse `spare_brain`). Not Yamamoto's code: no earlier draw scene reached a
first stand-in rollout on a counted, keyless frame (select-2404's human Hisagi draws no search); a human Yamamoto does. So `yamamoto_select_scenes_match` is red on `check_with`'s `allocs 0` and nothing else.
Fix, proven in a scratch build and reverted (cpu/ is Task 4's lane): in `Search::warm`,
`self.spare_brain.get_or_insert_with(|| Box::new(Brain::new(Difficulty::Normal, 14)));`; `rollout_start` already `reset`s a spare to
its difficulty and delay (`reset` rebuilds `with_vecs`, the same Brain as `new` but for kept capacity), so the sim is unchanged:
select-ya `draw OK`, `--exact`, 1018 vpad reads equal, `allocs 0 in 490 frames`. For the lead to apply.

### 8.5 Gates run on this lane

- page-log-check (dist/rs-m4b-t8, the frozen dist of build/oracle): rows 1-14 PASS; row 15 equal on every line, run before Task 7;
  row 16's s5-kikon equal, sp30 stopped at 87448 (§8.3). Rows 15 and 16 are rerun after Task 7's merge.
- page-smoke 15/15; the startup heap (M4b-R2) row 1's last `perf:` line `wasm memory 112.7 MB`, 111.6-113.1 MB across the rows, under
  116.6 (Task 6's lane: 113.1 MB; no growth: this task adds no table).
- `duel-tools draw --check --exact`: §8.4 (110 of 130; the 20 others Task 7's, cine-ic-kessa-getsuga within the tolerance).
- `ORACLE=… cargo test --release --workspace --no-fail-fast`: 471 passed, 1 failed (`yamamoto_select_scenes_match`: select-ya's 2
  allocations, §8.4), 3 ignored. (The m0a spike reads `build/port/capture/frames.bin`: this worktree has `build/port` linked to the
  main checkout's, untracked.)
- `cargo clippy --workspace --all-targets` (also `--release`; duel-app / -look / -sim / -data on wasm32): 0.
- `tools/port/replay-gate.sh`: 79 OK; `--live`: 87 OK. `duel-tools cvc --check`: cvc-tag 88, cvc-tag-h 193, cvc-tag-y 224 lines equal.

### 8.6 Round 0 follow-up (the lead's rulings)

- The select-ya fix applied (§8.4): `Search::warm` makes the rollouts' stand-in brain (`spare_brain`) once; `rollout_start` resets it to
  the real difficulty and delay. select-ya allocates 0 in 490 frames, `yamamoto_select_scenes_match` passes.
- Debug 2101 / `Match.konpaku_start` (state.rs, flow.rs): accepted by the lead.
- Gates: `cargo test --release --workspace` 472 passed, 0 failed, 3 ignored; replay-gate `--live` 87 OK, `--wasm --live` 87 OK;
  cvc-tag 88, cvc-tag-h 193, cvc-tag-y 224 lines equal; clippy 0.

### 8.7 After Task 7's merge (bevy-m4b f52f9a93, merged into bevy-m4b-t8: a fast-forward)

page-log-check on the rebuilt dist (dist/rs-m4b-t8 from f52f9a93), the frozen dist of build/oracle: **rows 1-16 PASS**. Rows 15 and 16
ran their filled-in minimums for the first time and met each one at the frozen run's own counts (frozen lines = Rust lines):
duel-yama-bankai 72 combat (14 P1), 1 hash below 1123, 24 LOG-MSG (20 probe); duel-yama-k4-kikon 88 combat (13 P1), 6 hash below 591,
60 (32); duel-yama-s5-kikon 134 combat (20 P1), 10 hash below 569, 78 (38); duel-yama-sp30 82 combat (20 P1), 2 hash below 1531,
32 (28), its 87448 / 87449 consing probes now ported (Task 7), no stop. Rows 1-14 unchanged by Task 7's look sink (row 2:
`duel match seed 150 VS-CPU KENPACHI vs YAMAMOTO NORMAL`, frames done 471 / 591). No threshold changed.

## 9. The stills sheet with Yamamoto (Task 9)

- `tools/port/stills.py`: the default list is now fourteen scenarios (the twelve of M4a, then `cvc-yk` and `cine-yama`); `SKIPPED` and the
  `M4` note map are empty (`menus` select-2 no longer carries a note). `cine-yama` (M4b-R10) is defined in stills.py, one script for both
  dists: for each of debug 87440, 87450, 87451, 87452, 87482, 87483, 87484, 87485 the command, then stills 1.0 s and 2.0 s after it (16
  stills, 2.5 s apart from START 4.0 s). It is not one of the 83 looks stills.
- Run: `ORACLE=<main>/build/oracle python3 tools/port/stills.py --rust dist/rs-m4b-t9 --twice --jobs 4` on a release dist built from
  f52f9a93 plus the stills.py change (`tools/port/build-web.sh duel-app dist/rs-m4b-t9 release`), 1015 s.
- Result: **132 stills in 14 scenarios** (109 of M4a + cvc-yk 7 + cine-yama 16); **every Rust still byte-identical across the two renders**;
  **none under SSIM 0.98**, minimum 0.9976 (cvc-hk w0-0). `menus` select-2 (Yamamoto's card): 1.0000. cvc-yk 0.9985-0.9998, cine-yama
  0.9997-1.0000. No exception to explain.
- To rerun after Task 8's merge: the same command on a dist built from the merged tree.

## 10. The M4 scaffolding out (Task 10)

Every `unported!` / `look_unported` site in `rs/` at f52f9a93, with what reaches it, found by grep and by reading each caller (no
coverage run: `cargo llvm-cov` is not installed). The data holds four characters' kits only (kits.json: Kenpachi, Ichigo, Hisagi,
Yamamoto; the retired kits' code and data left before the freeze), so "a retired kit's path" turned out to mean "a symbol no data
names": each became a **load check** (the table is built at `Match::new` / `LookTable::new` and a missing symbol panics there) or an
`unreachable!` naming that check. The brief's three kinds did not cover everything: a fourth, **a Lisp path no frozen scene reaches**
(a debug int nobody sends, a float Reishi from a trial, integer style weights no data has), stays `unported!` so a stray `_debug_cmd`
stops the page with its name instead of panicking the wasm.

### 10.1 Removed (only Yamamoto, the stubbed mode or an unregistered kit reached them)

Sim (duel-sim):

| site | what reached it | now |
|---|---|---|
| `kit::hooks_for`'s second branch (`Hooks::set_stub` over a kit's keys) | a kit whose character is not in `REGISTRY` (Hisagi until M4a Task 3, Yamamoto until M4b Task 2) | an `Err` naming the character: `KitTable::new` panics at load |
| `MoveCall::call`'s `None` arm (kit.rs) | a move / :enter / :exit hook symbol of an unregistered kit | `MoveCall.f` is a `MoveHook`: `resolve_call` panics at load on an unknown symbol |
| `SegCall::call`'s `None` arm | an unresolved `:seg-fn` (Hisagi's Bankai until M4a Task 4) | `SegCall.f` is a `SegFn`, `call` returns the capsule; `resolve_seg` panics at load; `window_touches_p` / `seg_gap` lose their `?` |
| `hazards::hook_of`'s `None` arm | a hazard hook symbol no registered kit has | `hz_hook` resolved at the spawn and panics there (`SPAWN-HAZARD`'s callers are ported code; tests/kit.rs names each symbol); `hook_of` takes `&Match` |
| `cpu::style::run`'s `None` arm and `STYLES`' "style NAME" column, `style::resolve` | a style not ported (none since M4a Task 7) | `STYLES` holds each style's function; `StyleId::f`; glue.rs's event call takes it unconditionally (it always resolved) |
| `debug::force_cine`'s `_` arm (`force-cine of a retired kit's cinematic`) | debug 2200+k for a NIL slot of `*cine-names*` (Yamamoto's old 0 2 3, Kenpachi's 4 5 10, the retired kits' 11-19) | ported as the Lisp: FORCE-CINE's CASE has no clause, only `*cine-hold*` is set |

Look (duel-look):

| site | what reached it | now |
|---|---|---|
| `LookHooks.unported` (the bit field), `LookHooks::unported`, `kits::LATER` (empty since M4b Task 6) | a Hisagi / Yamamoto look symbol not yet in `LOOKS` | gone: a symbol not in `LOOKS` (a hook key, the meter's :label, an upper-case :aura) panics at load |
| canvas.rs :deck (`Hisagi's sickle dot: M4`) | the bit | `if let Some(h)` |
| fx/feedback.rs :hit-fx (`Hisagi's chain tip: M4`), :armored-fx (`Yamamoto's garb: M4`) | the bit | the hook or the generic rule |
| draw/fighter.rs :planted, :pose, :victim-look, :body-alpha, :draw, :charge (six `… : M4` texts) | the bit | the hook or the generic rule; `draw_fighter` returns only the auras' guard text (10.3) |
| hud/webhud.rs WEBHUD-TAG's :hud-tag (bit) and `(None, Some(label))` arm | the bit; a meter :label without its `meter_label` hook | gone (the load check binds every :label); `webhud_tag` returns `&str`, `WebHud::side` / `sync` return nothing, scene.rs's `flow_sync` takes no text |
| `Hud.unported` (hud/battle.rs) and draw/mod.rs's `take()` | nothing: no writer | the field gone (tests/heat.rs's assert on it too) |
| cine/mod.rs INTRO-WEAPON (`Yamamoto's cane: M4b`) | a kit weapon / prop whose meshes are not built | gone: `mesh::PORTED` holds all four characters, so every kit's weapon and :intro-weapon is built |
| `vfx_smear`, `stamps_draw`, `vfx_line_cut` returning `Option<&str>` | always `None` (their Yamamoto kinds were the M4 stand-ins: smear looks 3-5, stamp kinds 17-29, the :enjo / :kyoku / :south / :kyokko cuts) | return nothing; their callers' `un.or(...)` / `if let` go |

Texts reworded (no M4 left at a reachable site): yama/debug.rs's header (87448 / 87449 / 87480 / 87481 go to the look since Tasks 6-7),
the kit.rs / fighter/mod.rs / components.rs / hazards.rs docs, draw/mod.rs's camera doc (no unported path), round.rs SETTLE-KONPAKU's
bind note, canvas.rs's deck note, ichigo/clones.rs's `:seg-fn` assert text, vfx.rs VFX-AURA's doc, `Hooks::stubbed`'s probe docs.

### 10.2 Kept for M5

| site | what reaches it |
|---|---|
| flow.rs `practice`, `practice match-over`, `practice-step` | PRACTICE (`Mode::Practice`, M4b-R7) |
| hisagi/debug.rs `unp` for 83811-83814 | HS-J1-CANCEL-SCENE, PRACTICE's |
| cpu/core_ai.rs `masher-step` | a masher brain (`Brain.masher`): only debug 81030+ (masher.lisp, `*masher-seats*`) sets one, itself unported (the catch-all below); `snap_rollout_keeps_unported` (replay.rs) uses it as the one in-step `unported!` source |
| the macro, `Match.unported`, `Scene.unported`, `Search.cut`, replay's exit 3 / `check_unported`, `duel-app`'s STOPPED line, and the `m.unported` guards (68 lines in 14 files of duel-sim/src, from 74) | everything above and in 10.4. The masher fires inside the CPU step before combat runs, and the float-damage sites are inside combat, so the guards after hooks and hits still stop a step at the Lisp's point. M1_NOTES §10's "delete the macro and the guards" moves to M5, with PRACTICE |
| kit.rs `unp` / `Hooks::stubbed` / `set_stub` (the hook table's `stub` column) | no kit's table: only tests (tests/kit.rs review focus 3 proves each hook site is reached; tests/fighter.rs `awaken_command_without_p` now probes :p on Ichigo's row instead of a fake Rukia kit) |

### 10.3 `unreachable!` (proved at load)

| site | proof |
|---|---|
| round.rs `cine_named` (SETTLE-SOULS' cinematic) | `KitTable::new` now checks every cinematic symbol of the data (each kit's :cine and :kikon-cines, each move's :cine; :soul-break-cine was already in `check_hooks`) against `CineName::from_lisp` |
| gauges.rs `start_kit_cine` (the awakening's / Bankai's :cine) | the same check |

No retired kit has a path of its own left: their data is not in kits.json, so nothing routes a retired character to a hook, a move, a
hazard, a style or a cinematic. The two inputs that can still name a retired roster slot are debug ints (10.4).

### 10.4 Kept: Lisp paths no frozen scene reaches (`unported!`, reworded where they said M4)

| site | what reaches it |
|---|---|
| debug.rs `_ => "debug N"` | any command without a handler (debug ranges no gate trace, draw scene or page check sends, 81030+'s masher among them) |
| debug.rs 2393 without fighters; 2311 / 2510-2512 without P1 | those commands on the title (the Lisp signals an error) |
| debug.rs ICHIGO-TEST's P2 action | rows 2, 4, 10 of `*ichigo-tests*`; only 74007 (row 7, no action) is routed |
| yama/debug.rs `unp` (87470-87479 / the 南 SA with P1 not in that form) | the Lisp's error in KIT-MOVE |
| gate.rs START-PAIR-GATE without a roster slot | a gate command naming a retired / reserved slot |
| combat.rs float damage under a float Reishi (`:spare`, chip) | a trial setting a float Reishi; no gate trace does |
| cpu/ichigo_ki.rs `iks-mode-pick integer weights` | every IKS weight an integer: no shipped arm or mix has one |
| look data guards: `vfx_aura`'s unknown kind / a kit aura outside DRAW-AURA, `hazard_draw`'s unknown hazard look, Ichigo's clone / echo look without its hazard data | a data or state the Lisp would error on |

### 10.5 Counts and gates

**Removed: 23** (6 sim: 10.1's first table; 17 look: the bit field with `LATER`, the 13 arms and fields of its second table counted one
per text, the three `Option<&str>` channels). **Kept for M5: 5** (the three PRACTICE sites, 83811-83814, the masher), with the
mechanism and the test probe. **`unreachable!`: 2** (10.3). **Kept as Lisp paths no frozen scene reaches: 14** (9 sim, 5 look texts:
10.4; 15 before §10.6 ported PERFECT HINT's HOHO!). Behaviour: no gate trace, draw scene or test reached a removed site (every gate below is unchanged); the one semantic change is
debug 2200+k for a NIL slot, which now runs on as the Lisp does instead of stopping (no key scene sends one).

Gates (this worktree, the release binaries of the Task 10 tree):

| gate | result |
|---|---|
| `tools/port/replay-gate.sh` / `--snap` / `--wasm` | 79 / 79 / 79 OK |
| `--live` / `--live --snap` / `--wasm --live` | 87 / 87 / 87 OK |
| `duel-tools cvc --check`: cvc-tag.txt, cvc-tag-h.txt (kh,hk,hi,ih,hh), cvc-tag-y.txt (yk,ky,yi,iy,yh,hy,yy) | 88, 193, 224 lines equal |
| `ORACLE=… cargo test --release --workspace` | 474 passed, 0 failed, 3 ignored (as at f52f9a93: the rewritten tests replace, never drop, a check) |
| `duel-tools draw --check --exact`, all 130 scenes | 127 exact; battle-2001 (fxa 1.86e-9), battle-2025 (2.98e-8), cine-ic-kessa-getsuga (3.73e-9): the known three, Ichigo's KESSA C (§7.3) |
| `cargo clippy --workspace --all-targets` (and `--release`; duel-app / -look / -sim / -data on wasm32) | 0 warnings |

Tests changed: tests/kit.rs `hook_tables_cover_the_data` (the HS_BANKAI / YA_BANKAI "later" lists gone: every symbol resolves),
tests/sp.rs `hooks_load` (an unknown symbol now panics), tests/fighter.rs `awaken_command_without_p` (the :p probe on Ichigo's row, not a
fake unregistered Rukia kit: that kit now fails the load), duel-tools replay.rs `live_first_step_matches_the_key` (no style stops a step: the
"style NAME" branch gone), duel-look tests/heat.rs (the dead `Hud.unported` assert), hud/yama.rs (the bit's assert).

### 10.6 Round 1: PERFECT HINT's HOHO! ported (the lead's ruling on concern 2)

A player could reach the last `unported!` text in canvas.rs on the page: SETTINGS turns the hint row ON (screens/set.rs), and a human
fighter then stopped the fight with `STOPPED: unported PERFECT HINT's HOHO!`. Ported now.

- **port: hud.lisp HUD-HINT** (`Scene::hud_hint`, canvas.rs), called where HUD-BATTLE calls it: per side, after HUD-RUSH-LINES and
  HUD-WORLD. It draws when the setting is ON (`(= 1 (setting :hint))`), E has no brain (`(not (cpu-p e))`), PERFECT-UP-P holds for E
  in his state, and WORLD-TO-SCREEN succeeds at his head (drawn place y + the body's hurt height + 0.15, left to right). It then draws
  BRUSH-TEXT "HOHO!" there at 0.035 h in portrait and 0.045 h otherwise (h the window's height), `*c-hint*` (0.6 0.95 1.0 1.0), alpha 1.
- **Reused:** `brush_text` (canvas.rs), `world_to_screen`, `drawn_pos` and the hurt height the way `hud_world` reads them,
  `portrait_p`, `hint_on`. PERFECT-UP-P is the deck's port (touch/onehand.rs), now `pub(crate)` and taking E (the deck passes P1).
  `hud_canvas` takes `&mut Match`, because PERFECT-NOW-P (combat.rs) takes it for a `:seg-fn` window. draw_frame already holds
  `&mut Match`, and the deck calls the same function from the look side the same way. No new channel, and no allocation.
- **The key scene `hint-on`** (tools/port/oracle/draw-scenes.json, group shell):
  - PERFECT HINT ON from the page (`"page": {"16": 2}`: PG_SETTING 10 + the hint row 6, value index + 1).
  - Then settings-saved's VS CPU from the menus, the intro skipped. The human P1 stands while the CPU attacks him.
  - Frames 0-1500, every third keyed: 501 keyed frames, 58.7 MB, 10 plays, a .vpad.
  - Recorded by `gen.py draw hint-on` (ORACLE_OUT=build/oracle-t10) from the pinned draw image (sha1 1f941ffe, copied: the same file
    the key's INDEX names). "draw OK twice, identical", check PASS. meshes.json was byte-identical to the key's.
  - Copied beside the 130 others in build/oracle/draw, its INDEX entry merged before select-ya, and pinned in docs/bevy/oracle-index.json
    (`draw.scenes["hint-on"]`, `m4b_t10_note`).
- **Result:** `duel-tools draw --check hint-on.bin --exact` gives `draw OK hint-on 501`, every array and the RNG, sound bit for bit,
  1280 vpad reads equal, 0 allocations in 1488 steady frames and in `draw_frame`.
- **The scene draws the hint (an experiment, reverted).** With the brush text left out, the check fails at frame 345 (`ui: 0 floats,
  key 36000`, key tick 65), so the key draws HOHO! there and the port matches it.
- **Test:** `hint_scene_matches` (duel-tools tests/draw.rs). duel-look tests/mesh.rs now counts 131 scenes.
- **Note for other lanes:** the shared key now holds 131 scenes, so a branch without this commit fails `tests/mesh.rs`'s count of 130
  until it merges.

- **Gates after round 1:**
  - replay 79 / `--snap` 79 / `--wasm` 79 OK; `--live` 87 / `--live --snap` 87 / `--wasm --live` 87 OK.
  - cvc 88 / 193 / 224 lines equal.
  - `cargo test --release --workspace`: 475 passed (+1, `hint_scene_matches`), 0 failed, 3 ignored.
  - Draw sweep: 128 of 131 exact (`hint-on` exact). The other three are the known battle-2001, battle-2025 and cine-ic-kessa-getsuga.
  - clippy 0 (native, `--release`, the four crates on wasm32).
  - page-smoke 15/15 on dist/rs-m4b-t10 (release), startup heap `wasm memory 113.1 MB` (as Task 6's).

## 11. Closing M4b (Task 11, 2026-11-30)

On bevy-m4b at 85d95abd (Tasks 1-10 merged). No code changed: docs only (this section, BEVY_PORT §7, DIVERGENCES §1 / §2 / §3 / §4,
docs/README.md, PORTED.md's rows).

**Result.** M4b is done. Yamamoto is ported whole: YSS, the Shikai's fire, heat and 爆炎 (Task 2); the Bankai, the step events of his
eight cinematics and his debug range 87000-87999 (Task 3); the CPU plays him with no code of his own (Task 4); his bodies, weapons, HUD
bits (Task 5), YAMA-DRAW and his fire's looks (Task 6), his eight cinematics' looks and the consing probes (Task 7); his card on SELECT
and the page, where nobody is refused but PRACTICE (Task 8); the stills sheet (Task 9); the M4 scaffolding out (Task 10). Every roster
fighter that plays in the frozen build plays on the Rust page (M4b-R1). The 79 brainless and 87 live rows replay bit for bit natively,
in wasm32 and with snapshots; `cvc-tag.txt`'s 88, `cvc-tag-h.txt`'s 193 and `cvc-tag-y.txt`'s 224 lines are equal; 128 of the 131 draw
scenes are `--exact` and the other three are within the tolerance for one cause (Ichigo's KESSA C, DIVERGENCES §3); 16 page-log rows
equal the frozen page's. PRACTICE stays M5, and with it the `unported!` macro and its guards.

### 11.1 The numbers (BEVY_PORT §6.4; M4A_NOTES §12.1's table, M4a's column kept)

Measured on the final tree's binaries (duel-tools from 85d95abd; the release dist `dist/rs-m4b-release` from 85d95abd), one session.
M4a's binary is duel-tools built from 9ba4d278 (`main`, M4a's final code) in its own target dir, run alternately with the head.

| measure | frozen Lisp | Rust release, M4b's final tree | M4a's close (M4A_NOTES §12.1) |
|---|---|---|---|
| native sim with both CPUs on, steps/s, cvc-kk-s1 / cvc-ki-s1 / cvc-ii-s1 | 144,144 / 119,400 / 75,380 | 925,366 / 822,188 / 565,101 (**6.42 / 6.89 / 7.50×**); M4a's binary in the same session 925,192 / 822,135 / 569,201: head / base **1.000 / 1.000 / 0.993** | 928,574 / 821,193 / 567,399 (6.44 / 6.88 / 7.36×) |
| native sim, Hisagi's pairings, cvc-hk-s1 / cvc-hi-s1 / cvc-hh-s1 | 144,746 / 97,789 / 54,396 | 874,656 / 730,363 / 515,016 (**6.04 / 7.47 / 9.47×**); M4a's binary 880,109 / 731,698 / 516,643: head / base **0.994 / 0.998 / 0.997** | 880,693 / 729,999 / 516,648 (6.07 / 7.10 / 9.68×) |
| native sim, Yamamoto's pairings, cvc-yk-s1 / cvc-yi-s1 / cvc-yy-s1 | 88,969 / 80,703 / 79,220 | 796,771 / 691,173 / 709,082 (**8.96 / 8.56 / 8.95×**; the gate is 3×); CPU rollouts a second 17,304 / 17,228 / 16,936 against the Lisp's 1,932 / 2,008 / 1,891 | (refused) |
| wasm32 sim (node, `replay-wasm.mjs --live --bench`), steps/s, KK / KI / II / HK / HI / HH / YK / YI / YY | (none) | 594,929 / 523,767 / 361,355 / 578,466 / 460,253 / 337,019 / 490,770 / 408,856 / 438,506 (one process each, the median of 11 runs, pinned; KK / KI / II / HK / HI / HH against M4a's table +3.4 / +2.5 / +0.6 / −0.8 / −0.4 / +0.8 %: within the session spread) | 575,087 / 511,189 / 359,204 / 583,174 / 461,878 / 334,235 |
| headless frame time, SwiftShader 1280x720, wall clock (`perf:` windows of 2 s, the first left out; debug at 1.0 s, 25 s) | `stats:` fps, not comparable (M3A_NOTES §11) | a Yamamoto fight (debug 2028, YK seed 28, HUD and sound on; its first 24 s are the Shikai: his first cinematic is at frame 4557) 40.8-59.8 ms (16.7-24.5 fps); beside it 2005 39.7-51.4 ms (19.5-25.2 fps) and 2041 41.5-52.5 ms (19.1-24.1 fps); load 8-12 (the three Chrome runs). The same 2028 run for 100 s (`?log`): the Shikai 41.1-62.7 ms over 72 s, no climb; from his awakening (tick 4257, YAMA-BANKAI-CINE) the cinematic and the Bankai 55.2-72.4 ms (below) | 2041 40.1-52.1 ms, 2005 41.7-56.4 ms |
| startup: the `startup:` line, s after navigation (640x360, wall clock, 3 runs each, interleaved, load 2-9) | 2.96, 3.27, 2.98 | 2.62, 2.70, 2.72 | frozen 2.77-3.18, Rust 2.67-2.94 |
| startup to the first battle frame (Enter every 0.25 s from 0.5 s, `duel -> BATTLE`) | 4.52, 5.01, 5.02 | 4.52, 4.77, 4.78 | frozen 4.51-5.02, Rust 4.50-4.77 |
| startup heap / peak heap (the wasm memory) | 128.0 MB peak | startup 111.6-113.1 MB across page-smoke's rows; 113.1 MB at the end of each 24 s fight above (2028, 2005, 2041) and of page-smoke row 1 (the gate 116.6 MB, M4b-R2) | 109.8 MB (gate 113.3) |
| `index.wasm` / `index.gzip.wasm` | 11,899,490 / 3,761,550 B | 40,369,902 / 10,755,398 B (under the Artifact's 15 MB) | 39,903,559 / 10,587,427 B |
| allocations a step and a frame | (Lisp conses) | 0: `draw --check` in all 131 scenes (every frame after the command frame, and `draw_frame` from frame 1); the battle steps of the 28 Yamamoto cvc rows with both CPUs on (`live_allocs_yamamoto`), his rows brainless (`yamamoto_bench_allocs`), the page loop on his Bankai frames (`yamamoto_frames_allocate_nothing`) and M4a's / M3b's alloc tests, in `cargo test` | 0 |

- **The kits cost nothing measurable on the old pairings.** Head and M4a's binary alternated, pinned to one core (`taskset -c 5`), three
  rounds of `--live --bench` (each the median of 11 runs; the table gives the median round): KK +0.0 %, KI +0.0 %, II −0.7 %, HK −0.6 %,
  HI −0.2 %, HH −0.3 %. Each binary's own rounds spread up to 0.6 % (HH's base had one disturbed round, 463,759). The 0.6-0.7 % on II and
  HK is the size of the run-to-run spread; not profiled.
- **Yamamoto's pairings run 8.6-9.0× the Lisp.** His matches queue many full-sim jobs (540 / 482 / 588 rollouts in YK / YI / YY), where
  the Rust gains most (17,000 rollouts a second against the Lisp's 1,900-2,000). The 3× gate holds on all nine rows. Round 2 of the Rust's
  Yamamoto rows was disturbed (678,770 / 579,812 / 616,482); the table gives the median of the three rounds, rounds 1 and 3 agreeing to
  0.2 %.
- **The startup heap** (M4b-R2, task by task): 109.3 MB on `main` (§1.1) → 112.6 MB with his 217 meshes (Task 5) → 113.1 MB with his look
  tables (Task 6) → 113.1 MB at Tasks 7, 8 and 10 and here. The gate is 116.6 MB (112.6 + 4, his meshes and tables).
- **His Bankai draws slower than the other fights.** In the 100 s 2028 run the 2 s windows stay at 41-63 ms through the Shikai (36
  windows, no trend: the 24 s run's last windows, 53-60 ms, were its spread, not a climb), then rise to 55-72 ms from the awakening on:
  YAMA-BANKAI-CINE, then the Bankai's own looks (which of them costs most is not measured). The heap stays 113.1 MB.
  This is the look's own drawing cost on SwiftShader (it compares nothing with the frozen page, whose `stats:` fps measure no GPU
  wait: M3A_NOTES §11); M4a had no Yamamoto fight to compare against. Not profiled; the user's phone playtest judges it.
- **The wasm** grew 0.47 MB (gzip 0.17 MB) since M4a: his sim, looks and cinematics.
- **Startup** is the same on both pages within the measure's grain (one 0.25 s beat for the battle frame); the Rust page's `startup:`
  line comes 0.3-0.6 s earlier.

### 11.2 Coverage (Step 2; M4A_NOTES §12.2's method)

`cargo llvm-cov` is not installed, but rustup's `llvm-tools` are: duel-tools built with `-C instrument-coverage` in its own target dir
(from 85d95abd), the 87 live rows (replay-gate.sh `--live`'s set and flags: `--inject-side 0` on the vs rows) once plainly and once with
`--snap 40`, **all 174 runs OK**; merged with `llvm-profdata`, read from `llvm-cov export`. A function is named by the `fn` on the line
its first region starts (a closure by its enclosing `fn`).

**`duel-sim/src/yama/`: 122 functions (closures counted), 109 reached, 13 never.** None is reached by the `--snap` rollouts alone. The
13, with what else runs each:
- **`yama/debug.rs`, all of it** (`yama_debug` and its two closures, `cine_at` and its closure, `scene`, `probe_line` and its three
  closures): his debug commands. No live row sends one; the draw key's 35 Yamamoto scenes, the trials (trial-yamamoto-core / -blaze /
  -sp30 / -bankai, in the brainless gate) and page-log rows 14-16 do. Host tests: `tests/yamamoto.rs` `debug_scenes_match_the_key` and
  `form_change_keeps_the_lisp_state` (21 key scenes stepped headless, every probe and combat line equal to the key's `.log`).
- **`yama/state.rs` `garb_copy`** (`*ya-garb-copies*`, NS1c's copy under 西's garb): **no match reaches NS1c with the garb on** (YAMA-REACH-SWAP's
  garb branch; its charge branch, `reach_copy`, is reached). Host test: `tests/yamamoto.rs` `bankai_reach_and_garb` (yamamoto.lisp 412-466:
  the copies, their reach and the swap on a stand-in fighter).
- **`yama/fire.rs`, two closures:** `fire_hw`'s panic on an unknown `:react` name (the data has none: a guard), and `topple_fire`'s
  `tower_height` default when no tower stands at the topple (YAMA-TOPPLE-FIRE's `(or … level 1)`): every live topple has a tower. Host
  test: none (`bankai_tower` topples a standing tower).

**The branch no row reaches** (M4B_NOTES §3.4): the awakening out of 爆炎. No match enters 爆炎 and then awakens from it (each of the six
entries in the key decays out, §1.5). Its `:enter-hook` from 爆炎 is forms-yamamoto's 87446 (SET-FORM: heat 84.0 -> 0), with no hazard of
his alive; `form_change_keeps_the_lisp_state` checks it against the key's log.

### 11.3 The carries, checked off (Step 3)

M4A_NOTES §12.4's M4b items and every "owed by" entry in PORTED.md, checked against the code at 85d95abd (grep), not copied from the
ledger.

| carry (M4A_NOTES §12.4) | outcome |
|---|---|
| Yamamoto whole: hooks, ticks, traces | done: Tasks 2-4 (79 brainless, 87 live rows), Tasks 5-9 (looks, cinematics, page, stills) |
| delete the stubbed mode, `flow::stub_tick`, `Match.stubs` | done: Task 3 (M4b-R6; nothing in `rs/` or `tools/` names them) |
| delete the `m.unported` guards and the `unported!` macro with `Match.unported` | **carried to M5** (the lead's ruling): PRACTICE (83811-83814, `Mode::Practice`) and the masher still reach `unported!`; Task 10 removed the 23 sites only Yamamoto, the stubbed mode or an unregistered kit reached (§10.1). Today 18 `unported!(` lines in 10 files of duel-sim/src (the macro's own included) and 73 lines reading `.unported` in 14 (every read, not only the guards §10.2 counts as 68) |
| the kit `:hash` hook and YSS in `hashline.rs` | done differently: his data names no `:hash` hook (the Lisp's H line prints nothing of his), so YSS is printed in the B line once attached (Task 2, §2.1) |
| `find_move`'s 7 Yamamoto names with a `var/` entry | done: Task 2 (`tests/yamamoto.rs` `find_move_his_names`, against the frozen image's answer) |
| `E core-start`'s lower-case lookup for his moves | moot: no trace starts one of his moves through `core-start` (trial-yamamoto-bankai's two start P2's `:KE-Z-AS1` / `:IC-AS2B`; Task 3, §3.2) |
| the YAMA-TICK stub's guard reads `:max` | moot: the stub went with the stubbed mode (R6); YAMA-TICK is ported (Task 2) |
| `Params` f32 keys holding integer tokens: audit with his readers | done: Task 2 (§2.3: no integer token in a float field of any of his moves) |
| his meshes (`yamamoto`, `-bare`, `-tybw`, `skeleton`, `ryujin-jakka`, `zanka`, `ya-cane`) | done: Task 5 (670 of 670 built, 558 drawn equal) |
| his stamp kinds (17-22, 25-29; 18 in `st_ring`), the `:hellfire` / `:garb` auras, smear looks 3-5 | done: Task 6 (`fx/stamps.rs`, `fx/vfx.rs`); stamp kinds 17-22, 27, 29 and the old line cuts are drawn but unkeyed (only live wrappers nobody calls, or debug 2328, unported, reach them: §6.7) |
| the line cuts `:enjo` / `:kyoku` / `:south` / `:kyokko` | ported in `vfx_line_cut` (fx/hazard.rs); no keyed path draws them (debug 2328's consing rows only) |
| the heat strip | done: Task 5 (`Hud::heat`, keyed by `hud-ya`, `deck-87030`, `deck-87446` and `tests/heat.rs`) |
| `:kikon-n`, `:cancel` | done: Tasks 2-3 (`yama::REG`: `heat::cancel`, `bankai::kikon_n`) |
| `:armored-fx`, `:planted`, `:victim-look` | done: Task 6 (`kits::LOOKS`: YAMA-ARMORED-FX, YAMA-PLANTED, YAMA-VICTIM-LOOK) |
| the look-side `unported` texts saying "Hisagi / Yamamoto: M4" | done: Task 10 (removed or reworded; no reachable site says M4) |
| the vs-hisagi-mirror trace | done: Task 1 (`--live --inject-side 0` OK, 77 jobs keyed: §4.3) |
| M3B_NOTES §11's Yamamoto rows: `menus` select-2, cvc-yk | done: Task 8 (the menus compared whole), Task 9 (select-2 1.0000, cvc-yk in the sheet) |
| M2_NOTES §12: Yamamoto's CPU | done: Task 4 (no CPU code: no strategy, style or knob names him; HARD search, deferrals and jobs keyed by his 11 HARD / EASY / vs rows) |

**PORTED.md's "owed" entries:** yamamoto.lisp's ten "Task 5's" checks (144, 536, 538, 540, 604-610) are in Task 5's `hud::yama` tests:
the row is now **241 of 241**. art.lisp's "42 … M4b" are 41 ported by Tasks 5 / 6 (`tests/art.rs`, each line named in the row) and 375
(the source walk) not ported with its reason: **45 of 46**. input-test.lisp's row still said 26 of 33 although M3b Task 7 ported its 7
device checks (`vpad::tests::device_read_is_injection`): **33 of 33**. Totals: **1,644 checks, 1,607 ported**, 37 deferred or not ported
with their reasons; no "owed by" line is left. (Three art.rs doc comments quote stale art.lisp line ranges; PORTED.md gives the frozen
file's.)

**Open for the lead:** §1.4's `vs-yamamoto-mirror` (if R11 is read as the sum over the four seeds, the mirror has the most jobs, 544;
`vs-yamamoto` took the seed-4243 maximum, Kenpachi's 172). Not recorded.

**Carried to M5** (unchanged from M4a's list, plus M4b's): PRACTICE and 83811-83814; the `unported!` macro, `Match.unported`, the guards
and the hook table's `stub` column (tests only); the masher; the 14 `unported!` sites on Lisp paths no frozen scene reaches (§10.4,
DIVERGENCES §2); `*auto-render-scale*`; a real GPU failure's overlay; the portrait band past DPR 1; the pads' frame of lag and index ≥ 4;
a key released and pressed in one update; the stamp buffer past 64; `HwRef::Perfect`; FORCE-CMD's default button; the `musl_powf`
inline; a scrolled-out canvas whose tab is then hidden. **Any time:** M1_NOTES §10's tidiness list, the M3a / M3b / M4a minors
(M4A_NOTES §12.4), and the three art.rs doc comments' line ranges.

**The accepted rulings of M4b, carried into the docs:** the `unported!` deletion moves to M5 (above); the 14 unreached Lisp paths stay
`unported!` (§10.4, DIVERGENCES §2); the look sink swaps the actors' START-CINE places around frame 0's AT forms (§7.6, DIVERGENCES §4);
the rollouts' stand-in brain is made in `Search::warm` (§8.6); battle-2001 / -2025 within the tolerance (§7.6, DIVERGENCES §3);
`Match.rulings`: the page `Rulings::ALL`, the key's tools and every check here `Rulings::default()` (off).

### 11.4 The gates (Step 4; the final tree 85d95abd, release dist `dist/rs-m4b-release`)

Every row run on this tree in this session (the CPU rows by one script, 4 replays at a time; the page rows on the release dist). Every key
check runs with `Match.rulings` at its default (off: the frozen Lisp); the page plays `Rulings::ALL`, and page-log-check's Rust side runs
`?lisp` (off).

| gate | expected | result |
|---|---|---|
| `cargo clippy --workspace --all-targets` (also `--release`; duel-sim / -data / -look / -app on wasm32 with build-web.sh's RUSTFLAGS) | 0 warnings | 0 / 0 / 0 |
| `#![forbid(unsafe_code)]` in duel-sim / duel-look / duel-data | present, builds | present (each lib.rs), builds |
| `tools/port/replay-gate.sh` (also `--snap`, `--wasm`) | 79 OK | 79 / 79 / 79 OK |
| `tools/port/replay-gate.sh --live` (also `--snap`, `--wasm --live`) | 87 OK | 87 / 87 / 87 OK |
| `duel-tools cvc --check` cvc-tag / `--pairs kh,hk,hi,ih,hh` cvc-tag-h / `--pairs yk,ky,yi,iy,yh,hy,yy` cvc-tag-y | 88 / 193 / 224 lines equal | **88 / 193 / 224 lines equal** |
| `ORACLE=… cargo test --release --workspace --no-fail-fast` | 0 failed; 436 + the new; 3 ignored or fewer | **475 passed, 0 failed, 3 ignored** (M4a's 435 at its close, 436 with DEVLOG §880's ruling test; M4b +39) |
| `tests/duel-rules/yamamoto.lisp`'s 241 checks | ported, or in PORTED.md with a reason (no "owed by") | **241 of 241 ported** (231 in duel-sim's `tests/yamamoto.rs`, 10 in duel-look's `hud::yama` tests); art.lisp's Yamamoto block 41 of 42 (375 with its reason) |
| `duel-tools draw --check --exact`, every scene | all `--exact` but cine-ic-kessa-getsuga (and any written up); 0 allocations | **131 scenes: 128 `--exact`** (largest error 0 in every array). The other three pass the tolerance, **one cause, accepted:** cine-ic-kessa-getsuga fxa 2.05e-7 (accepted at M4a), battle-2001 fxa 1.94e-7 and battle-2025 fxa 1.64e-7 (accepted by the lead, §7.6), each VFX-IC-C-CUT's long-float `pi` in Ichigo's KESSA C, the native key's own artifact (DIVERGENCES §3). Their largest errors are the full runs' without `--exact` (the `--exact` run stops at the first frame over 0: 3.73e-9, 1.86e-9, 2.98e-8). Sound bit for bit in all 131; `allocs 0` and `draw_frame allocs 0` in all 131 |
| `tools/port/page-smoke.sh` | 15/15 under R2's gate | **15/15** (every run.mjs call under `--max-heap 116.6`; `startup: heap` 111.6-113.1 MB across the rows; load 6-12) |
| `tools/port/page-log-check.sh` | rows 1-16 PASS | **rows 1-16 PASS** (`dist/rs-m4b-release` against `build/oracle/frozen-dist`; rows 14-16 Yamamoto's six scripts at the frozen counts, §8.7; load 6-26: the CPU gates ran beside it) |
| `stills.py --twice` | every still byte-identical over two renders; none under 0.98 | **132 stills in 14 scenarios, every Rust still byte-identical over the two renders; none under 0.98**, minimum SSIM 0.9976 (cvc-hk w0-0); `menus` select-2 (Yamamoto's card) 1.0000, cvc-yk 0.9985-0.9998, cine-yama 0.9997-1.0000 (`ORACLE=build/oracle python3 tools/port/stills.py --rust dist/rs-m4b-release --twice --jobs 4`, 574 s; it reran Task 9's sheet on this tree, after Task 10's canvas.rs change) |

### 11.5 The release dist (Step 5; not published: the lead publishes the Artifact)

`tools/port/build-web.sh duel-app dist/rs-m4b-release release` on 85d95abd (no built file changed: the only working-tree edits were
this task's docs). `index.gzip.wasm` is 10,755,398 B (under the Artifact's 15 MB) and **decompresses to `index.wasm` byte for byte**
(`gzip -dc index.gzip.wasm | cmp - index.wasm`: equal; index.wasm 40,369,902 B, sha256 `28e9f5a1fc15cb3930c66bdb49ab738e4a1a92409eb7cc02788a1fe6fbe7d4ec`, not published).
sw.js's `FILES` names index.gzip.wasm and not index.wasm (M3B_NOTES §8's ruling). page-smoke, page-log-check and the stills of §11.4 ran on
this dist. The files the Artifact publishes:

| file | bytes | sha256 |
|---|---|---|
| index.html | 13,322 | `3f4dc53869bc0e464a4633c2b24b9d50d139709d8d36fe7a05960b9aecf395e8` |
| index.js | 114,483 | `7e0045725d4035a8a5affc5193c49fcb03632692f87ab10015de57dcf6585810` |
| index.gzip.wasm | 10,755,398 | `5f7278a3f3076212d6f6e92e56940b577f6bc609f2885d43608645e4f1839e7b` |
| pwa.js | 9,715 | `45bd19341866be4d8a5b0bf9ab29e7130b72d0d5fe5b67c99117e5cf66baa7ce` |
| sw.js | 1,888 | `ff7de4bcc9b332704540242e57b948eed1a2ceeefda842039c496c665cb82672` |
| manifest.webmanifest | 584 | `fd1ac6e20cd7ce95f71fde3643e7c030a4a986e2e9396da97b3298d50b395b97` |
| apple-touch-icon.png | 15,112 | `01977fb64663b2a5b3fef847aa997d4669af9370d8113f7f10f6c1adfec53951` |
| icon-192.png | 17,704 | `350d602b8bcb3424b2ff512531323e87ddf64f6322cc8164631a5f087aec3c03` |
| icon-512.png | 50,036 | `a8e1c62508da2f00a381b26543de679f2f93b6dd699b481a57b5958972630e20` |
| icon-maskable-512.png | 38,385 | `f27a8839077d0126a924b67c77dc3b19c366f7910bc32e074a239872707e6c50` |
| manual.html | 110,540 | `504139a7f6f06adda3c9d98b66ae8194ab65bf3e06852739a7deb876ea3c4ade` |

### 11.6 For the user

Nothing to rule on before the playtest: M4b found no Lisp bug (DIVERGENCES §1). The playtest: all four fighters on the Rust page,
Yamamoto against each CPU and in the mirror (every NORMAL CPU searches against a human Yamamoto, §1.4), and the stills (the sheet's
`cine-yama` 16 and `cvc-yk` 7).
