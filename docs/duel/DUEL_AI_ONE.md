# One CPU brain for every kit (2026-12-22, stages 1 and 2 done; stage 2: §5)

The user: 「Push 後幫我思考如何製作一套統一的 AI」. The proposal: one brain, the kits only data; staged, each stage passed before the next, CPU
matches allowed for "new brain against old" and for the difficulty ladder (not for tuning a kit's strength). The user: 「好」.

| Stage | What | Passes when |
|---|---|---|
| 1 | Yamamoto plays the new brain (he had no strategy to lose) | clearly beats today's Yamamoto; no dropped frames on a phone |
| 2 | the other kits, their exchange after a cancel first | beats each one's old CPU |
| 3 | every decision; the opponent model learns the player's habits | each difficulty ≥ 70:30 over the one below |
| 4 | the style code (~4,200 lines of `cpu/`) and the strategy tables go | the user finds it better in play |

It replaces the plan of DUEL_AI_MCTS (whose goals stand: 「全部決策，移除風格 CPU」, habits kept across matches in the browser).

## 1. How it plays (`rs/duel-sim/src/cpu/one.rs`)

- **The generic core CPU plays on**, step by step (`core_ai::generic`, `cai_clash`, `cai_xch_step`, `cai_finish`); its strategy, style and
  old MCTS neutral are off for this side.
- **Beside it, one question at a time**: the match as it is at step T is kept; every entry of one list is played forward in the full sim
  from there, pressed at T + BRAIN-DELAY, 130 steps on; the score is his gain in health (Konpaku + 1.5 x the Reishi bar + 0.3 x each full
  gauge) less the opponent's. UCB1 shares 28 rollouts over the delay's steps. The answer is pressed when it is due if it beats "the CPU's
  own play" (entry 0) by 0.05; then the next question.
- **One list, no kit and no state in it**: nothing, J, SP, SP held (the Kikon), Hoho, steps, walks, a run in, a wait, Burst, awaken, the
  pointer left / right. What a button does (a link, an AS, an SA, nothing) is the sim's to say, so a new kit needs no code, and gauges like
  Yamamoto's heat count without being named.
- **He never stands still to think** and never plays worse than the generic CPU by design: both causes of the ungated full-sim search's
  0 of 80 (DUEL_AI_MCTS).
- **Fair**: an answer uses what was true a reaction time ago. The delay counts his own steps, so a hitstop or a slow motion gives no extra
  time (the first build counted ticks: a cancel's slow motion let him react almost at once). The opponent in the rollouts is a fresh
  stand-in brain: neither a CPU's rolls nor a human's hand is read. `tests/one.rs` `it_never_sees_past_its_reaction_time`: another hand
  played from step T changes none of his presses before T + 8 (HARD); with the delay cut by 3 the test fails.
- Who: `Match.one` per side, set at a match's start from `Rulings::one_brain` (the page's rulings; off for the answer key): Yamamoto.

## 2. Settings (`one::Cfg`; tuning.json keys when they are final)

| Setting | Value | Measured |
|---|---|---|
| rollouts a question | 28 | under one per entry it falls apart (14: 31-55 %); 17 already wins 98-100 % at NORMAL; not a difficulty lever |
| horizon | 130 steps | 30 / 60 / 90 / 130 at 2 rollouts a step: YH 56 / 54 / 92-98 / 98 % |
| UCB 0.5, margin 0.05 | | no clear effect at 0.25-1.0, 0-0.15 |
| **focus**, the chance he thinks at a question | EASY 0.35, NORMAL 0.6, HARD 1.0 | the difficulty lever: smooth from 0.15 to 0.8; a lapse is the generic CPU's play, and costs nothing |

The reaction delay stays `*AI-DELAY*` (24 / 14 / 8). Slower by 8 and 20 steps (NORMAL, focus 1, horizon 60) YK falls 100 → 92 → 54 %: a
brain that peeked would not.

## 3. Results

`duel-tools arena` (new: win rates of page-play CPU matches; P1's share).

200 seeds a cell, both sides at the row's difficulty; "old" is today's Yamamoto (seeds 5001-), "new" the settings above (seeds 9001-):

| Yamamoto against | K old | K new | I old | I new | H old | H new | old Yamamoto, new |
|---|---|---|---|---|---|---|---|
| EASY | 16 % | 87 % | 8 % | 85 % | 7 % | 92 % | 98.5 % |
| NORMAL | 23 % | 97 % | 19 % | 100 % | 6 % | 89.5 % | 99.5 % |
| HARD | 30.5 % | 98.5 % | 38.5 % | 99 % | 3 % | 83 % | 100 % |

The ladder, new against new (YY): HARD over NORMAL 99.5 %, NORMAL over EASY 100 %.

- **Any kit, no change** (focus 1, horizon 60, 48 seeds): KK 100, II 100, HH 100, KI 94, IH 69, HK 58 % against their own CPUs with
  tables and styles: stage 2 is open.
- **Its weak spot**: an opponent unlike the stand-in, with lapses on. The button-masher as Kenpachi beat NORMAL (focus 0.4) 74 of 100; at
  focus 1 NORMAL wins 75 %, HARD 300 of 300. Stage 3's opponent model is the cure.
- **Cost** a frame, one side: wasm32 under node on the desktop, HARD avg 0.27, p99 0.60 ms; NORMAL (focus 0.4) avg 0.08, p99 0.34 ms.
  **A phone is not measured** (`?perf`). Wasm and native play the same match. 0 allocations a frame (`page_vs_one_brain_allocates_nothing`).

## 4. Open

- Stage 1 approved after the playtest (2026-12-22): 「非常好玩！」. No word yet on each difficulty against a person.
- A phone's frame time.
- `Cfg` into tuning.json when stage 2 has settled it; the strategy personality weights (the user picks per kit) once the brain is accepted.

## 5. Stage 2: every kit (2026-12-23; approved after the playtest: the user, 2026-12-25, 「順暢，體驗都不錯 請繼續」)

`Match.one` is on for every CPU of VS CPU and CPU VS CPU on the page. No code a kit: Rukia's frost and cold came in by the merge alone.

- **The fault** (found because twice the rollouts played *worse*, 56 against 28): sequential halving spent its last few rolls on the first
  answers of the list, and `best` compared only answers with as many rolls as the CPU's own play. So the last choice was "nothing" against
  J, whatever had looked best. Now every answer still alive is compared. `halving_is_fair_to_every_place_in_the_list` fails on the old rule.
- **The stand-in**: half the rollouts give the opponent his kit's strategy for the pairing (`good` 0.5: a good player of it), half the
  generic play. Neither reads anything of the real opponent. All of them good is no better and is worse against a masher at EASY.
- **The habits model is out** (kept on the local branch `wip-habits`): its share of the rollouts was drawn from `crn_seed`, which is always
  small, so it played in all of them; with the draw mended it gives nothing (I-H HARD 98 -> 73 %). Stage 3 starts from a mended search.
- **Settings** (`Cfg`): horizon 130 -> **70** steps, margin 0.05 -> **0.02**, focus EASY 0.35 -> **0.5**, NORMAL 0.6 -> **0.7**, HARD 1.0;
  28 rollouts as before. Horizon and margin were swept before the fault was mended, not again after it.

100 seeds a cell (5001-), row's fighter (P1) old brain → new, against the same old CPU of the column, % won by P1:

| | K | I | H | R | Y |
|---|---|---|---|---|---|
| EASY K | 45 → 85 | 97 → 100 | 100 → 96 | 78 → 100 | 87 → 100 |
| EASY I | 4 → 36 | 46 → 95 | 71 → 81 | 77 → 100 | 97 → 100 |
| EASY H | 3 → 4 | 23 → 87 | 53 → 93 | 89 → 100 | 87 → 100 |
| EASY R | 22 → 68 | 27 → 86 | 23 → 81 | 53 → 94 | 68 → 98 |
| EASY Y | 16 → 88 | 9 → 53 | 6 → 81 | 34 → 91 | 43 → 100 |
| NORMAL K | 54 → 99 | 55 → 100 | 90 → 99 | 74 → 100 | 69 → 100 |
| NORMAL I | 31 → 93 | 46 → 100 | 21 → 92 | 59 → 100 | 84 → 100 |
| NORMAL H | 10 → 77 | 79 → 100 | 54 → 100 | 93 → 100 | 94 → 100 |
| NORMAL R | 22 → 93 | 43 → 98 | 17 → 94 | 51 → 100 | 61 → 100 |
| NORMAL Y | 15 → 100 | 13 → 100 | 6 → 97 | 25 → 100 | 43 → 100 |
| HARD K | 48 → 100 | 30 → 100 | 26 → 100 | 60 → 100 | 71 → 100 |
| HARD I | 79 → 99 | 50 → 100 | 11 → 98 | 34 → 100 | 69 → 100 |
| HARD H | 75 → 100 | 90 → 99 | 42 → 100 | 66 → 100 | 95 → 100 |
| HARD R | 35 → 100 | 70 → 100 | 31 → 100 | 43 → 100 | 73 → 100 |
| HARD Y | 26 → 100 | 38 → 100 | 3 → 99 | 28 → 100 | 40 → 100 |

- 74 of 75 cells rise; K-H EASY 100 → 96 is inside the noise. Weakest left: Hisagi against Kenpachi at EASY (3 → 4 %).
- The ladder, new against new, five mirrors: NORMAL over EASY 100 %, HARD over NORMAL 98-100 %.
- Against a button-masher (Kenpachi), EASY / NORMAL / HARD: K 76 / 100 / 100, I 54 / 100 / 100, H 57 / 99 / 100, R 10 / 72 / 100,
  Y 21 / 95 / 100 %. **Open**: EASY Rukia and Yamamoto lose to a masher.
- Cost a frame, both sides thinking, native on the desktop: NORMAL avg 0.09-0.14, HARD avg 0.19-0.31, p99 0.43-0.79 ms. A phone is not measured.
- **LEARNING CPU does nothing for now**: it adjusted the old CPU's strategy choice (HARD, against a person), which the new brain does not play.
  Asked 「你可以接受 LEARNING CPU 先停用到第 3 階段嗎？」, the user: 「接受」. The setting and RESET LEARNING stay on the menu; the manual says it is paused.
- The stand-in still plays the strategy tables and styles, so stage 4 cannot delete them before `good` has another source.
- Checked: duel-sim / look / app tests, clippy, page-smoke 18/18. Not yet: the user's playtest, the full gates.
