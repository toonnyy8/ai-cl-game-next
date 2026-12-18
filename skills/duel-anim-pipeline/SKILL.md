---
name: duel-anim-pipeline
description: Use when producing or reworking a fighter's clips in volume for SOUL DUEL (stances, NA strings, NS / AS segments, Kikon beats) with subagents — especially when a strong model's reviews are the cost, attempts are judged one screenshot at a time, a cheap model is asked to write raw 68-float poses, a reviewer hands back joint angles, failed attempts are thrown away, the same defect is found by eye a third time, or the user asks for a 規劃 / 審核 model with 實作 / 探索 models and 降低成本.
---

# Clip pipeline: a director, cheap animators, and a script between them

## Overview
Built 2026-12-17 from a research review of LLM motion planning (2024–2026), the animation-principles skill set and dream-rsi
(DEVLOG §905; evidence, numbers and sources: `reference.md`). Core principle: **pay for each judgment once, at the cheapest rung
that can make it, then turn it into something free**: a check, a library pose, a labelled example, a line of the brief. **Haiku is the
body**: a Haiku agent runs the batch's loop and Haiku animators write the pose sheets. **Opus is the director**: it plans in words,
removes the obstacles the body hands back, and judges the look on contact sheets. Scripts measure and draw. No model writes pose
floats, and no model is paid to find what a script can measure.

It starts where `duel-motion-style` ends (the style and the per-move table the user approved) and ends where `procedural-ink-style`
verification begins (the real page, the user's eyes). The ledger is REQUIRED `dream-rsi:dream-rsi` (`drsi.py`).

## Roles
| Role | Who | Does | Never |
|---|---|---|---|
| Body | Haiku: one fresh agent per batch (the main session only relays its hand-backs) | fills the briefs from the plan rows, runs the Runner, spawns the cells, records by command, picks finalists by rule, hands back one compact table; stops and hands back `blocked` after two failed cells on the same check | designs, judges the look, edits a plan row or the style card, trusts a cell's claim, drops a failed cell |
| Animator | Haiku; Sonnet for an opener's first attempt or after two Haiku cells under the baseline | one cell = one pose sheet + `proposal.md`, from `assets/cell_brief.md` | edits the repo, reports its own score as the record |
| Director | Opus: a fresh `model: "opus"` agent for each plan pass, review and unblock | the batch's plan in words (a style card, a row per clip: beats, 2–3 directions); the look review on contact sheets (silhouette, whether the weapon reads, the grace of the line); unblocks a `blocked` batch by changing a row or the brief, then the Body re-runs | writes angles, reads a sheet's numbers, sees a single attempt, re-judges what the audit measured |
| Runner | no model: `python3 skills/duel-anim-pipeline/scripts/anim.py` | compile, audit, strip, contact sheet, negatives, install | |
| Fable | not in this pipeline by default | a second read of one disputed verdict, only when the user asks | |

## The ladder (each rung only sees what the rung below could not decide)
0. **Compile** (free): a sheet that does not compile fails with the key and field named.
1. **Audit** (free, 0.1 s): reach, link, rhythm, the tell, the peak on the hit, the recovery, floor, joint and root range, jump, twinning
   (`reference.md` "The audit"; limits set from the 264 shipped move clips, `anim.py calibrate`).
2. **Strip** (free): the blockout picture, made from the same FK dump as the audit.
3. **Animator cell** (cheap): at most 4 tool runs, then it stops and says why.
4. **Director review** (Opus, dear): finalists only, 3 strips an image, one call a group. Coarse questions and the look only.
5. **The real page** (40 s a shot): once per group that passed, `?data=dev` after `anim.py install` on a scratch copy of the data.
6. **The user**: the playtest Artifact, once a batch. "Checked by numbers and a blockout review; needs your eyes."

## The loop
1. **Plan the whole batch in one Director pass (Opus)**: a style card (5–10 lines) and a JSON row per clip (`reference.md` "The
   plan row"). The row is written once and read four times: the brief, the audit (move, role, striker, enter), the review's intent,
   the design doc's table. Get the user's 「可以」 on the table (`duel-motion-style`).
2. **Freeze the evaluator (Body)**: note `anim.py calibrate`'s audit version; `drsi.py init --branches 3 --refines 1 --workers 3
   --baseline-score <the placeholder clip's cell score> --eval-command "python3 …/anim.py cell {node_dir}"`. One clip = one round.
3. **Run the round (Body)**: `plan`, `next-batch`, one Animator per cell in parallel. Attempt 0 opens a direction from the row; later
   attempts refine their parent or merge a sibling's keys. The brief carries the measured failures (check id, value, limit), never
   prose advice.
4. **Record what you measured, by command (Body)**: `drsi.py record --cell C $(python3 …/anim.py cell NODE --drsi)` (the score, or
   `--fail-class shape` with the tool's error). Never type a score: the pilot's lead recorded a cell's claimed 0.71 against a
   measured 0.86, and a closed round cannot be corrected. Every cell the policy asked for is recorded. `close-round`.
   **Blocked**: after two failed cells on the same check, or a cell that does not compile twice, the Body stops the round and hands
   back the check ids, values, limits and the rows involved. It does not try a third idea of its own.
   **Unblock (Director)**: reads the hand-back and the strips, then changes the row (a new direction, a `from` source, a sibling's
   keys, a lower target for one beat) or the brief; never a sheet's numbers. The Body re-runs from step 3.
5. **Pick finalists by rule (Body)**: the top cell, and a second only if it comes from another branch and is within 0.05; a cell failing
   a weight-3 check is not a finalist unless the sheet `skip`s it with a reason. Stances also pass `anim.py apart`. **A tie at the
   top** sends every tied cell (one per branch) to the review, never "first on the tie"; a next link that must start before the
   review enters from a pose the tied cells share. **Seeds** (Rukia zero group 1, 2026-12-19: twins named on two pairs): no two
   branches of a round, and no two links of one string, seed their hit key from the same library `{clip, key}`; a row with fewer
   directions than branches runs that many branches, the Body never invents a direction.
6. **Review a group in one call (Director, Opus)** (`anim.py sheet`, `assets/review_brief.md`). `accept` installs; `retake` opens a new
   round for that clip whose brief quotes the fixes (frames, part, defect, want).
7. **Promote** (below; the Director decides, the Body applies), then the real page, then the user.

## Every output is used again
| Output | Used again as |
|---|---|
| Plan row | the brief; the audit's context; the review's intent line; the design doc row |
| Accepted sheet | the clip; the next link's `enter`; `from` sources for siblings; library lines (`anim.py index` reads its `note`s); the committed source of the clip |
| Failed cell | a parent to refine; a sibling to merge from; a world for the allocation policy; its failed check in the next brief |
| `audit.json` | the score; the fix list; the strip's title; the reach table of the design doc |
| Strip | the animator's last look; the review; the user's sheet; a calibration picture |
| Review verdict | the gate; a labelled example for testing a changed review brief or another model; a new check when its defect repeats |
| Accepted sheet + `anim.py break` | three labelled negatives (no rhythm, no wind-up, twinned arms) for free: a reviewer or a new check must catch them before it is trusted |
| Shipped clips | the audit's limits; `anim.py decompile` starting points; the rig's vocabulary (`anim.py vocab`) |
| Closed rounds | the next clips' allocation policy (`drsi.py replay / compare / promote`); the next workspace starts from it (`init --policy`) |

## Promote: the Director never looks for the same thing three times
A `defect` class the Director names on **two** clips is compiled before the third is reviewed:
- **Measurable** (a speed, a distance, an angle, a count): a check in `scripts/audit.py`, its limit from `anim.py calibrate`'s
  distribution, proved on `anim.py break` negatives and on the cells the Director failed. Re-run the open cells (the cache key
  carries the audit version); start the next drsi workspace: an evaluator change does not mix with old worlds.
- **Not measurable** (taste, character): one line in the style card, so every later brief carries it.

## dream-rsi here
- A clip is a round; a batch is one workspace on one audit version. The first clip runs the whole grid.
- **Dreaming is on only with 3 closed rounds of 6 cells or more on one audit version**; before that the grid and the ledger are the
  whole benefit, and say so (the project's own finding: `docs/guides/DREAM_RSI.zh-TW.md` §6). An Opus agent writes the three policy
  rewrites (planning, not a cheap task); the selected policy can only shrink the grid.
- The policy allocates the cheap rung only. The Director's `retake` is a new round, not a score.

## What a review may say
- First a description of each strip **before** its intent is read, then six pass / fail answers, meaning, naturalness and look apart
  (the look question is the Director's aesthetic check: the eye's grace, the weapon's read, the body's line).
- Spans of frames and parts of the body; a `defect` from the fixed list; what should be seen. **No angles, no single joints, no
  left / right calls from one row**: a strong vision model agrees with people on the coarse read and not on the parts
  (`reference.md` "What the reviewer is good at"), and finds more errors than it can fix.
- Before a changed brief or another model reviews for real: run it on accepted strips and their `break` negatives; it must pass the
  first and fail the second.

## Status
One pilot clip (`reference.md` "The pilot"): the cell loop, the audit, the strip, one blind review and one promotion ran; a whole
group's review, a retake round, the real page, stances, cinematic beats and dreaming have not. Treat the limits as first settings.

## Red flags
- An Opus call on one attempt, or a screenshot of the page per attempt.
- The main session running the loop itself (it relays; the Body runs it, so the expensive model stays out of the loop).
- A Body that keeps trying its own ideas after `blocked` instead of handing back.
- A model running the tools: the Runner is a shell loop.
- An animator handed the design doc instead of a filled brief, or typing radians.
- A fix note with degrees in it, or "make it better".
- A failed cell deleted, left unrecorded, or recorded with the score its proposal claims.
- Prose advice from earlier attempts pasted into a brief (the dream-rsi paper's own ablation: it hurt both arms).
- A check loosened so a clip passes; a `skip` without a reason; a new check not tried on negatives.
- A limit invented at the desk: limits come from `anim.py calibrate` over shipped clips.
- The audit read as taste: it is a floor (shipped clips fail some checks too, `reference.md`).
- A clip installed into `rs/duel-data/data` before the review, or without `duel-tools repin-data` and the fast checks after.
