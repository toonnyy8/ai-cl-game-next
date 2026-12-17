# STYLE_INKWASH: the battle effects in ink wash (2026-12-14)

Status: step 2 merged to main 2026-12-14 (§6, DEVLOG §893). §7 (the hit's mist replaced by slash marks behind the victim) merged 2026-12-14 (§7.1, DEVLOG §894-§895).

## 1. The request and the decisions

The user (2026-12-14): 「幫我重構水墨特效的風格」. The effects today are hard-edged flat ink shapes and speed lines
(STYLE_STORM_DESIGN §3, the Kubo manga language). The ink impact frame from DUEL_HITFEEL HF4 is one flat black ellipse. They read
as manga silhouettes more than as ink wash.

The user's answers (AskUserQuestion, 2026-12-14):

| Question | Answer | Consequence |
|---|---|---|
| Which direction? | 「水墨暈染 (推薦)」 | Ink wash: density from dark to pale (焦濃重淡清), edges that bleed, dry-brush broken edges (飛白), paper grain, splats that soak outward; the reference is 墨染无双 (docs/research/hit-feel/notes.md S2). This needs the effect shaders to change (procedural noise and bleeding), not only the shapes. Rejected: calligraphy strokes on hard edges; keeping the manga hard edge and fixing details. |
| Which scope? | 「全部戰鬥特效 (推薦)」 | All battle effects: hit stamps, ink splats, floor stains, swing trails and the solid brush, impact frames, sword waves and beams, auras. Characters, stage and HUD stay. Cinematic-only effects and title cards are not in scope. Rejected: only the hit-feel effects; effects plus cinematics. |

The second round (AskUserQuestion, 2026-12-14, after the references `.refs/inkwash/sheet.png` and the notes' §7):

| Question | Answer | Consequence |
|---|---|---|
| A pooled dark rim on ink bodies? | 「要 (推薦)」 | T1 (the ink denser at the boundary as it dries) on wash bodies. It supersedes STYLE_STORM §3.3's review 2 for ink bodies only: it is the same ink, denser, not an outline of another value. Rejected: no rim. |
| The colours? | 「墨+紙白+角色自己的色 (推薦)」 | Ink, paper white and the owner's one spot hue (Kenpachi's REIATSU yellow, Yamamoto's fire, as STYLE_STORM §A.2); blood red where there is no owner. Rejected: ink, paper and vermilion only for every effect. |
| Dark ink on the dark night stage? | 「紙白芯+墨邊，加淺色溼紙 (推薦)」 | Two-value strokes: a paper-white core or dry-brush streaks inside an ink rim (Realm of Ink on grey). Stamps and waves get a pale damp-paper backing drawn behind them. Floor stains need neither. The stage does not change. Rejected: strokes only, without the backing; repainting the stage as paper. |

## 2. Rules

- **Presentation only.** No file under `rs/duel-sim/` changes, and no knob the sim reads. The batch runs no match test (AGENTS.md);
  `duel-tools cvc --check docs/bevy/cvc-tag.txt` stays 88 lines equal as a tripwire.
- **No art files.** Every texture (paper grain, bleed noise, dry brush) is computed in WGSL or in `duel-look`.
- **0 heap allocations per frame**, fixed pools, and the phone's frame and startup heap budgets.
- **Colour.** Ink, paper white and the counter red (0.82, 0.06, 0.11), plus each kit's existing spot hue (≤ 3 hues per effect).
- **Cosmetic randomness** only from `duel-look` `rng.rs`; the drawn result stays byte-identical across two renders (`stills.py --twice`).
- **Parity.** The key's rows this moves are retired in `docs/bevy/PARITY_RETIRED.md` (one line each, citing DEVLOG §889); the looks
  gate is Rust vs Rust (`stills.py --base`).

## 3. Design

The techniques (T1-T10) and the mapping per effect family are in `docs/research/inkwash/notes.md` §5-§6; this section fixes the
choices.

**The shader: one ink-wash style in `fs_fx_toon`**, switched by a new pk flag (+256). The flags in use today are +16 fan, +32·g
glass and +128 flame, so +256 is free. There is no new pass, and the vertex layout does not change.
- T1 pooled rim: `dens = 1 + rim·smoothstep(k − w, k, d)`, with `w` in pixels scaled by `F.scr.w`. The rim strength goes in the
  palette's `body.w`, which no palette uses today.
- T2 warped, fibrous edge: the fibres run outward, so the noise is high-frequency along the edge and low-frequency across it.
- T4 density ladder: one palette spans 焦 → 淡. The load rides the heat lane on ribbons and `d/k` on blots.
- T5 dry brush (飛白) on ribbons: bristle strands across `uv.x`, and gaps open as the load falls toward the tail.
- T6 granulation: today's `grain`, stronger on pale washes. Its strength goes in `shade.w`.
- Two values, for the dark stage: a paper-white core or dry streaks inside the ink rim. The owner's spot hue sits on the rim or core
  as its palette does today.
- Budget: about 3 more `vnoise` calls, 5 → 8 per fragment.

**The CPU side** (`duel-look` fx):
- T3 bleed over time: a blot's quad is sized for its final spread, and `k` grows along `k0 + (k1 − k0)·√(t/T)`. The warp animates
  on the continuous clock (`F.clk.z`), not on twos.
- T9 stroke anatomy for trails, the HF9 brush and waves: a heavy start blot, then thinning, then a split dry tail.
- The damp-paper backing behind stamps and waves: a larger pale shape, drawn first with the same flag and a paper palette at a low
  glass level.

**Impact frames**: the `ink` preset's two-tone threshold gets a noise-warped boundary and paper grain inside `RP_COMP_FX` (T10). That
is a full-screen pass, but it runs only for the 1-2 frames of an impact.

**Not in the first cut**: T8 multiply for floor stains. It needs a new pipeline and blend arm, and is added only if the alpha stains
read wrong on the floor. T7 backruns on big stains go to the second phase.

**Order**:
1. A prototype on hit stamps (cut and heavy), floor stains, swing trails with the HF9 brush, and the `ink` impact frame. Before/after
   stills against `hf-dmg` go to the user.
2. After the user's word, parallel lanes by file:
   - stamps, splats and stains;
   - trails, the brush and waves (`hazard.rs`);
   - auras, where fire stays fire;
   - each kit's `draw/` and `cine/` effects;
   - puffs, dust and particles;
   - impact frames.

## 4. The prototype and the user's word (2026-12-14)

The prototype is on branch `ink-spike`, cut from `hf-dmg` (commits cd22aa88, eccee7dc and 1e91e7d8; playtest Artifact v14). It
changed four families:
- the cut and heavy hit stamps, with a damp-paper backing in the blended `fxa` batch (no alpha-to-coverage screen door);
- the HF8 splats and the HF10 stains (T3 bleed as k grows over √t, drying over `*INK-STAIN-DRY*` 2.5 s);
- `vfx_smear` and the HF9 brush (the T9 profile `*INK-STROKE*`, T5 dry brush, a paper spine);
- the `ink` impact preset: the scene is read at a domain-warped point, with paper grain on the light side and a 焦 rim over a 重 wash
  on the dark side (`"wash"` rides the keep-sat lane, because the post block has no free float).

The shader flag is `INK` = +256 on pk. `IPAL` in `fx-toon-pal.wgsl` is the ink version of palette p:
- core: the paper core (w: its size);
- body: dry 淡 (w: rim px);
- shade: wet 焦 (w: granulation);
- edge: the rim colour (w: fibre bleed).

Cost: 7 `vnoise` on ink shapes, or 8 plus 1 hash on strokes; shapes without the flag are unchanged. Gates: 600 / 0 / 8, clippy
0 / 0 / 0, cvc 88 equal, allocs 0, page-smoke 18 / 18, `stills --base` 104 of 137 byte-identical, and the 33 that moved all show
hits, smears or impacts.

The user's answers on the before|after sheets (AskUserQuestion, 2026-12-14):

| Question | Answer | Consequence |
|---|---|---|
| May this direction go to every effect? | 「可以，分線改完全部 (推薦)」 | Step 2 in parallel lanes (§5). Rejected: playtest first; change the direction. |
| The damp-paper backing reads as grey smoke. | 「改成更小更亮的紙白暈 (推薦)」 | A smaller radius and near paper white: a tight contrast ground behind the ink star, not a grey cloud. Rejected: drop it; keep it. |
| The floor stains are too small to show the bleed and drying. | 「變大加疊色混合 (推薦)」 | Larger radii, drawn with T8 multiply (a new blend and pipeline entry): overlaps darken and there is no white halo. Rejected: larger only; keep them small. |

The lead's ruling on the prototype's weak spot: kits with no smear of their own default to look 1 (Kenpachi's REIATSU yellow), so
base Ichigo and Hisagi swing yellow ink. Under 「墨+紙白+角色自己的色」 a kit without its own colour gets ink with a paper core
(`INK_CORE`); only Kenpachi keeps the yellow.

## 5. Step 2: the lanes

Each lane is one worktree and branch cut from `ink-spike`, and is merged on `ink-batch`.

| Lane | Owns (files) | IPAL rows it designs |
|---|---|---|
| ink-stamp | `fx/stamps.rs` (every other stamp kind), `fx/splat.rs`, `fx/feedback.rs`; the shaders `fx-toon.frag.wgsl`, `fx.frag.wgsl`, `fx.vert.wgsl`, `composite-fx.frag.wgsl`; the T8 multiply for stains (`duel-app` render pipes and frame) | 3 INK, 5 HIT, 6 SMOKE, 9 SOUL, 10 BLOOD, 11 BLACK_SMOKE |
| ink-trail | `fx/vfx.rs` trails and brush, `fx/shapes.rs`, `draw/fighter.rs` (the smear default) | 2 REIATSU, 4 STEEL, 12 BLUE |
| ink-aura | `fx/vfx.rs` auras (`vfx_aura`, `garb_aura`), `fx/mod.rs` (particles, rings), `fx/crack.rs` | 1 EMBER, 7 DUST, 8 ASH |
| ink-ken | `draw/ken.rs`, `fx/hazard.rs` | none |
| ink-ih | `draw/ichigo.rs`, `draw/hisagi/*` | 13 JADE, 14 GOLD |
| ink-yama | `draw/yama/*` | 0 FIRE, 15 FLAME (fire stays fire; only its smoke, ash and shock turn ink) |

- `cine/` stays as it is: cinematics were not in scope.
- Only ink-stamp edits shader logic. The other lanes edit only their own IPAL rows, and ask the lead for anything more.
- The lead does the integration: merging the lanes, unioning `tuning.json`, repinning the data, retiring the draw / stills rows with
  their measured SSIMs (§890), the full gates, and the before|after sheets for the user.

## 6. Step 2 as built, the review, and the user's third round (2026-12-14)

Six lanes merged on `ink-batch` (playtest Artifact v15). The full report of each lane and of the integration is in the lane reports
(`.superpowers/sdd/inkwash/`, git-ignored). The integrated gates (ink-batch 14c4a716):

| Gate | Result |
|---|---|
| Host tests | 601 passed / 0 failed / 8 ignored |
| Clippy | 0 / 0 / 0 |
| `cvc --check` | 88 lines equal (nothing under `rs/duel-sim` changed) |
| Allocations | the alloc test passes; `allocs 0` in all 139 draw scenes |
| Draw key | 2 OK + 137 RETIRED: `ft` and `fxa` only, never `hb`, `hk` or `ui` |
| page-smoke | 18 / 18 |
| Key-mode stills | 49 retired with their SSIM floors; 137 byte-identical over two renders |
| `stills --base` against hit-feel batch 2 | 31 identical, 106 moved |

The user's answers (AskUserQuestion, 2026-12-14, on the six before|after sheets and v15):

| Question | Answer | Consequence |
|---|---|---|
| Battle draws the shared cuts in ink, but a Kikon cinematic a second later still draws them as manga cuts. Ink there too? | 「也改成水墨 (推薦)」 | The cuts the cinematics share with battle (`vfx_line_cut`, `chigiri_cuts`, `tategoto_wave_at`, `ken::tornado`) draw ink in cinematics too. No other cinematic change. Rejected: keep the manga cuts. |
| The trail's wash band is faint and reads as a grey shadow on KESSA. | 「先試玩再說 (推薦)」 | Unchanged until the playtest; `*INK-TRAIL-SMEAR*`[2] = 0 turns it off. Rejected: remove it; make it darker and wider. |
| Multiplied stains pile into large dark areas over a long round. | 「疊到一定深度就停 (推薦)」 | Each stain dries paler, and the multiply is floored, so overlaps stop at about mid grey. Rejected: keep it; decide after the playtest. |

The lead's rulings on the final review (`.superpowers/sdd/inkwash/final-review.md`: 0 Critical, 3 Important, 9 Minor):
- **I1.** The glass route is connected: ink auras keep their glass level and draw translucent through `RP_FXT_G`.
- **I2.** Cinematics already reuse the shared battle effects, so they turned ink there unevenly. The user's 「也改成水墨」 makes
  the shared cuts ink too.
- **I3.** IPAL row 11 (BLACK_SMOKE) changed meaning at the merge. It becomes dense ink with a paper core, so the shout strokes,
  Yamamoto's tower smoke and the black puffs keep 「紙白芯+墨邊」.
- **Cheap minors fixed:**
  - the wash flag's exact compare;
  - the glass bit test;
  - knobs used as divisors guarded against 0.

  The other minors go to `docs/bevy/BACKLOG.md`.
- Kenpachi's yellow smear comes from data (`"smear": 6` in `kits.json`), not from a name check.

The fix pass (ink-batch 7e0cbcb1, 2c4841c5, dfb4d878):
- **Glass.** Ink auras keep their glass level, so Kenpachi's Bankai oni reads translucent.
- **Cinematic cuts.** The shared cuts draw ink in cinematics.
- **Row 11.** IPAL row 11 is dense ink with a paper core. KESSA's black crescent and a few stamp rings gained a thin paper core too,
  which the lead accepts under 「紙白芯+墨邊」.
- **Stains.** Each stain is lifted by the number of stains overlapping it, so a pile holds at about 0.6 of the floor instead of going
  black. The floor is `STAIN_CAP` 0.5, a WGSL constant: a uniform would have moved the draw key's `fu` in all 139 scenes.
- **Cheap minors.** The wash flag uses a threshold, the glass bit test is consistent, and zero knobs are guarded.
- **Kenpachi's smear stays on the name check in `draw/fighter.rs`.** `"smear": 6` in `kits.json` breaks
  `duel-sim/tests/yamamoto.rs` `bankai_looks_data`, which pins "only Yamamoto's forms have a smear". The lead's ruling: a sim test is
  not worth loosening for a look-only choice.

Gates after the fix pass:

| Gate | Result |
|---|---|
| Host tests | 602 / 0 / 8 |
| Clippy | 0 / 0 / 0 |
| check-data | PASS |
| cvc | 88 lines equal |
| Alloc test | 10 passed |
| Draw key | 2 OK + 137 RETIRED, nothing new; allocs 0 in all |
| page-smoke | 18 / 18 |
| Key stills | 137 byte-identical, 0 below floor |

Playtest Artifact v16. The deferred minors are in `docs/bevy/BACKLOG.md`.

## 7. Slash marks behind the victim instead of mist (2026-12-14)

The user, after v16 (2026-12-14): 「集中對手後不要有灰白色霧氣，與之相對的請一句攻擊強度從對手背後飛散出斬痕」 (read as: after hitting
the opponent there should be no grey-white mist; instead, slash marks should fly out from behind the opponent, according to the
attack's strength).

The lead's reading and the starting values (tuned on the playtest):
- **The mist goes.** Everything grey-white a hit spawns goes: the damp-paper backing behind the ink star (`*INK-BACKING*`, §4) and
  the smoke and dust puffs the hit stamps emit. The ground dust from steps, landings and dashes stays, because it is movement and not
  a hit.
- **Slash marks.** Thin tapered ink strokes, each a paper core inside an ink rim (T9 profile, T5 dry tail). They burst out of the
  victim's back along the hit direction, in a cone around it, start at the body, fly outward and dry as they go.
  - Light hit: 2-3 short marks.
  - Heavy hit: 4-5 marks.
  - Breaker or counter: 6-8 long marks that fly farther. On a counter a third of them are blood red.
  - A blocked hit gets none.
- **Knobs**: `*INK-SLASH-N*` (the counts per tier), `*INK-SLASH-LEN*`, `*INK-SLASH-SPEED*`, `*INK-SLASH-CONE*`, `*INK-SLASH-LIFE*`.
- Presentation only. A fixed pool, 0 allocations, cosmetic randomness only.

### 7.1 As built (2026-12-14, DEVLOG §895)

- **Removed**:
  - the `backing()` call in `st_hit_ink` (cut, heavy, counter, reiatsu), `st_guard_break`, `st_guard_crush` and `st_konpaku`;
  - `vfx_hit`'s three heavy `PAL_DUST` puffs;
  - the knockdown landing's 4 puffs.
    - `:land` is only a launched fighter hitting the floor (`fighter/states.rs` `air_step`), so the brief's "landing dust is
      movement" did not hold.
    - The ring, the floor mark and the chips stay (`vfx_shockwave(…, puffs: false)`).
  - The dropped puffs' cosmetic draws are still taken, so the stream and every other stamp stay as recorded.
- **Kept**:
  - `backing()` and `*INK-BACKING*`, for Kenpachi's ink waves (`draw/ken.rs`, `fx/hazard.rs` tategoto), which are not hits.
  - Step dust; the heavy hit's blood droplets; the breaker's blood blobs; fire; rock chips; the guard hexagon; the clash star.
  - **Kenpachi's ground-cut dust** (`fx/hazard.rs` `vfx_line_cut`), the grey row along his Buttagiru crack.
    - It is the move's own crack, drawn on a whiff too, so it stays until the user rules.
  - **Cinematic hits** keep their own dust (`cine/hisagi.rs`, `cine/ken.rs` shockwaves and `ke_z_dust`) and throw no slash marks
    (`vfx_slash` runs only outside a cinematic). The Kikon rush's 5 dust puffs (`vfx_kikon_rush`), a dash, stay too. Both wait
    for the user's playtest.
- **Slash marks** (`fx/stamps.rs` `vfx_slash`, `st_slash`, `slash_mark`; spawned in `fx/feedback.rs` `show_hit`):
  - Each hit takes one stamp (kind 31) in the fixed 48-slot pool.
    - It takes only a free slot and is the first stamp evicted.
    - Its seed comes from its place and the fx clock, so the other stamps keep their slots and seeds.
  - Origin: the victim's axis at the hit's height. Direction: `hit_dir`.
  - Each mark's pitch is floored so its head, at its farthest, stays 0.05 m above the ground (`slash_pitch_floor`, after the
    final review: at chest height about 1 mark in 4 of a breaker had ended under the floor).
  - Each mark is a `fx_crescent` comet:
    - paper core in an ink rim (`INK_CORE`; `INK_BLOOD` on every third mark of a counter);
    - T9 profile;
    - T5 dry brush as it fades, 0.98·(1 − t²);
    - faded near the camera.
  - Tiers: `cut` light; `counter` / `breaker` big; everything else heavy, fire included.
  - No marks on a guarded hit, on a guard break (not a Hit event), or on the hit that starts a cinematic.
- **Knobs** (tuning.json; the float checksum 96910dd0e0682d4b → 33495d3f146d8d25):

  | Key | Value | Meaning |
  |---|---|---|
  | `*INK-SLASH-N*` | [2,3, 4,5, 6,8] | count [lo hi] for light, heavy, big |
  | `*INK-SLASH-LEN*` | [0.5, 0.8, 1.2, 0.14] | length (m) per tier; half-width × length |
  | `*INK-SLASH-SPEED*` | [4.0, 5.0, 7.0] | launch speed (m/s) per tier, easing to 0 |
  | `*INK-SLASH-CONE*` | [70.0, 0.3] | full cone (deg); start radius from the axis (m) |
  | `*INK-SLASH-LIFE*` | [0.35, 0.45, 0.6] | seconds per tier |

- **Test**: `fx::stamps::slash_tests::marks_leave_the_victims_back_and_dry` (the tail, the head, the dry, the tiers, the pitch floor).
- **Final review** (Fable, 2026-12-14): 0 Critical, 2 Important (the floor: fixed; the cinematic hits: left to the user, above), 6 Minor (`.superpowers` scratch, not committed).
- **Gates**: host tests 603 / 0 / 8; clippy 0 / 0 / 0; check-data PASS; cvc 88 equal; alloc test 10; draw 2 OK + 137 RETIRED, nothing new, allocs 0 in all 139; page-smoke 18/18; key stills 137 byte-identical over `--twice`, exit 0.
- **Retired**: cvc-ik w3-0 re-pinned 0.1409 → 0.1195 (`PARITY_RETIRED.md`, §886 + §894). No draw row moved.
- **Playtest**: v19 (v17 still had the knockdown puffs; v18 the marks under the floor).

## 8. Lighter swings, the heavy stroke kept for strong attacks (2026-12-17)

The user (2026-12-17): 「目前斬擊特效太過厚重又遮蔽視線，請在部份攻擊保持現在的厚重感，其他幫我調整的清爽一點」 (the slash effects are
too heavy and block the view; keep today's heaviness on some attacks, make the others cleaner).

**Where the weight was.** Three effects draw on a connecting swing, and the biggest two do not depend on the move's role:
- the blade smear (`vfx_smear`): a T9 comet 0.33 x the blade's length in half-width over the last 5 trail samples, plus the wash
  band behind it (`*INK-TRAIL-SMEAR*`[1] = 1.6 x as wide), drying over about 3 drawings once the trail runs out;
- the HF9 brush: the same comet at `*HF-BRUSH-WIDTH*` 1.6 x that width with its own 1.6 x wash band, held through the hitstop.
  It fires on every "heavy"-look hit, which is every kind but `quick`, `bind` and `fire`, so every NS link (kind `flash`) took it;
- the slash marks (§7): the "heavy" tier (4-5 marks of 0.8 m) on those same hits. They fly out behind the victim, so they hide
  less than the two strokes.

**The split** (read from the data the look already has: the move's class in its kit, `kits.json` `cls`, and its `ns-next`):

| Tier | Moves |
|---|---|
| HEAVY (today's look) | the SA, each AS segment, an NS route's last segment (no `ns-next`), a kind `sp` special, a Breaker, a Kikon, any swing while a cinematic runs; a counter or Breaker hit's brush |
| LIGHT | the NA, an NS link (a segment with an `ns-next`), and any other swing (stance follow-ups, `sig`) |

`fx::vfx::swing_light` decides it (pure; `swing_tier_tests` walks every playable kit's data). The smear latches its tier at the
swing's last trail sample (`Model.swing_light`), so a stroke drying after its move ended keeps it; the brush takes its tier when
the hit pends it (`Brush`[12]).

**LIGHT** (`*INK-SWING-LIGHT*`, new): the smear and the brush
- [0] 0.58 x as wide. The brush of a LIGHT swing is its light smear held through the hitstop: 0.58 x the smear's width in place of
  `*HF-BRUSH-WIDTH*` 1.6 x it (0.58 x 1.6 = 0.93 x still hid the victim in the first close-ups, so it is 36 % of today's brush);
- [1] 0.7 x the life (the smear's dry step / 0.7, the brush's fade x 0.7);
- [2] 0.75 x the presence (the shader's load: a paler ladder, more dry brush showing the paper core, a thinner silhouette; 0.85 in
  the first close-ups read barely paler);
- [3] the smear spans 4 trail samples instead of 5 (a shorter arc and tail);
- no wash band.

A heavy-look hit of a LIGHT swing also throws the light tier of slash marks (2-3 short marks). Fire smears (Yamamoto's looks
0, 3-5) take the width, span and presence; they have no wash and no dry step. Ichigo's charged-blade smears (`draw/ichigo.rs`)
stay HEAVY (`vfx_smear` is the heavy tier).

## 9. Kit-coloured ink for the chains and lightning (2026-12-17)

The user (2026-12-17): 「我發現一護的血鎖、檜佐木的鎖鏈跟電擊特效都被厚重的墨黑包覆而看不出原色，請依據每個角色的專屬印象色調整對應的墨彩主題」
(Ichigo's blood chains, Hisagi's chains and his electric effects are wrapped in heavy black ink and their colour does not read; give
each its kit's own colour). After the first cut the user narrowed it: 「檜佐木的鎖鏈還是維持黑色」 (Hisagi's chains stay black).

As built (branch ink-hue, then ink2 a8a6fa65):
- **Ichigo's blood chain** (`draw/ichigo.rs` `vfx_ic_chain`): the links INK_CORE → INK_BLOOD (blood-red ink, deep crimson rim), the
  core strand INK_BLOOD → PAL_BLOOD (red with a pale hot centre). It reads red first, ink second.
- **Hisagi's lightning**: IPAL row 13 (JADE) retuned to a white-hot core, bright jade body and a thin jade-dark rim (it was a near-black
  2 px rim); the HODEN flash disc and its flecks INK_JADE.
- **Hisagi's chains: unchanged** (black kite for P1, P2's white-edged shard, DUEL_HISAGI §22.10 stands). The jade chain of the first
  cut was reverted on the user's word; `chain.rs`, `bankai.rs` and `cine/hisagi.rs` are main's files.
- Kenpachi's yellow and Yamamoto's fire already read in colour: no change.
- Parity: no draw scene and no key still moves (the 16 draw scenes the jade chain moved are back to their old status); against main,
  4 stills move with the red chain (fx-a hud-7 and ichigo-clones, mobile ichigo-clones and deck-ichigo). The lightning moves none, so
  it has no gate: the playtest checks it.
