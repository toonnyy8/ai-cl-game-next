# STYLE_OIL: an oil-painting look for the characters and the effects (2026-12-20)

Status: **cancelled 2026-12-20** (the user: 「算了，調回去吧」, DEVLOG §942). No code was kept; this file and docs/research/oil-houtu/notes.md stay as the record of the three prototypes and the research.

## 1. The request and the decisions

The user (2026-12-20): 「https://x.com/simonxxoo/status/2134247581077426198/video/1 我希望角色渲染跟特效能做出這種油畫風格」.
The reference (Simon Lee, "Painted Island"): 3D scenes re-drawn as Gaussian-splat point clouds whose splats are elongated paint strokes
laid along the form and the flow (Van Gogh's Starry Night, Wheat Field, Seascape), thick impasto ridges, saturated colour; on a scene
change part of the splats stretch into long strokes so the paint seems to re-form. Frames: the scratchpad `oilref/` (not committed:
third-party video).

The user's answers (AskUserQuestion, 2026-12-20):

| Question | Answer | Consequence |
|---|---|---|
| Oil vs today's ink wash? | 「設定裡可切換，預設油畫（建議）」 | A STYLE setting (OIL / INK), OIL by default. Both share the frame; the ink wash stays whole (STYLE_INKWASH) behind INK, the phone's fallback. Rejected: replace the ink wash; oil only for characters and effects over an ink stage. |
| Colour? | 「角色照原作上色，油畫筆觸（建議）」 | The characters keep their canon palette (they are already coloured: bodies.json), painted in strokes; the stage's night palette leans to the reference's deep blue. Rejected: the full Van Gogh grade; low saturation. |
| Technique? | 「1 + 隨著角色表面的移動速度越快會呈現越明顯的的筆觸粒子（在設定可開關）」 | (1) a full-screen oil filter (strokes along the image's structure) and the effects drawn as elongated paint strokes; plus (2) stroke particles on the characters' surfaces whose visibility grows with the surface's speed, behind a STROKES setting (ON / OFF). Rejected as the main road: splatting every surface (the heaviest); the filter alone. |

### 1.1 The correction (2026-12-20)

The user, on the first prototype (a full-screen post filter, `RP_COMP_OIL`): 「你該做的是改變著色器的風格並增加粒子特效來模仿厚重的油畫，不是加一個後著色器直接改畫面ㄟ」.
The post filter is removed. The oil look is made where the things are drawn: the surface shader paints each part in strokes that ride
it, and paint-stroke particles give the thick paint. §3.1 below is superseded by §3.4.

## 2. Rules

- **Presentation only** but for the two settings rows (`tuning.json` `*SETTINGS*`, `duel-sim` `state::SETTINGS_N`): the CPU-match check
  (`cvc --check`, 88 / 193 / 224) proves the shared state change moves nothing.
- **No art files**: the brush, bristle and canvas textures are computed in WGSL / `duel-look`.
- **0 heap allocations per frame**; the phone's frame budget: the filter may run at half resolution there.
- **The main session writes this code itself** (AGENTS.md, DEVLOG §930).
- **Prototype first** (DEVLOG §921): a web-dev build on the playtest Artifact for the user's word before the full gates.

## 3. Design

**3.1 The oil filter** (`RP_COMP_OIL`, `oil.frag.wgsl`, a sibling of `fs_comp` taking the same scene / bloom textures): per pixel
- the structure tensor from the scene's luma (Sobel) gives the stroke direction (along the edges, across the gradient) and its
  anisotropy;
- an anisotropic Kuwahara-style smoothing along that direction (sectors on a rotated ellipse, the lowest-variance mean) turns the cel
  shading into flat paint patches;
- a stroke field: noise stretched along the direction (bristle streaks), read as a height; its gradient lit from the upper left gives
  the impasto ridges and their shadow;
- a canvas weave under it, and a small saturation lift.
Bloom, vignette, desaturation, the split and the impact frame's two-tone (`RP_COMP_FX`) stay as they are.

**3.2 Speed strokes** (STROKES ON): `duel-look` keeps each fighter's joint positions a frame back; a bone moving faster than a floor
emits paint-stroke particles on its surface (a fixed pool), oriented along its velocity, coloured from the body part, more and longer
as the speed grows, fading in ~0.2 s. Drawn as fx quads with the oil stroke flag.

**3.3 The effects as strokes**: an oil flag in `fs_fx_toon` (beside the ink flag +256): ribbons and blots become bristle strokes with
an impasto ridge and a loaded head; the families map as the ink wash's did (STYLE_INKWASH §3).

**3.4 As built (the prototype after the correction)**
- `fs_toon` (toon.frag.wgsl), when Draw.toon.w = 1 (`duel-look` `fill_oil`: every stage and character toon draw with STYLE OIL; the
  lane is spare in modes 1 and 2): triplanar strokes in the part's own space (`ToonV.lpos` / `lnrm`: a character's mesh space scaled
  to metres, so the strokes move with the part; the stage's world space). Three crossed layers of brick-bonded strokes (rows that curve
  with a smooth flow, each stroke turned a little), the uppermost covering stroke gives the tone; a ridge across, bristle grooves, a
  loaded head and a narrowing tail; the light / shadow band breaks along the strokes; each stroke lighter or darker, warmer or cooler;
  the relief lit from the upper left by the screen slope of the paint height; dark paint gets a cool sheen on its ridges; far strokes
  fade to their mean (`fwidth`) so they do not shimmer. Strokes 0.04 × 0.15 m on characters, 0.11 × 0.7 m on the stage.
- `draw::oilfx` (per fighter, in `Model.oil`): 5 strokes held on each bone a little outside its surface, in the joint's palette colour
  (linearised: the fx batch blends in linear light); with SPEED STROKES on they stretch back along the bone's motion past 1.5 m/s and
  the bone sheds strokes past 4 m/s that stay where laid and fade in 0.3 s (96 per fighter). Drawn as the fx alpha batch's paint
  strokes (`fs_fx_alpha` `paint`, alpha + 4): a hard, bristle-broken edge, a rounded head, a dry tail, a ridge and its catch light.
  The randomness is a hash of the bone, the stroke and the clock (never the cosmetic stream).
- The draw key keeps the INK look (to do at the finalize step: `duel-tools draw` sets STYLE INK).

## 4. Order

1. The STYLE setting and the oil filter (3.1): the prototype on the playtest Artifact, stills for the user.
2. Speed strokes (3.2) and the STROKES setting.
3. The effects (3.3), family by family.

## 5. PAINT FLAKES (reopened 2026-12-20, particles only)

The user (2026-12-20): 「重開原型，只加粒子」, with 「你的片狀粒子應該要跟身體揮動時的體表顏色一樣」 and 「讓下一個動作變化越劇烈，就主動向尖端與行動的
反方向飛散出越多顏料片」. The look stays the ink wash; only the flakes are added, behind a setting.

- **Setting**: PAINT FLAKES (ON / OFF, ON by default): `tuning.json` `*SETTINGS*` row `flakes`, `state::SETTINGS_N` 11 → 12, pwa.js's
  storage name `soulduel.flakes`.
- **The colour is the body's own**: `mesh::BodyIds::samples` holds 24 points per joint on its solid surface (triangle centroids of the
  part and its untagged solid extras, in the joint's frame: position, normal, sRGB colour). A flake is the mesh `*PAINT-FLAKE*` (id 875,
  `tables.json` `mesh_ids`: a flat flat-brush mark, square start, broken dry end, every normal +Y, white, both windings) drawn with
  `draw_mesh` through the body's toon pipeline: its Y axis is the sample's world normal, its tint the sample's colour (× the body's
  own tint), its toon lanes the body's (feet height): so it is shaded as the surface point it left.
- **When and where** (`draw::flakes`, per fighter in `Model.flakes`): each part's tip (its sample farthest from the joint) is tracked;
  its acceleration (the change of its motion: the snap out of a coil, a dead stop) above 30 m/s² sets the rate (0.35 flakes a second
  per m/s² above it). Flakes leave from the part's far half, flung toward the tip and against the motion (0.7 tip + 0.9 back + 0.25
  normal), 0.8 + 0.025 a m/s (≤ 4.5), drag 6 /s, gravity 3 m/s², 0.3–0.45 s, shrinking over the last 40 %; length 4.5–15 cm growing
  with the acceleration, width 2.4–4 cm. 128 per fighter; the randomness is a hash (never the cosmetic stream).
- **Long axis along the flight** (the user, 2026-12-20: 「請讓粒子的長軸與飛行的切線方向平行」): each frame a flake's long axis is its
  velocity's direction (bent by drag and gravity), its face the surface normal made perpendicular to it (the nearest to the surface's,
  so the shading stays the point's).
- **Flight across the motion, an afterimage** (the user, 2026-12-20: 「飛行方向應該要與身體的移動方向垂直，呈現如拖動遺留的殘影才對」):
  a flake now leaves at 0.3 + 0.006 a m/s (≤ 1.4) in the direction of (0.8 tip + 0.5 normal) made perpendicular to the part's motion,
  so the flakes stay where the part passed and drift out across its path; life 0.35–0.55 s, gravity 1 m/s² (the earlier "against the
  motion" fling is gone).
- **Faster lingers longer, and the weapon too** (the user, 2026-12-20: 「速度越快遺留實際越久，然後武器也要遺留殘影」): a flake's life is
  min(1.4, 0.3 + 0.035 v) s (v the part tip's speed when it leaves, ×0.8–1.2). The weapon in the hand is a part of its own (the parts
  are the 21 joints and the weapon, posed at `joints[weapon-r] × weapon_m` as `draw_body` draws it); its samples are its solid
  sections' (`Ids::weapon_samples`, 24 per weapon); its tip is the blade's point. 192 flakes per fighter.
- **Drift away against the swing, no gravity** (the user, 2026-12-20: 「不要讓他受重力影響飄落，讓其朝著的身體揮動軌跡的反方向飄走消失」):
  a flake leaves along the reverse of its part's motion (with a little spread across the path, toward the tip and off the surface),
  no gravity, drag 2.5 /s; its long axis follows that flight, so the flakes line up along the swing's path and drift back off it.
- **A continuous trail** (the user, 2026-12-20: 「增加產出的密度使其變成連續軌跡」): besides the acceleration burst, a part's tip faster
  than 2.5 m/s lays one flake every 4 cm it travels, and the flakes of one frame are spread along the path the point took from the
  last frame (no gaps between frames). 384 flakes per fighter (each a draw record: the phone's cost to watch).
- **A dense weapon trail** (the user, 2026-12-20: 「武器的軌跡怎麼這麼稀疏？」): the samples were spread evenly over triangles, and a
  blade is a few long ones beside a many-triangle hilt and guard, so most flakes left from the hilt. Weapons now get 96 samples, the
  far-half pick retries 8 times, and the weapon lays one flake every 1.5 cm (a blade sweeps an area, not a line). 512 per fighter.
- **Samples by area** (the user, 2026-12-20: 「不能以面積為單位取樣嗎？面積越大取樣數量越高」): `surface_samples` now spreads points by
  area: one per 15 cm² of a part's (or weapon's) surface, 8 to 192 per part, stratified along the cumulative triangle area, each at its
  own place inside its triangle (a low-discrepancy pair), with the triangle's mean normal. The weapon's special 96-sample count is gone
  (a blade gets the samples its area earns); its 1.5 cm spacing and the 8 far-half retries stay.
- **Not when hit, and only the outermost surface** (the user, 2026-12-20: 「受攻擊不要飄散顏料塊」「只有最外層的表面會飄散顏料塊」): a
  fighter in GUARD-HIT, STUN, AIR, DOWN or WAKEUP sheds nothing (the tips' speeds start over after). At start each body is posed at
  rest and a ray goes 15 cm out along every sample's normal; a sample whose ray meets another solid triangle of the body is covered (a
  robe over the shihakusho, a sleeve over the arm) and is dropped (`mesh::outer_only`, an 8 cm grid; weapons are not filtered).

### 5.1 Open (2026-12-20, at the session's context limit)

The prototype is uncommitted in the working tree (`rs/duel-look/src/draw/flakes.rs`, `mesh/mod.rs` samples + `outer_only` + the flake
mesh, `draw/fighter.rs` call, `draw/mod.rs` `flakes_on`, `scene.rs` `Model.flakes`, `tables.json` mesh 875, `tuning.json` row `flakes`,
`state.rs` `SETTINGS_N` 12, `pwa.js`, `tests/control.rs`); the playtest Artifact holds it (version 1797757775-76e6).

1. The user: 「如果打中對手或是發生相消就加速顏料塊消失的速度」. Plan: at a hitstop's onset (`m.time.hitstop > 0` this frame, not the
   last; pass it into `Flakes::draw` with a `was_stop` latch), every live flake of both fighters gets `life = min(life, age + 0.12)`.
   Check that a clash (相消) also starts a hitstop; if not, also trigger on the fighters' `Phase::Clash`.
2. The user: 「檜佐木卍解降下的鎖鏈你忘記加顏料塊了」. The chains are fx shards, not meshes: `draw/hisagi/chain.rs` `vfx_hs_chain`
   (each link a black kite at (px, py, pz) along (ux, uy, uz)), called from `bankai.rs` (`%HS-CURTAIN-DRAW` the eight hanging chains,
   `cubic_chain`, `%HS-BK-STRIKE`, `grip_chain`). Plan: a fx-side flake pool in `FxState` (`fx/mod.rs`) with a per-frame call counter
   and each call's link positions a frame back (`[[f32; 3]; 48]` × ~16 calls); a link moving faster than 2.5 m/s lays a flake every
   4 cm along its path (same rules as `Flakes`: drift against the motion, long axis along the flight, life by speed); colour the
   chain's black; draw the pool once a frame (after the fighters in `draw_frame`) with the flake mesh id kept in `FxState`.
3. Finalize after the user's word: `duel-tools draw` (and the key's checks) with PAINT FLAKES OFF, the 0-allocation tests, clippy, the
   CPU-match check (`SETTINGS_N` is shared sim state), page-smoke, page-log-check (the settings line now has 12 values: retire that
   row with a PARITY_RETIRED line), `docs/bevy/DATA_FORMAT.md` (tables.json mesh 875, the settings row), the manual's settings list,
   then commit / push.
