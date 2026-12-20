# 人物厚塗 (character "thick paint") and flat stroke particles: reference notes (2026-12-20)

The user (2026-12-20), after two wrong oil prototypes (a post filter, then a uniform stroke texture over every surface): 「你風格完全不對，
先停下來去搜尋人物厚塗風格，在以此搭配上片狀筆觸粒子」. The images are in `.refs/houtu/` (third-party, not committed): the 萌娘百科
「厚涂」 entry's examples (`moe.txt`: Krenz, Ross Tran, Zeen Chin, ASK, the 日韓厚塗 and 厚塗寫實 examples, LoL splash art), Blender
Studio's Brushstroke Tools (`bs.jpg`) and PaintKit's stroke cards (`pk*.png`); contact sheets `houtu-a.png`, `houtu-b.png`,
`detail.png` (crops at native size).

## What the references show (looked at, not read)

1. **Form by planes, not by texture.** Large areas are smooth gradients; where the form turns, the value steps into a new flat plane
   with a hard edge laid by a flat brush. Strokes show only at those turns and at the light / shadow boundary; inside a plane there is
   almost no texture (Krenz, Tracer, Jeanne crops). A uniform stroke pattern over everything (the second prototype) is the opposite.
2. **Colour temperature carries the light.** Warm light, cool and *more saturated* shadow; the terminator (light→shadow) is a band of
   higher saturation, often warmer; reflected light lifts the shadow side with a coloured bounce (Ross Tran, Ahri, Saber).
3. **Lost and found edges, no outline.** Sharp edges where values contrast (the terminator, a cast shadow, the silhouette against
   light), soft within a value family; the silhouette is broken by loose strokes into the background in places.
4. **Few, decisive highlights**: a single bright stroke on hair, metal, the nose ridge; a hard rim light on the edge away from the key.
5. **Stroke shape**: flat brush (a square or chisel tip): a slightly tapered rectangle with a dry, broken end, laid along or across
   the form; palette-knife flakes in the painterly-background cases (Justyna Kopania).

## Flat stroke particles (片狀筆觸粒子)

- Meier 1996 (Disney, "Painterly rendering for animation"): the surface as a set of particles, each drawn as a brush stroke whose
  colour and direction come from the surface's shading at that point; the particles stay attached to the surface (temporal
  coherence).
- Blender Studio's Brushstroke Tools (Project Gold, 2024) and PaintKit: cards scattered over the mesh, oriented along the surface flow,
  textured with a brush alpha, a little offset from the surface; on a character they deform with it.
- Disney Research's fin textures (2015): strokes extending off mesh edges, faded in at grazing angles: the silhouette's broken paint.
- So: **flat cards lying on the surface** (tangent-aligned, not camera-facing), a flat-brush alpha, coloured by the light at their
  spot (light tone, shadow tone or the terminator's saturated tone), denser at the silhouette where they overhang it, and released
  into the air when the part moves fast.
- **The user's rule (2026-12-20, after the cancel)**: 「你的片狀粒子應該要跟身體揮動時的體表顏色一樣」: a flake's colour is the body
  surface's own drawn colour at the spot it leaves, at that moment (its plane: light, half tone or shadow, with the same warm / cool
  shift and saturation as `fs_toon` paints it there), so the swing reads as the body's paint flung off. The third prototype got it
  wrong: it guessed three tones on the CPU from the part's palette colour, which did not match what the surface showed. Doing it right
  means the flakes run the surface's shading (the same function, the same light and the same stroke under the point), e.g. by
  shading the flakes in their own shader with the part's colour and normal passed per vertex, not by a CPU guess.

## Real-time 厚塗 anime rendering (the user: 「還有請調查厚涂风格实时二次元渲染」)

- The Zhihu series 「厚涂风格实时二次元渲染」 (p/547829067 前言, p/548788797 (2) 皮肤) refuses automated reads (HTTP 403); its search
  summaries: 厚塗 is the middle road between PBR (fine) and NPR (anime); its skin starts from a cel shader and adds specular and
  subsurface scattering, then a LUT correction, every part weighted by parameters. The full text needs to be pasted by hand.
- Unity-Chan Toon Shader 2 ships a 厚塗 variant (ToonColor_DoubleShadeWithFeather beside the cel Toon_DoubleShadeWithFeather): base
  colour, 1st and 2nd shade colours with a step and a feather each (the boundaries sharp or blended), ShadingGradeMap for the softer
  illustration look.
- NetEase, GDC 2022 TA Summit, "Finding Harmony in Anime Style and Physically Based Rendering" (Chen Zhou): anime feel inside a physically
  based world (members-only).
- In practice these games also lean on hand-painted textures (brush marks and AO painted into the albedo) and smooth normals; this game
  has neither (primitive bodies, palette colours), so the planes, colour shifts and edges must come from the shader and the flakes.

## Sources

- 萌娘百科「厚涂」: https://zh.moegirl.org.cn/%E5%8E%9A%E6%B6%82
- CLIP STUDIO 厚塗與運筆: https://www.clipstudio.net/painting/archives/161271
- Meier 1996: https://www.cs.princeton.edu/courses/archive/fall00/cs597b/papers/meier96.pdf
- Blender Studio Brushstroke Tools: https://studio.blender.org/tools/addons/brushstroke_tools
- PaintKit: https://superhivemarket.com/products/paintkit
- Fin Textures for Real-Time Painterly Aesthetics: https://la.disneyresearch.com/publication/fin-textures-for-real-time-painterly-aesthetics/
- 厚涂风格实时二次元渲染 (0): https://zhuanlan.zhihu.com/p/547829067 ; (2): https://zhuanlan.zhihu.com/p/548788797
- Unity Toon Shader, shading steps and feather: https://docs.unity3d.com/Packages/com.unity.toonshader@0.9/manual/ShadingStepAndFeather.html
- GDC 2022, Finding Harmony in Anime Style and PBR: https://gdcvault.com/play/1027995/Technical-Artist-Summit-Finding-Harmony
