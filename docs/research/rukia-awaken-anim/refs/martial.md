# Martial references for Rukia's awakened forms (iaidō, kendō, kodachi): motion bars

Research pass 2026-12-19. Scope: martial arts only (games and anime are other files). Companions: `../style.md` (the
cards), `docs/research/rukia-rework/style-refs.md` (dance). Method: `skills/duel-motion-style`. Frames are at 60 Hz
(1 s = 60 f). Directions are hers (right = sword hand). No joint angles.

**Honest limit up front.** The open web gave little measured data on one-handed or draw cuts. Only one hard timing source was
found (kendo men strike, below). Everything about nukitsuke speed, one-handed reach and the free hand is text description
(C) or my inference (D). Several good sources (Tenshin-ryū members pages, the Budokan Katori booklet) were login-walled or
404, so no federation iaidō text was read. Nothing was watched in motion.

## 0. Sources and grades

**A** (canon) does not apply. **B** official federation / school / peer-reviewed measurement. **C** secondary, encyclopedia,
instructor essay, search-summary only. **D** my inference.

| # | Source | Grade | Used for |
|---|---|---|---|
| S1 | Murase, Horiuchi, Sumi, Horiyama, Sakurai 2017, *Int. J. Sport Health Sci.* 15:36-45 (jstage `ijshs/15/15_201611`), 20 university kendoka, men strike from 2.30 m | B (abstract read; abstract only) | skill vs strike time; upswing and right-foot lift shorten it |
| S2 | Murase's Chukyo Univ. doctoral thesis (`chukyo-u.repo.nii.ac.jp/record/18439`, text extracted locally with pdftotext) | B | the numbers in §2.1 (read first-hand) |
| S3 | Choi, Mukaida, Sekiguchi, Hachimura 2012, *Research Journal of Budo* 45(1):35 (jstage `budo/45/1/45_35`), iaidō motion capture, kirioroshi and roppon-me | B (abstract via search summary) | skilled = faster centre of gravity and sword hand, *steadier* body |
| S4 | Miyake & Kaga 2003, *Research Journal of Budo* 36(2):51; Horiyama 2004, 36(3):1 | B (search summary) | top vs college: same shinai speed; difference is wrist and shoulder extension |
| S5 | Jeong & Fuss, ISBS 2024 (commons.nmu.edu `isbs/vol42/iss1/63`) | C (summary) | foot-stomp vs strike timing by rank |
| S6 | ja.wikipedia 残心 | C | zanshin definition; iaidō: a brief pause before sheathing in a ready posture |
| S7 | ja.wikipedia 居合道; en.wikipedia Iaido | C | four parts (抜付, 斬り, 血振り, 納刀); nukitsuke is draw and cut at once, with the saya pulled back (鞘引き) |
| S8 | British Kendo Association "About the meaning of Seme and Tame" (britishkendoassociation.com `?p=381`) | C | tame = "active waiting", suspended breath, strike "in one single motion" |
| S9 | kenshi247.net "Seme" (Sakudō Masao); kendo-guide.com seme pages | C | seme is felt by the opponent; strike straight from kamae; short rhythmic blows read less |
| S10 | kendojidai.com, Iguchi Kiyoshi footwork lesson | C | left foot is the pivot; sword and feet synchronise; forcing leans the upper body forward |
| S11 | kendo.readthedocs.io (distance), kendo-guide.com (issoku-ittō no maai) | C | entering distance ≈ 2 m, one step in, one step to strike; shinai goes up as the left foot pushes, down as the right lands |
| S12 | japanesewiki Kodachijutsu (ja source translated) | C | kodachi's method is irimi (step into the attacker's dead zone); mixed with jūjutsu; reach is shorter by nature |
| S13 | Katori Shintō-ryū 居合腰 (Budokan search summary: spine straight, weight 7:3 on the heels, quick both ways) | C | the poised body of iai |
| S14 | Tenshin-ryū member pages (login wall) summaries: zanshin after the cut, again after the return to seigan, then chiburi; "rushing to grip does not speed the whole cut, optimise the first movement" | C (search summary, not read) | phase order; speed is in the first motion |
| S15 | `style-refs.md` §1 (序破急: start slow, speed up, stop dead; stillness as "forces in balance") | C (repo) | already covered; reused |

## 1. Iaidō / battōjutsu

### 1.1 What the sources give
- Iai is structured as **draw-and-cut (抜付) → finishing cut (斬り下ろし/切り上げ) → chiburi → noto**, each kata starting and
  ending sheathed (S7). Nukitsuke is not a separate draw then a cut: the blade leaves the saya *as* it cuts, and the left
  hand pulls the saya back along the hip (鞘引き) (S7). [C]
- The origin of the word, 居合, "be present, then meet at once" (居て合わす), puts the weight on being already *there* before
  the draw (search summary of a Japanese dictionary entry). [C] The body that waits is upright and balanced (居合腰, weight
  low on the heels, spine straight, quick to move any way, S13). [C]
- Skilled practitioners (S3, one kata set) show **higher centre-of-gravity speed and sword-hand speed** and, notably, a
  **steadier body** than beginners. So the speed lives in the root and the hand; the head and trunk do not wobble. [B]
- **Zanshin** (S6): not dropping the mind after the cut: relaxed yet alert, the posture held, ready to answer at once; a flourish
  of triumph is the opposite. In iaidō it is "a brief pause before sheathing, in a posture that allows an immediate response".
  Tenshin-ryū adds two stops: after the cut, and again after returning to seigan, before chiburi (S14). [C]
- **Speed is in the start** (S14, search summary): hurrying to the grip does not shorten the whole cut; the first motion is what
  to optimise. Related to 序破急: nothing visible, then everything. [C]
- No source found for a nukitsuke duration or tip speed (search of J-STAGE and Konstanz found none). **No ms numbers; do not
  invent them.** [gap]

### 1.2 Body by phase (standing draw-cut, as the texts describe it; frames are my budget, D)
| Phase | Body | Leads | Stillness | Budget (D) |
|---|---|---|---|---|
| Wait (居合腰) | upright, weight settled, hand near the hilt, eyes on him | none | total, but breathing | any length; a tell |
| Start | the left hand turns the saya out and back; the hips begin to turn; the right hand has not moved on the hilt yet | hips and left hand | the head and shoulders stay | 3-6 f |
| Draw-cut | the sword leaves the saya through a level arc as the saya goes back; one foot slides in | **hips, then the saya hand, then the right hand**; the tip last | arm lines stay long, trunk quiet | 3-5 f of blade travel |
| Stop | the blade ends at the end of its line, held a beat, not wavering | | **dead stop** | 4-8 f |
| Finishing cut / chiburi / noto | slower, even, big, the blade returns past the body to the saya | the whole arm | | 30-60 f, no gameplay need |
| Zanshin | the posture held, the gaze held, a stated pause before the return | | full | 10-30 f |
The pattern to take is "stillness, tiny prep at the hips, one sharp stroke, dead stop, held posture", not the full kata.

### 1.3 One-handed cut
- One-handed cuts in iai are normal in the finishing and in chiburi (a single-hand flick); a one-handed *nukitsuke* is the
  draw itself: the right hand alone holds the hilt while the left controls the saya. The left hand's job is the saya, which
  is why it is *near the hip*, not thrown out. [C/D; the texts say the left hand pulls the saya]
- For Rukia the saya is absent in the game. The transferable rule: **the free hand stays at the body's own line (hip, belly,
  or over the blade) during the active frames**, and it moves *back* with the cut (counter-motion), never out. [D]

## 2. Kendō / kenjutsu

### 2.1 Measured numbers (S2, read first-hand)
Men strike from 2.30 m to a target, LED-cued, 20 university players (strike time measured from movement start to the hit):
- mean **0.781 s ± 0.081 (0.567 to 0.904 s)** = **47 f** (34-54 f). [B]
- the take-off leg is on the ground for mean **0.720 s ± 0.073** = **about 90% of the strike** (≈ 43 f of 47 f); the
  body's centre of gravity travels **0.63 m ± 0.07 (0.51-0.83)** before the foot leaves the ground. [B]
- strike time correlates strongly with take-off time (r = 0.951): a fast strike is a short *push*, not a faster arm. [B]
- S1's abstract: higher level players have shorter reaction, movement and shinai-upswing times; factors are lifting the right
  foot quickly, pushing off the left, and raising the shinai fast. [B]
- S4: top and college athletes had equal shinai velocity; the difference was in how the wrists and shoulders extend. [B]
- S5: stamping foot vs strike: kyu holders stamp before the hit (median -0.040 s = 2 f early), dan holders around or after
  it (the paper reports +0.502 s; implausibly large, take only the direction: **experts' foot lands at or after the hit**,
  the hit is not carried by the stamp). [C]
- No source for kote or tsuki durations. [gap] By proportion (D) a kote is shorter in travel (the target is nearer, the
  swing smaller) and a tsuki the shortest in arm travel but its body travel is the same.

Reading for our frames: a *real* travel strike is about 40-50 f from first move to the hit, **dominated by the body's slide**
(0.5-0.8 m of root travel), the arm arriving last. Our clips run far shorter (3-8 f active); the lesson is the *shape*,
not the length: the long piece is the weight moving, the arm is the end of a chain. [D]

### 2.2 Principles
- **気剣体の一致** (ki, ken, tai as one): the shout, the sword and the body arrive together at the hit (S10: sword and feet
  synchronise). Body travel and blade arrival should *end on the same frame*. [C]
- **Seme** (S8, S9): pressure the opponent feels; physical forms are advance, sideways move, changing the kensen height; "if
  he does not react it did not exist". A tell that the opponent can read is the point. [C]
- **溜め (tame)** (S8): "active waiting" between creating pressure and striking; balance kept, full spirit, breath suspended
  (not stopped), the *kensen still on him*; "strike in one single motion"; the phase gets shorter with experience. [C]
  So a tame is a still pose that **still aims at him**; it is not slack.
- **Take-off, not swing** (S2): start with the weight, the arm follows. [B]
- **Left foot is the pivot** (S10): the rear leg drives and holds; a stray left-foot step gives the counter. [C]
- **Strike straight from kamae** (S9, Sakudō): no detour; short, rhythmic blows read less than a big one. [C]
- **摺り足 / 送り足**: the lead foot goes first, the rear follows, the body keeps one height; entering distance is about 2 m,
  one step in and one step to strike (S11). The shinai goes up as the left foot pushes and comes down as the right lands
  (S11). [C]
- **引き技 / 残心** (S6): after a strike the body keeps going past him with the kensen up and the posture intact, then
  re-faces; a point is cancelled by a flourish. [C]
- Target lines: men (head, top-down centre), kote (right wrist, short diagonal), dō (flank, level, hips turn), tsuki
  (throat, straight, arms driven by the body). Their body shapes: men and kote use the arms up then down; dō the hips
  turn; tsuki is arms straight with the hips behind. [C, standard]

## 3. Kodachi and small-body fencing

- Kodachijutsu is built on **irimi** (step into the attacker's dead zone) rather than on distance, mixed with jūjutsu, and
  its reach is "naturally shorter" (S12). [C] The practice mockup sizes: kendo kodachi bokutō ≈ 55 cm vs tachi ≈ 102 cm (MEXT
  kendo material via search). [C]
- So a short person with a short blade gets reach from **body travel** (a step or slide in) and from *time* (the first
  motion), not from the arm. This matches our finding that her 1.6 m links are drawn by a 0.22-0.66 m root slide with the
  blade only 0.72 m. [C/D]
- Free hand: no source found that says what it does in a one-sword stroke. What is known: in iai it controls the saya; in
  kendo (two-hand) it anchors the hilt end; the free hand is not a weapon or a balance-wing in any text read. Our rule 7
  ("free hand never thrown out for balance") is consistent with this. [D, no contradicting text]
- **Gap**: nothing found on one-handed kendo (片手突き, katate-men in nitō) numbers. [gap]

## 4. Footwork, stillness and the shape of a stroke (cross-cutting)

- **The shape**: stillness (nothing seen) → tiny preparation at the hips/weight (the part skilled players shorten) → one
  travelling push → the arm/blade arrives last on the same frame as the body's end → dead stop → posture held (zanshin).
  Sources: S2 (push 90% of the time), S3 (steady body), S6 (zanshin), S8 (tame). [B/C]
- **No lifting**: gliding steps keep the head level (S11 notes, style-refs §1 of the dance sources). [C]
- **Speed comes from the root and the hand, not the head** (S3). A head that bobs reads as unskilled. [B]
- **Where the stillness is**: before the start (tame, kensen on him) and at the end (zanshin). Not in the middle: during the
  push the body is *continuously* moving, which is what "gliding" looks like. [D]

## 5. For absolute zero

Mapped to the cards. Tags: [B/C] source grade, [D] my proposal. Budgets are active-frame budgets for the sim's own
timing; check against the clips' phases. Body parts and directions only.

| Our move | Motion bar | Grade |
|---|---|---|
| **Every stance (tell)** | seme + tame: the pose clearly away from frame 0, the **blade tip still aimed at him**, weight settled, breath-sized motion only (few-cm pommel circle, a 1 cm hip sink); the free hand rests at the belly line (the palm, not the arm, shows the intent). A stance that reads as "slack" breaks tame. | C (S8) + D |
| **J1 (arm)** | iai-like: hips and weight move first (**the root slides 0.35-0.5 m, front knee takes it**), the right arm arrives last on the same frame as the slide ends, cut level at chest or waist height; then dead stop 4-6 f. Left hand stays near the belly line, drifts back slightly. | B (S2 push dominates) + C (S1.2) + D |
| **J2 (arm + light hip)** | the return cut rises as the hips unwind; the same root travel but shorter (0.25-0.4 m); no second travelling push, the body "re-arrives" at the end. Free hand: back with the cut. | C + D |
| **J3 (hips: the point)** | tsuki line: hips behind the stab, the blade arm straight and level, the root slide the longest of J1-J3 (0.45-0.66 m, the mean from S2 is 0.63 m for a *full* strike, so this is a near-full drive); the other hand stays at the belly. Dead stop with the point held 4-8 f. | B/C |
| **J4 (knees, half step)** | the first lift: a half step (front foot slides, lifts the last 2-3 f, lands on the hit); weight low; the cut is the low line (dō/kote-low); re-pause. | C (S11) + D |
| **J5 (full step, quarter turn, frozen)** | a real takeoff-length travel (up to the full 0.63 m body shift); the quarter turn is the *finish* (the hips turn after the arm arrives, a kendo 抜き胴 passing), ending in a zanshin posture with the blade low, held longest (20-30 f). | B (S2) + C (S6) |
| **SA** (in the NS gap) | a small *re-arrival*: one step's worth of weight shift with the blade tip kept aimed; no flourish. | D |
| **NS a / b / c** | each segment = tame (still, tip on him) → one push; the held time grows, the push does not. The three segments should differ by *which part leads* (hips, then arm, then knees), not by arm path. | C (S8) + D |
| **AS1 (palm LOW)** | a close palm lay: the weight slides in (0.2-0.3 m), the palm touches at the hip/belly line and stays on contact; blade held low and back as counter-weight. No arm wing. | D |
| **AS2 (stab that returns up)** | a *tsuki*-then-return: arm straight, hips behind, a dead stop of 2 f, the return rises with the weight back (引き技 feel). | C (S2.2) + D |
| **AS3 (pass, no swing)** | a nuki-dō pass: the slide runs past him and the cut is made *by the passing line*, not by a swing; ends upright, turned the other way, blade low, **zanshin held 15-25 f** (the side swap is the sim's). | C (S6) + D |
| **AS3b (fist)** | the fist replaces the blade at the same belly line, the hips drive it (a *tsuki*-shaped strike); the sword hand stays low and back. | D |
| **Release timing** | tell/hold: 20-40+ f of tame; **release 2-3 f (the arm) riding on 8-14 f of root slide**; then dead stop 4-8 f; then zanshin 12-30 f; then ease back slower than the strike (matches card rule 6). | D (S2 proportion) |
| **Silhouette** | upright (居合腰), head level, the head does not bob; eyes on him. | C (S3, S13) |

Per pointer:
- 凍觸 (touch): the touch is the *end* of the slide; the hold on contact is zanshin applied to the palm.
- 氷震 (ground): the "stab into the plaza" is a tame (still) then a drop of the whole weight onto the point; the drop is vertical and the head does not dip.
- 静止 (pass): nuki-dō plus zanshin; the blade is up and the gaze is back over the shoulder only after the stop.

## 6. For the Bankai

| Our move | Motion bar | Grade |
|---|---|---|
| **Entry / home pose** | iai waiting body: upright, weight settled, blade point-down across her legs, the sword hand's small pommel circle, no other motion. Equivalent to the stillness of 居合腰 before the draw. | C + D |
| **J1-J2 (level arcs, arm)** | seme-and-sweep: same root slide as the Shikai cuts (0.22-0.40 m), the long blade swings last; the stop is a held end pose 2-4 f, then a slow thaw. A *wide* kendo-style stroke reads slower: the arm line is long, so the stop must be clear. | C (S9: big blows read) + D |
| **J3 (vertical cut, two hands, trunk)** | men line: the blade up on the weight shift, down on the arrival (S11: up as the back foot pushes, down as the front lands); hips behind it. | C (S11) |
| **J4 (low sweep, knees)** | dō line, low: hips turn, knees bend, the sweep arrives at the end of the turn; recovery slow. | C |
| **J5 (rising diagonal, half step, frozen)** | the longest travel (the half step), then the longest hold (zanshin applied: 25-40 f); the thaw is the slow re-opening of the posture. | C (S6) + D |
| **SA** | a pause-and-tip: the blade tip lifts to him from the held pose, weight shifts, no travel. | D |
| **Pillar (霞の柱, pointer 1)** | the blade raised straight up as the heels rise (kendo's *furikaburi*, seen in suburi); held at the top (tame, **the tip is the only still point**), then the drop. The cut is the arrival, not the raise. | C (S11, S8) + D |
| **Wave (白霞の波, pointer 2)** | a level slide-out with the whole arm and the hips turning behind it (dō line widened); ends with the arm and blade one line, held; nothing else moves. | C + D |
| **風化 (pointer 3)** | the tip lays on him (a seme contact, the kensen touch of Sakudō's pressure, S9: lightly touch, do not push), the press = tame on contact, the crumble a wrist-and-hips turn that draws back (引き). | C (S9) + D |
| **AS** | the shorter, quicker version of its pointer's stroke from the recovery; a half step; the stop is shorter than the NS's. | D |
| **Rhythm** | long charge = tame (still, kensen on him, the blade as the one still point); release 2-3 f over a wide arc *on a long slow root travel*; hold 2-4 f (most), 25-40 f (J5); thaw slowly. | D |

## 7. What contradicts the current style card (`../style.md`)

1. **Card zero rule 2: "no tremble, a calm coil".** Consistent with tame (balance kept, breath suspended, S8), but "dead still"
   is too strong: S8 says "suspension, not a halt"; keep the breath-sized motion, which the card already allows (rule 2
   note). **No contradiction, a reinforcement.**
2. **Card rule 3: reach is drawn by a slide-in.** Strongly supported (S2: 90% of a strike is the push; a mean 0.63 m centre
   shift). But it implies the *slide should be longer than the arm's motion in time*: on a real strike the push is 40+ f
   and the arm is a few frames at its end. Our 2-3 f release on 8-14 f of slide is a compression; fine, but **a 3-4 f slide
   will read as a teleport, not a glide** (D).
3. **Card rule 7: free hand within a forearm of the trunk.** Supported (the iai free hand is on the saya at the hip). A
   stricter version that sources support: it goes *back* with the cut, it does not hover forward. The Bankai's two-hand
   moves are fine.
4. **Card Bankai rule 2: "barely steps; no lean".** Kendo sources say the strike carries the body forward as one (気剣体一致);
   the "no lean" part matches S10 (a forced strike leans the upper body forward = worse). **Consistent.**
5. **Card Bankai rule 3: end pose holds 2-4 f.** Zanshin in iai and kendo is a *stated pause* (S6, S14), longer than 2-4 f in
   practice; for a frame budget the 2-4 f is a compression. J5 and the passes should hold longer (see §5-6).
6. **Card zero rule 11: AS "quick stroke, shorter coil than the NS".** Consistent with S8 (tame shortens with experience); no
   source asks for a *visible* difference beyond that.
7. **Nothing found that contradicts the card's themes.** The card is more stylised than any source (stillness that strikes
   is the iai idea); it does not conflict.

## 8. Gaps to close (if the look needs more)
- Watch an iaidō nukitsuke and a kendo men / kote in slow motion and write the real phase times (this pass has no video).
- Find a measured one-handed cut (nitō katate-men, iai's single-hand chiburi) and a kodachi reach number.
- Read the Budokan Katori booklet text (`tankoubon37.pdf`, URL 404 at fetch time) and a Tenshin-ryū nukiuchi page.
- S1/S3 numbers beyond abstracts; kote and tsuki times.
