# Ichigo's two Kikon looks: 王虛の閃光＋月牙天衝 (Cero Creciente) and 漆黒の月牙天衝 (the black Getsuga)

Research date 2026-12-25, for the rebuild of SOUL DUEL's Ichigo Kikon cinematics (`DUEL_ICHIGO.md`: the Shikai Kikon "王虚の閃光を込めた月牙天衝",
the KESSA Kikon "漆黒の月牙天衝"). Research only: no design here, no code touched. Companion to `canon-looks.md`, `canon-motion.md`,
`style-refs.md`, and `../tybw-characters/notes/ichigo_tybw.md`; this file only adds to them and corrects them (section 5).

## 0. Method, grades, what was and was not seen

**Access.** `bleach.fandom.com` page views answer HTTP 402 / 403; its MediaWiki API works (`api.php?action=parse&prop=wikitext`,
`list=allimages`, `prop=imageinfo`), as `canon-looks.md` §0 says. Images came from `static.wikia.nocookie.net` with `&path-prefix=en`
(a generic client name; no login). Reviews and Japanese blogs were read through WebFetch; YouTube, X and the games' own video were not
reachable, so **no audio was heard and no game cinematic was watched**; every sound/voice line below is secondhand (grade C) or a gap.

**Pictures**: 43 stills and clips plus 16 contact sheets in `.refs/ichigo-getsuga/` (git-ignored, third-party; never commit), index in its `INDEX.md`. I looked at every file
kept; the animated WebPs (named `.gif` on the wiki) were read as contact sheets in `_sheets/`. **Frame timing differs per file** and I
parsed the `ANMF` durations: `CeroCreciente.gif` 40 ms (25 fps, 25.9 s), `BloodChainsGetsugaTensho411.gif` **50 ms (20 fps, 43.6 s)**,
`GetsugaTensho367A.gif` 40 ms, `GetsugaTensho373A.gif` 50 ms, `GetsugaTensho59.gif` 40 ms, `GetsugaTensho414.gif` mixed 30/40/70 ms (not
timed). All times below are real seconds in that file. The wiki **replaces GIFs**: the revisions used are `CeroCreciente.gif`
cb=20261003220842, `BloodChainsGetsugaTensho411.gif` cb=20261019075346, `…367A` cb=20221104, `…373A` cb=20241010, `…59` cb=20160304.

**Grades.** A = manga page or official anime still / clip I looked at (named). B = official game text or in-engine screenshot. C = secondary
(wiki prose, review, blog, forum). D = my inference. "digital colour" = the wiki's colour panels of the manga (an official colour edition is
unverified; see gap G1).

**Naming (important for the Kikon names).** The anime's official synopsis (ep. 45, Aniplex / oricon / dengeki, all 2026-08) calls the fused
attack 「月牙の力を融合させた『王虚の閃光』」 (C-official): the user's 「王虛閃光＋月牙天衝」 is that wording. **Cero Creciente / 月虚閃** is the name
RoS gave it (wiki, "Conjectural-Named"; the manga never names it). The black one: Byakuya calls it 黒い月牙 (ch. 166 p. 6), Ichigo 黒い月牙天衝
(ch. 212 p. 5) [A via wiki cites]. KESSA's (血鎖の一護) is the **anime-original** version, ep. 45 (TYBW ep. 45 = overall Ep411, 2026-08-22,
Kubo designed and named the form: dengeki / oricon, C-official).

**Episode map (wiki infoboxes, A).** Ep410 "The Perfect Crimson" (TYBW 44, aired 2026-08-15, adapts ch. 676): ends with the half-Hollow
Ichigo and the Cero Creciente (the post-credit scene; animeexplained calls it "2 minutes of pure action" for 17 manga pages, C). Ep411
"LIFE TO DEFEND YOU" (TYBW 45, 2026-08-22, ch. 677 + original): Yhwach shatters the Creciente, a second point-blank Creciente, then the
KESSA form and the black Getsuga. Ep414 (TYBW 48): the true Tensa Zangetsu, **gold** Getsuga.

---

Hex values are my samples (PIL, median-cut and point samples) of the stills and GIF frames unless marked "eyeballed"; the anime grades its scenes hard, so they are screen looks, not albedo.

---

## 1. A. 王虚の閃光＋月牙天衝 (Cero Creciente)

### 1.1 Beat table: the anime scene (`CeroCreciente.gif`, 25 fps, cb=20261003; the whole GIF is Ep410's closing scene)

The wiki's own Ep410 text: "Ichigo stops in midair and begins charging a Getsuga Tenshō, but … Yhwach … sees the energy curving into a
crescent and realizes that it is being fused with a Gran Rey Cero prior to Ichigo glaring at him with completely red eyes and firing the Cero
Creciente directly into Yhwach's left side" [C, Ep410 page].

| t (s) | body and sword | energy | camera | world | sound | grade, source |
|---|---|---|---|---|---|---|
| 0.0–2.3 | Yhwach, grinning, the blue Reishi broadsword at his side, mocking ("useless attack as before") | none | tight on Yhwach's face, held | crimson-violet throne room, purple ground glow | (C) the post-credit scene ends on the Number One remix; no line heard | A GIF; C review |
| 2.5–3.9 | hard cut to black (1 s), then a black / white **manga-style radial burst frame** at 3.9 | none | impact frame | black field | (C) "distinct impact frames" | A GIF; C animeexplained ep. 44 |
| 4.0–4.4 | blade (diagonal) with a **gold-orange flame** streaming off its edge, a pale crescent edge behind it | the Getsuga ignites on the long blade | low, tilted | black | n/a | A GIF |
| 4.5–6.4 | a **long-haired figure** front-on (Yhwach, D: the same pose as 0–2.3 s), black robe, orange-lit chest, a thin **pink-violet wavy outline** | a vertical red-pink light band behind his head with blue sparks at its base (source unclear) | held 2 s, almost still | deep magenta-crimson haze | n/a | A GIF |
| 6.5–8.8 and 11.5–14.5, 18.0–18.2 | **extreme eye close-ups: red iris with a black pupil**, a hard dark brow line; orange-lit skin at 6.5–8.8, violet-lit at 11.5–14.5, a glowing red-white eye at 18.0 | none | the eye is held ~2.5 s each time; the repeated cut-aways are the "glare" | colour shifts orange → violet → red with the charge | n/a | A GIF |
| 9.0–9.4 | Ichigo's arm out at the bottom of frame, a **gold ball** on the blade tip (spark flares, lens stars) | gold orb, hot white-yellow centre | wide, far, night sky; a rock ridge on the left edge | black-violet, lit pink at the ridge | n/a | A GIF |
| 9.4–9.8 | flash | orb bursts into a flat red-orange star, a pale violet band across the bottom, then full **cream white-out (9.6)** | cut | white | n/a | A GIF |
| 9.8–10.0 | (small figure below) | a **gold hooked crescent** hanging in the dark, then the same hook in violet | wide, same angle | dark | n/a | A GIF |
| 10.2 | | a **violet square / diamond frame with gold corner marks** around a dark disc (looks like a held freeze) | punch-in | rock-grey torn slabs round it | n/a | A GIF (the "hard stop on the Gran Rey Cero", C) |
| 10.4–11.2 | | the disc is circled by **3–4 hooked blades, gold on the inside edge, violet outside, spinning (pinwheel)**; the ring core stays dark; magenta glitter; turns pink-red by 11.0 | camera pushes in and rotates | grey-white rubble slabs fly past | n/a | A GIF (this is the *charge*, not the projectile) |
| 14.8–16.2 | a small figure with a large blade at the centre (Ichigo, D) | **cyan-blue lightning** (the colour of Yhwach's Reishi broadsword in this scene, D) crackles around a white orb, with pink-red crescent arcs fighting it; a white line cuts through at 16.2 | whip-pan, tilted | crimson | n/a | A GIF |
| 16.4–17.0 | | white-gold orb in a red void, 6 orange sparks, a dashed white line | far, almost still | dark crimson | n/a | A GIF |
| 17.2–17.8 | arm raised with the blade, from below; the cloak | thin white-gold streaks | low angle | red | n/a | A GIF |
| 17.9–18.2 | roaring face, teeth bared, **both eyes white-hot**; a bent plate horn visible | white-gold sliver streaks across the face | close | red | n/a | A GIF |
| 18.6–19.2 | he is hurled toward camera in an outlined **dust cloud**; a **white-gold orb at the horn tip with a thin horizontal gold line (dashed) running through it** | the horn-to-blade-tip aim (matches RoS's text, section 1.4) | wide, held | red-brown dust | n/a | A GIF (enlarged at `_sheets/cero_aim_17.9-19.0.png`); the line is also the blade seen edge-on: D |
| 19.4 | | black field with **white radial speed lines** (a one-frame manga impact) | | | n/a | A GIF |
| 19.6–19.9 | | the **crescent edge**: a hot **pink-magenta rim with a white-hot core** sweeps across frame, glitter around it | very close, the rim fills the frame | | n/a | A GIF |
| 20.1–22.0 | Yhwach hanging on its edge (hair and robe streaming), the blade-wake behind | a huge arc, dark inside (a night-sky disc with violet smoke and magenta sparkles), **thin bright rim, white core behind him**; torn **orange dust sheets** lay over it | slow drift, 2 s | warm orange-brown graded field | n/a | A `Ep410CeroCreciente.png` |
| 22.1–25.5 | cut to Ichigo's face (plain, a black stripe over the left eye, no mask), then he **leaps with the long blade raised high** (22.6–23.5 s, X-strap outfit, red sky), then **lands in a crouch, the blade trailing up and back behind him** (24–25.5 s) | a **red glowing dust dome with a red edge-on ring (the hanging crescent) and a small cyan-white blade shape beside it** in the dark: the first Creciente's aftermath (the cyan blade is Yhwach's Reishi sword; enlarged in `_sheets/cero_landing_22.6-25.0.png`) | wide, low, static | black field, crimson dome | n/a | A GIF; D that it is Ep410's tail |

Rough duration: first orb (9.0 s) to the hit (19.6 s) ≈ 10.5 s; the arc itself is on screen only ≈ 2.5 s (19.6–22 s). The body motion is almost nothing (a held pose with
cut-aways); **the staging is carried by the eye cut-aways and the colour changes**.

### 1.2 Beat table: the manga (ch. 676 p. 14–17, ch. 677 p. 1–3) and RoS

| t | body and sword | energy | camera | world | sound | grade, source |
|---|---|---|---|---|---|---|
| before | Yhwach slashes him away; Ichigo flies back, blood spattered (the blood is the catalyst: 「血の触媒で放つ」; the spray is wrapped into the reiatsu as it is released: hatena review) | | | | | C hatena review; wiki "his blood as a catalyst" |
| charge (p. 14–15) | Ichigo stops midair, the **long (white) blade raised as "a substitute second horn"**, the horn aimed at its tip; an ordinary Getsuga starts; Yhwach sees it "curving into a crescent" | gold Getsuga **bends and fuses** with a violet Gran Rey Cero | double-page spreads (the blog: the chapter's many double spreads) | | no name shouted in any source I read; one blog says Ichigo "calls out his Gran Rey Cero" (shannaro); another has Yhwach recognise it (nekokick). Conflict, C | A wiki; C blogs |
| release (p. 16, `676Ichigo_fuses.png`) | | a white-hot burst, **lilac crescent arms** (one big arc with a smaller inner sub-arc), cyan sfx shards, red-brown radial lines | | | | A |
| hit (p. 17, `676Yhwach_is_slashed.png`) | Yhwach in black silhouette, mouth open, blood flecks | the crescent is **white core, violet-lilac outer glow, thin black ink outline**; Yhwach's side is cut / opened (wiki "cuts deep"; one blog "left half blown away") | the arc crosses the page edge to edge | pink-peach sky | | A |
| aftermath (ch. 677 p. 1) | Yhwach calls it proof that Ichigo must be taken seriously; **crushes the crescent with his bare hand** | the crescent stays hanging as an **edge-on ring**, white core, lilac rim, black outline (`677Cero_Creciente.png`) | low angle | pale blue sky, Yhwach's red-orange blast streaks | | A; C wiki |
| RoS Kikon "Cero Creciente" (Sublimation state, B, wiki "Other Media") | **raises the larger blade, roars, aims the horn at the blade tip** | the crescent wave "magnify[ies] exponentially as it shifts from **gold to violet**" and is released | | | | B (text); `RoS_Ichigo_Cero_Creciente.png` (a pink-white ring seen from below over a magenta-orange smoke field, Ichigo reaching up with the blade) |
| RoS Kikon "Gran Rey Cero" | charges and fires a large violet Gran Rey Cero from the horn tip | | | | | B text; `RoS_Ichigo_(TYBW)_Gran_Rey_Cero.png` (magenta flood with a white-hot core, the horn drawn as a long **bent flat plate** with an inner groove, black stripes down the left eye, white eyes) |
| anime Ep411 aftermath | Ichigo thrown back "in Half-Hollowfication", Yhwach smashes it **with the Reishi broadsword** (anime change; manga: bare hand) | the crescent **shatters into large torn flakes: red-pink with white-pink cores, glitter** (`Ep411YhwachDestroysCreciente.png`) | | black void, crimson | | A still; C wiki trivia |
| anime Ep411 second Creciente | Ichigo above Yhwach, point-blank; a white X of crossing blades-of-light around a disc, pink-white flood (`Ep411CrecienteBeamCollide.png`) against Yhwach's beam | | | | | A still, C wiki |

His pose after (anime): the body in a dust cloud at the release (18.6–19.2 s), then **the leap with the blade raised (22.6–23.5 s) and the crouched
landing, blade trailing up behind, beside the red-lit hanging ring (24–25.5 s)** (the cyan blade in the dome says this is the first Creciente's tail).

### 1.3 Shape and colour table, by era

| Era | Shape | Edge | Core / rim / sparks / light | Hex (samples) | Grade |
|---|---|---|---|---|---|
| Manga 2016 (b/w treatment, my read of the panels' tone structure) | **one big crescent, nearly a ring, seen edge-on at its end**; a smaller inner arc beside the main one in the fuse panel; a thin black ink outline | smooth inside, a few ink flecks and blood slivers outside; no flame | **white core, mid-tone (screentone) rim, black outline**, black Yhwach silhouette against it | digital colour: core `#FFFFFF`; rim lilac `#B38FB5`–`#975282` (677), `#CDBDD9`–`#AB799E` (676); outline `#05030D` | A (colour edition unverified: G1) |
| Manga digital colour | same | same | sky pale blue (677) or pink-peach (676); cyan sfx shards `#4FE5F7`; red-brown radial lines `#C07467` | | A |
| Anime 2026 (Ep410–411) charge | gold hook crescents **inside** violet blades round a dark disc; violet square with gold corners | clean cel edge, hooked tips | gold inner edge (`#F9BB9C` sampled lit part; the repo's `#FFC23A` is the saturated read), violet `#BA2BB6` / `#B516BD` / `#A41071`, dark disc `#330D18` | | A (GIF 10.2–11.2 s) |
| Anime 2026 projectile | **huge arc, thin bright rim, white-hot core on the inner side, dark inside** | the rim is a clean cel line; the inside has black smoke blobs; glitter specks | rim hot magenta `#F1346F` (outer `#B7294F` / `#D04F69`), core `#F1CDCA`–`#FAF4F1`, field warm orange-brown dust `#A94230` / `#6F2D1C`, shadow `#1E0D0C`, sparks (eyeballed) `#FF5FA0` | | A (`Ep410CeroCreciente.png`, samples) |
| Anime 2026 aftermath | torn flakes | jagged | red-pink flakes (eyeballed `#F2574F`) with pale cores (`#FFE0E0`) on black | | A (`Ep411YhwachDestroysCreciente.png`) |
| RoS 2025 | a bright ring / disc, layered thin rings (a vinyl-record look), smoky wake | soft glow | white-pink `#E19FCE` core, magenta `#DC53A8`, red `#D23052`; Gran Rey Cero flood `#A1158D` / `#C74EB7` with white `#D0D3CE` core | | B |
| Brave Souls | "Getsuga Tenshō – Gran Rey Cero (月牙天衝と王虚の閃光の融合)", "a purple energy blast" | | purple | | B text (wiki) |
| Ep44's stated palette | "Purple combining red (Hollow) and blue (Quincy) sides, with a yellow core for the Soul Reaper side" | | | | C animeexplained |

**What it leaves behind**: in the manga a ring hanging in the air until Yhwach crushes it; in the anime a held arc, then crimson flakes; no
ground scar is drawn in any source I saw.

### 1.4 World's reaction (A unless noted)
- **Colour grade**: the throne room runs crimson-magenta; the cut to the charge goes violet, then white-out (9.6 s, and 18.5 s), then the hit
  scene is warm orange-brown with a magenta rim. Light-to-dark: black cut (2.5–3.9 s), radial manga frames (3.9 s, 19.4 s).
- **Debris**: slabs of the torn palace wall fly in the charge (10.2–11.2 s); orange dust sheets lie over the hit arc (20–22 s); violet smoke
  and magenta glitter inside the arc.
- No screen inversion in this scene (that belongs to B). Wind: the cloak and hair stream hard in the dust-cloud shot.
- A counter-colour: **cyan-blue lightning** fights the charge (14.8–16.2 s): a colour war, magenta vs blue (what the blue is: D, section 3 #6).

### 1.5 Sound and calls (C / gap)
Ep44's scene ends "with a hard stop on the Gran Rey Cero" in the Number One remix (animeexplained, C): the music is cut to silence on the
cero. No exact voice line is documented anywhere I could read: gap G3. The manga has no sound words I could verify.

### 1.6 What fans and critics single out
- "BEST POST-CREDITS SCENE CUT", "one of anime's most iconic post-credit scenes", "a hard stop on the Gran Rey Cero was perfection",
  "sweep akin to a crescent sword swing" (the zoom) (animeexplained, C).
- The fusion idea itself ("Getsuga × Gran Rey Cero", "月牙に虚閃を混ぜた斬撃": blogs and The Bleach Asylum, C); the Espada Gran Rey Cero is
  "many times more powerful than a normal Cero, spinning like a razor" (wiki, C), which the anime's pinwheel charge shows.
- Forum remark that the attack is "white rather than black" (Bleach Asylum, C): the black / white contrast with the black Getsuga.

---

## 2. B. 漆黒の月牙天衝 (the black Getsuga)

**Which black?** Four lines, never one: (a) the **old Tensa Zangetsu** (2004–2012 anime, ch. 166 on), pure black body, red outline in the
anime; (b) TYBW 2022 anime black Getsuga, monochrome / inverted frames; (c) **KESSA's** (anime-original Ep411), black body with a
**white-silver luminous outline** and a white-hot interior; (d) the **true Tensa Zangetsu of TYBW (ch. 683, Ep414) is GOLD**, not black.
Row (c) is the game's form; rows (a), (b) are the sources it quotes; row (d) is the contrast to avoid.

### 2.1 Beat table: KESSA's Getsuga (`BloodChainsGetsugaTensho411.gif`, **20 fps**, cb=20261019; the wiki infobox)

The wiki: "gathers the dark Reiatsu around his sword … a Getsuga Tenshō that produces a blinding light and coalesces into the shape of a massive
black crescent moon, visible to all the combatants on the branches of Wahrwelt below. … Ichigo floats between the two points of the
crescent with his eyes glowing red until it fades alongside the light" [C, Ep411 page]; "black and white", "illuminates the surrounding area
for several hundred meters", "the clones are absorbed back" [C, Getsuga / Reiatsu Clones pages].

| t (s) | body and sword | energy | camera | world | sound | grade, source |
|---|---|---|---|---|---|---|
| 0.0–1.5 | (the clones are being drawn in) | black smoke tendrils, **red ember glints** | dark, slow | black | (C) "chain-blood effect" praised | A GIF; C matome |
| 2.0 | | **white flash with an orange-gold vertical streak**, black inked feather shapes | impact frame | white | | A GIF |
| 2.5–3.0 | head with pink hair-light, **gold lightning outlines** a mask-like shape, red eye | gold electric arcs | tight | dark grey | | A GIF |
| 3.5–4.0 | tiny silhouette (red glints) low in the frame | **black calligraphic arabesque flourishes burst from the centre on a pale blue-white ground** (brush-ink swirls) | wide, symmetric | white-blue | | A GIF |
| 4.5–6.0 | Ichigo plunging head-down, bent back, **neon pink rim light**, one red eye, open roaring mouth, the blade raised | red eye glow only | tilted, tight, 3 cuts | dark teal | | A GIF |
| 6.5–7.5 | the blade's sweep: a **white-blue wedge** across the frame | | whip | | | A GIF |
| 8.0–9.0 | | white spark star on crimson; a black frame with white shards; a violet floor with two small figures | rapid | | | A GIF |
| 9.5–12.0 | two silhouettes (Ichigo, Yhwach) on a curved dark horizon | **blinding white**, the horizon is the near edge of a huge disc | held ~2.5 s | silent white | (D) | A GIF |
| 12.5 | the blade, diagonal, in the burst | gold-white blast | flash | | | A GIF |
| 13.0–15.0 | **no body**: night sky, the Wahrwelt tower (violet-white glow, `#928D9E` / `#D5D3E1` sampled) below | **a black ring crescent with a white-hot interior**, ragged cloud torn away radially, **white radial light shafts**, orange sparks, thin shock-rings | static, wide, low, with shake | **the whole frame drained to greyscale**; floor glitter `#1B1B6B` | | A GIF; `Ep411GetsugaTensho.png` |
| 15.5–17.0 | | **inside the ring**: a black **V tip above and a Λ tip below, a tiny red dot between them** (Ichigo), grey radial smoke either side | locked, symmetric | white-grey | | A GIF |
| 17.5–19.5 | **Ichigo from behind**, small, black robe, wide sleeves, horns, **red chain scarf at the neck and chains at both wrists**, the big blade low at his right | | held ~4 s | pale grey-white sky, dust specks | | A GIF |
| 20.0–23.5 | | the ring over the tower, rays pulsing, **fading from the inside out; the rim goes last (23.5 s)** | wide | tower stays lit | | A GIF |
| 24–27 | | pale dust, a blue-white streak | | | | A GIF |
| 28–31 | Yhwach shredded | **neon-pink outlines on black-crimson fragments**, a white X of crossing slashes (30 s) | | back to crimson | | A GIF; `Ep411YhwachInPieces.png` |
| 32–43.6 | Orihime and Rukia; Yhwach's face; Yhwach's "eye-wing" robe (42–43.6 s) | | | crimson | | A GIF |

Total from the first black to the ring's last glow ≈ 23.5 s; the white-out ≈ 4.5 s (7.5–12 s); the ring on screen ≈ 11 s.
Stills: the slash itself is drawn as **two thick diagonal black bars with a pale-blue / white luminous edge over a crimson scene**
(`Ep411YhwachSlashed.png`); the aftermath is a dark crimson floor with glitter and a lone glowing silhouette
(`Ep411TechniqueAftermath.png`). Ichigo's body in this beat is almost never seen whole: **close-ups, white-outs, one far silhouette**.

### 2.2 Beat table: the older black Getsugas (for the sources the anime quotes)

| Source | Body and sword | Energy | Camera / world | Grade |
|---|---|---|---|---|
| Manga ch. 166 (`166Getsuga_Tensho.png`) | (Hollow-Ichigo / Zangetsu in control) a one-arm sweep, far away at the top left | **pure flat black**, a thick crescent with two thin nested sub-crescent lines inside, torn brush-stroke tails; **no outline** | desert, blue and black speed lines | A |
| Manga ch. 513 (`513Getsuga_Tensho.png`) | **Ichigo floats in the concave side of the crescent**, tiny, a red scarf and a white wing | solid black crescent, jagged tails | white ground, **gold speed lines** | A: the pre-echo of KESSA's "floating between the points" |
| Manga ch. 346 / 270 / 344 (hollow mask vs Ulquiorra) | mask Ichigo at the lower right | **a black mass filling the page**, ragged edges; a white splash cut out of it | violet or blue vertical speed lines | A |
| Anime ep. 59 (`GetsugaTensho59.gif`, 25 fps) | masked Ichigo grinning (0 s); a **heavy overhead-to-side sweep (0.3–1.5 s)** | a **black spiral wave with a thick red glowing outline, concentric red bands inside, pink senbon petals round it** (2.1–3.6 s); hits as a **grey-white burst of spikes (4.8 s)** | white ground at the sweep, dusk behind the spiral | A |
| Anime ep. 152 / 162 | Bankai / mask Ichigo | black torn shards **edged in red glow**, light pillars with lilac impact puffs (`Ep162…Ulquiorra.png`) | | A |
| Anime TYBW 2022 ep. 1 / 7 (`GetsugaTensho367A.gif`, `373A.gif`) | blade raised **two-handed overhead**, Ichigo with a long coat in a night city (367A 6–10 s) | black ink on **inverted white frames**, blue-white highlights, diagonal parallel black bars (373A 3.2–3.6 s), grey dust, an orange / red fireball and a red mushroom cloud after | | A |
| RoS 2025 (B, wiki "Other Media") | Kikon "Grand Getsuga Tensho" (Hollow, Sublimation): raises the blade overhead, "supercharges" it, "a whirlwind of **black-and-red** reiatsu", glares, swings down | a massive crescent; the ordinary Getsuga is "a crescent … **black-and-red** slash projectile" | | B text |
| Manga TYBW true Bankai (`683Ichigo_attacks.png`, `Ep414GetsugaTensho.png`) | one-arm upward thrust, then the point-blank cut | **gold** | yellow streaked field, a black silhouette of Yhwach | A (the contrast) |

### 2.3 Shape and colour table, by era

| Era | Shape | Edge | Interior / rim / light | Hex (samples) | Grade |
|---|---|---|---|---|---|
| Manga 2004–2012 (b/w treatment: flat ink, no tone) | thick crescent, **fat at the middle, tapering to needle tips**, one or two thin nested crescent lines inside | brush-torn, ragged at the tips, no outline | flat black; the inner side may carry one or two white gaps; the world around carries the speed-line tone | `#000000` over `#D3D1C7` / white; blue speed lines `#002468` | A |
| Anime 2005–2010 (ep. 59, 152, 162) | spiral / crescent with concentric inner bands | thick **red** outline, glowing | body `#211D1E`–`#1D1D1D`, outline `#CB090D` / `#BB090C`, inner red `#860E17` / `#9A0B14`; senbon petals pink-lilac (eyeballed `#E060A0`); grey-white impact | | A (samples of `Ep59…png`) |
| TYBW anime 2022 | ink-black ragged mass on a white field | torn | black `#050505`, ground white, blue-white highlights (eyeballed `#8FB5FF`) | | A |
| **KESSA anime 2026 (primary)** | **a thick ring crescent, almost closed**, thickest at the lower right; interior **luminous white-grey**; a clean outer edge with smoke blobs torn away round it | crisp black ring; clouds **torn radially** with white rays | black ring `#0B0C0C`–`#272828`; interior `#C0C1C0`–`#EFF1EF`; sky `#272828`–`#424343`; rays `#DFE0DF`; tower glow `#928D9E` / `#D5D3E1` (sampled in the still); floor glitter blue-violet | **no red outline**: wiki says "black Getsuga that glows with a white outline" / "black and white" | A (`Ep411GetsugaTensho.png` samples), C wiki |
| KESSA slash / aftermath | two black diagonal bars `#020202` with white-blue glow; crimson scene `#8A113E`; pink rim on shreds (eyeballed `#FF70B0`); dark floor `#150206`–`#710D25` | | | | A |
| True Bankai TYBW (contrast) | broad diagonal | torn black shreds on it | **gold** `#F2D731`–`#FBFA95` | | A |
| RoS 2025 | crescent with black-and-red whirl | | black-and-red | | B |

**What it leaves behind**: the ring hangs in the sky "like a scar" and fades from inside out (animewithsenpai, C; GIF 20–23.5 s, A).
Brave Souls and Heat the Soul stagings are not canon sources.

### 2.4 World's reaction (A)
- **Total colour drain**: the red-graded fight cuts to **greyscale / near-monochrome** from the moment of the white-out (9.5 s) to the ring's
  fade (23.5 s); colour returns only as crimson in the aftermath (24+ s). The Ep411 title shot before is crimson, the eclipse darkens the sky,
  the palace tower is the only lit thing, pale violet-white.
- **Light-to-dark inversion**: the sweep goes white-blue (6.5–7.5 s) → full white-out (9.5–12 s, a curved dark horizon at the bottom: the disc's
  near edge) → black ring in a dark sky. Impact frames and radial rays at 2.0 s and 13 s. The ring is "visible to all the combatants on the
  branches of Wahrwelt" (wiki, C).
- Silence: the credits of ep. 45 arrive "in an almost surreal silence" (butwhytho, C). No other documented silence beat.
- Debris: soft: dust specks in the white sky (17.5–19.5 s); glitter in the aftermath.

### 2.5 Sound and calls
- A: Byakuya names it 黒い月牙 (ch. 166 p. 6); Ichigo, 黒い月牙天衝 (ch. 212 p. 5). The old anime has Hollow-Ichigo / Zangetsu delivering it.
- C: the fan joke that Ichigo names every move "Getsugatensho" (matome-anime-kaigai) implies he **says 月牙天衝** in ep. 45; delivery,
  pitch and where the silence falls are not documented (gap G3).
- C: sound design "amazing, theatrical", singled out: Yhwach's beam, the chain-blood effect, the black crescent, the Shakkahō (matome);
  Sagisu's score "triumphant, dreadful or despairing" (butwhytho).

### 2.6 What fans and critics single out
- It is "THE BIGGEST GETSUGA TENSHO IN ALL OF BLEACH", "big enough to create a WHOLE CRESCENT MOON to light up the entire Soul King Palace",
  the callback to the Aizen-ending one-shot black Getsuga (animeexplained, C).
- A black crescent moon left hanging "like a scar" (animewithsenpai, C); "way too stylish", "god-tier animation", "stays easy to follow
  even at high speed in a mostly dark environment" (matome-anime-kaigai, 2026-09-01, C); the continuous Ichigo-vs-Yhwach shot called "the most
  impressive animation sequence this entire series has produced" and "deep crimsons and blacks … gorgeous" (butwhytho ep. 45, C).
- Cons (C): manga readers uneasy at anime-original material; one blog calls the form's design "yōkai-watch"-like and objects to where the
  original episode was inserted (note.com): a taste split, not about the Getsuga's look.

---

## 3. What NOT to do (often wrongly attributed)
1. **A is not a beam.** It is a crescent: never a straight Gran Rey Cero ray, and **not cross-shaped** (that is Jūjishō).
2. **A is not red or gold at the hit.** Gold is the *charge* (and the plain Getsuga); the projectile is magenta-violet with a white core.
   The anime's **pinwheel of hooked blades round a dark disc is the charge image (10.2–11.2 s)**, not what flies at Yhwach; the repo cinematic's
   "violet ring 8 m round a dark disc with four gold spikes" as the flying shot (`DUEL_ICHIGO.md` "The Shikai's Kikon") looks like that charge
   image used as the projectile: **a check for the lead, not a verdict**.
3. **A has no full Hollow mask.** Left-side horn, black stripes over the left eye, a red / white-hot glare; the long blade is white. Anime and RoS
   draw the horn as a **bent flat plate** (RoS: with an inner groove), not the manga's thin spike.
4. **B is not red-rimmed at KESSA.** The red outline is 2005–2012 anime and RoS's base Bankai; KESSA is a white-silver glow.
5. **There is no black Getsuga in the manga's true Tensa Zangetsu**: it is gold (ch. 683). Mugetsu (a black blade, ch. 420) is not a Getsuga Tenshō.
6. There is **no named "Quincy blue-black Getsuga"** (the older fact file already said so); the cyan lightning in A is a clash colour (probably Yhwach's blue Reishi sword, D), not a Getsuga variant.
7. Do not give the manga a spoken attack name: unverified (G3).
8. Do not copy Jump Force's staging (a horizontal slash with both blades), Brave Souls' or Heat the Soul's counter-grab versions: game inventions.
9. KESSA's world is **greyscale, not red**: the red sky/ground belongs to the scenes around it.

---

## 4. Beat order the lead can storyboard from (my distillation, D)

**A (Cero Creciente):** enemy's mockery held → black cut + radial impact frame → blade ignites gold → Ichigo's silhouette with violet rim, red
eye close-up (×3, orange → violet → white-hot) → gold orb on the blade tip, white flash → hooked gold-violet blades pinwheel round a dark
disc, stone slabs flying → cyan Quincy lightning fights it → horn aimed at the blade tip (white-gold orb, horizontal line) → roar, white eyes →
manga radial frame → a magenta-rimmed white-core arc sweeps across the screen over an orange dust field → arc hangs, then shatters (anime) or is
crushed (manga) → he drops / lands crouched, blade trailing.

**B (KESSA black Getsuga):** black tendrils + red embers (clones absorbed) → white flash with a gold streak → gold lightning and black brush
arabesques on pale blue-white → plunging head-down roar, neon-pink rim → white-blue blade sweep → full white-out, two silhouettes on a curved horizon
→ cut to **greyscale night, the ring over the tower, rays, shock-rings** → **inside the ring, V and Λ tips with a red dot** → **Ichigo from behind,
chains**, blade low → the ring fades from inside out over ~3.5 s while the tower stays lit → pale dust → crimson returns with the shredded foe.

---

## 5. Corrections to the older notes
1. `canon-looks.md` §5 and `canon-motion.md` §1.7 give `BloodChainsGetsugaTensho411.gif` times "18–33 s the crescent, 34.3–36.3 s him floating in
   the gap" and call the GIF 41 s: **stale**. The wiki replaced the file (now cb=20261019, 872 frames at **50 ms = 43.6 s**). Now: ring first seen
   13.0 s, the inside-ring view 15.5–17 s, **Ichigo from behind at 17.5–19.5 s**, ring fade 20–23.5 s; 34–36 s is Yhwach's face and eye-wings.
2. `canon-motion.md` §1.6 on `CeroCreciente.gif` ("9.7 s blade overhead with a gold flame at the tip, 23.1 s hanging in the air blade high, 24–25.6 s
   landing crouched"): **stands**. Only the first timing is off by 0.3–0.7 s on today's file: the gold orb on the blade tip is at 9.0–9.4 s
   (the flame streaming off the blade is 4.0–4.4 s). The 22.6–25.5 s beats are confirmed as the aftermath of the first hit (a cyan blade lies beside the
   red-lit ring).
3. `canon-looks.md` §3 draws the horn as a long thin spike (true of the manga, ch. 675 p. 16–17). The **anime and RoS draw it as a bent flat
   plate**; Ep410's face close-up also shows a slim straight spear. Both exist.
4. `ichigo_tybw.md` line 64 (a JP snippet, marked UNVERIFIED): "A red crescent moon appears in the sky": **wrong**. The crescent is black with a
   white-hot interior, in a drained-grey sky; red is only the surrounding scenes and the form's skin. The "giant crescent afterimage" and
   "extreme speed" lines **are confirmed** (hanging ring, section 2.3).
5. `ichigo_tybw.md` line 37 ("no reliable source for a Quincy-infused blue-black Getsuga") **stands**; the wiki now lists "Blood Chains Getsuga Tenshō"
   as the black-and-white one and "True Bankai Getsuga" as gold.
6. `DUEL_ICHIGO.md` (the repo design): KESSA's ordinary giant L is "a BLOOD-rimmed ink crescent" (line ~338): **canon (2026) has a white-silver rim,
   not blood**. The 2026-09-29 playtest note ("thicker, pitch black, smoky outer edge, bright inside") matches ep. 45 well. Its
   "camera inside the C looking back through the gap, V tip over his head, Λ tip at his knees" **is** in the anime (section 2.1, 15.5–17 s).
   "The C burning away from both tips" differs: the ring fades from the inside, rim last.
7. The Shikai Kikon in `DUEL_ICHIGO.md` ("gold orb, a thread of gold light from the horn's tip to it … hooked gold flame crescent … violet ring 8 m
   round a dark blood-red disc, four gold spikes at its diagonals (a diamond)") was built from these same frames: the thread / orb (9.0–9.4,
   18.6–19.2 s), the hooked gold crescent (9.8–10.0 s), the diamond (10.2 s) and the pinwheel (10.4–11.2 s) are right **as the charge**; what is
   missing from the cinematic: the eye close-ups, the manga radial frames, the cyan Quincy lightning, the white-outs, and the magenta-rimmed
   white-core arc over orange dust as the actual projectile.

## 6. Gaps and how to close them
- **G1 manga b/w pages.** Only the wiki's digital colour panels were seen, and whether they are the official colour edition is unverified. Close:
  the Viz / Shueisha volume 74 pages (ch. 676 p. 14–17, ch. 677 p. 1–3) and ch. 166, 513, 346 in black and white. (The one b/w hint, a forum post, says
  the Creciente is drawn white, not black.)
- **G2 audio.** No sound of either attack was heard. Close: one playable pass of ep. 44 post-credits and ep. 45 min. 14–20, and a RoS gameplay
  video of Ichigo (TYBW) Kikon (the Cero Creciente's gold → violet) and of the base Bankai's Grand Getsuga (black-and-red).
- **G3 calls.** Whether Ichigo names 王虚の閃光 / 月牙天衝 aloud (manga ch. 676, anime ep. 44 and 45) is a conflict: the two blogs disagree,
  the fan joke implies "月牙天衝" in ep. 45. Close: the Japanese episode subtitle track or a transcript.
- **G4 RoS cinematics.** RoS text (B) exists; no RoS frames of the TYBW Cero Creciente Kikon beyond one still, and none of the base-Bankai black
  Getsuga Kikon. The wiki has no Brave Souls frames of "Getsuga Tenshō – Gran Rey Cero" (a special named, purple).
- **G5 which episode each cut of `CeroCreciente.gif` belongs to**: the whole clip reads as Ep410's closing scene plus its tail; the wiki gives no cut list. Close with the episode.
- **G6 KESSA full-resolution neutral light.** All Ep411 stills are red-graded or drained; the true albedo of the ring edge, the form's skin and
  chains is only in the 1470×952 stills. Close: bleach-anime.com's official key visual or the Brave Souls art.

## 7. Sources
- Bleach Wiki (MediaWiki API): Getsuga Tenshō (+ Image Gallery), Cero Creciente (+ Image Gallery), Gran Rey Cero, Blood Chains Ichigo, Reiatsu Clones,
  Ichigo Kurosaki/Other Media, "The Perfect Crimson (episode)" (Ep410), "LIFE TO DEFEND YOU" (Ep411), THE DEATH AND THE STRAWBERRY (Volume 74);
  images listed in `.refs/ichigo-getsuga/INDEX.md`.
- Reviews and reactions: animeexplained.com ep. 44 review ("gran-rey-cero-gloryyyy-ichigo-on-demon-time…") and ep. 45 review
  ("blood-chains-ichigo-true-bankai-breaks-the-internet…"); butwhytho.net ep. 44 and ep. 45 reviews (2026-08);
  matome-anime-kaigai.jp 2026-09-01 "ep45 getsugatensho anime-only japanese reaction"; animewithsenpai.com 2026-08 "ichigo new bankai blood chains";
  note.com/what_art_is_/n/nb2870b684ae1.
- Japanese official / blogs: dengekionline.com/article/202608/85230; oricon.co.jp/news/2475447; animeanime.jp 2026-08-23; nekokick3.com/wordpress/bleach676/;
  hoasissimo.hatenablog.com/entry/2016/06/06/194318 (ch. 676 review); shannaro.wordpress.com 2016-06-04 (ch. 676).
- The Bleach Asylum thread "Bleach 676: Horn of Salvation" (forum, C).
