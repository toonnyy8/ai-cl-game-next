# Rukia's awakened forms: style cards (Director; redesign 2026-12-20)

The user, 2026-12-20: 「絕對零度跟卍解動作請根據原版風格與戰鬥特色重新設計」. This card replaces the 2026-12-19 one. It keeps what canon
backs and changes what the combat features added since then (R19 / R23 快慢刀, R20 the 0.3 m link, the 10 s brittle Bankai with its
long `ru-ice` blade and its long cloth) made wrong or left out. Rows: `build_plan.py` → `plan.json`; the user's table: `table.zh-TW.md`.

Tags: `[canon A]` = `../rukia-rework/canon-motion.md` §1.7–§1.9, §4 (A: canon text or a frame looked at); `[anime §n]`, `[martial §n]`,
`[games §n]` = `refs/*.md` (grade after the §); `[buyō]` = `../rukia-rework/style-refs.md` (C); `[core Rn]` = the user's decisions in
DUEL_RUKIA_CORE §15–§18; `[meas]` = measured for this pass (`build_plan.py` NOTES). D = the Director's proposal.

## 0. The frame limit and where stillness lives
Every clip lives inside its move's S / A / R (`moves.json`; the sim owns them). Canon's hold : burst is about 4–5 : 1 [anime §2 A]; a
10–18 f startup holds 3–10 f of it. So stillness lives in: the stances (144 f loops), the held part of a startup (slow segments), the
quiet start of a fast segment, the J hold (R19, up to 60 f), the hit pose and R (enders longest), `ru-hakka-in` and RU-HAKKA-CINE.
No S / A / R change is proposed.

## 1. 快慢: the two rhythms (R19, R23)
The hit is pinned on S, so 快 / 慢 is what the opponent sees: **how long between the first visible threat and the hit**.
- **慢 (slow, delayed snap)**: the coil is reached by about S/3 (eased), held still (breath-sized, C3) to S−3, then a 2–3 f snap lands
  on S. The threat is on screen for 8–14 f: he sees it coming and has to guess the moment.
- **快 (fast, out of rest)**: no coil. The entry pose is held still (it is already the threat: the stance, the palm on him, the blade
  level), then ONE unbroken strike of 5–6 f, accelerating, lands on S. The first motion IS the strike: 4–6 f of warning.
  "Snap early" in the brief means this: the snap starts straight from rest, with no wind-up in front of it.
- A fast segment's quiet part is never dead to the presser: the look starts on f0 (frost on the palm or tip, the ribbon lifting:
  look task L4), so the press reads as taken.
- **Audit**: slow passes `tell` / `rhythm` / `peak_on_hit` as written. Fast passes `rhythm` and `peak_on_hit` (the peak is in the last
  frames); a fast **opener** skips `tell` with the reason "R23 fast: the entry stance is the held threat".
- **Alternation** (no S change): inside each NS route a → b → c alternate, and the routes start differently, so no one rule times
  them. Zero: 凍觸 慢快慢 · AS1 快; 氷震 快慢快 · AS2 慢; 静止 快慢快 · AS3 慢 → AS3b 快. Bankai: 霞の柱 慢快慢 · AS1 快; 白霞の波
  快慢快 · AS2 慢; 風化 慢快慢 · AS3 快 → AS3b 慢. SAs are 快 (gap punishes). Totals: zero 6 慢 / 8 快 (with SA), Bankai 7 慢 / 7 快.
- **A frozen tell shows the strike's line and height** (Director review of the re-cut, 2026-12-20, named on J2 and J3): the blade never
  hangs at rest or points at the floor unless that is the strike's own line; a blade still where the previous link's recovery left it is
  not a tell.
- **Zero's J (R19)**: one clip, two rhythms: tapped it is 快 (the coil passes through S−3), held it freezes at S−3 (J1 f11, J2 f5, J3 f6,
  J4 f5, J5 f9) up to 60 f. So **the pose on the frame S−3 is reached and still** (body speed under 0.05 m a frame on S−4..S−3, measured
  with clip-fk), and it must read frozen as a loaded threat aimed at him. The five frozen tells are five silhouettes (line, height), so
  a held J hides the moment, never the line (R24: 「純騙時機」).
  - The release is the last 3 f.
  - A coil still travelling on S−3 freezes mid-motion and reads as a stall.

## 2. Shared craft (both forms; kept from 2026-12-19, trimmed)
- **C1 Snap in, ease out**: the hit key snapped (1–3 f); recovery keys eased, ≥ 4 f apart. [games P2.1 C]
- **C2 Reach**: zero's J have the sim's 0.3 m glide (R20): the clip root stays within 0.1 m forward (J5 0.15) and never returns. That
  return was the rocking. A sim slide (n1a, n3a, n3b, b-n3a) carries its own travel and the body stays quiet. The Bankai's J (slide 0)
  slide in 0.22–0.40 m (`B_SLIDE`; question 2 would move it to the sim). [core R20; martial §2.1 B; meas]
- **C3 Tame is active waiting**: a held coil aims at him; breath-sized motion only; no tremble. [martial §2.2 C]
- **C4 序破急, then zanshin sized to R**: links hold the hit 3–6 f; enders 8–15 f (R 18–20) or 12–20 f (R ≥ 30); the return is slower
  than the strike. [buyō C; martial §2.2 C]
- **C5 Weight after contact**: a sweep carries past his line, decelerating into a dead stop; a thrust, touch or point-set stops dead.
- **C6 The free hand** stays at her line (belly, chest) or over the blade; never thrown out for balance; it leads only a palm move.
- **C7 Head level** through glides and drops; into an ender's end pose the head arrives last (見得). [buyō C]
- **C8 A stance is one held silhouette plus a slow pommel circle** (quarters ~36 f apart), so the ribbon moves and she does not.

## 3. Absolute zero (−273): stillness that strikes
Canon in four lines [canon A; anime §2 A]: she stands still while the cold works (the −50 quake comes from her stillness); the left palm
catches and freezes from the point of contact (forward-high, fingers spread, the blade low and back); the −18 / −273 pass is near
instant and she ends beyond him, low or upright, still, back turned, the ribbon trailing; vs Tatarforas she raises the blade overhead and
cuts. Combat features: the cold gauge rewards switching pointers (an AS to a new pointer cools, every SP segment warms) [core R6]; the J
hold and the 0.3 m link [core R19, R20]; the three themes 凍觸 / 氷震 / 静止 [core §10.3].
- **Z1** The stillest form: no bounce, no spin for show; one held pose, one short sharp beat. Fast segments are her nature: the still
  stance, then it is done.
- **Z2** The NA is a 摺り足 advance: five links that walk her forward about 1.4 m on the sim's glide, the feet gliding, the head level.
  Each link adds a body part and has its own frozen tell (§1):

  | Link | Frozen tell | Cut |
  |---|---|---|
  | J1 (arm) | blade low behind the right hip, the left palm forward as a sight | the rising draw cut |
  | J2 (arm + hip) | the backhand gathered at the left hip | the waist-level backhand |
  | J3 (hips) | the point drawn back level at the right hip, aimed | the thrust |
  | J4 (knees) | low and wide (Ep411's stance), the blade cocked low on her left | the low backhand sweep |
  | J5 (whole body) | the blade raised overhead, the left palm at him | the descending diagonal (Tatarforas), frozen longest |

  [canon A for J4 / J5; core R17; martial §2.1 C]
- **Z3** The open left palm is a weapon (凍觸): it touches, never punches through, and stays ON him while the freeze climbs; the touch
  and the bloom are apart in time. [canon A; anime §5 A]
- **Z4** The blade lives low (low and back, point-down, level at the knees), with one exception: J5's overhead raise (canon Tatarforas,
  A). The 2026-12-19 rule "no overhead in zero" is dropped for J5 only.
- **Z5** Silhouette: low, narrow, the one reaching limb; gaze fixed on him; the free hand per C6.
- **Z6** A pass ends beyond him, upright and still, the blade low behind; she does not look back. The side swap is the sim's.
- **Z7** 氷震 is a 落とし: the hips drop and carry the point or the palm into the plaza, the head level, then the ground works while she
  holds. [buyō C]
- **Z8** 静止's enders are 地唄舞「雪」: the form's longest stillness, then one small wrist-led gesture (a flick, a fist). [buyō C]
- **Z9** Every zero AS ends with one breath-sized exhale (the shoulders settle): the AS that writes a new pointer is the one that cools
  her (R6), and the body says so. The cold mist on the breath is a look. [core R6; canon A, the cooling]
- **Z10** SA is canon's cooling turn: a quarter turn on the spot, the arms opening like a fan, the blade sweeping out level, the left
  arm out to her side at the end. [canon A, `SodeNoShirayuki.gif` 0–1.5 s]

## 4. Bankai 白霞罸: wide, slow, brittle, and dressed
Canon in four lines [canon A; anime §2 A]: the release is a still figure (eyes closed, the blade held up), a one-frame white-out, then
the pillar while she does not move; the blade held level and slid out horizontally sends the wave ("similar to Hakuren": the high
two-hand guard); she ends upright and still, the blade point-down low across her, the ribbons looping; what the wave hits freezes and
crumbles to ice dust (風化); her body is brittle (the hand cracks). Combat features: 10 s only; big rings, pillars and fans [core §16];
the J have no hold; the blade `ru-ice` (len 1.34, drawn 1.07 m); the white kimono with the long hem and knee-long sleeves (cloth in work).
- **B1** Few, large motions: level arcs at full arm, the blade level. The wave's width is the look's (RU-FAN), not the body's.
- **B2** Brittle: she barely steps. A half step only for J5 and AS3; turns on the spot only (SA); no stomp, no hard landing.
- **B3** Every strike ends in a dead stop and a frozen hold (links 3–5 f; J5, AS and enders 6–15 f), then a slow thaw, never a snap
  back.
- **B4** Three lines, one per pointer: the pillar vertical (the blade straight up or point-down at her feet, the rise onto the toes); the
  wave horizontal (level at the shoulder, slid out); 風化 the diagonal from high on her right.
- **B5** Home pose: canon's still figure, upright, the blade point-down low across her legs, the pommel circle (C8).
- **B6** Silhouette: upright and tall; one long horizontal line (back hand to tip) or one vertical (hands to sky). Never hunched.
- **B7** 風化 is the tip's, not zero's palm: touch (light), press (a tame on contact), crumble (a wrist turn, 扇の手).
- **B8** The NA's lines are a family by height: J1 a shoulder-level sweep, J2 a chest-level backhand, J3 the vertical two-hand cut, J4 a
  knee-level sweep, J5 the rising diagonal onto the toes, frozen longest.
- **B9** `ru-hakka-in` keeps one 2 f `snap` at the white-out hinge (f9–11); around it she is still. `ru-hakka-slide` is canon's level
  slide-out, stopped dead at f20 and held. [anime §2 A]

### 4.1 Cloth and ribbon (the Bankai's long hem and sleeves; the audit cannot see cloth)
- **K1** The body stops dead, the cloth carries on: the brittle stop reads by the hem, sleeves and ribbon overshooting a body that does
  not. End poses are held ≥ 6 f so the cloth can settle inside the hold.
- **K2** Raised arms let the sleeves fall down the forearms: the vertical lines (the pillar, the Hakuren guard, the battle stance)
  are held with the arms high.
- **K3** A level sweep at full arm trails the right sleeve behind the blade; the left hand stays at her line, so its sleeve hangs still.
- **K4** Turns on the spot (SA only, ≤ 270°) bell the hem, canon's cooling flare. No step through a turn.
- **K5** No kneeling and no deep crouch in the ankle-length hem: J4's knees bend moderately, the hips no more than 0.2 m low.
- **K6** Rises onto the toes (J5, n1b, n2c, AS1) lift the hem off the plaza; the heels come down slowly in the thaw.
- **Zero** has no long cloth (the black shihakushō): its ribbon is the moving line. It trails in the pass and the glide, hangs in the
  stillness, and is stirred by the pommel circle only (C8).

## 5. Changed from the 2026-12-19 card
- New:
  - §1 (快慢 and the frozen J tells, R19 / R23)
  - Z2's frozen tells; J4 as Ep411's low stance; J5 as Tatarforas' overhead cut (Z4 relaxed)
  - Z9, the exhale on the AS; Z10, SA as the cooling turn
  - K1–K6, the cloth
- Replaced:
  - zero's slide-in (old Z3, 0.35–0.50 m and back) → the sim's 0.3 m glide with the root still (R20; measured, NOTES RECUT)
  - the blade W1 `ru-hakka-blade` 1.4 → `ru-ice` 1.34 (measured, NOTES ICE)
- Kept: C1–C8 (C2 rewritten); the pointer lines (B4); 風化 by the tip (B7); `ru-hakka-in`'s hinge (B9); 「雪」 (Z8); 落とし (Z7).
