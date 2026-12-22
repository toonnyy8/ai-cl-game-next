# One CPU brain for every kit (2026-12-22, stage 1 done)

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
