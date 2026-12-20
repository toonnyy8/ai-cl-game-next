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
