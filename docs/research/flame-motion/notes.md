# How smoke and flame rise: paths, formulas, light simulation (2026-12-22)

The user, 2026-12-22: 「現在的焰氣一堆看起來都像觸手一樣，請你去調查煙霧、火焰等等粒子/流體的上升路徑應該要怎麼做？他們的軌跡會符合什麼樣的數學
公式？又有什麼輕量又逼真的模擬方式？」, then 「調查完成後，請以效能與逼真程度作為首要考量來決定如何實作新版的焰氣。」 The design it led to:
`docs/style/STYLE_OIL.md` §6.10.

## Why the flakes read as tentacles

Every flake rode one centre line (FX-RIBBON's sway, evaluated at the current clock for all of them), and the flakes past the tip
followed the tip's current direction. A whole column of flakes then swung as one body: a rope, a tentacle. In smoke and fire a parcel
of gas, once it has left the source, is carried by the flow and never by the source's present state; the column has no shape of its
own beyond the flame's base.

## What the physics says (graded)

| Claim | Grade | Source |
|---|---|---|
| A buoyant diffusion flame has three zones. **Continuous flame** at the base: the centre-line speed starts at zero at the burner and grows as z^½, the temperature rise constant. **Intermittent flame**: speed about constant, "clumps of visible flame are seen to rise periodically from the continuous flame zone at a regular frequency of a few Hz" (~3 Hz in his burner). **Plume**: speed falls as z^(−1/3) (temperature as z^(−5/3)), as plume theory predicts. | confirmed (report text) | McCaffrey 1979, NBSIR 79-1910, [PDF](https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nbsir79-1910.pdf) |
| The puffing (flicker) frequency scales as f ∝ D^(−1/2) with a factor of about 1.5 (SI: f ≈ 1.5/√D Hz); a toroidal vortex forms at the base and pinches the flame off into a detached puff. | confirmed (paper text) | Xia & Zhang, "Flickering of buoyant diffusion flames: a vortex dynamics revisit", [arXiv:1803.10400](https://arxiv.org/pdf/1803.10400), citing Cetegen & Ahmed 1993 and Trefethen & Panton 1990 |
| A plume widens at a constant half-angle (6–15°): the radius grows linearly with height (entrainment coefficient ~0.1–0.12). | confirmed (half-angle); the (6/5)αz form and z^(−1/3) from Morton, Taylor & Turner 1956 not read in a primary source | [Wikipedia: Plume (fluid dynamics)](https://en.wikipedia.org/wiki/Plume_(fluid_dynamics)) |

So a particle's height over time: constant acceleration in the continuous flame (V ∝ z^½ ⇒ z ∝ t²), constant speed through the
intermittent flame (z ∝ t), then z^(4/3) ∝ t in the plume (dz/dt ∝ z^(−1/3) ⇒ z ∝ t^¾). Sideways: a cone widening linearly with height,
plus eddies.

## Light simulation methods

| Method | Cost | Fits us? |
|---|---|---|
| Closed-form particle paths: each particle's position a function of its age and its random keys (the rise above, a cone, per-particle wobble) | per flake a few sines and one powf; no state | yes: our flakes are stateless draws (STYLE_OIL §5), so this is the method |
| Puff shedding: particles born in clumps on the puffing beat, each clump drifting its own way | free (a quantised birth time and a hash per puff) | yes: it is what breaks the rope |
| Curl noise (Bridson, Hourihan & Nordenstam 2007, [PDF](https://www.dneg.com/wp-content/uploads/2022/11/2007.pdf)): a divergence-free velocity field from the curl of a noise potential, so particles swirl without bunching | a noise gradient per particle per step; needs integration (state) to be exact | sampled as an offset only (no state); the per-flake wobble does that job at our scale |
| Flow noise (Perlin & Neyret 2001, [notes](https://evasion.inrialpes.fr/~Fabrice.Neyret/flownoise/index.gb.html)): rotating gradients, small scales advected by large | shader texture work | no: we draw flakes, not textures |
| Vortex rings + curl noise for smoke without a solver (Brochu & Bridson 2009, [PDF](https://www.cs.ubc.ca/~rbridson/docs/brochu-sca09-smoke.pdf)) | moderate, stateful | the puffs stand in for the rings |
| Grid fluid solvers (Stam's stable fluids), GPU sims (e.g. [Unity's Ignitement breakdown](https://unity.com/blog/real-time-fluid-simulation-fire-vfx-ignitement-breakdown)) | a grid per effect, state, GPU passes | no: phones, 0 allocations a frame, stateless looks |

## Chosen (performance and realism first)

The closed-form rise with McCaffrey's three zones, puff shedding with a wander per puff, a per-flake wobble, the plume's cone past the tip,
no shared sway; the same flake count as before. STYLE_OIL §6.10 holds the numbers.
