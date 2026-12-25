# STYLE_MIX: NPR + PBR mixed shading (2026-12-25, prototype)

Status: **mix 2, matte (§3.1), chosen by the user (2026-12-25: 「可以」)** and on by default (branch `npr-pbr`); mixes 1 and 3 and the look button
are out. `?mix=0` = the plain cel look (what the frozen page's stills are compared with).

## 1. The request

The user (2026-12-25): 「之後幫我製作 NPR + PBR 混合的渲染風格」. Agreed order: 2–3 mixes of one same scene side by side, the user chooses, then
it is built out.

## 2. References (images in the git-ignored `.refs/npr-pbr/`)

| What | Source | Grade |
|---|---|---|
| Arknights: Endfield shades each cloth against a named real material (Ardelia's skirt = steel wool) in one PBR + NPR system | the team at the third test's press event (163.com KJTA56FE0511CVBI) | A |
| Girls' Frontline 2: faces lean NPR, clothes lean PBR, the neck and shoulders are where the two have to meet; metal is what pure NPR cannot do; how far the outline goes has no settled answer | the art team's interview (taptap 765417765036099071) | A |
| Read off their pictures: skin a two-tone with a warm edge; hair flat with a broken band of light; black cloth lifted by its sheen; guns fully reflective; cast shadows across the body; thin outlines; the ground fully PBR | the same pages' stills | D (our reading) |

Rules taken from them: the drawn face and the palette stay ours; every surface names a real material; the light, not the colour, tells
materials apart; one set of cast shadows ties the fighters to the ground.

## 3. The three mixes (`mix.wgsl`, `F.mx.x`)

| | 1 cel-led | 2 half and half | 3 light-led |
|---|---|---|---|
| Outline | as today | × 0.65 | none |
| Skin | today's two tones, a thin warm edge | a soft-edged two tone, warm in its shadow | the same, softer, lit by strength |
| Hair | flat, a hard-edged band of light | a band broken along the strands (Kajiya-Kay) | the same |
| Cloth | flat, a hard edge light | a wide ramp, folds and weave, sheen at the edge | falls off as real light does |
| Metal | flat steps of what it mirrors | GGX and a mirrored night sky | the same |
| Ground | as today | paving, grain, damp patches (0.55) | the same at full strength, darker shadow tones |
| Cast shadows | hard | soft | soft |

- **Materials** (`duel-look` `mesh/material.rs`): 0 cloth, 1 skin, 2 hair, 3 metal, 4 leather and lacquer, 5 drawn (eyes, ink,
  markings: palette colours, never glossy), 6 ice, 7 bone and porcelain,
  8 paint (the flakes: lit as before). A body's come from its palette keys, a weapon's from its colours.
  They ride in the vertex colour's red (r + 2 x material, `frame.wgsl` `unpack`): a vertex stays 9 floats.
- **No texture**: folds, weave, strands, brushed steel, paving are noise in the part's own space (they ride the part), faded by the
  metres a pixel covers so nothing shimmers far away.
- **Shadows**: two 1536² maps in one depth texture, about the fighters: the key light's (falls on the fighters) and the moon's (falls on the
  ground, from 34 degrees up: the drawn moon hangs at 9). They replace the ink disc under the feet.
- **Fires light the bodies**: in 2 and 3 the frame's point lights fall on the fighters too.
- Untouched: effects (paint flakes, ink), HUD, the sky, the transparent (alpha < 1) draws, the draw records and the sim.
- Off (`F.mx.x` 0) every pixel takes today's path; the shadow pass does not run.

### 3.1 Mix 2 without the plastic (the user, 2026-12-25: 「你能將 2 的塑膠感去除嗎」)

What read as plastic, on the first version's close-ups: a smooth grey highlight down every black sleeve (a vinyl tube); airbrushed folds
and no weave on the white cloth; a wide orange gradient where the skin turns from the light (a figurine); hair with a blurred gloss.
The rule since: **in mix 2 only steel and ice have a highlight of their own; every other surface is flat tones with a surface on them.**

| | Before | Now (`cloth_matte` and mix 2's branch of `mix_char`) |
|---|---|---|
| Cloth light | a ramp 0.48 wide + GGX 0.6 | three flat tones, edges 0.06 wide |
| Weave | a 4 mm twill, under 1 mm a pixel only | two thread directions, slubs of 2 mm and 6 mm; each fades before it is smaller than a pixel |
| Folds | rounded noise | two faces meeting in a drawn line that fades in and out; none where the cloth lies flat |
| Black cloth | sheen + highlight | the light its threads scatter, + 0.0085 linear in the lit tone |
| Skin | edge 0.09 wide, a warm band 0.10 | edge 0.03, a warm line 0.035 wide; no highlight, no rim |
| Hair | a soft lobe and a wide one | locks lighter and darker, a stepped band of light |
| Steel | even, blue | brushed along the blade, greyer |
| Leather, horn, porcelain | rough noise bumps and a mirrored sky | three flat tones, a 5 % grain, one small hard glint |
| Damp ground roughness | 0.24 | 0.36 |

What a body mirrors of the horizon is capped (`haze`, luminance 0.05): a cinematic's white card sets the fog white, and Zangetsu's black
blade came out silver on it. Checked in mix 2 on 2026-12-25: SELECT, Ichigo's RAKUGA card, ten forms in the viewer.

## 4. Cost

Fine grain, the finer creases and the threads are computed only where a pixel is small enough to show them; the ground's shadow takes four
taps, a body's eight. When the render-scale ladder leaves its top rung (`page.rs` `RenderLadder`, a slow phone), `F.mx.y` = 1 drops the
grain and the soft edges first. In the software renderer the first version of the look cost about 5 % of a frame's time; a real phone: not
measured.

## 5. Open

The user's phone; the see-through draws (alpha < 1: clones) still take the old lit shader; the full gates and the stills' new baseline.
