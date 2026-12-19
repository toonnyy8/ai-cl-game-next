# Anime motion references for Rukia's absolute zero and Bankai (researcher pass, 2026-12-19)

Scope: anime and animation craft only. Canon beats already gathered are in `rukia-rework/canon-motion.md` §1.7–§1.9
(not repeated). Local images/GIFs are not on this machine (`.refs/rukia-rework` is absent), so I re-fetched the two
Bleach-wiki GIFs and measured them (below).

**Grades.** A BLEACH canon I saw or measured (episode / GIF). B official staff / production text. C sakuga sites, fandom,
secondary. D my inference. **Honest gap: the web search tools returned almost nothing at frame level. Sakugabooru has no
post under the Bleach TYBW or `rukia_kuchiki` tags that I could load; no animator interview about Rukia's −273 / Bankai
cuts turned up. So sections 1–2 hold little staff data, and most of the craft in §3 is D built on small C facts.**

## 0. Sources and what each gave
| Source | Grade | Gave |
|---|---|---|
| Bleach wiki `File:HakkaNoTogame.gif`, `File:SodeNoShirayuki.gif` (fandom API, 190x108, 50 ms frames, 31.1 s / 36.9 s), measured by me with PIL frame differencing | A (measured) | scene structure and time spans, §2 |
| ANN encyclopedia, TYBW "The Separation" part 2 staff list (via search snippet; not opened) | C | Arisa Konishi listed as 2nd key animation on eps 14, 19, 22 of the cour; ep 19 = Ep385. Unverified for Rukia's cuts. Studio Pierrot |
| Episode page "The White Haze" (Ep385 = 19th TYBW ep, Rukia vs Äs Nödt) | C | identity only |
| Sakuga Blog, "The Power Of Ufotable's Harmony" (2019) | C | Obunai's snappy, widely spaced drawings read as force; Kunihiro's anticipation before clashes and lingering follow-through; Shirai drew his own layouts for the Hinokami dance ep 19 |
| Sakuga Blog, Frieren production notes 05-10 (2023) | C | Kariya's ep 10: half the drawings of ep 9; "something is there even if it cannot be seen yet"; Stark's "weighty walk" before the dragon fight |
| canmom.art/animation/smears | C | smear counts: one frame typical; a 4-frame hammer drop planned with two or three inbetweens; Kameda sumi-e impact frames "only a few frames" (FMA:B) |
| Fire Emblem animation write-up (lost-worlds.neocities.org, search snippet): anticipation key held, example 3-3-3-4 / 1-1-1-3-10 / 1-1-2 / 2-8 | C | a long held anticipation, then 1-frame contact drawings, then a long end hold |

## 1. Staff and sakuga notes for the Rukia scenes
- Ep385 (TYBW part 2, Ep19): 2nd key Arisa Konishi (C, ANN). No chief animation director or Rukia-cut animator found.
- Ep411 (anime-original, ice spikes round Yhwach): nothing found.
- Nothing on sakugabooru for Rukia / Bankai. **Not claimed:** any animator attribution for the pillar or the wave.
- Director question to hand to a human: a Japanese-language search (「朽木ルキア 白霞罸 作画」, Twitter/X animator posts
  after Ep385) would likely name the cut; I could not run it.

## 2. What I measured on the two GIFs (A, retimed: read time spans, not the drawing cadence)
Both GIFs are re-sampled to a fixed 20 fps with compression noise (zero exact-duplicate frames), so ones / twos / threes
cannot be read from them. What survives: when the picture changes a lot, when it barely does, and the hard cuts.
Mean abs grey difference between successive frames; a "cut" is > 60 on a 0–255 scale.

**`HakkaNoTogame.gif` (Bankai, 31.1 s)**
| Span (s) | GIF read | @24 f | @60 Hz | Reads as |
|---|---|---|---|---|
| 1.80–3.30 | quiet, mean diff 1.7 | 36 f | 90 f | the held tell, eyes closed (the "stillness"). Then a 22.7 jump at 1.75 and a 38 jump at 3.70 (the eyes open / the cut in) |
| 5.70–6.30 | flurry, diffs 12–41 on 8 frames | 14 f | 36 f | the gathering flash building |
| 6.70 | one frame, diff 175 | 1 f | 2–3 f | **the white-out**: one hard cut, then image |
| 7.55–9.60 | every frame changes, diff 13–60 | 49 f | 122 f | the snowflake blooming into the pillar (a long, wide move, ~2 s) |
| 10.15–11.60 | every frame changes, 14–77, hard cut 11.60 (diff 125) | 35 f | 87 f | the blade slid out level, then cut |
| 13.80 | diff 100, then 30+ per frame to 15.35 | 37 f | 93 f | the wave: a camera-led rush, ~1.5 s, then it decays to ~14 over 1 s |
| 19.90–22.20 | cut (81) then still | 55 f | 138 f | **the end figure held ~2.3 s**: she does not move, only ribbons |
| 22.20–27.05 | small periodic jumps every 6 GIF frames (0.3 s) | | | ribbon / mist drifting on a slow ~7-frame@24 step (D: ribbon on 6s or 8s) |

**`SodeNoShirayuki.gif` (Shikai, Ep385, 36.9 s)**
| Span (s) | GIF read | Reads as |
|---|---|---|
| 1.8–4.5 | quiet (two spans, ~1.2 + 1.4 s) with a 62 cut at 1.75 | the standing "cooling" pose; she barely moves |
| 4.50–4.55 | two frames diff 110–115 | the cut into the −18 °C pass: **1–2 GIF frames of near-total change** (the pass itself is shorter than a tenth of a second on screen, A) |
| 4.85–5.40 | 12 frames, diff 15–29 | the pass travel and freeze growth, ~0.55 s |
| 9.45–12.55 | quiet ~3 s, diff 1.8 | she holds still (raised-palm catch, blade low back) while the ice grows |
| 13.90–19.05 | quiet ~5 s, diff 1.6 | the long still beat: stillness is the attack (−50 quake) |
| 19.10–20.70 | quiet, diff 1.15 | another hold before the next cut |
| 22.95–23.75, 27.1–28.1, 31.9–33.2 | bursts of 12–120 per frame | the three Tatarforas exchange bursts: **0.5–1.3 s of fast motion between 1–5 s holds** |

Take-away (A + D): in both forms the screen time is mostly **stillness (1.2–5 s holds)** with **one burst of 0.1–1.5 s**
and **a single-frame cut or white-out at the hinge**. The ratio hold : burst on the −273 sequence is about 4–5 : 1.

## 3. Craft: "stillness then one beat" and "slow, wide, brittle"
All D unless a grade is given; terms used as animators use them (I could not source Japanese genga-sheet sources, so
treat the term mapping as my reading).
- **溜め (tame)**: the wind-up held; **止め (tome)**: the end hold after the stroke; **ツメ (tsume)**: removing in-betweens so
  the move gets quicker / "closer packed" at the end; **タメツメ**: slow-in, fast-out spacing. The iai cut = long tame,
  a few frames of smear, 1–2 frames at the contact pose (impact frame or pose with an effect cut), long tome.
- Drawing economy: the long hold is 1 drawing (or 2 with a sub-pixel drift so it is "alive"), the burst is **2–4 drawings
  at 1–2 f each** (smear counts: 1 f typical, 4 f hammer drop at 24 fps, C canmom / Kameda impact "a few frames").
- Hold, burst, hold shape in a Fire Emblem sword attack (C): anticipation held ~3-3-3-4 f, contact 1-1-1-3, **10 f hold on the
  strike pose**, 1-1-2, end 2-8. Anticipation 13 f, burst 6 f, hold 10 f, return 13 f.
- Obunai / Kunihiro (C, Sakuga Blog): widely spaced drawings = force; anticipation and lingering follow-through make a
  strike satisfying. For "stillness that strikes" the force comes from spacing (a big jump between two drawings), not
  from many frames.
- Kariya on Frieren ep 10 (C): a restrained episode with half the drawings still reads because **space and distance
  imply the threat**; a still body with a held gaze is the beat.
- "Brittle": lines that stop dead and end poses that freeze; no overshoot or settle. In 2D this is a hard stop on the
  extreme (no follow-through drag, no bounce). The thaw then eases slowly (the GIF end figure is held ~2 s, A).
- Frozen "wide, slow": the large arc is spent on twos or threes with a smear in the middle, the camera and effects doing the
  rush (A: the wave on HakkaNoTogame.gif is camera-led, diff 30+ every frame, over 1.5 s).

## 4. Other anime widely cited for this feel (C, thin: only a single page each loaded)
1. **Demon Slayer (ufotable), Water Breathing**: 2D effects painted over the cut; slow-motion beats inside hectic action;
   Obunai-style widely spaced drawings. What reads: a held ready pose, a short effect-led sweep, a held finishing pose.
   (The loaded sources do not give frame counts.)
2. **Frieren (Madhouse)**: restraint, "weighty walk" before the fight, fewer drawings carrying tension (Kariya ep 10; Iwazawa
   boards for Stark). What reads: distance and a held beat before the first move.
3. **Bleach's own Ep385 Shikai** (A, GIF above): long holds and one pass.
(I could not source Fate / JJK-specific frame data; no claim made.)

## 5. For absolute zero (tags: A measured/canon, D inference)
Timing chart for one strike (hold : burst about 4 : 1, A pattern):
| Phase | @24 | @60 Hz | Notes |
|---|---|---|---|
| Hold of the coil | 12–20 f | 30–50 f | dead still, drifting a few cm only (A: the 1.2–5 s holds) |
| Release | 2–3 f | 5–8 f | 1–2 drawings of travel, one smear on the blade / palm (D) |
| Contact pose | 1–2 f impact, then 4–8 f hold | 3 f, then 10–20 f | the freeze climbs while she is still (A: −50 quake, palm catch) |
| Return | 8–14 f | 20–35 f | slower than the strike |
- NA J1–J3: the 2–3 f release only; the hit pose holds 4 f; the arm leads, the hips follow one frame later (D).
  J4: the first with a foot lift (knees lead), J5: the longest travel, then a long frozen end pose (A: the end figure
  held 2.3 s on the Bankai GIF; for J5 hold 8–12 f @24, 20–30 @60).
- Stances (pointers 2, 3): the stance is a **held** pose, not a loop; ribbon only moves (A: the ribbon drift on a
  slow ~0.3 s step on the end figure, so the pommel circle can step on 6–8 f, not 1).
- 凍觸 (palm): left arm to forward-high, palm open to him, **held** 8–16 f @24 while the freeze grows; the blade stays
  low and back (A: SodeNoShirayuki.gif 9.45–12.55 s is exactly this hold, ~3 s).
- 静止 / the pass (AS3): near-single-drawing travel (A: the −18 pass is 1–2 GIF frames at 20 fps, ≤0.1 s), then she is
  already beyond him, upright, back turned, **still** for 20+ f @24 (50+ @60) before the wound reacts.
- 氷震: the body does one small thing (set the point, lay the palm) over 3–4 f, then the longest hold of all (24–36 f @24)
  while the ground works (A: ~5 s still in the −50 quake span).
- SA: the one full-body beat; keep the coil the longest of the set (20 f @24 / 50 @60), the release shorter than any J's.

## 6. For the Bankai (tags as above)
- Entry `ru-hakka-in` (23 f, 9 f @24): the GIF's order is eyes closed, still (~1.5 s), white-out (1 f), snowflake bloom
  (~2 s of continuous change), blade slid out level (~1.5 s), then the wave. Our 23 f is a short cut (D). Suggested
  split at 60 Hz: 8 f still (eyes closed, ribbon only), 2 f flash (hard cut), 8 f bloom (body rises on the toes), 5 f the
  blade slides level and **stops**; the end pose is held by the next state, not by this clip.
- Pillar (pointer 1): vertical: rising on toes with the blade straight up or point-down at her feet. Slow rise
  (D: the bloom is ~2 s on screen, A), ends in a hard stop with the ribbon trailing (no overshoot).
- Wave (pointer 2): blade level at shoulder height, slid out; the body does not travel (A: the wave is camera-led).
  Burst 2–3 drawings; then the arm freezes in the extended pose 4–8 f @24 (10–20 @60).
- 風化 (pointer 3): diagonal from high on her right; tip touches and stops; press as a held 6–12 f @24 (15–30 @60); crumble
  as a short wrist turn or second diagonal (2–3 f burst), end frozen.
- NA J1/J2 level sweeps: arm-led, 2–3 drawings, end hold 4 f @24 (10 f @60); J3 vertical: two hands; J4 low sweep: knees
  lead; J5 diagonal rise with the half step, longest end hold (8–12 f @24).
- Home pose (A): still figure, blade point-down low across her legs, ribbon drifting on a step of ~6–8 f @24 (15–20 f @60).

## 7. What contradicts the current style card
1. Card says every strike "holds 2–4 f then thaws slowly" (Bankai rule 3). The two GIFs show holds of **1.2–5 s** (30–120 f @24)
   where the figure is still, but these are story holds (cut by cut), not move-end holds. Our move-end holds of 4 f @24 are fine
   for combat; do not extend them (D). The *tell* hold before the release (card: "a pose clearly away from frame 0 and HOLDS it")
   is supported by A, and can be longer than the card's 2–3 f release implies: the ratio is ~4–5 : 1.
2. Card rule 4 for the Bankai: the wave is "horizontal arc at full arm". In Ep385 the wave rush is **camera and effects**
   (continuous 30+ change per GIF frame for 1.5 s), the body slides the blade out and barely moves. Keep the body small and let
   the effect carry the width (D reading of A).
3. Card says the Bankai reads "slow". The measured burst moments (pillar bloom ~2 s, wave ~1.5 s) are slow, but the **hinge is
   a single-frame white-out** and the −18 pass is ≤0.1 s. The Bankai entry should keep one 2 f hard cut, not slow all of it.
4. "Still is never nothing moves" (zero rule 2): supported (A, ribbon steps ~0.3 s); but the step is slow (6–8 f @24), not a
   continuous pommel circle every frame. A continuous circle would read as the Shikai's "light" motion.
5. Nothing found contradicts zero's rule 5 (no overhead raises) or rule 8 (the pass ends beyond him, still).
