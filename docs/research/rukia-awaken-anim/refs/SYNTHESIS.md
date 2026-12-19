# What the research pass changed (Director, 2026-12-19)

The user asked 「你設計動作時有先對相關的武術與遊戲/動畫的動作進行分析嗎？」. The honest answer was: canon stills, the Rebirth of Souls text and a
text-only nihon buyō pass (`../../rukia-rework/style-refs.md`); no martial arts, no game movesets, no frame analysis. They said 「好」 to a
research pass first. Its three files are `martial.md`, `games.md`, `anime.md`. This page says what each one changed in `../style.md`
(rule ids C / Z / B), `../build_plan.py` (each row's new `why`) and group 1 (`../group1_rereview.json`). Most sources are C or D grade
(search summaries, secondary pages, inference). The few A / B facts are named below. Nothing here was watched in motion.

## The constraint every change works inside
Each clip is bound to its move's S / A / R in `moves.json` (zero J1 14/3/12, the NS openers 16–18 f), and the sim owns the hit-stop.
Canon holds about 4–5 times longer than it moves (anime §2, measured from two GIFs, A), and that ratio cannot fit a 14 f startup. So the
stillness is put where frames exist: the stances (144 f), the held tell inside S (3–5 f), the hit pose and the R after it (enders the
longest), `ru-hakka-in` (23 f) and the Kikon cines (not this batch). No S / A / R was changed; that is a sim decision for the user.
Three rows say where a source asked for more than the frames hold: J5's held wind-up, `ru-b-j5`'s zanshin (25–40 f against R 18), and
凍觸's palm hold.

## What each source changed
**Martial (`martial.md`)**
- Murase's kendo men-strike data (B): 90% of a strike is the take-off push, the body travels 0.63 m, the arm arrives last → C2 (the push
  no later than the arm, ≥ 3 f at ≤ 0.15 m a frame, arriving with the tip; now in `SLIDE`). It found the group-1 defect: ru-z-j3 slides
  0.42 m in one frame (the audit's `jump` skips the hit frame, so it passed).
- Tame as active waiting (C) → C3: a held coil aims at him and moves only breath-sized. The old card's "dead still" is now "breath-sized",
  which still passes the audit's `tell`.
- Zanshin (C) → C4: the hit pose is held, sized to R.
- The iai saya hand (C/D) → C6: the free hand stays at her line and moves back with the cut. This backs the group-1 rule with a source.
- Kendo footwork (S11 / S5, C) → J4 / J5 / B-J3 / B-AS3: the foot lands on the hit, and the blade goes up on the push and down on the
  arrival.
- Kodachi irimi (C) supports the slide-in measured earlier (Z3).

**Games (`games.md`)**
- GG Xrd's every-frame keys (C) → C1: snap into the hit, ease out.
- Ghost of Tsushima's "embrace stillness" and "a still individual with a dynamic environment" (B) → Z1, B6 and C8: she holds, the
  ribbon and the effects move.
- Heavy-swing weight in the deceleration after contact (C) → C5 and B3: carried past the line, decelerating, a dead stop, then frozen.
  The same guide's "keep the wind-up at full speed" was **not taken**, because it fights every stillness source (B5).
- Nioh's stance height as the family (C) → B10: each Bankai link has its own height.
- Rimururu's seed → bloom → solidify → shatter (C) → the 凍觸 / 氷震 / 風化 rows: the source and the effect are kept apart in time.
- Brave Souls' pillar (B) → `ru-hakka-in` and 霞の柱: she is the still centre.
- Azami's held pose (C) → the stances keep a visible slow cue (C8).

**Anime (`anime.md`)**
- The measured GIFs (A):
  - The hold : burst ratio (the frame-limit note).
  - The one-frame white-out at the Bankai hinge → B11: `ru-hakka-in` gets a 2 f `snap` at f9–11.
  - The wave is carried by the camera and effects, not the body → B1: n2a–n2c stop sliding wide, and the n2b intent was narrowed. The
    NA keeps full arm, because W1's 1.8 m needs it.
  - The end figure is held about 2.3 s while the ribbon steps slowly → C8.
- 止め / brittle (D) → B3's dead stop. Move-end holds were not stretched to story length (anime §7.1).

**Nihon buyō (`style-refs.md`, C; not cited by the old card)**
- 摺り足 → Z3's glide and C7's level head.
- 序破急 → C4.
- 落とし → Z8, n2a–c, as2, n1c and b-n1a / b-n1c: the hips drop to carry the point or the palm.
- 見得 → the head arrives last into the enders' end poses.
- 扇の手 → the wrist leads in n2b, n3c and b-n3c.
- 地唄舞「雪」 → Z9: 静止's enders.
- 回り → b-sa's turn, with zero's SA turn removed.

## Plan rows by group (counts unchanged: 44 new, 1 reused)
- 2 J4 / J5 / SA: half step landing on the hit; J5's turn finishes after the arm, then 見得; SA's full-turn direction → "no turn".
- 3 凍觸: the touch is the end of the glide; the palm is held on him 8–12 f; the grip and the shatter are separate keys.
- 4 氷震: the point set is a 落とし with the head level; holds of 10–17 f while the hazards work.
- 5 静止: snapped 2 f cuts under the sim's glide; zanshin after the pass; she does not look back; the enders as 「雪」.
- 6 Bankai stances / entry: stance-2 gets a pommel circle; `ru-hakka-in` re-timed: raise and hold to f9, a 2 f cut, still to f18, a 5 f settle.
- 7 NA / SA: carried past the line → dead stop → freeze; J3 is up on the push and down on the arrival; J4's balance-arm direction
  dropped; SA pivots instead of stepping.
- 8–10: plant / touch / press / crumble as distinct held keys; the wave narrowed to the look; 見得 on the enders.

## Group 1 re-review
J1, J2, stance-3 keep; stance-2 keep (check on the real page that its ribbon stirs). J3 retake: spread the slide over f6–f9 and keep the
free hand over the blade on f10–f12; f0, the hit key and the last pose stay.

## Open questions for the user
1. **Stillness placement**: canon's long holds can't fit the moves' startups. The plan puts them in the stances, the hold after each
   hit, and later the Kikon cines, and leaves every S unchanged. *Recommended: accept (no sim change).*
2. **The NA rocks**: zero's J links have sim slide 0, so each link slides her drawn body in 0.3–0.5 m and back by its end. Kendo carries
   the body forward instead. A small sim slide per link would fix it, but that is a spacing change. *Recommended: keep slide 0 and judge
   it in the playtest.*
3. **The Bankai's release** is 23 f (0.38 s) against canon's ~6 s. *Recommended: keep 23 f (eyes closed, a 2 f white-out cut, still,
   settle) and leave canon's full release to a later Kikon cinematic.*
