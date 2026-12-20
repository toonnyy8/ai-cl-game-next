# duel-anim-pipeline: evidence, formats, numbers

The user's request (2026-12-17, DEVLOG §905): 「請結合上面列出的資料與 dream-rsi 的流程創造一個由高階視覺審核/規劃模型（opus, fable 等等）
與輕量實作與探索模型（sonnet, haiku 等等）構築的遊戲角色動畫製作 skill，請進可能增加每次子產出的利用價值以減少製作過程中所花費的成本。」
The material: a research review of LLM motion planning 2024–2026 (committed as `docs/research/anim-pipeline/llm-motion-planning-2024-2026.zh-TW.md`),
`github.com/dylantarre/animation-principles` (MIT, © 2024 Dylan Tarre; read at 8359713), and the `dream-rsi` skill.

## Why it is shaped this way (the review's findings, as design rules)

| Finding (source, grade) | Rule here |
|---|---|
| An LLM that outputs joint values directly does poorly; the working systems have it write an intermediate form that an executor runs (UniHSI's chain of contacts, ICLR 2024; LaMoGen's LabanLite, CVPR 2026; Programmable Motion Generation's constraint code, CVPR 2024) | Three layers: plan row (words) → pose sheet (sparse named degrees on frames) → clip (compiled). No model types pose floats |
| Vocabulary must be what the executor knows (CoMA rewrites prompts to dataset terms, preprint) | `anim.py vocab`: each joint axis's measured effect on this rig, in every brief; unknown joints fail the compile |
| Direction (front / back, left / right) is every VLM's weakest axis; BABEL's own labels mix observer and character sides (NextMotionQA, 2026 preprint) | The fighter's own directions everywhere; the strip labels each row and colours right red, left blue |
| A VLM judge agrees with people on the coarse read (Cohen's κ 0.70, system r 0.966) and not on per-part detail (κ 0.10, system r −0.146); it finds 76.8 % of bad segments and fixes 44.9 % (same paper, one study, 60 raters) | The Director answers coarse pass / fail questions and names spans and parts; it gives no angles; details belong to the audit |
| Foot-skate and penetration metrics track human judgment weakly (PP-Motion, ACM MM 2025: PLCC 0.219 / 0.169) | The audit is a floor, never the verdict; a clip at 1.00 still goes to review (the pilot's first 1.00 had a snap-back the Director would fail) |
| Describe first, then judge; meaning apart from naturalness (the judge prompt of "Video Models are Excellent Motion Models", preprint) | `assets/review_brief.md` Step 1 / Step 2, five separate answers |
| Generate → assess → refine in a loop helps, and more rounds keep helping (IRG-MotionLLM, ECCV 2026) | Refine cells read their parent's measured failures; at most 4 tool runs a cell, a `retake` is a new round |
| Constraint code from an LLM goes wrong on inequality direction and surplus constraints (Programmable Motion Generation) | A new check is proved on `anim.py break` negatives and on the cells the Director failed before it counts |
| Shipped games let the model choose and the engine move (PUBG Ally, inZOI) | The clip the page plays is compiled data; nothing here runs in the match |
| Community skills that work measure and look for themselves (keyframe-coach's audit script and two-camera check; an n = 1 demonstration) | `anim.py cell`: compile, audit, strip in one command |

Not verified by anyone: that this division of work between a strong and a cheap model beats another (the review says so itself).
What is measured here is the pilot below.

## The twelve principles: who checks which
From the animation-principles set (its `game-development`, `game-designer`, `problem-diagnosis`, `anticipation-payoff` skills), mapped
to this rig. A = the audit, D = a Director question, P = the plan row must say it, — = not this pipeline's.

| Principle | Here | By |
|---|---|---|
| Anticipation | the tell: a held pose against the strike's direction, openers S ≥ 14 | A `tell`, D wind-up, P a beat |
| Timing | S / A / R are the move's; inside them slow charge, 3–5 f held coil, 2–3 f release (`duel-motion-style` "Rhythm") | A `rhythm`, `peak_on_hit`; D rhythm |
| Slow in / slow out | eased keys; `snap` only for keys a frame or two apart | A `jump`; D "settles, not a dead stop" |
| Staging | the hit pose open from the match camera (the CAM row) | D reads |
| Exaggeration | poses pushed past the plain ("20–30 %" is the set's rule of thumb) | D reads; P the beat's words |
| Arcs | the striker's trail (the PATH panel): a swing curves, a thrust is straight on purpose | D rhythm / its own |
| Follow through / overlap | a recovery that overshoots and settles; hips, then shoulder, then arm | D rhythm; P "leads" |
| Secondary action | the free hand, the head | D its own; twinning is its failure: A `twinning` |
| Solid drawing | volumes and limits are the rig's | A `joint_range`, `floor` |
| Appeal | the style card: the character in the stance and the habits | D its own |
| Straight ahead / pose to pose | pose to pose only: the sheet is keys | by construction |
| Squash and stretch | a `:pose` look hook about the feet, never along the facing (`duel-motion-style`) | — |

The set's diagnosis table is the Director's `defect` list read backwards: floaty → `flat-rhythm`, `dead-stop`; stiff → `twinning`,
`stiff-trunk`; unclear → `closed-silhouette`, `no-anticipation`; boring → `flat-rhythm`, `off-style`.

## The plan row (the Director writes one per clip)
```json
{"clip": "ru-s-shunpo-thrust", "body": "rukia", "weapon": "sode-no-shirayuki", "move": "rukia/base/ru-n2a",
 "role": "opener", "striker": "tip", "enter": {"clip": "ru-s-stance", "frame": 0},
 "frames": {"S": 18, "A": 3, "R": 18, "length": 39, "reach": "the tip 2.0 m from her centre on f18-f20 (within 0.15)"},
 "intent": "one or two sentences a stranger could check against a picture",
 "beats": [{"f": "5-15", "pose": "what the body is doing, in words; which part leads"}],
 "directions": ["a way in, a few structural words: what to start from, where the reach comes from"]}
```
`role`: `opener` (must carry a tell), `link`, `ender`, `stance` (a loop), `beat` (a cinematic pose). `striker`: `tip` or a joint
(`hand-r`, `foot-l`). `enter`: the pose the clip starts from (a link's is the frame its predecessor is left on). One direction per
branch; directions differ in structure, not in adjectives.

## The pose sheet (`scripts/sheet.py`)
The fields are in `assets/cell_brief.md`. Rules the compiler enforces: `f` 0 first and never going back; known joints and rig
groups (`arms`, `knees`, …) only; `[flex, twist, side]` degrees or one axis by name; `root` r / u / f metres, yaw / pitch degrees;
marks inside the clip. `f` is game frames: the compiler multiplies by the move's `clip_speed`, so the animator never sees it.
`skip: {check: reason}` leaves a check out of the score and prints it as skipped (a hazard's reach drawn by a look, a ground slam's
tip under the floor). Round trip (`decompile` → `compile`) of the 264 shipped move clips: worst error 8.5e-6.

## The audit (`scripts/audit.py`, `limits.json`)
Everything comes from `duel-tools clip-fk` (`rs/duel-tools/src/clip_fk.rs`): the page's own `sample` and `pose_fk` at 60 Hz with
the rig's `key_ease`. Its reach equals the frozen `art.rs` rows (Yamamoto's Bankai: j1 1.52, j2 1.59, j3 1.71, as4 2.44 / 2.40,
sa 1.96 / 2.00).

| Check (weight) | Value | Limit | Shipped pass |
|---|---|---|---|
| `reach` (3) | the striker's farthest point in the active frames − the hit volume's end (cap: ahead; arc: radial) | ±0.15 m (the project's rule) | 55 % (hands, looks and hazards strike in many: declare `striker` or `skip`) |
| `aim` (3) | the worst active sample's distance outside the row's band: the striker's height above the floor (m) and \|sideways\| / forward from her centre in frame 0's facing; a hit on the wrong line (overhead, sideways) scores 1.0 on `reach` | 0 (inside both bands) | not calibrated: the limits are the row's own `frames.aim` `{height: [lo, hi], side: [lo, hi]}` (either key may be left out), copied into the sheet; absent = reported skipped. Promoted 2026-12-19 from two Director reviews of Rukia's zero J2 |
| `tip_at` (3) | stances, frame 0: the tip against her pelvis's plane (`front` / `behind`, forward = -z) and its height | 0 (right side, tip at or under `y_max`) | not calibrated: the row's own `tip_at` `{side, y_max}` (either may be left out), copied into the sheet; a stance without it is reported skipped. Promoted 2026-12-19 from two stance reviews |
| `joint_range` (3) | channels (joint angles, root r / u / f) outside the shipped range widened by a tenth and 3° | 0 | 100 % by construction |
| `floor` (3) | the lowest joint | ≥ −0.12 m | 95 % |
| `rhythm` (2) | peak striker speed in S−3..S ÷ the startup's mean, S ≥ 10 | ≥ 2.0 | 84 % (median 5.4) |
| `tell` (2) | longest run of frames with every joint under 0.05 m a frame and 0.10 m or more away from frame 0's pose, inside the startup; openers | ≥ 3 f | 74 % (median 4) |
| `link` (2) | frame 0 against the `enter` pose, the farthest joint | ≤ 0.12 m | not measured on shipped clips |
| `loop_seam` (2) | last key against first, loops | ≤ 1e-4 | 100 % |
| `peak_on_hit` (1) | the striker's fastest frame | in [S−4, last active] | 65 % (multi-hit moves, flourishes) |
| `settle` (1) | the recovery's peak striker speed ÷ the release's (S−3..S), S ≥ 10 | ≤ 1.0 | 80 % (median 0.47); promoted from the pilot's review |
| `jump` (1) | the fastest joint in one frame away from the hit | ≤ 1.2 m | 95 % |
| `foot_slide` (1) | a low foot's horizontal step in a frame | ≤ 0.30 m | 95 % (a weak check: it only catches the gross) |
| `twinning` (1) | share of frames with the arms mirrored within 0.08 m | ≤ 0.6 | 88 % |
| `root_yaw` (1) | the largest root yaw | ≤ 300° | 93 % |
| `tell_hold` (3) | a row with `frames.tell` T (= S−3, the frozen frame of a 按住 row): the fastest joint's step on T−1..T ÷ 0.05 m (still) and 0.024 m ÷ the slowest step on T+1..T+3 (moving on each of S−2..S); value = the larger, capped at 99 | ≤ 1 | `release_move_min` 0.024 m = the median, over 278 shipped strikes, of each strike's slowest step on S−2..S (`anim.py calibrate`: 0.024; the per-frame p25 pooled over S−2..S is also 0.024, p50 0.289); the still side is `hold_speed` 0.05. Promoted 2026-12-20 from the re-cut review of Rukia's zero J2 / J3 (J3: still to f8, then a one-frame pop). Skipped without `frames.tell` |
| `trunk_release` (2) | strikes (role opener / link / ender): max(the pelvis's turn S−3..S, from the hip line's heading, ÷ 10°; its drop ÷ 0.024 m) | ≥ 1 | `trunk_turn_min` 10° and `trunk_drop_min` 0.024 m = the p25 of the shipped strikes that move that channel at all (191 of 278 turn, 118 drop; shipped pass 74 %). Weight 2, not 3: arm-only strikes are legal (about a quarter of shipped strikes keep the pelvis still), so it is a floor, not a verdict. Promoted 2026-12-20 from the same two reviews (J2: hips still f3–f15) |
| `measure` (3) | the row's `frames.measure` list, copied into the sheet whole: `{what, frames: [a, b], part?, min? max? band?}`; `what` = `wrist_to_blade` (the part's distance to the hand-r → tip segment, m), `part_y` (height), `root_forward` (the root's f channel), `body_speed` (the fastest joint's step), `tip_side` (the part's (default the tip's) offset to her right of the pelvis in the fighter's facing, m; − = her left; `side` the same, `forward` toward him, `part_y` without a part the tip's height: a cut across the body, promoted 2026-12-20 after two J5 cells ended on her right); value = the lines outside their bound | 0 | not calibrated: the row's own numbers (J3's left wrist ≤ 0.25 m on f9–f15; the frozen tell's body_speed ≤ 0.05). The plan's prose `measure` stays for the animator; the list is what runs. Promoted 2026-12-20 (the Director's MEASURE lines were read by nobody) |
| `tip_floor` (1) | the weapon tip's lowest point | ≥ −0.5 m | 95 % |

Score = passed weight ÷ applicable weight (0.01 at least: drsi wants positive scores). Limits were set at about the shipped clips'
5th / 95th percentile, except the project's own rules (`reach`, `link`, `rhythm`). The audit's version is the hash of `audit.py` +
`limits.json`; `anim.py cell` caches on it, the sheet and the data's manifest.
**Run limit** (2026-12-20, after both of Rukia's zero J2 / J3 retake cells broke the brief's four runs: J2 about 60, J3 with tuning
scripts looping the audit): every `anim.py cell` run appends a line to `NODE_DIR/runs.log` (`cell`, `drsi`, `lead` or `refused`);
a plain run (the animator's) past `RUN_LIMIT` 4 exits 3 with the reason and is logged `refused`. The Body records with `--drsi`
and checks with `--lead`, the Director checks with `--lead`: logged, never refused. drsi's `--eval-command` stays plain: `drsi.py`
only hands it to the worker, so it is the animator's run and counts. The refusal does not name the flags (the docstring does). A
`refused` line, or a script that imports `audit.py` itself (outside the log; J2 / J3's loops shelled out to `anim.py cell`, so the
counter stops them), is a broken brief: the Body says so in its hand-back.

`anim.py apart` (stances): a pair passes with a mean joint distance ≥ 0.12 m or a tip distance ≥ 0.5 m at frame 0 (first guesses,
not calibrated: the three stances of a shipped form are the test to run first).

## What the reviewer is good at (and the strip's design)
Coarse: is this the action, does the hit pose read, is there a wind-up, is it slow-then-sudden, is it different from its sibling.
Not: one joint, one frame, left against right, foot contact. So the strip shows three labelled views of the same eight frames
(the ends, S−3, S−1, S, the last active frame, the startup's middle), the active frames boxed, the volume's end ticked, and a
PATH panel that puts the rhythm into a still. It is a blockout: stick limbs, no costume, no effects. What only the real page
shows (the costume's silhouette, the ink, the camera in a match) is rung 5.

## dream-rsi: what is taken, what is not
Taken: the branch × attempt grid with "new direction" and "refine / merge" cells; every cell recorded with the lead's own
measurement and a truthful failure class; closed rounds as replay worlds; a policy that only allocates and can only shrink the
grid; no prose guidance in briefs (the paper's ablation). Why it fits clips better than the project's CPU search did
(`docs/guides/DREAM_RSI.zh-TW.md` §5.10, §6: one world, W = 1, a noisy scorer that changed mid-run): a clip is a round, so a form
gives 14–35 worlds; the scorer is deterministic; W = the branch count. Not taken: a score for taste. The Director's verdict gates
and opens rounds; it is not folded into the cell score, so the policy learns where cheap attempts stop paying, not what looks good.

## Who does what (the user, 2026-12-17: 「請以 haiku 為主體，並基於 opus 進行任務規劃、障礙排除與視覺審美等等輔助監工」, DEVLOG §906)
- **Haiku is the body.** The batch's loop (fill briefs, run the Runner, spawn cells, record by command, pick finalists by rule) runs
  in one fresh Haiku agent. The main session only relays its compact hand-back, so the expensive model never runs the loop.
- **Opus is the director.** It writes the plan in words (style card, rows), reviews the look on contact sheets (review brief
  question 6: the eye's grace, the weapon's read, the body's line), unblocks a `blocked` batch by changing a row or a brief, and
  writes the dream-rsi policy rewrites.
- **Why**: in the pilot, the strong-model review was one call per group (74 k tokens) and the cells were 75–86 k tokens each; the
  cost was the loop's own reasoning, so the loop goes to the cheap model and the strong model is called only at the three points
  that need taste or a decision.
- **Risk to watch**: a cheap body may record loosely or keep trying its own ideas after a failure. The guards are the record-by-
  command rule (the score is printed by the tool, not typed), the `blocked` hand-back after two failed cells on one check, and
  the Director reading every hand-back. Not yet tested: the first real batch will show whether they hold.

## The pilot (2026-12-17, one clip, the measured part)
`rukia/base/ru-n2a` (pointer 2's opener, S 18 / A 3 / R 18, reach 2.0 m), which batch 1 plays on the borrowed `ru-thrust`. Files:
`docs/research/anim-pipeline/pilot/` (the plan row, a filled brief, the four cells' sheets, proposals and audits, the blind sheet).
Nothing was installed: the clip the game plays is unchanged.

| Cell | Who | Time, tokens | Reported | Measured by the lead (audit 13e6e5b3) |
|---|---|---|---|---|
| baseline (the borrowed clip) | — | — | — | 0.64: reach −0.345 m, peak off the hit, rhythm 1.12, link 0.25 m |
| b0_a0 (from the old clip) | Haiku | 69 s, 86 k | 0.857, reach −0.387 | 0.86, reach |
| b1_a0 (a lunge from the stance) | Haiku | 33 s, 75 k | 1.00 | 0.91: `peak_on_hit`, `settle` (both closed after this cell showed the gap) |
| b0_a1 (refine) | Haiku | 57 s, 82 k | 0.714 (reach, joint_range) | 0.86: the sheet on disk was not the run it reported |
| b1_a1 (refine) | Haiku | 33 s, 79 k | 1.00, one run | 1.00 |

- **Cost**: 4 Haiku cells (about 320 k tokens, 3 minutes of wall time in two parallel pairs), 1 strong-model review (74 k, 83 s), no
  page build, no screenshot. The plan row was written by the lead (a strong model) in the same pass as the design.
- **The audit is a floor**: b1_a0 reached 1.00 on the first audit while its recovery snapped back faster than its thrust. Two gaps
  were closed on the spot: `peak_on_hit`'s window ended a frame late, and a root offset was outside `joint_range`'s view.
- **A refine can lose**: b0's refine did not beat its parent; the branch that started from the stance won. Both stayed on the ledger.
- **Reports drift**: two of four cells reported a score other than what their sheet measures. The lead typed one of them into
  `drsi.py record` and the closed round could not be corrected: hence `anim.py cell --drsi`.
- **The blind review** (`review_blind.png`, titles hidden; A the borrowed clip, B the finalist b1_a1, C `anim.py break`'s
  no-wind-up negative of B; one fresh Fable agent, `assets/review_brief.md`): C `retake` (`no-anticipation`, `flat-rhythm`): caught.
  B `accept` with three fixes (the coil stays tall, the free hand idle in the hold, a recovery nearly as fast as the thrust).
  A `accept`: the eye did not see 0.35 m of missing reach or the first-frame jump, which is the case for keeping those in the audit
  and for the finalist rule (no weight-3 failure reaches the Director). Its fixes named spans and parts and no angle. n = 1.
- **Promote, once**: "the recovery is faster than the strike" was named on two strips, so it became `settle` (limit 1.0 from the
  shipped distribution; B measures 0.85 and passes, b1_a0 fails). "The coil stays tall" was named on two as well and is not general:
  it goes to the plan row's beat ("sinks", with how far) and the style card.
- **dream-rsi**: one closed round of 4 cells replays to reward −0.025 (auc 0, the beta sweep degenerate): one world says nothing,
  as the skill states. Dreaming is untested here.
- **Not tested**: a whole group in one review; a `retake` round; rung 5 (the real page); stances and `apart`; the Kikon beats; a
  Sonnet animator; whether the result survives the user's eyes.
