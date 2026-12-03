---
name: sim-balance-gates
description: Use when changing game rules, frame data, damage, reach, tuning knobs or CPU AI in a deterministic game sim, before calling the change done — or when match pacing, win rates, awaken/transformation balance, seed-gate medians or reference hash lines move, or a CPU behaviour needs measuring.
---

# Gating a deterministic game sim

## Overview
A balance change is done when **measured** gates pass, not when it compiles. The exemplar (SOUL DUEL, this repo) runs a
fixed-step sim with a split RNG, so a seed replays the same match bit for bit, natively and in wasm32; every gate below relies on
that. Since M6 the game is the Rust port (`rs/`); the frozen Lisp build is its answer key (`build/oracle`, AGENTS.md "Tests and
gates"). Kenpachi, Ichigo, Hisagi and Yamamoto play: `duel-tools cvc --pairs` names a pairing by two letters (`ii,ik,kk` G2's three,
`kh,hk,hi,ih,hh` Hisagi's, `yk,ky,yi,iy,yh,hy,yy` Yamamoto's; the list is `PAIRS` in `rs/duel-tools/src/cvc.rs`, each with its
seed). A new roster member's pairings join that list. Details, numbers and evidence: `reference.md` (much of it the Lisp build's,
on `lisp-archive`); the project's current policy text: `docs/duel/DUEL_GAMEPLAY.md` "Gate policy".

## Since 2026-10-29: no balance gates unless the user asks
- The user: 「以後不用跑平衡測試」 (DEVLOG §468). The seed / pacing gate, the edge rerun, the awaken A/B and the CPU score run
  **only on request**, and their tools left `main` with the Lisp (on `lisp-archive`): asked for one, port it first (a seed loop over
  `duel-tools cvc`'s matches) and say so. Every change still runs `cargo test`, clippy, the page build, `page-smoke.sh` and the
  CPU-match check (`duel-tools cvc --check`).
- The user: 「以後要測什麼招式就直接寫好指定的控制腳本，如非必要就不再依賴 CPU 賭機率」. Test a move with a **scripted scene**: both sides'
  inputs are keys in `tests/scripts/duel.py` (e.g. `duel-hisagi-bankai.json`, run with `tools/run.mjs DIST --script`; a new script
  needs its row in `tools/port/script-flags.json`), or a debug setup.
  Each scene puts the distance and pointer in place, presses, and reads the combat log (`[tick] P1 … HIT n`, the kit's own log lines).
  Add a distance / state probe every 2–3 f when a link or a reach is in question.
- **The presentation-only proof** is that scripted smoke: its `grep -E "^\[ *[0-9]+\]|^duel hash"` lines must be identical to a
  baseline saved before the change, and `duel-tools cvc --check` must pass. A baseline is void once anyone changes the sim, a parallel session
  included (a shared gauge rescale moved every hash line). Regenerate it from current `main` before you compare.

## Implement so it can be audited
- One knob: a key of `rs/duel-data/data/tuning.json`, typed once into `Knobs` (`rs/duel-sim/src/knobs.rs`); after the edit
  `duel-tools repin-data`. The JSON holds no docstring, so old → new value, date, who decided go in the design § and the DEVLOG.
  Never bury a number in code; never retune other knobs to compensate for a deliberate change of the user's.
- A chance of 0 must not roll; instrumentation counts, never rolls; side systems get their own RNG.
- Encode geometry/frame relations as host-test invariants (e.g. grab reach < every light-attack reach; art reach
  within ±0.15 m of the hit volume).

## The gate stack — run every layer the change touches
(`T` = `rs/target/release/duel-tools`; the full list with today's numbers is AGENTS.md "Tests and gates".)
| Layer | Exemplar command | Pass |
|---|---|---|
| Host tests | `cd rs && cargo test --workspace --release` (`-p duel-sim --test triangle`, `sp`, `<char>` …; the key's tests read `ORACLE`) | 0 failed |
| CPU matches (the key) | `$T cvc --check docs/bevy/cvc-tag.txt`; `--pairs kh,hk,hi,ih,hh --check docs/bevy/cvc-tag-h.txt`; `--pairs yk,ky,yi,iy,yh,hy,yy --check docs/bevy/cvc-tag-y.txt` | 88 / 193 / 224 lines identical; a change the user asked for that moves them: the baseline row below, and the moved row retired in `docs/bevy/PARITY_RETIRED.md` |
| CPU matches (a requested change) | on the parent commit `$T cvc [--pairs P] --write docs/bevy/ref/cvc-<topic>.txt` (plays as the page: every user ruling on), after it the same with `--check` (follows the file's header) | identical; an intended move rewrites the file with `--write`, commits it with the DEVLOG §, and updates every place a quoted line appears |
| Replay (the key) | `tools/port/replay-gate.sh` (`--live`, `--snap`, `--wasm`; `NAMES="trial-sp-costs …"` for chosen rows) | 83 / 99 OK |
| SP rules | the trial rows `trial-sp-costs`, `trial-sp-kits-<char>`, `trial-sp-xch-r3` / `-r4` (replay) and `cargo test -p duel-sim --test sp` | every row OK; every check passes |
| Seed / pacing gate, edge rerun, awaken A/B, CPU score | on `lisp-archive` only (no Rust port); their pass rules, for a port: every match K.O., cross-pairing medians 125–210 s (mirrors may exceed), a 20-seed median outside rerun at 60; the never-awaken side ≥ 20/60 on three streams | only on the user's request |
| Shipping build | `tools/port/build-web.sh duel-app dist/rs-release release` last | `index.gzip.wasm` newer than every edited source |

Match time excludes every cinematic since 2026-10-08 (`MATCH-PLAY-TICKS`, the frames the match timer ran). The 125–210 s window
was measured with them; medians now read 30–60 s lower (DEVLOG §134). A presentation-only change must leave the scripted smoke's
log and the CPU-match lines byte-identical to a baseline saved before it.

Scope: a change inside one character's files, or a shared hook only he uses → his pairings (Ichigo `ik,ii,hi,ih,yi,iy`; the
user, 2026-10-27, DEVLOG §424); shared rules (combat, fighter, core_sim, cpu/core_ai, rules, knobs, kit) → all of them. A
touch-only change (the recogniser, the phone's mapping) moves no sim gate: `duel-tools` has no touch; check it with
`cargo test -p duel-look --test touch` and `run.mjs --mobile`. ASSIST and the old learner left `main` with R4 (branch
`frozen-modes`). Take a baseline on the parent commit (`git worktree add` → run the same gate) whenever you need to attribute a
shift.

SP (DUEL_SP, since 2026-11-13): NS / AS segments pay from the flash-step gauge at start, priced from their damage (damage x 0.4,
rounded to 5, 10-60, x the `sp-cost-mult` of the kit's `core`: `duel_sim::sp::sp_cost`). In the Rust build the price is data: the Lisp computed
it at registration and the extractor stored it as each form's `sp` map in `rs/duel-data/data/kits.json` (`kit::kit_sp_cost` reads
it), so a damage change must update that map by hand (compute it with `sp_cost`), then `repin-data`. The host test
(`rs/duel-sim/tests/sp.rs` `sp_table`) pins every route total and fails first; DUEL_DESIGN §5.1's tables were generated by a Lisp
tool (on `lisp-archive`): update them from the map. The sim's SP rules (a short gauge scales the damage, a later NS segment at 0 is
refused, refunds, gains, the breakthrough, waves in the triangle) are proved by the trial traces (`trial-sp-*`, exact `SP` /
`BREAK` / `refund` log lines) and `duel-sim/tests/sp.rs`, not by CPU matches; the CPU-match lines move with any SP rule (the CPUs read the
gauge): a requested change gets a `docs/bevy/ref/` baseline, no balance gate.

## When a gate fails
1. Measure where the time/wins go (counters, logged runs: one log file per process).
2. Pull the design's named lever; record what was tried and dropped, with numbers.
3. Still failing → **stop and report to the user** with before/after numbers and 2–3 options. Do not quietly retune
   unrelated knobs. If the user accepts, quote their words and date in the gate policy, the design §, the DEVLOG
   and the commit.

## Noise (read numbers with it)
20 seeds ≈ ±2 wins, ±5 after any extra RNG roll reshuffles the stream; 60 seeds ≈ ±4. A/B on one stream overfits →
three disjoint streams. Choose a setting by "every constraint satisfied", not by the single best number.

## CPU AI rules that keep recurring
- A rule that reads input timing (a hold, a confirm window) changes the CPU's outcomes through its press lengths: check the CPU
  before blaming the rule (a 12-frame Kikon confirm moved IK 191.9 → 201.1 s until the CPU held through it; then identical).
- A reaction slower than the threat never fires → decide from what the CPU feels at once (its own state), read the
  opponent through the perception delay.
- Roll once per event, never per step (a per-step chance is a certainty).
- Use the real distance for the CPU's own movement, the perceived one for the opponent's intent.
- A held button can suppress the reflex path; add explicit exceptions.
- Every new mechanic gets a CPU rule (EASY ≤ NORMAL ≤ HARD chances) and a measurement (counts of uses and outcomes).
- Freeze the rules before a dream-rsi CPU search; each rule change mid-search forced a re-freeze and a 3-way merge of every cell.
- Feel numbers (dash distances, slow-motion scales) churn in playtests: settle the unit and trigger first, then tune by play, not by gate cycles.

## Report template (design §, DEVLOG, commit)
"cargo test N passed / 0 failed; clippy 0 / 0 / 0; cvc 88 / 193 / 224 identical (or: the docs/bevy/ref baseline identical /
regenerated, rows retired); replay 83 / 99 OK; page-smoke 18/18". A balance run, when asked: "Gate (native, 20 seeds): all N K.O.;
cross medians a–b (list); mirrors (list); [60-seed rerun]; A/B rows (all ≥ 20)". A change claimed inert shows bit-identical rows.
