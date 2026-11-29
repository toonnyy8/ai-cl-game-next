# M4b notes: Yamamoto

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
- **YAMA-BK-TAG**: `bk_tag_of(marks)`, `*ya-bk-tags*` verbatim; marks 0 or no YSS is "" (the hook's NIL: WEBHUD-TAG does not fall
  through to the meter's name). **Its row and `(m, e)` adapter wait for Task 2's `Yss`** (the t2 lane had no commit while this ran), so
  the symbol stays under `LATER` (unported bit) and the build is green. At the merge, add to hud/yama.rs:

  ```rust
  /// port: yama.lisp YAMA-BK-TAG — the Bankai's :hud-tag: the marks held, else NIL.
  pub fn bk_tag(m: &Match, e: Entity) -> &'static str {
      bk_tag_of(m.yss.get(e).map(|s| s.marks))
  }
  ```

  and the row `("YAMA-BK-TAG", Look::HudTag(crate::hud::yama::bk_tag))`. The accessor assumed: `Match.yss: Store<yama::state::Yss>`,
  read with `get` (the Lisp's `yss`, never `ys`: no insert on a miss), and `Yss.marks` an integer (the Lisp's fixnum). The t2 worktree's uncommitted
  state.rs had both, so the adapter should compile as written.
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
