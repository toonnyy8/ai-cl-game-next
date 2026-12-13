# Ink wash (水墨暈染) for the battle effects: references, real-time techniques, mapping (2026-12-14)

The user (2026-12-14) chose 水墨暈染 for every battle effect: hit stamps, ink splats, floor stains, swing trails and the solid
brush, impact frames, sword waves and beams, and auras. Today these are hard-edged, flat black vector shapes with speed lines, which
read as manga silhouettes and have no wash. These notes collect references and the techniques that would produce the look inside
the current effect pipeline. They do not decide anything.

Read first: `docs/research/hit-feel/notes.md` (墨染无双 = S2 there) and `docs/style/STYLE_STORM_DESIGN.md` §3 (palettes,
primitives, envelope) and §15 (soft flame: the blended fringe pass). Images are in the git-ignored `.refs/inkwash/`. The contact
sheet is `.refs/inkwash/sheet.png`.

## 1. Sources

Grades: A = primary footage, paper or code, read this session. C = secondary (press, wiki, a summary). D = my inference.

| # | Source | What it gives | Grade |
|---|---|---|---|
| S1 | Curtis, Anderson, Seims, Fleischer, Salesin, "Computer-Generated Watercolor", SIGGRAPH 1997 (grail.cs.washington.edu/projects/watercolor/, paper_tiny.pdf) | §2.2 defines drybrush, edge darkening, backruns, granulation, flow patterns and glazing, with Fig. 1 photos of each. §4.3.3: edge darkening is pigment carried to the boundary as the water evaporates. They simulate it by removing more water near the wet-area boundary, with the distance taken from a Gaussian blur of the mask. Glazes are composited with Kubelka-Munk | A |
| S2 | Bousseau, Kaplan, Thollot, Sillion, "Interactive watercolor rendering with temporal coherence and abstraction", NPAR 2006 (artis.inrialpes.fr/Publications/2006/BKTS06/watercolor.pdf) | Eq. 1, the colour-density model `C' = C(1 − (1 − C)(d − 1))`, where d = 1 is the base colour and d = 2 is two layers. Three density layers: turbulent flow (low-frequency Perlin), pigment dispersion (high-frequency Gaussian noise) and paper. Edge darkening uses a 4-tap image gradient. Dry brush thresholds the paper height. Wobble offsets the image by the paper gradient. Fig. 2 shows real edge darkening, density variation and dry brush. It is a screen-space post pipeline | A |
| S3 | Montesdeoca et al., MNPR (github.com/semontesdeoca/MNPR, MIT; shaders `quadEdgeManipulation10.fx`, `quadPigmentApplication10.fx`) and "Edge- and substrate-based effects for watercolor stylization", NPAR 2017 (DOI 10.1145/3092919.3092928) | Edge darkening is `pow(C, 1 + edge)`, with the edge from a blurred DoG pass scaled by a per-object control map. Dry brush is `paperHeight + application < 0`, which shows the paper. Granulation is density `1 + D·a·(1 − h)`. Every effect is driven per vertex or object through control maps (pigment, substrate, edge, abstraction). The paper's own text was not reachable (HAL bot wall); its abstract is graded C | A (code), C (paper) |
| S4 | Chu and Tai, "MoXi: real-time ink dispersion in absorbent paper", SIGGRAPH 2005 (TOG 24(3) 504–511) | Ink bleeding through unsized paper as a lattice-Boltzmann simulation on the GPU. It is the physical reference for 暈 | C (abstract only) |
| S5 | Perlin and Neyret, "Flow Noise", SIGGRAPH 2001 sketch; Neyret's experiments page | Noise with rotating gradients, where large scales advect small ones, gives a liquid, swirling evolution over time. Rotation without advection only "rolls" | C |
| S6 | Inigo Quilez, "Domain warping" (iquilezles.org/articles/warp) | `f(p + fbm(p + fbm(p)))`. Each warp level costs two extra fbm calls per pixel | A |
| S7 | Wikipedia, "Ink wash painting" | Tone comes from ink density (grinding, ink load, pressure inside one stroke). Xuan and washi papers are absorbent and unsized, so every stroke shows and a stroke bleeds | C |
| S8 | 墨染无双 footage (`.refs/hit-feel/musou-noah.mp4`; hit-feel notes S2) | Ink-wash effects on a pale-paper world in a real-time 3D game | A (what the footage shows) |
| S9 | Steam store screenshots (appdetails API) of Realm of Ink (2597080), Ensō: The Ink Spirit (5422700), Inkighter (1337930), Ōkami HD (587620) | Shipped games with ink effects | A (what the images show) |
| S10 | Okami's technique: the Ogre3D wiki (inverted-hull outlines, the author's guess), UE forum threads (paper overlay), Wikipedia (cel shading chosen for the PS2 load) | No primary Clover Studio breakdown exists | C/D |
| S11 | 80.lv on *Thousands Layered Blade: Reforged* (Unity) | Post-process outline shaders that draw a line several times at offsets to soften and thicken it; "simulated brush strokes" in post; black and red only | C |
| S12 | Five Wikimedia Commons scans: Muqi, *Six Persimmons*; Sesshū, *Haboku* landscape; Liang Kai, *Immortal in Splashed Ink*; Hasegawa Tōhaku, *Pine Trees*; Izawa Deiryū, ensō | Real sumi-e traits, listed in §2 | A |

Games named in the brief and checked (D = what the check found):

| Game | Checked how | Ink-wash VFX visible? |
|---|---|---|
| Ōkami | Steam screenshots | Yes (brush puffs, paper, ink shadows). Kept |
| Sekiro | Steam screenshots (5) | Not in the store shots. Its ink 死 / menu art was not found as a free image, so it is not described here |
| Ghost of Tsushima | Steam screenshots (9) | No |
| Black Myth: Wukong | Steam screenshots (6) | No. Its ink-wash chapter animations were not captured (gap) |
| Phantom Blade Zero | Steam (4115450, 9 shots), PS Store text | The store calls the maps ink-wash, but the combat VFX in the shots are realistic, with no wash |
| Sifu | Steam (9 shots) | No |
| Afterimage | Steam (12 shots) | No: a hand-painted colour world with glow VFX |
| Shan Gui (山桂) | Steam (307050) | No: a visual novel with an anime palette |
| Kenshi | Steam description only | No: a sandbox RPG with no ink claim (screenshots not viewed) |
| Shadow Blade / 影之刃 | not found under that name on Steam | Unverified (gap). Phantom Blade Zero is the same studio's (S-GAME) newer title |

Found while searching and kept: Realm of Ink, Ensō: The Ink Spirit, Inkighter (as an anti-reference).

## 2. Images (`.refs/inkwash/`)

| File | What it shows | Technique it illustrates |
|---|---|---|
| `musou-floor-stains-brush-rings-t6.5.jpg` | 墨染无双: red and grey floor pools with ragged, dry-dragged edges. Grey dry-brush arcs circle the hero, with streaks broken along the stroke. Voxel debris | Floor stains as wash pools; a ring as a dry-brush stroke (飛白 along the stroke) |
| `musou-grey-swing-smear-stains-t21.jpg` | A grey translucent swing smear (a wide flat wash band with a darker leading edge), over a floor of mixed grey and red blots. Red splatter dots on the walls | Swing trail as a wash band; a darker leading rim |
| `musou-dark-ground-red-pool-t13.jpg` | The ground turned dark ink with horizontal brush streaks, a pale-red wash pool, and white calligraphy 血墨居合 | An impact or big-move moment: the ground repainted as ink, red wash under the hero |
| `musou-drybrush-ring-red-rings-t25.5.jpg` | Concentric grey dry-brush rings broken into strands, saturated red rings with soft trailing edges, and a red wash smudge | Shockwave rings as dry-brush strokes; one spot red |
| `realm-of-ink-brush-trail.jpg` | A slash trail drawn as one black brush stroke: a heavy, blunt head that tapers and splits into dry bristle strands at the tail, plus a yellow glow on the edge | Swing trail = one stroke with a pressure profile and a 飛白 tail |
| `realm-of-ink-spin-slash-ring.jpg` | A spin-attack ring of white, black and red brush bands with dry breaks. Hit stamps are black ink bursts with white cracks. A red wash disc on the floor | Two-value strokes (white plus ink) that read on a mid-grey world; ink-burst hit stamps; a floor wash |
| `realm-of-ink-crescents-splat.jpg` | Black crescents with red rims and tapered tips, and grey ink-cloud splats where they hit | Crescent waves; ink-cloud hit puffs |
| `enso-ink-spirit-wet-blots.jpg` | Ensō: The Ink Spirit. A big wet ink blot with a darker pooled rim, a lighter granular interior and red flecks. Grey wash blots with soft dark edges. Dry pale stroke trails on washi | Edge darkening, granulation, density variation, splatter flecks |
| `okami-swirl-puffs-paper.jpg` | Ōkami: dust puffs as sepia wash discs outlined by spiral brush lines, black ink-blob shadows with dry edges, washi grain over the whole frame, variable-width black outlines | Puffs as wash plus a brush contour; a paper overlay |
| `inkighter-wash-world-glow-fx.jpg` | Inkighter: a granular ink-wash background with ragged dark contours, but the slash VFX are white and blue additive glow | **Anti-reference**: glow effects on a wash world break the medium |
| `paper-curtis97-fig1-real-watercolor-effects.png` | S1 Fig. 1, real paint: (a) drybrush, (b) edge darkening, (c) a backrun with a branching dark front, (d) granulation, (e) a wet-in-wet feathery flow, (f) glazing | The six traits, side by side |
| `paper-bousseau06-fig2-edge-density-drybrush.png` | S2 Fig. 2, real paint: (a) edge darkening and wobble, (b) low-frequency density variation, (c) dry brush with gaps along the stroke | Edge darkening, turbulence density, dry brush |
| `paper-curtis97-glazing-still-life.jpg` | S1 result: fruit with dark pooled rims, paper-grain granulation, soft shadow glazes | Simulated edge darkening and granulation |
| `paper-curtis97-wet-in-wet-cloudscape.jpg` | S1 result: wet-in-wet clouds with feathery fringes bleeding into the sky | 暈: a feathered, striated bleed edge |
| `sumi-muqi-six-persimmons.jpg` | Six persimmons, from near-black (焦/濃) through mid (重/淡) to an outline-only white (清), with dark calligraphic stems | The ink-tone ladder (墨分五色) |
| `sumi-sesshu-haboku-splashed-ink.jpg` | Splashed ink: wet blots that bled into soft edges, grey washes for mist, a few dry dark accents on top | 潑墨 and 破墨: dark wet-on-wet over lighter wash; soft bleed edges |
| `sumi-liangkai-splashed-ink-immortal.jpg` | A figure in big wet strokes. The robe is a grey wash with soft blooms, one dense black belt stroke, dry streaks at the hem | Density contrast in one figure: wash mass plus one 焦 accent |
| `sumi-tohaku-pine-trees-mist.jpg` | Pines in mist: the near trees are dark and wet, the far ones pale wash fading into the paper | Density as depth (淡 = far, 濃 = near); fading into paper |
| `sumi-enso-izawa-deiryu-dry-brush.jpg` | An ensō ring: a heavy wet start at the lower left, then the stroke thins and dries, with grey wash, a darker rim and 飛白 streaks along the ring | Ring = one stroke: start blot, pressure falloff, dry tail; edge darkening on a wet stroke |
| `sheet.png` | Contact sheet: musou floor stains, Realm of Ink's brush trail, Ensō's wet blots, Curtis Fig. 1 | |

## 3. What reads as ink wash (the traits, from S1, S2, S7, S12)

1. **Density ladder** (墨分五色: 焦 scorched, 濃 dense, 重 heavy, 淡 light, 清 clear). One mass holds several densities. The convention is
   C; the persimmons and the Liang Kai show it.
2. **Wet bleed (暈)**. On unsized paper a wet stroke spreads past its brush shape. The front is soft, feathery and striated along the
   fibres (Curtis Fig. 1e, the cloudscape, Sesshū).
3. **Pooled rim (edge darkening)**. As a stroke dries, pigment collects at its boundary, leaving a dark line of the same ink around a
   lighter interior (Curtis Fig. 1b, Bousseau Fig. 2a, Ensō). It appears as the stroke **dries**, not when it lands.
4. **Dry brush (飛白)**. A nearly dry brush skips the paper's low spots, leaving gaps **parallel to the stroke** (Curtis 1a, Bousseau
   2c, Realm of Ink's tail, the ensō).
5. **Granulation**. A fine grain of pigment settled in the paper's hollows, strongest on wet washes (Curtis 1d, Ensō).
6. **Backrun or bloom (水漬)**. Water flows back into a drying wash and leaves a pale area with a dark, branching front (Curtis 1c).
7. **Stroke anatomy**. A heavy start blot (起筆), a pressure falloff, and a dry, split tail (收筆) (the ensō, Realm of Ink).
8. **Splatter**. Satellite droplets and flicks off the main mass (Ensō, musou).
9. **Glazing**. Overlaps get darker. Ink only subtracts light (Curtis 1f).

## 4. The pipeline these must fit (read 2026-12-14)

- `fs_fx_toon` (`rs/duel-app/assets/shaders/fx-toon.frag.wgsl`) shades every toon effect shape. Each shape already has a
  **silhouette field** `d` with level `k` (presence) and an **along-coordinate** (heat: ribbons run base 1 → tip). It also has
  wobble, a seed, the fx clock (`F.clk.x` steps on twos and threes; `F.clk.z` is continuous for soft flame), and **five `vnoise`
  calls** (n1, n2, n3, grain, holes).
- Output is alpha-to-coverage: an opaque cut plus glass levels g/4 under MSAA 4×, and fully opaque without MSAA. The shader edge
  band is a hard select.
- `RP_FXT_F` / `RP_FXT_FL` (§15, the soft-flame fringe) is a blended pass (alpha, depth test, no write). It already draws a soft band
  inside the silhouette for the flame-class shapes. The flame layer `RP_FXT_L` has its own target.
- `pipes::blend` has no multiply mode. It has alpha, premultiplied-alpha and additive.
- `RP_COMP_FX` is the impact-frame composite (negative, two-tone, manga page, spot-keep). It is full-screen, but only while an impact
  is active.
- Ink is already a material: `PAL_INK` and BLACK SMOKE / charcoal (style 3). `fx/splat.rs` handles splats and a 32-stain pool
  (HF8 / HF10), and `fx/stamps.rs` the stamps.

## 5. Techniques

The cost is per fragment on top of today's `fs_fx_toon`. "Port" says whether the technique works in **shape space** (inside
`fs_fx_toon`, from `d`, `k`, heat and the seed, with no new pass). The papers all work in **screen space**, with neighbour taps on a
render target.

| # | Technique | Produces | Source | Port to shape space | Phone cost | Fits per-vertex vector shapes? |
|---|---|---|---|---|---|---|
| T1 | **Pooled rim as a density rise**: density `dens = 1 + rim·smoothstep(k − w, k, d)`, applied with Bousseau's eq. 1 (or MNPR's `pow(C, dens)`). The rim width `w` is in pixels, as the edge band is today | Edge darkening (trait 3) | S1 §4.3.3 (distance to the boundary), S2 eq. 1, S3 | **Yes**. `d` *is* the analytic distance that S1 approximates with a blur | ~5 ALU, no noise. Free | Yes. Rim strength per shape (a vertex lane or the palette) |
| T2 | **Warped, fibrous bleed edge**: perturb `d` with low-frequency noise (the wash outline) plus one domain-warp level, and add a fibre term. The fibres run **outward, perpendicular to the boundary** (Curtis Fig. 1e, the cloudscape), so the noise is high-frequency along the edge tangent and low-frequency along the normal. For a disc that is `vnoise(vec2(angle·N, radius·m))` with N ≫ m. (T5's strands are the reverse: high-frequency across a ribbon, low along it) | Wet bleed silhouette (trait 2); wobble (S2) | S2 (wobble), S6, S1 Fig. 1e | **Yes**, inside the silhouette. The shape cannot draw past `k`, and `RP_FXT_F` cannot either: it fills only the band `kc..k` *inside* the silhouette and never grows the edge (shader header). Outward bleed is T3. The fringe pass can soften the moving edge, but it is gated by `soft_class`, so ink shapes need their own pk flag. Today's flags are +16 fan, +32·g glass and +128 flame, which leaves +256 free (D) | +2–3 `vnoise` (5 → 8) | Yes. `wobble` already exists. A bleed amount per material can go in the palette's free `body.w` / `shade.w` (0 in all 16 palettes today) |
| T3 | **Bleed over time** (the only outward bleed in shape space): size the quad for the final spread (`k_max` plus the fringe), start the shape at a small `k`, and grow `k` toward about 0.98 with age along `k(t) = k0 + (k1 − k0)·sqrt(t/T)`, a fast spread that then slows as capillary flow does (the Lucas–Washburn √t law, textbook, D here). Animate the warp continuously, like the soft flame's `F.clk.z`, not on twos | 暈 spreading after impact | S5 (advected noise reads as liquid), S1 (wet-area growth), D | **Yes**. The CPU sets `k` per shape in `fx-envelope` (the pk lane), and the shader reads it | 0 ALU. The cost is **overdraw**: the quad is sized for the full spread from the first frame, and its discarded pixels still run the shader. Blended pixels (fringe, T8) also get no early-z | Yes |
| T4 | **Density ladder inside a mass**: `dens` as a function of (load along the stroke, `d/k`, age, low-frequency turbulence noise); the colour from eq. 1 on a mid-ink base, so one palette spans 焦 → 淡 | Trait 1; Bousseau's turbulent-flow layer | S2 §4.1.2, S12 (persimmons) | **Yes**. Reuse n1 as the turbulence | ~0–1 `vnoise` | Yes. The load per vertex is the heat lane |
| T5 | **Dry brush (飛白)**: bristle strands = a 1-D hash of `floor(across·N + seed)` times an along-stretched `vnoise(vec2(across·N, along·2))`. Keep a pixel when it is above `1 − load`, with the load falling toward the tail and with swing speed | Trait 4; a split tail (trait 7) | S2 (threshold of paper height), S3 (`h + application < 0`), Realm of Ink | **Yes**. Ribbons already carry across (`uv.x`) and along (heat) | +1 `vnoise` + 1 hash | Yes. This is the best fit of all |
| T6 | **Granulation**: `dens *= 1 + g·(1 − h)`, with `h` a high-frequency paper height (today's `grain` noise), stronger on light washes | Trait 5 | S1 (adsorption by paper height), S3 (`1 + D·a·(1 − h)`) | **Yes**. Anchor `h` to shape uv + seed: effects live under 1 s, so the screen-space "shower door" problem does not arise | 0 (reuse `grain`) | Yes |
| T7 | **Backrun / bloom**: a second, lower-`k` level set inside the shape, with a radial-noise (scalloped) boundary. The inside of it is lighter; its front gets a T1 rim | Trait 6, for the drying phase of big stains | S1 Fig. 1c, §4.6 (they simulate it; this is a shape-space stand-in, D) | **Yes** | +1 `vnoise` | Yes, for stains and pools only |
| T8 | **Multiply (subtractive) blend for washes**: a new blend code `src·dst` (src factor Dst, dst factor Zero), with no depth write. Overlapping washes darken, as glazes do. It has **no alpha**: fading means lerping the output colour toward white, and the shader's fog mix must also go toward white, not `F.fog`, or a fogged wash becomes a fog-coloured stain. The scene target holds sRGB-encoded values in `Rgba8Unorm`, so the multiply happens in encoded space, not as linear glazing | Trait 9; translucent wash bands (the musou swing smear) | S1 (glazing; Kubelka-Munk is the full model), D | A new pipeline def plus one arm in `pipes::blend`. **No new pass or target** | Blending only. Multiply is **order-independent**, so it needs no sorting | Yes. It cannot lighten, so paper-white needs the alpha pass |
| T9 | **Stroke anatomy as a width profile**: a ribbon's width `w(u)` with a heavy start blot, then thinning, then a split tail (with T5 at the tail) | Trait 7 | ensō, Realm of Ink; `fx-crescent`'s `:comet` profile is the existing hook | Geometry (CPU), already parameterised | 0 | Yes |
| T10 | **Screen-space paper grain or edge pass** (MNPR, Bousseau, S11's offset-line outlines, Kuwahara) | Paper over the whole frame; edges from an image gradient | S2, S3, S11 | **No**. It needs neighbour taps on a target. Cheap only inside `RP_COMP_FX` while an impact frame runs | A full-screen ALU pass. Fine for a 0.1–0.3 s impact, not every frame on a phone | Impact frames only |
| T11 | **MoXi lattice-Boltzmann ink** | Physically correct bleed | S4 | No. It needs persistent simulation state (render targets per stain) and many iterations | High | **Rejected** |
| T12 | **Okami-style outlines plus a paper overlay** | A brush outline on solids, washi grain | S10 (C/D) | Outlines are the characters' job (the ink hull), not the effects' | n/a | Out of scope. Noted for the puffs only: wash disc + brush contour (the Okami image) = T1 + T2 + a T9 spiral ribbon |

Budget: T1 + T2 + T4 + T5 + T6 adds about 3 `vnoise`, taking the shader from 5 to about 8 per fragment. On a phone the limit is fill:
T3's quads are sized for their full spread, and the fringe and T8 pixels are blended. Cap the spread and the fringe in pixels at 720
lines, as `F.clk.w` is today.

Where the parameters live: `FxT` carries uv, heat, seed, wobble, flat pk and fog, with no free lane.
- Per shape, the existing lanes are enough: ink load rides heat (ribbons) or the seed, and spread and age ride `k` through the
  envelope.
- Per material (rim strength, granulation, bleed amount): the palette's `body.w` and `shade.w`, which are 0 in all 16 palettes
  today (`fx-toon-pal.wgsl`; only `core.w` style and `edge.w` edge px are used).
- The ink-wash switch: a pk flag (+256).
- Anything truly per vertex beyond that changes the vertex layout (`FxT`, the 9-float toon vertex and its writers): a real cost.

## 6. Mapping: effect families

Hues for every family: **ink** (V0, #08080C–#14151C, with the wash range spanned by T4), **paper white** (V4, #EEEEEA), and **one
spot**. The default spot is blood red #D0101C. Where §A.2 gives an owner, the spot is the owner's: Yamamoto's fire, Kenpachi's
REIATSU yellow (see §7, decision 2).

Life cycles are written as the existing `fx-envelope` phases (flash, grow, hold, out). "Land" means the flash frame at 焦 density.

| Family (today) | Techniques | Life cycle (envelope) | Hues |
|---|---|---|---|
| **Hit stamps** (`stamps.rs`, cut / heavy / counter / breaker) | T2 + T3 bleed burst, T1 rim, T5 on the spikes, T8 for the outer wash | flash: a 焦 star or blot, opaque, no bleed. grow (2–3 f): spikes fly, the body bleeds outward (√t). hold: the interior drops to 重/淡 while the T1 rim stays. out: fades to 清, with `holes` eating it | ink + paper (white cracks or core, as Realm of Ink's bursts) + red on a counter |
| **Ink splats** (`splat.rs`, HF8) | T9 teardrop with T2 edge, T1 rim on landing | in flight: an opaque 焦 drop with a tapered tail. On landing it hands off to a stain (exists) | ink; every third red on a counter (as today) |
| **Floor stains** (HF10 pool) | T2 + T3 spread, T7 bloom while drying, T1 rim, T6 granulation, T8 multiply onto the floor (the fade lerps to white, not alpha) | land: a small dark blot. grow: spreads √t to its size over about 0.3 s with a warped edge. hold (seconds): dries, the interior lightens, a rim appears, an optional bloom. out (pool overflow, exists): fades to 清 | ink or red wash. Multiply darkens the stone floor without a halo |
| **Swing trails and the solid brush** (`vfx.rs` trails, `fx-crescent`) | T9 profile (start blot, thin, split tail), T5 dry brush toward the tail and the older samples, T8 wash band behind the edge (the musou smear), T1 on the leading edge | flash: the stroke appears whole and wet at the head. hold (the swing): the head stays 焦. out: the body dries back from the tail (T5 load → 0 as it ages), and the wash band fades faster than the edge | ink + paper core (two values, as Realm of Ink, so it reads on mid-grey), the owner's spot on the rim |
| **Impact frames** (`RP_COMP_FX`) | T10: paper grain plus the two-tone mapped to ink/paper; an ink-splash card (`ui-ink-splash`, existing) with T1 + T2 | flash: two-tone ink/paper with grain (1–2 f). hold: the splash card. out: back to the scene | ink, paper, red (manga-page mode keeps the spot) |
| **Sword waves and beams** (Getsuga, fire waves, Hisagi's) | T9 crescent with a T5 dry trailing edge, T2 bleed on the front, T1 rim; a T8 wash wake | grow: the crescent forms from a blot. hold (travel): the front stays 焦, and the wake behind bleeds and lightens. out: breaks into dry strands (T5 load → 0) | ink + paper + the owner's spot |
| **Auras** (tongues, flame class, §15) | T2 + T3 continuous flow (already continuous via `F.clk.z`), T4 density turbulence, T1 rim only on the drying wisps; on the fringe pass | continuous: wisps rise as wet strokes, bleed at the edges and lighten as they rise (淡 at the top), then fade into paper | owner's spot body + ink rim (fire stays fire, see §7) |
| **Puffs and dust** (matter, style 1) | Okami-style: a T4 wash disc + T1 rim + a T9 spiral contour stroke | grow / hold / out as today, with `holes` | ink wash (淡) or paper |

Rates: spread, drying and bleed are continuous, like the soft flame's flow, because a slow liquid stepped on twos reads as jitter (D).
Shape reseeds keep the material rates (twos and threes), and positions that gameplay depends on stay unstepped (§3.5).

## 7. Open decisions (each changes the mapping)

1. **The pooled rim against user review 2.** STYLE_STORM §3.3 removed every dark ink *outline* from toon effects. T1 is not a line of
   another value: it is the same ink, denser at the boundary, and it shows on wash bodies only (on a 焦 body it is invisible). Does the
   new 水墨暈染 request supersede review 2 for ink bodies, or must the rim stay a density step under some cap?
2. **"One spot red" against two standing rulings.** §A.2 keeps Kenpachi's REIATSU yellow in every form, and fire is Yamamoto's
   identity. The mapping above uses "ink + paper + the owner's single spot", with blood red as the default. Is that right, or should
   ink wash override the owners' colours?
3. **There is no paper behind the effects.** Every reference paints ink on light paper (musou's world is pale), but the stage sits at
   V1–V2 (luma about 40–125). There dark ink nearly vanishes on the V1 sky and reads only on the V2 floor. Options:
   (a) two-value strokes: a paper-white core or dry streaks plus an ink rim (Realm of Ink reads on mid-grey this way; it is the
   existing value-opposite rule);
   (b) a paper-white wet backing around each ink mass: a second, larger pale shape drawn first on an alpha pass (a damp-paper bloom;
   the fringe pass alone cannot draw past a silhouette);
   (c) white ink (胡粉) variants on the sky.
   The table assumes (a), plus (b) for stamps and waves. Floor stains need neither, because multiply works on the floor.

## 8. Gaps

- No frames of Ōkami's brush VFX in motion, Sekiro's ink menus, or Wukong's ink-wash chapter animations (no free images found; not
  described from memory).
- Montesdeoca 2017's paper text and MoXi's full text were not reachable. Both are cited from MNPR code and abstracts.
- Shadow Blade / 影之刃 was not found on Steam under that name.
- No cost was measured. The `vnoise` counts are from reading the shader, and the phone cost (fill from full-spread quads, the fringe and washes) needs the
  first prototype on a phone.
