// fx-toon-pal.wgsl — the toon effects' 16 palettes (docs/style/STYLE_STORM_DESIGN.md §3.3), sRGB, as a WGSL
// constant: palette p = PAL[4p .. 4p+3] = core (w = style: 0 energy, 1 matter puff, 2 fire hybrid),
// body, shade, edge (w = edge width in px at 720 lines). No dark ink edge (user review 2, §13 round 6): fire,
// ember, blood and matter have none (w 0), light energy keeps a coloured edge (its own shade tone), and the dark
// shapes (INK, BLACK SMOKE) keep their white value-opposite edge.
// Generated once by hand from the design table; edit here and rebuild (no uniform, no sync point).
var<private> PAL: array<vec4f, 64> = array<vec4f, 64>(
  vec4f(1.0000, 0.8941, 0.5137, 2.0), vec4f(1.0000, 0.3529, 0.1176, 0.0), vec4f(0.7216, 0.1020, 0.0471, 0.0), vec4f(0.1020, 0.0157, 0.0078, 0.0),   // 0 FIRE (core #FFE483: a yellow core, Phase 3; no edge)
  vec4f(1.0000, 0.6902, 0.5412, 2.0), vec4f(0.9098, 0.1882, 0.1020, 0.0), vec4f(0.4157, 0.0392, 0.0235, 0.0), vec4f(0.0392, 0.0157, 0.0157, 0.0),   // 1 EMBER / HELLFIRE (no edge)
  vec4f(1.0000, 1.0000, 1.0000, 0.0), vec4f(1.0000, 0.8471, 0.2275, 0.0), vec4f(0.7843, 0.5412, 0.0392, 0.0), vec4f(0.7843, 0.5412, 0.0392, 1.0),   // 2 REIATSU (edge = the shade gold)
  vec4f(1.0000, 1.0000, 1.0000, 0.0), vec4f(0.0471, 0.0471, 0.0706, 0.0), vec4f(0.1490, 0.1569, 0.2000, 0.0), vec4f(1.0000, 1.0000, 1.0000, 1.2),   // 3 INK
  vec4f(1.0000, 1.0000, 1.0000, 0.0), vec4f(0.7843, 0.8314, 0.8941, 0.0), vec4f(0.4784, 0.5490, 0.6588, 0.0), vec4f(0.4784, 0.5490, 0.6588, 1.0),   // 4 STEEL (edge = the shade steel)
  vec4f(1.0000, 1.0000, 1.0000, 0.0), vec4f(1.0000, 1.0000, 1.0000, 0.0), vec4f(0.7843, 0.8000, 0.8392, 0.0), vec4f(0.7843, 0.8000, 0.8392, 1.2),   // 5 HIT (edge = the pale shade)
  vec4f(0.9490, 0.9490, 0.9333, 1.0), vec4f(0.7686, 0.7843, 0.8157, 0.0), vec4f(0.4784, 0.5020, 0.5647, 0.0), vec4f(0.0627, 0.0627, 0.0941, 0.0),   // 6 SMOKE (no edge)
  vec4f(0.8392, 0.8471, 0.8706, 1.0), vec4f(0.6510, 0.6667, 0.7137, 0.0), vec4f(0.4157, 0.4314, 0.4863, 0.0), vec4f(0.0784, 0.0824, 0.1098, 0.0),   // 7 DUST / ROCK (no edge)
  vec4f(1.0000, 1.0000, 1.0000, 1.0), vec4f(0.8157, 0.8235, 0.8471, 0.0), vec4f(0.5412, 0.5569, 0.6039, 0.0), vec4f(0.1255, 0.1333, 0.1647, 0.0),   // 8 ASH (no edge)
  vec4f(1.0000, 1.0000, 1.0000, 0.0), vec4f(0.9020, 0.9255, 0.9569, 0.0), vec4f(0.6039, 0.6588, 0.7451, 0.0), vec4f(0.6039, 0.6588, 0.7451, 1.2),   // 9 SOUL glass (edge = the shade)
  vec4f(1.0000, 0.9098, 0.9098, 0.0), vec4f(0.8157, 0.0627, 0.1098, 0.0), vec4f(0.4157, 0.0000, 0.0314, 0.0), vec4f(0.0392, 0.0000, 0.0078, 0.0),   // 10 BLOOD (no edge)
  vec4f(0.2275, 0.2431, 0.2980, 1.0), vec4f(0.0627, 0.0627, 0.0941, 0.0), vec4f(0.0314, 0.0314, 0.0471, 0.0), vec4f(0.9098, 0.9098, 0.9255, 1.2),   // 11 BLACK SMOKE / INK SPLASH
  vec4f(1.0000, 1.0000, 1.0000, 0.0), vec4f(0.3804, 0.6392, 1.0000, 0.0), vec4f(0.1216, 0.3137, 0.7216, 0.0), vec4f(0.1216, 0.3137, 0.7216, 1.0),   // 12 BLUE (the duel's BLUE burst; edge = the shade)
  vec4f(0.9176, 0.9569, 0.9333, 0.0), vec4f(0.6118, 0.7686, 0.6745, 0.0), vec4f(0.4314, 0.6039, 0.5020, 0.0), vec4f(0.3059, 0.4314, 0.3608, 1.0),   // 13 JADE (the duel's muted jade: an ink tone, not a spot hue)
  vec4f(1.0000, 0.9647, 0.8627, 0.0), vec4f(0.8471, 0.7529, 0.5020, 0.0), vec4f(0.7216, 0.6039, 0.3529, 0.0), vec4f(0.5490, 0.4549, 0.2510, 1.0),   // 14 GOLD (the duel's muted gold #B89A5A)
  vec4f(0.9804, 0.8588, 0.6471, 2.0), vec4f(0.9451, 0.5137, 0.2863, 0.0), vec4f(0.5569, 0.2784, 0.2157, 0.0), vec4f(0.1647, 0.0627, 0.0314, 0.0)    // 15 FLAME (the duel's orange flame: Yamamoto's Bankai West, manga colour: core #FADBA5, body #F18349, shade #8E4737; no edge)
);
// The INK-WASH palettes (pk +256, docs/style/STYLE_INKWASH.md §3), indexed by the same p 0..15. One entry spans the density ladder
// 焦 -> 淡 (T4): core = the paper-white core (w = its size in d/k, 0 none), body = the dry 淡 value (w = the pooled rim T1, px at
// 720 lines), shade = the wet 焦/濃 value (w = granulation T6), edge = the rim's colour (w = the fibrous bleed T2, in d units).
// The entries an ink shape may use: 2 REIATSU stroke (Kenpachi's spot yellow, ink rim, paper core), 3 INK wash (no core: stains,
// splats, shards), 4 STEEL (a blue-grey ink), 5 INK with a paper core (stamps, strokes), 6 SMOKE a pale wash (a big paper core, a
// 重 ring, an ink rim: the ward, the clash, smoke), 7 DUST wash, 8 ASH / paper wash, 9 SOUL the soul's blue-grey inside ink, 10 BLOOD
// wash, 11 BLACK SMOKE a dense wet ink wash with row 5's paper core, 12 BLUE (the spot blue in an ink rim), 13 JADE (Hisagi's lightning: white-hot core, jade-dark rim) and 14 GOLD
// (his gold in an ink rim); 0, 1 and 15 read 3 (fire stays fire and draws without the flag).
const IK_CORE = vec4f(0.9333, 0.9333, 0.9176, 0.0); const IK_BODY = vec4f(0.4196, 0.4275, 0.4706, 1.6);
const IK_SHADE = vec4f(0.0471, 0.0471, 0.0667, 0.5); const IK_EDGE = vec4f(0.0196, 0.0196, 0.0275, 0.10);
const IC_CORE = vec4f(0.9333, 0.9333, 0.9176, 0.24); const IC_BODY = vec4f(0.2392, 0.2471, 0.2863, 2.0);
const IC_SHADE = vec4f(0.0588, 0.0588, 0.0784, 0.45); const IC_EDGE = vec4f(0.0157, 0.0157, 0.0196, 0.12);
var<private> IPAL: array<vec4f, 64> = array<vec4f, 64>(
  IK_CORE, IK_BODY, IK_SHADE, IK_EDGE,   // 0
  IK_CORE, IK_BODY, IK_SHADE, IK_EDGE,   // 1
  vec4f(0.9725, 0.9608, 0.9020, 0.38), vec4f(1.0000, 0.8471, 0.2275, 2.2), vec4f(0.7843, 0.5412, 0.0392, 0.35), vec4f(0.0275, 0.0275, 0.0392, 0.08),   // 2 REIATSU stroke
  IK_CORE, IK_BODY, IK_SHADE, IK_EDGE,   // 3 INK wash
  vec4f(0.9333, 0.9412, 0.9529, 0.24), vec4f(0.5490, 0.6000, 0.6784, 1.8), vec4f(0.0706, 0.0784, 0.1059, 0.4), vec4f(0.0196, 0.0235, 0.0353, 0.08),   // 4 STEEL: blue-grey ink, paper core (sparks, chains)
  IC_CORE, IC_BODY, IC_SHADE, IC_EDGE,   // 5 INK with a paper core
  vec4f(0.9529, 0.9490, 0.9333, 0.5), vec4f(0.7020, 0.7098, 0.7333, 2.0), vec4f(0.3804, 0.3922, 0.4314, 0.5), vec4f(0.0471, 0.0471, 0.0627, 0.12),   // 6 SMOKE pale wash
  vec4f(0.9333, 0.9333, 0.9176, 0.0), vec4f(0.7451, 0.7529, 0.7765, 1.4), vec4f(0.4392, 0.4471, 0.4863, 0.18), vec4f(0.0588, 0.0588, 0.0784, 0.06),   // 7 DUST wash (ink-aura: a puff dries from 重 grey to 淡, ink rim; light granulation and fibres so it reads as wash, not grime)
  vec4f(0.9333, 0.9333, 0.9176, 0.0), vec4f(0.9020, 0.9020, 0.8824, 1.2), vec4f(0.6784, 0.6863, 0.7176, 0.35), vec4f(0.0784, 0.0784, 0.0980, 0.08),   // 8 ASH / paper wash (ink-aura: ash flakes, and white energy as paper inside a fine ink rim)
  vec4f(0.9412, 0.9529, 0.9725, 0.42), vec4f(0.7216, 0.7804, 0.8627, 1.8), vec4f(0.2941, 0.3725, 0.5020, 0.45), vec4f(0.0549, 0.0706, 0.1137, 0.10),   // 9 SOUL blue-grey
  vec4f(1.0000, 0.9098, 0.9098, 0.0), vec4f(0.8588, 0.3608, 0.3804, 1.6), vec4f(0.7804, 0.0510, 0.1020, 0.4), vec4f(0.3608, 0.0000, 0.0392, 0.10),   // 10 BLOOD wash
  IC_CORE, vec4f(0.2784, 0.2863, 0.3216, 2.0), vec4f(0.0353, 0.0353, 0.0510, 0.4), vec4f(0.0118, 0.0118, 0.0157, 0.14),   // 11 BLACK SMOKE dense ink, paper core (「紙白芯+墨邊」: two values on the dark stage)
  vec4f(0.9333, 0.9412, 0.9529, 0.24), vec4f(0.3804, 0.6392, 1.0000, 2.0), vec4f(0.1216, 0.3137, 0.7216, 0.45), vec4f(0.0157, 0.0235, 0.0784, 0.12),   // 12 BLUE: the burst's spot blue (PAL_BLUE's body / shade) inside an ink rim, paper core
  vec4f(0.9725, 1.0000, 0.9725, 0.46), vec4f(0.6600, 0.9500, 0.8000, 1.0), vec4f(0.2800, 0.6900, 0.5000, 0.2), vec4f(0.0600, 0.2400, 0.1600, 0.06),   // 13 JADE: his lightning, sparks and chain trails: a white-hot core, bright jade, a thin jade-dark rim (not black: the user, 2026-12-17, 「電擊特效…看不出原色」)
  vec4f(0.9725, 0.9569, 0.9020, 0.36), vec4f(0.8471, 0.7529, 0.5020, 2.0), vec4f(0.5490, 0.4235, 0.1882, 0.4), vec4f(0.0275, 0.0235, 0.0157, 0.09),   // 14 GOLD stroke (his muted gold inside an ink rim, warm paper core; lane ink-ih)
  IK_CORE, IK_BODY, IK_SHADE, IK_EDGE    // 15
);
