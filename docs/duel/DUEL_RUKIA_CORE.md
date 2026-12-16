# SOUL DUEL: Rukia on the core system (preparation, 2026-12-17)

Status: **preparation**. This file has the inventory, the port path, the gates and the questions for the user (§7). No code or data has
changed yet.

Rukia is roster 2. She was retired when the core system arrived (2026-10-27). Her code left `main` on 2026-11-12 and now lives on the
branch `retired-kits`. She comes back as a core kit in the Rust game.

The precedent is **DUEL_YAMA_CORE**: Yamamoto's rules were redesigned on the core system first (2026-11-19, still in Lisp), and M4b only
moved an existing core kit to Rust. Rukia has no core version to move, so her rules are designed here and built straight in Rust.

Earlier records, still the source for her look and canon:
- DUEL_RUKIA: the old kit and its awakening's cold gauge.
- DUEL_RUKIA_TYBW: the TYBW look, the dance motion plan, and 霜の層.
- `docs/research/rukia-rework/`: canon looks, canon motion, style refs.
- `docs/research/rukia-cpu/`: the grid-era CPU's catalogues.

## 1. The request (the user, 2026-12-17, verbatim)

> 幫我做移植露琪亞的準備

## 2. What exists

Her last code is `retired-kits` feabc015, from the old system:
- the J1–J3 / K1–K3 grid;
- L, SP1, SP2, I and O;
- 霜の層, and the awakening's −18 / −50 / −273 bands on the cold gauge.

`rukia.lisp` has four `defkit`s (`:base`, `:m18`, `:m50`, `:zero`) and no `:core`. Under the core system K, L, U, I and O are unbound
(AGENTS.md), so **none of her rules carry over as they are**.

| Part | Where | Size | Carries over? |
|---|---|---|---|
| Body, weapons, poses, clips, strikes | `retired-kits:duel/lisp/rukia-art.lisp` | 231 KB: 1 `defbody` (`:rukia-core`), 24 `defweapon`, 81 `defpose`, 33 `defclip`, 62 `defstrike` | **Yes**, as data (§3.1). The TYBW look (DUEL_RUKIA_TYBW §7) and the dance motion (§13) are system-independent. |
| Procedural look code | the same file: 33 `defun-fast`, 17 `defun` | the ribbon, the hem, frost rims, the ice keyline, layer crusts, kidō effects | **Hand port** to `duel-look` (`draw/rukia/`), as M4b did for Yamamoto's fire (M4B_NOTES §6). Only what the new rules still use. |
| Cinematics | `rukia.lisp` / `rukia-art.lisp`: `ru-kikon-cine`, `ru-hakka-cine` (白霞罸), `ru-awaken-cine`, `ru-look-cine` | 4 `defcine` | **As storyboards.** Core Kikons are per pointer (DUEL_CORE §5b), so most need new boards. The awakening and 白霞罸 can be reused. |
| Rules | `rukia.lisp` (27 `defmove`, 17 `defmove-copy`), `rukia-meter.lisp` | 68 KB + 9 KB | **No.** Redesigned on the core system (§5). The ideas can come back: 霜の層, the dances, kidō, the cold bands. |
| CPU | `rukia-ai.lisp`, `docs/research/rukia-cpu/`, `rukia-ai-drsi/` | 66 KB | **No.** The generic core CPU (`cpu/core_ai.rs`) plays any core kit from batch 1 (skill `duel-character`). Her own reads come after the rules freeze. |
| Data in Rust | `rs/duel-data/data/` | | **Missing.** `kits.json` has no `rukia` kit; bodies, clips, poses and weapons have no rows for her. The roster keeps slot 2, and `retired` lists it. |
| Canon research | `docs/research/rukia-rework/`, `docs/research/tybw-characters/notes/rukia_tybw.md` | | Yes, as is. |

## 3. The port path

### 3.1 Her art data: the M0 extractor

`tools/port/extract/` on `lisp-archive` (plan: `docs/bevy/plans/2026-11-26-m0-extractor-oracle.md`) walks the registries of a
host-native ECL image and writes the JSON in `rs/duel-data/data/`. That is how every other kit's art reached Rust.

**What is checked:**
- ECL is installed (`/usr/local/bin/ecl`).
- Every macro `rukia-art.lisp` uses is still defined on `lisp-archive`:
  - `defpose`, `defstrike`, `defclip` and `defcine` in `engine/lisp/anim.lisp` and `cine.lisp`;
  - `defweapon` and `defbody` in `duel/lisp/body.lisp`;
  - `defun-fast` in `package.lisp`;
  - `defkit`, `defmove` and `defmove-copy` in `kit.lisp`.

**What is not checked:** whether an image of `lisp-archive` plus her art file still loads. The R2 / R3 refactors removed shared helpers
only the retired kits called (DEVLOG §735, B8a: `:freeze` hazards, frost, `kit-blade-chip`, her fields).

**The spike:**
1. Load her art file, and none of her rules, into a scratch build of `lisp-archive`'s simgate image.
2. Stub what is missing.
3. Run the extractor, and keep only her rows.

The spike costs one lane. If the image no longer loads, the fallback is a Python reader of her `def*` forms. Those forms are data-shaped
s-expressions, but their code fields would need a hand port either way.

Her rows join the data files with `duel-tools repin-data`. Nothing reads them until her kit exists, so the game does not change:
- cvc, draw and stills stay byte-identical;
- the startup heap and the wasm size grow, so quote both.

### 3.2 Her rules: designed here, built in Rust

This follows DUEL_YAMA_CORE's order:
1. The ⚠ questions (§7).
2. The pointer table: three themes per form, each with its stance, NS, AS n and Kikon (DUEL_CORE §5b).
3. The segment table: NA, NS, AS n, SA, reactions, reach, frames.
4. The user's 「可以」 on both tables.
5. Batch 1, the sim:
   - `rs/duel-sim/src/rukia/` (hooks, state, debug), on the model of `yama/`;
   - her `kits.json` forms with `core`, and her `moves.json` rows;
   - her `kit::Hooks` table;
   - functional clips at the right reach (her extracted clips where one fits).
6. The look and Kikon batches, presentation only.
7. Her CPU reads, after the rules freeze (skill `duel-character-cpu`).

### 3.3 Rust places that assume she has no kit

Each of these changes with batch 1. They are listed here and left untouched until then.

| Place | Today | With her kit |
|---|---|---|
| `duel-app/src/page.rs:116, :447` | `?p1=rukia` is a bad value (a retired kit) | a valid start; the test drops her from the bad list |
| `duel-sim/tests/kit.rs:485` | the roster list | unchanged (slot 2 stays); `retired` loses `rukia` |
| `duel-sim/tests/fq.rs:74` | no fuzzy-Q page for pairing (2, 1) | her pages appear, or stay absent until her CPU work |
| `duel-sim/src/debug/scenes.rs:633, :677` | START-GATE's 2129 (RK) halts as its first match starts; HR's second seed is `[Hisagi, Rukia]` | the RK / HR rows play; their expected lines are re-recorded (Rust against Rust) |
| `duel-sim/tests/mcts.rs:141` | `mc_outcomes.row("rukia", "base")` = 0.129, a frozen table's catch-all `((t t))` row, not a Rukia row | her own rows only if she gets a tuned MCTS row later |
| `duel-sim/src/components.rs:63` | `Character::Rukia` already exists | used as is |
| `duel-sim/src/kit.rs:165` | the per-link plist (her old `:l-after-*`) is not ported | stays unported; the core system has no `:l-after-*` |

## 4. Gates

**There is no answer key for her.** The frozen build (`lisp-freeze`) has no Rukia kit, so no replay, cvc, draw or stills row can compare
her against Lisp.

**Everyone else stays byte-identical.** This is the gate for adding her:
- `cvc --check` 88 / 193 / 224;
- draw 2 OK + 137 RETIRED, `allocs 0` in all 139;
- stills: 137 identical over `--twice`, none below its floor;
- page-smoke 18/18;
- replay 83 / 99.

Any shared hook her kit needs defaults off. A shared-file edit runs all three cvc files.

**Her own rows are new, Rust against Rust:**
- `cargo test -p duel-sim --test rukia`;
- her trial rows (`trial-sp-kits-rukia-*`);
- after her rules settle, a `docs/bevy/ref/cvc-rukia.txt` written with `--write` and checked from then on;
- her draw hooks' `allocs 0`.

Balance gates are not run (the user, 2026-10-29). Her pairings' pace is reported from the cvc lines.

## 5. Design starting points (the lead's, for the questions)

- **霜の層 (2026-10-24, approved then)** works without buttons, so it fits the core system:
  - layers sit on the opponent (0–3), thaw over time and slow him;
  - a hit with at least one layer bursts them.

  On the core system an NS segment could burst the layers, and NA, SA and AS hits could lay them. Yamamoto's heat is a gauge on
  himself; hers would sit on the opponent, so the two kits do not repeat each other.
- **Her canon has three dances and the kidō**, enough for the Shikai's three pointers:
  - 初の舞・月白: the pillar under the foe; control, placed;
  - 次の舞・白漣: the cold wave; long reach;
  - 三の舞・白刀: the ice blade off the tip; close finisher;
  - kidō: 白雷, 蒼火墜, 六杖光牢; old SP1 / L.
- **The awakening**: the old kit had three cold bands as forms. TYBW canon has 卍解・白霞罸 on the −273 body. The core kits have one or
  two awakened forms (Ichigo: KESSA; Yamamoto: the Bankai; Kenpachi: two Bankai steps). The old cold gauge had about 15 stacked rules,
  which DUEL_RUKIA_TYBW §3.2 already read as a redesign signal.

## 6. Debug range

Claimed when batch 1 starts, not now. Her old Lisp ranges are free in Rust: 2410+k, 2420+k, 43000–66000, 67000–73000+k and 85000–85900
(DUEL_GAMEPLAY "Debug commands"). Reusing 85000+ keeps her one range.

## 7. Questions for the user (asked 2026-12-17)

1. Her forms on the core system. 2. The Shikai's three pointer themes. 3. Her resource. 4. The next step. Answers: §8.

## 8. Decisions (AskUserQuestion, 2026-12-17)

| # | Question | Answer (verbatim) | Offered, not taken |
|---|---|---|---|
| R1 | Forms | 「始解狀態的三種 SP 指針分別對應鬼道/斬術/斬魄刀能力，並試著將這些特點能互相組合。覺醒則是進入絕對零度，會隨著某些條件而降溫並提升 SP 與對應毀魂技性能，當溫度到達最低的時候就會進入卍解，並大幅強化 SP 跟解放卍解的毀魂技。」 | Shikai + Bankai 白霞罸 (recommended); Shikai + −273 with 白霞罸 as its top move; the three old cold bands |
| R2 | The Shikai's pointer themes | 「照上一則要求討論後決定」: from R1, **鬼道 / 斬術 / 斬魄刀能力** (kidō / swordsmanship / the zanpakutō's dances), combinable; the details go to the next round (§9) | the three dances (recommended); dances + kidō; the user's own |
| R3 | Her resource | 「自己身上的冷度量表」: a cold gauge on herself | 霜の層 on the opponent (recommended); none |
| R4 | The next step | 「設計表＋造型抽取試做」: the design tables, and the art extraction spike (§3.1) at once | the tables only; the art first |

What R1 fixes:
- **Shikai**: three SP pointers, one theme each: kidō, zanjutsu, the zanpakutō's abilities. Their traits combine (how: §9).
- **Awakening = absolute zero (−273)**: a form whose temperature falls under conditions (which: §9). Each step colder strengthens her SP
  and the matching Kikon.
- **Bankai 白霞罸**: entered when the temperature reaches its lowest point. It strengthens SP greatly, and so does the Kikon that
  releases the Bankai.
- The forms are therefore `base` (Shikai), `zero` (−273) and `bankai` (白霞罸, reached from `zero` by the gauge, not by a button).

The art extraction spike started 2026-12-17 on the branch `rukia-art` (§3.1). Its result goes in §3.1.

### 8.1 The second round (AskUserQuestion, 2026-12-17)

| # | Question | Answer (verbatim) | Offered, not taken |
|---|---|---|---|
| R5 | How the Shikai's three traits combine | 「讓臨時切換指針能互相組合」: the combination rides **the temporary pointer switch** (DUEL_SUBLIMATION §17: in an NS gap, the stick left / right + SP starts another pointer's NS route; paid in SP since §17.8). A switch from pointer A's NS into pointer B's route plays B **carrying A's trait**. 3 × 2 = 6 ordered pairs. | the next NS after an AS carries the old pointer's trait (recommended); another theme's SA inside one NS route; only the Kikon combines |
| R6 | What cools her in −273 | 「指針交換時降溫，使用 SP 時少量升溫」: a pointer change cools her; spending SP warms her a little | hits / cancels cool and being hit warms (recommended); cooling over time; SP use cools |
| R7 | How the Bankai ends | 「放毀魂技或時間到」: a time limit (first number 10 s), or releasing the Bankai's Kikon ends it early; then back to −273 at its warmest | only the Kikon; lasts the round |
| R8 | −273's and the Bankai's pointers | 「覺醒換新主題」: −273 and the Bankai each get **their own three themes** | the Shikai's three themes, stronger (recommended) |

The lead's reading, to confirm with the pointer tables (§10):
- R5: does the switch keep the core rule that it opens only once the awakening gauge has been full (§17.8)? If it does, the Shikai's
  combinations appear only late in the round. The lead proposes that her switch is open from the start, as a kit hook that defaults off.
- R6: a "pointer change" is an AS writing a new pointer, and a temporary switch. Both cool her. Each SP segment paid warms her a little.
- R7: 10 s is a knob. "Back at its warmest" means −273's starting temperature.
- R5 inside −273 and the Bankai: whether their new themes combine too. The lead proposes yes, with the same rule.

## 9. Open (the next round)

- The pointer tables (§10, to write): the Shikai's 鬼道 / 斬術 / 斬魄刀 and their six combinations; −273's three themes; the Bankai's three
  themes.
- The cold gauge's numbers: the cooling per change, the warming per SP, and the steps that strengthen SP and the Kikon.
- The segment tables, after the pointer tables.
