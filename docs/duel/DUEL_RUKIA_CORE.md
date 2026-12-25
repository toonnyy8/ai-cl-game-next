# SOUL DUEL: Rukia on the core system (preparation, 2026-12-17)

Status: **batch 1 + batch 2 built and merged to `main` (the Shikai full mechanics, 2026-12-17, DEVLOG §900–§901)**; absolute zero and the Bankai's rules built 2026-12-19 with functional (borrowed) clips (§18, DEVLOG §916); their own clips are planned for the clip pipeline (§18.4).

Status (2026-12-17, DEVLOG §910): **Rukia is playable from SELECT.** The user: 「我的意思就是直接實作到選角頁面」. Her card is the
fifth (`menu_geom::NC` 4 → 5), second from the left (`*LM-CARD-ORDER*` `[1, 2, 3, 7, 0]`); `rukia` left both retired lists
(kits.json `retired`, tuning `*RETIRED*`).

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

### 3.1.1 The spike's result (2026-12-17, branch `rukia-art` 8b456cab, held)

**How the data came out.** The lisp-archive image could not be rebuilt: gcc 15 rejects ECL's `bool` under C23. So the extractor ran on
the prebuilt `duel.fas`, evaluating her art file after load (`tools/port/ru-extract/` on the branch).
- **Stubs**: none. One debug `pushnew` was dropped.
- **Control**: Yamamoto's art evaluated the same way gives byte-identical rows.

**Rows added.** Additions only, except the `grip_clips` line:

| File | Rows added | Detail |
|---|---|---|
| bodies.json | 4 | `rukia-core`, `rukia`, `rukia-zero`, `rukia-bankai` |
| weapons.json | 24 | |
| poses.json | 81 | |
| clips.json | 95 | 33 clips + 62 strikes |
| tables.json `grip_clips` | 22 | her clips |

**Code changes on the branch:**
- `duel-data` `body.rs`: a solid's `ink` is an f32 (her ice uses 0.6 / 0.7).
- `duel-look/tests/fk.rs`: her `ru-` clips are the only ones without a key.
- the data checksum moved: 33495d3f146d8d25 → 869e15745e723c18.

**Gates.** Play does not change:
- host tests 603 / 0 / 8;
- clippy 0 / 0 / 0;
- cvc 88;
- draw 2 OK + 137 RETIRED, allocs 0;
- page-smoke 18/18.

**Costs:**
- gzip wasm +62.7 KB;
- the startup heap 111.8 → 113.8 MB, against `run.mjs`' 116.6 MB cap.

**Batch 1 must answer the heap.** Her meshes come on top of the 113.8 MB. Hisagi's and Yamamoto's cost about 4 MB each, so the cap
will likely be crossed. Options:
- build only the art of the kits in play;
- parse retired art lazily;
- raise the cap, with a recorded reason.

Not yet ported (hand work for batch 1 and the look batches):
- her 14 look `defparameter`s and 4 `defconstant`s;
- her 50 look functions: the ribbon, the hakama bell, the hanging sleeves, frost;
- her `mesh_ids` and `PORTED` entry.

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

The art extraction spike is done (2026-12-17); its result is in §3.1.

**The branch is held, not merged**, until a clip inventory maps which of her 33 clips and 24 weapons the new tables use (skill
`duel-motion-style`: Clip | S/A/R | current use | proposed use). Most `ru-frost-*` weapons belong to the old −18 / −50 K1–K3, and dead
rows cost wasm size and startup heap (`run.mjs` caps the heap at 116.6 MB).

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
- R6 premise, not objected: the gauge exists only from the awakening; the Shikai's depth is the combinations.
- R7: 10 s is a knob. "Back at its warmest" means −273's starting temperature.
- R5 inside −273 and the Bankai: whether their new themes combine too. The lead proposes yes, with the same rule.

### 8.2 The third round: the pointer tables (AskUserQuestion, 2026-12-17)

| # | Question | Answer (verbatim) | Offered, not taken |
|---|---|---|---|
| R9 | §10's pointer tables | 「可以」: the segment tables are written from them | the order changed; the awakened themes changed |
| R10 | The combination rule | 「6 種各自專屬招」: each of the six ordered pairs (A > B) is its own move set with its own motion, not a carried trait. This replaces §10.2's trait table. | the carried-trait rule (recommended) |
| R11 | Is her switch open from the start? | 「一樣要滿過一次，請讓他的覺醒量表收集速度設計成其他人的 1.15 倍」: the switch keeps §17.8's rule (the awakening gauge full once), and **her awakening gauge fills 1.15× as fast as the others'** (a kit knob, default 1.0 for every other kit) | open from the start (recommended) |
| R12 | Does leaving the Bankai cost her? | 「沒有代價」 | lose some Reishi; slowed for a while |

Still open after R10: whether absolute zero and the Bankai have six bespoke combinations each (18 in all) or none. Asked with the
segment tables.

### 8.3 The fourth round: the Shikai's segment table (AskUserQuestion, 2026-12-17)

| # | Question | Answer (verbatim) | Offered, not taken |
|---|---|---|---|
| R13 | §11's Shikai segment table | 「可以」: batch 1 builds it (the rules, with functional clips borrowed from her old motion); the numbers are tuned by play | changes first |
| R14 | Do absolute zero and the Bankai get six bespoke switch routes each? | 「只有始解組合」: only the Shikai combines. In absolute zero and the Bankai a temporary switch plays the plain target route and still cools her (R6). | all three forms (18); the Shikai and the Bankai |

## 9. Open (the next round)

- The pointer tables (§10, to write): the Shikai's 鬼道 / 斬術 / 斬魄刀 and their six combinations; −273's three themes; the Bankai's three
  themes.
- The cold gauge's numbers: the cooling per change, the warming per SP, and the steps that strengthen SP and the Kikon.
- The segment tables, after the pointer tables.

## 10. The pointer tables (approved: the user, 2026-12-17, R9)

Grades follow `docs/research/tybw-characters/notes/rukia_tybw.md` §1–§2 and `rukia-rework/canon-motion.md` §1.7–§2.1:
- A: canon.
- B: an official game.
- D: the lead's proposal.

Pointer jobs follow DUEL_CORE §3:
- 1: heavy damage, long reach (Kikon Konpaku −1, Soul Break +1);
- 2: "equal" (red == zero);
- 3: the finisher (Soul Break +2).

The user listed the themes 鬼道 / 斬術 / 斬魄刀 without fixing their order. The order 1 / 2 / 3 below is the lead's call, by job:
- kidō has the long reach;
- the sword has the even trade;
- the dances end in the shatter.

### 10.1 The Shikai: kidō / zanjutsu / the zanpakutō (R1, R2)

| Pointer | Theme | Stance | NS (segments a > b > c) | AS n | Kikon |
|---|---|---|---|---|---|
| 1 鬼道 | her kidō; the free left palm (A) | left palm at the face, blade low behind (A) | 白雷 a thin beam > 蒼火墜 a blast before her > 六杖光牢 six rods: a bind ender (A: ch. 44, 266) | 這縄 a rope that drains flash-step (A ch. 266; AS1's job) | 双蓮蒼火墜 (B: RoS's awakened Kikon 2) |
| 2 斬術 | Kaien's swordsmanship; Shunpo passes (A) | two hands, blade upright before the face (A, Ep411) | a Shunpo thrust > a spinning cut (A, Kaien's spins) > a pass-through cut that ends behind him, back turned (A, ch. 567) | a rising two-hand cut that launches (AS2's job) | a run of Shunpo passes, the last one ending behind him with her back turned, still (A, ch. 567); no ice, so the dances keep the shatter (§5b) |
| 3 斬魄刀 | the three dances (A) | blade point-down, the ribbon looping (A) | 初の舞・月白: a circle under him > its pillar > 次の舞・白漣: a wave (A; RoS's repeated stabs, B) | 参の舞・白刀: the ice blade off the tip (AS3's high damage; A, ch. 268) | 月白's great pillar (B: RoS's Kikon) |

### 10.2 The combinations: the temporary switch carries a trait (R5; **replaced by R10**: six bespoke move sets, §8.2)

The proposal is one trait per source pointer, not six hand-made moves. A temporary switch from pointer A's NS plays pointer B's route,
and every segment of that route carries A's trait.

| Carried from | Trait on the other route's segments |
|---|---|
| 1 鬼道 | each segment adds a small kidō shot off the left palm: one more hit at range |
| 2 斬術 | each segment opens with a Shunpo step in: it closes the gap, and the last segment crosses behind him |
| 3 斬魄刀 | each segment's hit leaves frost: he is slowed, or frozen briefly at the third |

The six ordered pairs then read as follows:
- 鬼道 > 斬術: cuts with a 白雷.
- 鬼道 > 斬魄刀: a dance with a kidō shot.
- 斬術 > 鬼道: Shunpo in, then a point-blank 蒼火墜 (A: ch. 266, she switches from sword to kidō at once).
- 斬術 > 斬魄刀: a dance with Shunpo steps.
- 斬魄刀 > 鬼道: kidō that freezes.
- 斬魄刀 > 斬術: frozen cuts.

**Ranged hits are hazards**, never judged by the triangle (skill `duel-character`), so each must have an answer:
- 白雷, 蒼火墜 and the 鬼道 trait's shot are ranged;
- the segment table marks each as a hazard or a melee hit, and gives its answer (a side Step, a Hoho, its startup);
- the trait's shot is small (a fraction of the segment's damage), so a switch is not a free ranged win.

Proposed with it:
- ~~The switch is open from the start of the round~~ (R11: it keeps §17.8's rule; her awakening gauge fills ×1.15 instead).
- **The awakened forms combine by the same rule**, with their own traits (§10.3, §10.4).
- **Her CPU must switch, or it never shows the system.** The Rust CPU switches only through a strategy's `dswitch` chance
  (`cpu/core_ai.rs` `cai_dswitch`; Hisagi's range scene); no shipped strategy fires it for the generic kits. Batch 1 gives her a
  kit-scoped strategy row with `dswitch` > 0, so only her pairings change; the three cvc files stay identical.

### 10.3 Absolute zero: the true Sode no Shirayuki (R1, R6, R8)

**Canon (A).** The true power lowers her own body temperature, and what she touches freezes. Canon names three rungs:
- −18 °C: the Shunpo cut;
- −50 °C: the ice quake;
- −273.15 °C: the full freeze.

**The proposed gauge.** It reads in °C, from 0 to −273.15. A pointer change cools her: an AS writing a new pointer, or a temporary
switch. Each SP segment paid warms her a little. The rungs:

| Rung | What it gives |
|---|---|
| −18 | SP and its Kikon, step 1 |
| −50 | step 2 |
| −150 | step 3 (a lead's rung between canon's) |
| −273.15 | the Bankai |

The proposed new themes:

| Pointer | Theme | Canon | NS / AS / Kikon |
|---|---|---|---|
| 1 凍觸 | what she touches freezes | the bare-hand catch (A) | palm strikes that freeze on contact; AS1 a catch that drains flash-step; Kikon: the hand on his chest, the freeze climbing him |
| 2 氷震 | freezing the water under the ground | the −50 ice quake; ice spikes round Yhwach (A, Ep411) | spikes from the ground round him; AS2 the quake that launches him; Kikon: the plaza frozen and heaving |
| 3 静止 | "I am not alive right now": stillness | the −273 freeze; she passes him and he is ice (A) | a still stance whose contact freezes the attacker, then the shatter; AS3 the pass that freezes him solid; Kikon: he freezes mid-run and crumbles |

### 10.4 The Bankai 白霞罸 (R1, R7, R8)

**Canon (A).** On release, a pillar of cold rises from where she stands, with a lake-like chill underfoot and in the sky. A wave runs
past the blade's tip, and what it hits freezes and crumbles into ice dust. She is brittle, and the state is short.

**The proposed rules:**
- The Bankai starts when the gauge reaches −273.15. It plays `ru-hakka-cine` at the next neutral, after a short invulnerable pose (as
  爆炎's entry).
- SP is strongly boosted.
- It lasts 10 s (a knob), or ends when any of its Kikons is released (R7). She then goes back to absolute zero at 0 °C.

| Pointer | Theme | Canon | NS / AS / Kikon |
|---|---|---|---|
| 1 霞の柱 | the pillar round her | the release's pillar (A) | close area freezes round her; Kikon: the pillar through the sky |
| 2 白霞の波 | the wave off the tip | the Bankai's wave, "similar to Hakuren" (A) | long-reach waves; Kikon: the wave over the arena |
| 3 風化 | frozen, then crumbling to dust | the official site's 「氷の塵となって風化」 (A) | strikes that shatter what is frozen; Kikon: he crumbles to ice dust |

The cooling rules the numbers must keep:
- **A temporary switch cools her more than its SP warms her.** It is a pointer change, and it also pays its first segment's SP (§17.8),
  so a switch must cool her on net.
- **Only a real change counts.** An AS that writes the pointer she already holds does not cool her, so an AS loop on one pointer gains
  nothing.

Open with these tables:
- Whether leaving the Bankai costs her anything. Canon's thaw cracks her hand. The lead proposes no cost, because R7's limit is already
  the price.
- The numbers: the cooling per change, the warming per SP, and the rung boosts.

## 11. The Shikai's segment table (approved: the user, 2026-12-17, R13)

**How the first numbers are set.** They are calibrated against the shipped core kits:
- NA: Ichigo's and Yamamoto's J1 S 14 (the tell), J2 S 7–8, J3 S 8–9, 32–42.
- NS openers: S 18–22.
- NS links: S 12–16.
- NS enders: 80–110, R 30–34.
- AS1: S 10, with a steal.
- SA: S 8–16, 34–55.

Every number is a knob for play. The table's columns:
- **S / A / R**: startup / active / recovery in frames.
- **Haz.**: a ranged hit, not judged by the triangle; the "answer" column says what beats it.
- Only a route's last segment knocks down (DUEL_CORE).

### 11.1 NA, SA

| Move | S / A / R | Dmg | Reach | React | Motion (canon grade) |
|---|---|---|---|---|---|
| J1 | 14 / 3 / 12 | 32 | 1.5 | flinch | one-handed cut, the left hand free (A) |
| J2 | 8 / 3 / 13 | 32 | 1.5 | flinch | the return cut |
| J3 | 9 / 3 / 14 | 34 | 1.5 | flinch | Kaien's spinning cut (A); a middle link since 2026-12-18 (§17: was 9 / 3 / 18, 40, stagger) |
| J4 | 8 / 3 / 13 | 34 | 1.5 | flinch | an overhead into a forward diagonal cut (`ru-s-enbu`, reused) |
| J5 | 12 / 3 / 20 | 44 | 1.5 | stagger | the overhead cleave, the ender (`ru-s-k3`, reused) |
| SA | 14 / 6 / 22 | 2 × 26 | 2.2 | flinch, stagger | a two-hit turn, the ribbon swung round (A: the dance-like spins) |

### 11.2 The three NS routes and their AS

| Pointer | Seg. | Move | S / A / R | Dmg | Reach | React | Haz. / answer |
|---|---|---|---|---|---|---|---|
| 1 鬼道 | a | 白雷 Byakurai: a thin beam off the fingertip | 20 / 2 / 22 | 50 | 8 m line | stagger | Haz.: a side Step (the line is thin) |
| | b | 蒼火墜 Sōkatsui: a blast before the palm | 16 / 3 / 20 | 70 | 0–3.5 m cone | knockback 1.5 | Haz.: Hoho out of the cone |
| | c | 六杖光牢 Rikujōkōrō: six rods pin him where he stood at S | 18 / 2 / 32 | 90 | 0–7 m, marked at f2 | knockdown | Haz.: Step off the mark before f18 |
| | AS1 | 這縄 Hainawa: a rope from the palm; draws him 1 m in | 10 / 3 / 24 | 45 | 5 m | flinch | steals 30 flash-step (AS1's job) |
| 2 斬術 | a | Shunpo thrust (the tell: crouched, blade back) | 18 / 3 / 18 | 40 | 2.0 + a 3 m slide | flinch | melee |
| | b | spinning cut | 12 / 4 / 18 | 2 × 25 | 2.2 | flinch | melee |
| | c | the pass-through cut: she ends behind him, back turned (A, ch. 567) | 16 / 3 / 32 | 100 | 2.2 + a 3 m pass | knockdown | melee; the side swap |
| | AS2 | the rising two-hand cut (A, Ep411's guard) | 12 / 3 / 16 | 50 | 2.0 | launch | AS2's job |
| 3 斬魄刀 | a | 初の舞・月白: the circle drawn counter-clockwise under him (A) | 18 / 2 / 20 | 20 | 0–7 m, marked at S | slow ×0.7 inside | Haz.: leave the circle |
| | b | the pillar from the circle (wherever it was drawn) | 14 / 3 / 20 | 80 | the circle, r 1.4 | stagger | Haz.: a whiff if he left it |
| | c | 次の舞・白漣: four stabs, then the wave (A; RoS's stabs, B) | 18 / 3 / 34 | 100 | 0–7 m fan | knockdown | Haz.: a side Step out of the fan |
| | AS3 | 参の舞・白刀: the ice blade off the tip, then it bursts inside (A, ch. 268) | 10 / 3 / 14 > 14 / 4 / 34 | 60 > 110 | 3.4 | stagger > knockdown | AS3's job; melee |

Stances (DUEL_CORE §5b, the motion plan per `duel-motion-style`):
- 1: the left palm at the face, the blade low behind (A).
- 2: both hands on the hilt, the blade upright before her face (A, Ep411).
- 3: the blade point-down, the ribbon looping (A).

### 11.3 The six switch routes (R10: each its own moves)

A switch plays its own three segments in place of the target route. The canon basis for each:
- 1 > 2: Byakurai on the sword (A: she chains spells and cuts).
- 1 > 3: 這縄 holds him for the dance.
- 2 > 1: ch. 266, the sword dropped and kidō at once.
- 2 > 3: drawing the circle on the run.
- 3 > 1: the kidō turned to ice.
- 3 > 2: Shirafune's blade used for the whole string.

The pointer after the switch, its Kikon included, is B's (§17).

| A > B | Name (D) | a | b | c |
|---|---|---|---|---|
| 1 > 2 | 雷刃 | a thrust that fires 白雷 on through him (2.0 melee + a 5 m line; 40 + 20) | a spinning cut trailing lightning (2 × 28) | the pass-through cut, then 白雷 back over her shoulder (100 + 20, knockdown) |
| 1 > 3 | 縛月 | 這縄 holds him where he stands (5 m; 30, a 24 f hold) | 月白's circle under him, bound (20) | the pillar, then 白漣 at once (80 + 60, knockdown) |
| 2 > 1 | 瞬閃蒼火 | Shunpo to point-blank (a 3 m slide; 30) | 蒼火墜 at his face (0–1.5 m; 90) | 六杖光牢 at her feet, then a kick away (60, knockdown) |
| 2 > 3 | 舞閃 | she runs a circle round him, the tip drawing 月白 (a half orbit 2.5 m; 30) | the pillar under him (80) | 白刀 through him as she passes (110, knockdown) |
| 3 > 1 | 氷縛 | an ice 白雷 that freezes where it hits (8 m line; 40, slow ×0.7) | ice rods: 六杖光牢 in frost (0–7 m; 60) | the rods shatter (90, knockdown) |
| 3 > 2 | 白刀乱舞 | 白刀's blade out (reach 3.4; 40) | a spin with the long blade (3.0; 2 × 30) | the blade bursts into shards on him (110, knockdown) |

### 11.4 The Kikons (one per pointer, `:core :kikon-cines`)

| Pointer | Kikon | Storyboard (D, from canon) |
|---|---|---|
| 1 | 双蓮蒼火墜 (B: RoS's awakened Kikon 2) | the incantation, both palms forward, a twin blue blast down the arena |
| 2 | 瞬閃 | three Shunpo passes from three sides; she stops behind him, back turned, still (A, ch. 567); he falls |
| 3 | 月白 | she draws the circle; the air freezes into a pillar of light up the screen; she turns and walks away as it shatters (A, ch. 201) |

### 11.5 Asked with this table

- Absolute zero and the Bankai: six bespoke switch routes each, or none. Answered by R14: none; only the Shikai combines.

## 12. What batch 1 must handle (the wiring survey, 2026-12-17)

These are the places in the Rust code that block a fifth kit. The plan addresses each one.

**Registration**
- Add a `rukia` module with its `Reg`, and its `REGISTRY` entry in `duel-sim` `kit.rs`.
- Two tests change with the entry: `tests/kit.rs`, which checks the registry count and has an exact ALLOWED line.
- Her cinematics need a `CineName::Rukia` variant, plus `cine_at` / `cine_during` / `probe` arms in `duel-look` `kits.rs`.

**Unretiring her**
- Drop `rukia` from both retired lists: kits.json `retired` and tuning `*RETIRED*`.
- These tests change with it:
  - `page.rs` `retired_name_is_still_bad`;
  - `tests/fq.rs:74`;
  - `debug/scenes.rs`' START-GATE rows (RK, HR, "19 left").

**The awakening**
- With no `awaken_form`, a full gauge and Mod+P panic (`gauges.rs` `form_named`).
- Batch 1 must either point `awaken_form` at a stub absolute-zero form, or refuse the press for a kit without one (a guard in
  `awaken_ready_p`). The second option is generic and safe for the other kits.

**The awakening gauge ×1.15 (R11)**
- `awaken_fill` has no kit access.
- Add a new default-off `Hooks` field (`aw_mult`, generic 1.0), read in `gain_gauges` and `settle_konpaku`.

**The six switch routes (R10)**
- Add a new default-off hook at `core_latch_step`, where the first segment is chosen (`kit_core_move(.., Role::Ns, to)`). It returns
  the (from, to) route's first segment.
- `f.tmp` stays `to`, so the HUD and the Kikon follow B.

**Hazards**
- The generic sim moves only `Wave` volumes. Everything else is a kit hook (`HzHooks`), as in Yamamoto's `fire.rs`:
  - 白雷: a Wave, or a line hook;
  - 月白's circle and pillar, and 六杖光牢's mark: delayed discs;
  - 白漣: a fan.
- 蒼火墜 is a melee arc volume.
- New `params` keys need typed fields (`Params` denies unknown keys).

**Meshes**
- `duel-look` `mesh/mod.rs` `PORTED` and tables.json `mesh_ids` are frozen without her.
- Her body and weapons need `PORTED` and new mesh ids above the current maximum.

**SELECT**
- The menu lays out 4 cards (`menu_geom::NC = 4`). A fifth card means a new layout, with `*LM-CARDS*` and `*LM-CARD-ORDER*`.

**The CPU**
- The generic core CPU plays her as is.
- Her switch needs a `strat_library` entry with `dswitch` and a `dswitch-map`, plus `strat_lookup` rows, on the model of Hisagi's
  `h1-range`.

**Tools**
- `duel-tools` `cvc.rs` needs a pair letter for her.
- `replay-gate.sh` needs her rows.

## 13. Batch 1 as built (2026-12-17, DEVLOG §900)

- Built: §11.1 / §11.2's tables as `rukia/base` (17 moves), the `rukia` module with `Hooks::NONE`, her art pruned to the Shikai (clips 95 → 48),
  96 meshes (ids 670–765), the awaken guard (a kit with no `awaken_form` refuses Mod+P).
- Simplified for now: the ranged hits are `ranged` windows (Hisagi's NS1 style), not hazards; the three Kikons play the generic
  `SOUL-BREAK-CINE`; her `retired` entries left `kits.json` and `*RETIRED*` with her SELECT card (DEVLOG §910; `?p1=rukia` still starts her); stances play `ru-s-stance-1` / `-2` / `-3` (DEVLOG §908; were all `ru-s-stance` before, §906).
  Sode no Shirayuki's pommel ribbon is drawn (`RU-DRAW`, DEVLOG §909; see "Ribbon (look)" below), so stance 3's circling pommel
  shows the ribbon looping.
- Not built (the next batches): the six switch routes (§11.3), `aw_mult` ×1.15 (R11), the CPU's `dswitch` row, hazards, the cold gauge,
  absolute zero and the Bankai (their tables are still open: §9).
- Heap: startup 114.4 MB (default page) / 115.8 MB (`?p1=rukia&p2=ichigo`) of the 116.6 MB cap; the look functions of §3.1.1 will not fit
  without lazy building or a recorded cap raise.

### 13.1 Ribbon (look) (2026-12-17, DEVLOG §909)

The request: 「接著做」 (after §908's open item: stance 3's circling pommel should show the ribbon).

- **References** (gathered before the design; none gives the ribbon's length or how it moves, so both are this design's choice, not canon):
  - MyAnimeList, character 24524 (Sode no Shirayuki): released, the blade becomes completely white and a ribbon forms from the pommel.
  - animeexplained.com, "Rukia's Zanpakuto Sode no Shirayuki Explained": white ribbons emerge from the pommel; blade, hilt and tsuba turn white on release.
  - fictionhorizon.com, "Rukia's Shikai Sode no Shirayuki explained": "a long, white band wraps around the end of the hilt".
- **Where it is tied**: the pommel, 0.25 m behind the blade's base along the weapon axis (`sode-no-shirayuki`'s pommel cap spans mesh y
  -0.257 .. -0.214).
- **Look**: 8 camera-facing `toon_ribbon` strokes (one per segment), rest length 0.8 m, half-width 0.026 m at the pommel tapering to
  0.008 m; colour `INK + PAL_ASH` (the ink-wash paper wash: white inside a fine ink rim, the white the references give), the stroke's
  load 1.0 at the pommel drying to 0.5 at the tail (above the shader's 0.3 break, so the tail does not shred).
- **Motion** (`draw/rukia.rs` `ribbon_step`, a pure step over a per-side `RibbonTrail` in `KitState.ru`): a rest curve rising 0.3 along
  the hilt and toward her back, then falling; each point eases to it slower toward the tail (30 → 6 per second); the tail trails the
  pommel's motion ×7 (its high-pass over a 0.4 s low-pass, capped at 0.5 m), so the 4.6 × 3.7 cm pommel loop of `ru-s-stance-3` becomes a
  20 × 16 cm tail loop (host test `stance_3_loops_the_ribbon`); a segment never stretches past 1.25 × its rest length; reset to the rest
  curve on the first frame and after a jump over 1 m.
- **Hook**: `kits.json` `rukia/base` `"draw": "RU-DRAW"` (`kits::LOOKS`; the sim's `rukia::REG.looks` names the symbol, validation
  only); every other kit's output unchanged (`draw --check` 2 OK + 137 RETIRED, `allocs 0`).
- **Not done**: the ribbon is a simple lag, not simulated cloth (no collision with her body or the blade, no twist); it is drawn while
  the model's weapon is `sode-no-shirayuki` and visible, also through a body flash; not checked by eye yet (the user plays it).

## 14. Batch 2 as built (2026-12-17, DEVLOG §901)

User request (verbatim): 「我又更新了一部分工程進度，請你再次確認近況並接手處理」.

- **Shared default-off hooks (`duel-sim` `kit.rs`)**:
  - `aw_mult` (generic `1.0`): read in `gauges::gain_gauges`, `gauges::white_regen` and `round::settle_konpaku` (awakening fill only; SUBLIMATION / DRIVE unchanged). Rukia returns `1.15` (R11).
  - `switch_route` (generic `None`): read in `core_sim::core_latch_step` (`Queued::Sw | Queued::SwNs`); `f.tmp` and `f.sp_ptr` stay `to` so HUD and Kikon follow B.
  - `opp_speed_mult` (generic `1.0`): read via `gauges::move_speed_mult` in `fighter::states` (`neutral_walk`, `run_step`). Rukia returns `0.7` when the opponent stands inside her 月白 circle or carries 氷縛 frost slow.
  - All three added to `tests/kit.rs` `absent_hook_is_the_generic_rule` (proving every hook is reached and matches `None`).
- **Rukia's Shikai state & hazards (`rs/duel-sim/src/rukia/`: `state.rs`, `hazards.rs`, `hooks.rs`, `debug.rs`, `Match.rus`)**:
  - **6 bespoke switch routes (18 moves, §11.3, R10)**: `ru-sw12a..c` 雷刃, `ru-sw13a..c` 縛月, `ru-sw21a..c` 瞬閃蒼火, `ru-sw23a..c` 舞閃, `ru-sw31a..c` 氷縛, `ru-sw32a..c` 白刀乱舞; all classed `ns` and priced by `sp_cost` in `kits.json` (`moves.json` 566 → 584, `kits.json` Rukia moves 17 → 35).
  - **Hazards (`HazardKind::{RuMark, RuCircle, RuPillar, RuFan}`, `HzData::Ru`, `RUKIA-HZ`) & move mechanics (§11.2)**:
    - AS1 這縄 (`ru-as1`): `on_land` `RU-HAINAWA-PULL` draws opponent 1.0 m in (floor 1.2 m) + steals 30 FS.
    - NS1a 白雷 (`ru-n1a`) & `ru-sw12a` / `ru-sw12c` / `ru-sw31a`: thin fast `Wave` hazard (judged in the triangle; `ru-sw31a` chills ×0.7 for 120 f).
    - NS1b 蒼火墜 (`ru-n1b`): 0–3.5 m melee arc + kb 1.5 + visual burst (`RU-SOKATSUI-FX`).
    - NS1c 六杖光牢 (`ru-n1c`) & `ru-sw31b` / `ru-sw31c`: delayed disc mark placed at f2, fires at f18 (Step off before f18 dodges).
    - NS2c (`ru-n2c`) & `ru-sw12c` / `ru-sw23c`: `through` flag for pass-through side swap.
    - NS3a 初の舞・月白 (`ru-n3a`): persistent circle (`RuCircle`, r 1.4 m, 180 f, slows ×0.7 inside) stored in `Rus.circle`; NS3b (`ru-n3b`) erupts `RuPillar` at that circle (whiffs if left).
    - NS3c 次の舞・白漣 (`ru-n3c`) & `ru-sw13c`: expanding fan wave (`RuFan`, 0.5 → 2.4 m half-width, knockdown).
- **Hazard looks (`rs/duel-look/src/draw/rukia.rs`, registered in `kits::LOOKS`)**: `RU-BYAKURAI-LOOK`, `RU-SOKATSUI-LOOK`, `RU-RIKUJO-LOOK`, `RU-TSUKISHIRO-LOOK`, `RU-PILLAR-LOOK`, `RU-HAKUREN-LOOK` (0 allocations).
- **CPU & tools**:
  - `tables.json`: kit-scoped `ru-shikai-switch` (`apply: ["rukia"]`, `dswitch: 0.65`) in `strat_library` and 5 Rukia rows in `strat_lookup` (non-FQ plain strategy; other characters' strategies untouched).
  - `debug_ranges.json` & `debug/ranges.rs`: `85000–85099` (`RUKIA-DEBUG`: 85000 setup, 85001–85003 pointers, 85004 5 m distance, 85005 probe).
  - `duel-tools` `cvc.rs`: Rukia pairs `rk,kr,ri,ir,rh,hr,ry,yr,rr` added.
- **Data checksum**: `b1b04f306d95643c` → `498217f3c1767a3c` (`moves.json` 584, `debug_ranges.json` 91).
- **Gates**:
  - Host tests: `609 passed / 0 failed / 8 ignored` (including 6 Rukia integration tests: 4 CPU matches finish without halt and fire 63 Shikai switch combos total: vs Kenpachi 0–7 (4 sw), Ichigo 0–7 (12 sw), Hisagi 0–2 (28 sw), Yamamoto 1–6 (19 sw));
  - Clippy: `0 / 0 / 0`; `check-data PASS`; `check-deps` 0;
  - `cvc --check`: 88 / 193 / 224 equal;
  - `draw --check`: `2 OK + 137 RETIRED`, `allocs 0` 139/139;
  - `replay-gate.sh`: 83 OK / `--live` 99 OK;
  - `page-smoke.sh dist/rs-release`: `18/18`;
  - Scripted browser check (`?p1=rukia&p2=ichigo&log`, debug 85000 → `RU-N1A` → `1>2` `RU-SW12A/B/C` → `RU-N3A/B` + screenshot): 0 errors, startup heap **115.9 MB** / 116.6 MB cap (`wasm memory 115.9 MB`, default page `116.0 MB`).
- **Still open for next batches**:
  1. ~~Startup heap headroom~~ **Resolved (2026-12-17, §14.1 / DEVLOG §902)**: startup heap cut from **116.0 → 112.5 MB** (−3.5 MB, **4.1 MB headroom** under 116.6 MB).
  2. ~~SELECT 5th card (`NC = 4 -> 5`) & unretiring `rukia`~~ **Done (2026-12-17, DEVLOG §910)**: her card second from the left, both retired lists without her.
  3. Shikai look hooks (hem / face jaw rework per `FACES.md`; the 3 stance clips are in, DEVLOG §908; the ribbon is in, DEVLOG §909) and 3 Kikon cinematics (§11.4).
  4. Absolute zero (`zero`) & Bankai (`bankai`) segment tables and cold gauge numbers (**proposed in §15–§16, awaiting user 「可以」**).

### 14.1 Startup heap optimization (2026-12-17, DEVLOG §902)

User request (verbatim): 「這你說的建議處理」.

**Root cause measured.** All 766 built meshes total only 1.01 MB of floats, yet startup heap had grown to 116.0 MB (0.6 MB below the 116.6 MB cap) because:
1. `duel-app/src/main.rs` called `Meshes::build(data)` and held `MeshSrc(Arc<Meshes>)` forever, AND `FighterLooks::new(data)` (`duel-look/src/draw/fighter.rs`) called `Meshes::build(data)` **a second time** during `Game::on_page` just to keep `.ids`;
2. `StageMeshes::new(data)` re-parsed `tables.json mesh_ids` (766 rows) a second time;
3. `Data::embedded()` retained `Body.spec` (`Vec<Vec<Datum>>`), `Weapon.sections` (2.2 MB JSON vertex arrays), and `tables["mesh_ids" / "plaza_cracks" / "stage_ruins"]` permanently in `Box::leak`, even though nothing reads them after `Meshes::build`;
4. `MeshGpu` kept `Arc<Meshes>` alive forever after uploading all chunks to VRAM.

**Fix (presentation/startup only, zero sim/pixel change):**
- `Data::drop_mesh_sources(&mut self)` (`rs/duel-data/src/lib.rs`) releases `Body.spec`, `Weapon.sections`, and `mesh_ids` / `plaza_cracks` / `stage_ruins` right after `Meshes::build(&raw_data)` and before `Box::leak` / `Game` / Bevy allocate, so the WASM allocator reuses that memory.
- `Scene::new_with_ids`, `View::new_with_ids`, `FighterLooks::new_with_ids`, `DrawState::new_with_stage`, `StageMeshes::from_ids`, `Game::on_page_with_ids` share the single built `Ids` without rebuilding meshes.
- `MeshSrc` wraps `Arc<Mutex<Option<Meshes>>>` (taken once by `extract_frame`), and `MeshGpu::step` streams via `Meshes::take_mesh(id)`, freeing each mesh's CPU floats immediately after `queue.write_buffer` and dropping `src` when finished.

**Measured results (`dist/rs-release`, `index.gzip.wasm` 10.9 MB):**
- Default page: `116.0 → 112.5 MB` (**−3.5 MB**, 4.1 MB headroom under 116.6 MB);
- `?p1=rukia&p2=ichigo`: `115.9 → 112.5 MB` (**−3.4 MB**);
- `?view`: `92.2 MB`;
- Gates: `duel-data` / `duel-look` / `duel-app` tests 0 failed (new `drop_mesh_sources_and_take_mesh_preserve_scene`, `alloc` 10/10), clippy `0 / 0 / 0`, `page-smoke.sh` `18/18` (`wasm memory 112.5 MB` through the 17 s fight).

## 15. Cold gauge & Absolute Zero (`zero`) segment table (approved: the user, 2026-12-18, 「可以」; built §18)

All numbers below are knobs (`tuning.json` / `rukia::state`). Only the Shikai combines on temporary switch (R14); in `zero` and `bankai` a temporary switch plays the target pointer's plain NS route and still counts as a pointer change for cooling (R6).

### 15.1 Cold gauge (`zero`: 0 °C → −273.15 °C) & Bankai entry

| Knob | Proposed value | Rule |
|---|---|---|
| Range | `0.0 ..= 273.15` (shown as `−0 °C` .. `−273 °C`) | Starts at 0 °C on awakening (and after Bankai ends, R7) |
| Cool on AS pointer change | `−45 °C` (`+45.0`) | Only when AS writes `new_ptr != old_ptr` (looping one pointer cools nothing) |
| Cool on temporary switch | `−55 °C` (`+55.0`) | Net cooling after SP warming (`+12 °C`) is `−43 °C` |
| Warm on SP segment | `+12 °C` (`−12.0`, floor 0 °C) | Paid on every NS / AS segment started |
| Rung 1 (`−18 °C`) | SP dmg **×1.10**, Kikon base 2 | Canon −18 °C Shunpo cut |
| Rung 2 (`−50 °C`) | SP dmg **×1.20**, Kikon base **3** (+1) | Canon −50 °C ice quake |
| Rung 3 (`−150 °C`) | SP dmg **×1.35**, Kikon base **3**, Kikon follow speed ×1.15 | Lead's rung between −50 and −273 |
| Floor (`−273.15 °C`) | Enter **Bankai 白霞罸** at next neutral | Brief invulnerable release pose; no button needed (R1) |
| Bankai duration | **10.0 s** (`600` ticks) or any Bankai Kikon ends it early (R7) | Returns to `zero` at 0 °C, **no penalty** (R12) |
| Bankai boosts | SP dmg **×1.50**, Kikon base **4** (cap 5) | Greatly strengthened SP & Bankai Kikon (R1) |

### 15.2 Absolute Zero (`zero`) NA / SA & three pointer routes (§10.3)

| Move | S / A / R | Dmg | Reach | React | Notes / answer |
|---|---|---|---|---|---|
| `ru-z-j1` | 14 / 3 / 12 | 34 | 1.6 | flinch | cold slash |
| `ru-z-j2` | 8 / 3 / 13 | 36 | 1.6 | flinch | return slash |
| `ru-z-j3` | 9 / 3 / 18 | 44 | 1.8 | stagger | frost spin |
| `ru-z-sa` | 14 / 4 / 20 | 56 | 2.2 | stagger | frost palm turn |
| **1 凍觸** a `ru-z-n1a` | 18 / 3 / 18 | 45 | 2.0 + 2.0 slide | flinch | melee + frost slow ×0.7 |
| b `ru-z-n1b` | 13 / 3 / 18 | 65 | 2.0 | stagger (`stun 28`) | melee freeze grip |
| c `ru-z-n1c` | 16 / 3 / 32 | 105 | 2.4 | knockdown | melee zero-palm shatter |
| `AS1` `ru-z-as1` | 10 / 3 / 22 | 48 | 2.4 | flinch | steals 35 FS + frost slow |
| **2 氷震** a `ru-z-n2a` | 18 / 3 / 20 | 48 | 0–5.5 m line | flinch | Haz.: thin ground ice crack; side Step |
| b `ru-z-n2b` | 14 / 3 / 20 | 72 | 0–6 m, r 1.5 | stagger | Haz.: delayed spikes at f2; Step off mark |
| c `ru-z-n2c` | 18 / 3 / 34 | 105 | r 4.0 round her | knockdown | Haz.: −50 °C ice quake disc; Hoho / space out |
| `AS2` `ru-z-as2` | 12 / 3 / 18 | 58 | 2.6 | launch | ice quake uppercut |
| **3 静止** a `ru-z-n3a` | 18 / 3 / 18 | 40 | 2.2 + 3.0 slide | flinch | melee stillness dash (`turn-armor`) |
| b `ru-z-n3b` | 13 / 3 / 18 | 70 | 2.4 + 3.0 `through` | stagger | pass-through freeze + frost slow |
| c `ru-z-n3c` | 16 / 3 / 34 | 115 | 0–6 m, r 1.5 | knockdown | Haz.: delayed shatter on foe; Step / Hoho |
| `AS3` `ru-z-as3` > `3b` | 10 / 3 / 14 > 14 / 4 / 34 | 65 > 120 | 3.0 `through` | stagger > knockdown | pass freeze > shatter |

## 16. Bankai 白霞罸 (`bankai`) segment table (approved: the user, 2026-12-18, 「可以」; built §18)

| Move | S / A / R | Dmg | Reach | React | Notes / answer |
|---|---|---|---|---|---|
| `ru-b-j1` | 14 / 3 / 11 | 38 | 1.8 | flinch | white-mist cut |
| `ru-b-j2` | 8 / 3 / 12 | 40 | 1.8 | flinch | return cut |
| `ru-b-j3` | 9 / 3 / 16 | 48 | 2.2 | stagger | frost arc |
| `ru-b-sa` | 12 / 4 / 18 | 64 | 2.6 | stagger | mist turn sweep |
| **1 霞の柱** a `ru-b-n1a` | 16 / 3 / 18 | 55 | r 2.6 round her | flinch | Haz.: close mist ring |
| b `ru-b-n1b` | 13 / 3 / 18 | 85 | r 2.8 round her | stagger | Haz.: rising frost pillar |
| c `ru-b-n1c` | 16 / 3 / 30 | 130 | r 3.4 round her | knockdown | Haz.: sky-reaching Hakka pillar |
| `AS1` `ru-b-as1` | 10 / 3 / 20 | 55 | r 2.6 | flinch | steals 40 FS |
| **2 白霞の波** a `ru-b-n2a` | 16 / 3 / 18 | 55 | 0–8 m fan | flinch | Haz.: fast mist wave; Hoho / wide Step |
| b `ru-b-n2b` | 14 / 3 / 18 | 85 | 0–9 m fan | stagger | Haz.: wide white-mist surge |
| c `ru-b-n2c` | 16 / 3 / 32 | 130 | 0–10 m fan | knockdown | Haz.: full-reach Hakka wave |
| `AS2` `ru-b-as2` | 12 / 3 / 16 | 68 | 3.5 | launch | mist surge launch |
| **3 風化** a `ru-b-n3a` | 16 / 3 / 18 | 50 | 2.4 + 3.0 slide | flinch | melee frost touch + slow ×0.7 |
| b `ru-b-n3b` | 12 / 3 / 18 | 85 | 2.6 | stagger (`stun 28`) | melee deep-freeze lock |
| c `ru-b-n3c` | 16 / 3 / 32 | 140 | 3.2 | knockdown | ice-dust crumble burst |
| `AS3` `ru-b-as3` > `3b` | 10 / 3 / 14 > 14 / 4 / 32 | 75 > 135 | 3.4 | stagger > knockdown | freeze > crumble to ice dust |

## 17. NA five links (2026-12-18, DEVLOG §913)

The user, 2026-12-18: 「請把露琪亞的 ATK 改成 5 段攻擊」

- The NA string goes from 3 links to 5: `ru-j1 > ru-j2 > ru-j3 > ru-j4 > ru-j5` (`strings` `[ru-j3, q, ru-j4]`, `[ru-j4, q, ru-j5]`; both moves in `kits.rukia.base` `moves` and `cls` as `na`).
- Table as built (S / A / R, dmg, react): J1 14/3/12 32 flinch, J2 8/3/13 32 flinch (both unchanged); J3 9/3/18 40 stagger -> 9/3/14 34 flinch (whiff 24 -> 20; clip unchanged); J4 new 8/3/13 34 flinch, `ru-s-enbu` (clip_speed 1.375, whiff 20, adv_block -2); J5 new 12/3/20 44 stagger, `ru-s-k3` (clip_speed 2.167, whiff 26, adv_block -4), flagged `ender` on the move and its hit like Ichigo's and Hisagi's J3 (the flag makes the next move off a landed ender chase: `end_chase`). Reach 1.5 and the vol are J1-J3's; `duel-look/tests/art.rs` drawn reach stays within +-0.15 m (no reach change).
- Tests: `na_string_is_five_links` (the chain, only J5 staggers); `rukia.rs` kit move count 35 -> 37; `duel-data` moves 584 -> 586, float checksum ea9085646d78cd1c -> 515f6b2c44f33274. `gate-rows-2113.txt` (this build's own regression pin since §910): every Rukia row and the rows after them in the seeded stream re-pinned (15 lines); no frozen-key row.
- Gates: `cargo test --workspace --profile fast` 615 passed, 0 failed; clippy `-D warnings` clean; `check-data PASS`; `cvc --check` 88 / 193 / 224 lines equal (Rukia is in none of them); `alloc` 11 passed; no Rukia trial rows in the key (the Lisp trials are retired).

### 17.1 AS by press (2026-12-18, DEVLOG §914)

The user, 2026-12-18: 「J1, J2 對應指針一 J3, J4 對應指針二 J5 對應指針三」

- `core.as-by-press` [1,2,3] -> [1,1,2,2,3]: an SP after J1 or J2 starts AS1 (pointer 1), after J3 or J4 AS2 (pointer 2), after J5 AS3 (pointer 3). The same shape as Ichigo's, Hisagi's and Kenpachi's.
- Test: `na_string_is_five_links` asserts the table (`rukia.rs`, kit `base`).

## 18. Absolute zero and the Bankai as built (2026-12-19, DEVLOG §916)

The user, 2026-12-18, on §15–§16: 「可以」. Then (AskUserQuestion, 2026-12-19) on the clip plan and the open points:

| # | Question | Answer (verbatim) | Offered, not taken |
|---|---|---|---|
| R15 | The clip plan (§18.4) | 「可以」 | changes first |
| R16 | Drawing hit reach past ~1.9 m | 「特效補＋卍解長冰刀」: looks carry zero's reach (palm frost, tip frost); the Bankai gets canon's longer ice blade as its own weapon | cut the sim reach; accept the gap |
| R17 | Zero's and the Bankai's NA length | 「也改 5 段」: five links and as-by-press [1,1,2,2,3], as the Shikai (§17) | keep 3 (recommended) |
| R18 | Shared clips (AS1 / AS2 in all forms, the Bankai's 風化 replaying zero's 凍觸) | 「每招各自新做」: every move its own clip | share for this batch (recommended) |

And on the pipeline: 「記得要參照 /duel-anim-pipeline 的流程」 (the forms' own clips go through skill `duel-anim-pipeline`).

After the motion research (`docs/research/rukia-awaken-anim/refs/`, SYNTHESIS.md; the user: 「你設計動作時有先對相關的武術與遊戲/動畫的動作進行分析嗎？」, 「好」), AskUserQuestion 2026-12-19:

| # | Question | Answer (verbatim) | Offered, not taken |
|---|---|---|---|
| R19 | Canon's long hold → one burst does not fit a 14 f startup | 「做成類似快慢刀的風格」, then 「按住蓄勢、放開出手」: in absolute zero, holding J / SP keeps her in the held tell (up to about 1 s), releasing strikes; a tap is the fast blade; the CPU uses it too | keep every S, stillness in stances / R / Kikon (recommended); lengthen some startups |
| R20 | Zero's NA has sim slide 0, so the drawn slide-in rocks back and forth over 5 links | 「每段給一點實際前移」, 「每段 0.3 m」 | keep 0, judge in play (recommended); 0.15 m; 0.3 then more on J4 / J5 |
| R21 | The Bankai entry is 23 f against canon's ~6 s release | 「做成獨立的解放過場」: a release cinematic on entering the Bankai (storyboard first) | keep 23 f, the full release later as a Kikon (recommended) |
| R22 | The release storyboard (`docs/research/rukia-awaken-anim/hakka-cine.md`, RU-HAKKA-CINE 192 f) and repeats | 「可以，第二次起播短版」: the full cinematic on her first Bankai of the match, the 23 f `ru-hakka-in` after | the full one every time; ~300 f |
| R23 | Which moves hold (R19) | 「普攻 J 續力，SP 則是本身就帶有不同節奏」: only J holds; the SP segments carry fast / slow rhythm in their own motion | NA + NS / AS holds (recommended: NA only) |
| R24 | Does a held strike gain anything | 「沒有，純騙時機」 | damage by hold; a guard break when full |
| R25 | Can Step cancel the hold | 「可以」 | no |
| R26 | The awakened motion redesign (「絕對零度跟卍解動作請根據原版風格與戰鬥特色重新設計」; `docs/research/rukia-awaken-anim/table.zh-TW.md`, 46 slots, fast / slow per SP segment, every S kept) | 「可以」 | the slow segments' S +4 f |
| R27 | The Bankai's J links also move in the sim | 「要」: ru-b-j1..j5 `slide` 0.3, reach −0.3 (as R20) | keep |
| R28 | A fast segment stands still 6–12 f before its strike | 「第 0 幀用特效提示」: an f0 look cue (frost on the palm or tip, the ribbon lifting), the body still (look task L4) | a small head / shoulder move on f0 |
| R29 | Zero's SA draws ~1.4 m against its 2.2 m hit (a quarter turn on the spot, no step) | 「先裝，之後補刀尖冰霜特效」: install the clip with `skip.reach` (L2), add the tip-frost look (L2) later | wait for L2; cut the hit reach to ~1.5 m |

The lead's calls with them (design, not feel): the hold freezes the move in its held tell inside her own tick hook (no shared sim code), up to 60 f, then strikes; she is counter-hittable while holding (it is startup); the phone reads a J hold inside strings and from neutral; the CPU holds on its own rolls in absolute zero only (so no other pairing's stream moves); the Bankai cinematic starts when both fighters are free (never erasing her combo's launch or knockdown). R20 is done honestly: each zero J link moves her 0.3 m in the sim and its hit volume's reach drops by 0.3 m, so the threat range from where she started is unchanged; the clips' drawn root slide is re-cut to match.

### 18.1 Rules

- **Forms**: `kits.rukia.zero` (ABSOLUTE ZERO, `awaken_form` of all three forms, Kikon base 2) and `kits.rukia.bankai` (HAKKA NO TOGAME,
  Kikon base 4, `duration` 10 s, `inherit` zero, `exit_hook` `RU-BANKAI-EXIT`). `Form::Zero` appended to the sim's `Form` (the one
  shared-code edit). No `aw_mult`, no `switch_route` in either (R14: a temporary switch plays the plain target route).
- **The cold gauge** is the kit meter (`COLD`, 0..273, `start` 0), driven by her own `RU-TICK` in zero, read off her state each step (no
  new shared hook): an AS whose pointer differs from the last one seen cools +45; the first segment of a temporary switch cools +55; every
  paid NS / AS segment warms −12 (cool first, then warm, clamp 0..273: a switch nets +43, an SP at 0 stays 0). Consts and pure fns in
  `rukia/state.rs` (`cold_after`, `rung`, `sp_mult`, `kikon_n_for`). Ceiling: two SP segments started in one step count as one (the core
  starts one a step).
- **Rungs**: SP damage (her NS / AS moves and the hazards they fire) ×1.10 / ×1.20 / ×1.35 at cold ≥ 18 / 50 / 150, read at hit time
  (`RU-DMG-MULT`); Kikon +1 at cold ≥ 50 (`RU-KIKON-N`, cap 5). The Bankai: ×1.50, its data's 4 (no rung bonus). **Deferred**: rung 3's
  Kikon follow speed ×1.15 (no existing hook).
- **Into the Bankai** (R21 / R22, built 2026-12-19): cold ≥ 273 and free (idle, guard or run, no lock): `set_form(Bankai)`, meter
  pinned 273. The FIRST Bankai of a match (`Rus.hakka_seen`, kept by `reset`) waits until he is free too (idle, guard or run, on the
  ground), then plays **RU-HAKKA-CINE** (`rukia/cine.rs`, 192 f, hold 112; `kits.rukia.bankai.cine`; both idle after): the match is
  paused inside (hits, hazards, gauges and the clock are skipped while `m.cine` runs), so the 10 s starts after it and cold stays 273;
  frame 0 stages both at the arena's centre 6.5 m apart (`cine_stage` + `cine_place`), given back at the end. Later Bankais keep the 23 f
  `ru-hakka-in`, invulnerable 23 f. Look: `duel-look/src/cine/rukia.rs` (the storyboard's beats with existing fx primitives; deferred
  effects are listed in its header). Debug 85009 plays it now.
- **Out of the Bankai** (R7, R12: no cost): the generic 10 s `form_left`, or a reset after HER Kikon / Soul Break (her `Gauges.kikons`
  rose since the last reset; the opponent's Kikon leaves it running), so never inside the cinematic. Every exit lands in zero at cold 0
  (`RU-BANKAI-EXIT`).
- **Hazards** (no new `HazardKind`, no new look; reach and radius from each row's `reach`, damage and reaction from `params`):

| Rows | Hook | Fires | Built from |
|---|---|---|---|
| `ru-z-n2a` | `RU-LINE` | f18 | the 白雷 `Wave`, 0–5.5 m (the crack reuses the beam's look) |
| `ru-z-n2b`, `ru-z-n3c` | `RU-MARK` | f2, lands at S | `RuMark` r 1.5 on him, frost |
| `ru-z-n2c`, `ru-b-n1a` | `RU-RING` | S | `RuCircle` round her, r = reach |
| `ru-b-n1b`, `ru-b-n1c` | `RU-PILLAR-SELF` | S | `RuPillar` round her |
| `ru-b-n2a/b/c` | `RU-FAN` | S | `RuFan` to 8 / 9 / 10 m |

- **Melee frost** (slow ×0.7, 120 f) on a landed `ru-z-n1a`, `ru-z-as1`, `ru-z-n3b`, `ru-b-n3a`; `ru-z-n3a` has `turn-armor`; the
  AS1 rows are melee (Shikai AS1's `ranged` / `no-close` hit flags cleared).
- **NA five links (R17)**: as §17 in both forms (J3 a flinch link, J4 new, J5 the stagger ender, `as-by-press` [1,1,2,2,3]). Zero: J3
  9/3/14 36, J4 8/3/13 36, J5 12/3/20 46 stagger (reach 1.6 / 1.6 / 1.8). The Bankai: J3 9/3/13 40, J4 8/3/12 40, J5 12/3/18 52 stagger
  (reach 1.8 / 1.8 / 2.2). Borrowed clips as the Shikai's J4 / J5 (`ru-s-enbu`, `ru-s-k3`).
- **Clips for now**: every new move borrows a Shikai clip with `clip_speed` set so its impact mark lands on S (the build order's
  functional clips); `ru-hakka-in` plays `ru-s-stance-3`. Kikons play `SOUL-BREAK-CINE`.
- **Debug** (85000–85099): 85006 awaken now (zero, cold 0), 85007 cold 260, 85008 the Bankai now; the probe prints `form=` and `cold=`.

### 18.2 Tests and gates

- `tests/rukia.rs`: awakening enters zero at cold 0; AS to a new pointer 33 (+45 −12), the same pointer again 33 → 21; SP at cold 0 stays
  0; a switch from 0 gives 43 and plays `ru-z-n2a`; cold 273 + free → the Bankai, `ru-hakka-in`, invulnerable; 600 steps → zero at 0;
  her Kikon in the Bankai → zero at 0, the opponent's → still the Bankai; NS1a at cold 150 hits harder than at 0; cold 49 → 50 Kikon 2 → 3;
  all ten hazard rows spawn; the frost melee rows chill; the debug script 85000 → 85006 → 85007 → 85008; CPU matches vs Ichigo,
  Kenpachi, Hisagi finish and her CPU reaches zero; the awakened forms' five-link NA.
- `tests/yamamoto.rs` `bankai_looks_data` allows rukia/zero's turn armour; `tests/hisagi.rs` `bankai_dead_zones_and_annulus` knows
  `RU-DMG-MULT`.
- `gate-rows-2113.txt`: only Rukia's pairings re-pinned (she now awakens, and the awakened NA is five links; e.g. RUKIA KENPACHI
  217.3 / 209.9 s → 209.8 / 266.9 s, forms ZERO NOZARASHI); no row without her moved. `pointer_changes_cool_and_sp_warms` presses 3 for
  AS2 under [1,1,2,2,3].
- `cvc --check` 88 / 193 / 224 lines equal (after the shared `Form` edit), `check-data PASS`, clippy 0 / 0 / 0, alloc 11 passed,
  page-smoke 18/18.

### 18.3 Open

- Rung 3's Kikon follow ×1.15; the three Kikon cinematics per form; the HUD shows the meter as the generic `COLD` bar (0–273), not °C.

### 18.4 The clip plan (skill `duel-anim-pipeline`, R15–R18)

The Director's plan is the batch's input: `docs/research/rukia-awaken-anim/` (`style.md` the style cards, `plan.json` one row per clip
from `build_plan.py`, `table.zh-TW.md` the table the user approved, revised for R16–R18). 45 slots: 44 new clips, 1 reused (zero's
pointer-1 stance `ru-s-stance-1`); old clips (`ru-palm`, `ru-drop`, `ru-s-tsurara`, `ru-s-hainawa`, `ru-flower`, `ru-hakka`) only seed.
Ten groups: 1 zero J1–J3 + stances 2–3 (first, alone); 2 zero J4–J5 + SA; 3–5 zero's pointer routes with their AS; 6 the Bankai's
stances + `ru-hakka-in`; 7 its NA + SA; 8–10 its pointer routes with their AS. Groups 6–10 run on a stand-in blade (W1).
**W1, the Bankai's blade** `ru-hakka-blade`: Sode no Shirayuki's shape in translucent ice, `len` 1.4 (the Shikai's 0.9), measured on
the Shikai clips (planted cuts draw 1.78–1.93 m, a step-cut 2.00 m); it carries J1–J5 and n3a; SA, AS1–AS3b, n3b, n3c stay carried by the
mist / ice-dust looks. Before W1 is installed: a floor check of its tip over every clip the Bankai plays, and the startup heap. Style: absolute zero is stillness that strikes (a held tell, one short sharp beat,
the blade low and back or point-down, the left palm touches); the Bankai is wide, slow and brittle (level arcs at full arm, end poses
freeze, the pillar a vertical line and the wave a horizontal one). Reach past what a blade draws is carried by looks (zero: palm frost,
tip frost) and by the Bankai's own longer ice blade (R16, a weapon task before the Bankai's groups).

#### 18.4.1 Group 1 installed (2026-12-19, DEVLOG §917)

Absolute zero's J1–J3 and pointer 2 / 3 stances, through the pipeline (Haiku Body, Sonnet / Haiku animators, four Opus Director reviews):

| Clip | Accepted cell | Hit line (clip-fk) | Drawn reach vs vol 1.6 |
|---|---|---|---|
| `ru-z-j1` | ws2 round01 b0_a0 (from the stance, slide-in; the hit held still) | at him, 0.72–0.77 m | 1.649 |
| `ru-z-j2` | round03 b1_a0 (seed `ru-s-shimochiri` f9) | to her right front, 0.58 m | 1.549 |
| `ru-z-j3` | round01 b1_a0 (weight back, then a lunging thrust) | at him, 0.66–0.91 m | 1.666 |
| `ru-z-stance-2` | round03 b0_a0 | hilt at her right thigh, blade across the left shin, tip at the left foot | — |
| `ru-z-stance-3` | round01 b1_a0 | tip trailing behind on the floor | — |

- The string reads mid → low → high on its lines and arm → arm + hip → hips in the body (hip turn 0 / 27 / 4, slide 0.35 / 0.40 / 0.50 m).
- Installed: `clips.json` +5 (451 → 456), `moves.json` `ru-z-j1..j3` `clip` only (`clip_speed` 0.714 / 1.25 / 1.222 kept), `kits.rukia.zero.core.stances`
  `[ru-s-stance-1, ru-z-stance-2, ru-z-stance-3]`; sources in `docs/research/rukia-awaken-anim/accepted/`.
- New test `duel-look/tests/art.rs` `art_rukia_zero_j_reach` (drawn tip within ±0.15 m of the hit volume; her first reach guard).
- What the reviews changed in the pipeline: the plan's "feet planted" could not reach (her cuts reach by 0.22–0.66 m of root travel;
  planted tops at 1.39 m), so J1–J3 slide in; `enter` takes `"last"`; ties go to review; no shared hit seed across branches or links; the
  Body never invents a direction; zero rule 7 (the free hand never thrown out); stance-2's row was redrawn to what a 0.72 m blade can do;
  two new audit checks `aim` and `tip_at` (audit 639c719d).
- Gates (presentation only): 628 passed / 0 failed, clippy 0 / 0 / 0, alloc 11, `rukia` 19, `gate-rows-2113` unchanged, check-data PASS
  (51a7686612937fe5), page-smoke all pass; the real page (`?p1=rukia&p2=ichigo`, debug 85000 → 85006 → J J J) exit 0, no engine error.

### 18.5 The J hold and the 0.3 m link as built (2026-12-19, DEVLOG §918; R19–R20, R23–R25)

- **The hold** (`RU-TELL`, a move `tick` on ru-z-j1..j5; no shared sim code): at the tell frame S−3 (J1 11, J2 5, J3 6, J4 5, J5 9) with
  J down, the move's frame counter holds (`f.hold` counts, `TELL_MAX` 60), the slide stops and the clip freezes (`AnimSpeed` 0); a
  release or 60 f strikes (`AnimSpeed` back to the move's `clip_speed`); a tap released before the tell is the fast blade. Step cancels
  the hold (R25). No reward (R24); she is plain startup, so a hit ends it. A finger still down at the next link's tell holds that link too.
- **Phone**: a new contact bit `Thumb.atk` (a lower-zone finger resting); the phone holds inside strings (J2–J5). From neutral it does
  not (the lead): firing J 40 ms after a lower-zone touch would take the rest-flick Hoho out of the lower zone; `press_tap_lo` stays,
  off, for a later choice.
- **CPU** (`cai_tell_hold`, rolled once per own neutral J, only in absolute zero, so no other pairing's stream moves): hold chance
  0.15 / 0.30 / 0.50 (EASY / NORMAL / HARD), 15–44 f. Not yet: holds inside strings; the light MCTS model ignores the freeze.
- **The link** (R20): ru-z-j1..j5 `slide` 0.3, reach −0.3 (J1–J4 1.6 → 1.3, J5 1.8 → 1.5). The sim slides `60 × slide / S` m/s over
  S−1 frames, above the lunge stop (0.95 m), so a link moves 0.3 × (S−1)/S (J1 0.279, J2 0.263, J3 0.267): the threat range from her
  start is 0.02–0.04 m under the old one (0.32 would restore it). `art_rukia_zero_j_reach` is ignored until the clips' root slide is re-cut.
- Tests: `j_hold_freezes_at_the_tell_then_strikes`, `zero_j_links_move_her_03_m`, `cpu_holds_j_only_in_zero`,
  `phone_finger_holds_the_tell`; `touch.rs` `j_hold_pad`. Gates: 631 passed / 0 failed, clippy 0 / 0 / 0, alloc 11, check-data PASS
  (e449e99b38623e8d), cvc 88 / 193 / 224 equal, page-smoke 18/18; `gate-rows-2113` re-pinned for Rukia's pairings only.

### 18.6 The cold strip in the HUD (2026-12-20, DEVLOG §920)

The user: 「從哪裡看出目前的冷度？」 — the cold was not drawn (the kit strip had only Kenpachi's 腕 / 解 and Yamamoto's 炎 / 爆炎).
- Zero: "ZERO" then a bar filling with the cold (meter / 273), ticks at 18 / 50 / 150, the value as "-N C"; at 273 the bar pulses white (the
  Bankai at her next neutral). Bankai: 卍解 and the bar full and white (no countdown yet: `form_left` is not in the HUD model).
- Keyed through the meter's `label` hook `RU-HUD-LABEL` ("COLD" / "HAKKA" → strip kinds 6 / 7); `hud/plate.rs` `cold()`, the phone deck's
  strip range widened to 2..=7. Presentation only: draw check 2 OK + 137 RETIRED, allocs 0 in all 139.
- The baked HUD font has no 冷, 白霞罸 or °, so the label is "ZERO", the Bankai's 卍解 and the unit "C"; the SDF baker is on
  `lisp-archive` (`tools/sdf-bake.py`), so a rebake would bring the kanji back.

### 18.7 The awakened looks restored (2026-12-20, DEVLOG §922)

The user: 「你卍解連角色外觀都沒換」. The Lisp-era rows pruned in da2b87be come back: bodies `rukia-zero` (white hair, the ice keyline, the
black shihakushō: the user's 2026-09-28 call that −273 borrows the Bankai's colouring) and `rukia-bankai` (white kimono, white hair), and
the ice blade `ru-ice` (len 1.34 against the Shikai's 0.9; the plan's W1 asked 1.4). `kits.rukia.zero` / `.bankai` body + weapon; mesh ids
766–870 (105). The ribbon (`RU-DRAW`) also draws on `ru-ice`. RU-HAKKA-CINE shows the Shikai body and blade from f0 and swaps at the
white-out (f46). Not restored: `ru-bk-gore` / `ru-bk-sleeve` and the other cloth attachments (the Rust port draws no gore / sleeve cloth).
Presentation only (the sim reads only `hurt_r` / `hurt_h`, identical in the three bodies): draw 2 OK + 137 RETIRED, allocs 0; 636 passed /
0 failed. Heap: `?p1=rukia&p2=ichigo` 109.6 → 114.8 MB (cap 116.6), the default page 112.6 → 111.8.

### 18.8 The Bankai's cloth (2026-12-20, DEVLOG §926)

The user (2026-12-20): 「過場跟卍解布料，然後絕對零度跟卍解動作請根據原版風格與戰鬥特色重新設計」 (this is the cloth part).
`rukia-bankai` had no cloth (the Lisp `ru-bk-gore` / `ru-bk-sleeve` and the ribbons went with the pruning, da2b87be). Now
`draw/rukia.rs` `bk_cloth` (called from the `RU-DRAW` adapter in `kits.rs` when the drawn body is `rukia-bankai`) draws, as camera-facing
toon strips on the posed body, the Lisp's three pieces: 8 **gores** (0.9 m, half-width 0.06 to 0.125, hinged 0.15 m out from the pelvis
and opened by `hem.rs`'s hem spring: rest 0.1 rad + 1.6 per rad of yaw lag + the back / side swing), two knee-long **sleeve panels**
(damped pendulums from the forearms' middles, 0.56 m, 0.92 of the speed kept a step) and three **ribbons** from the bow at her back
(10 verlet segments of 0.22 m, gravity, drag 0.03, three length passes, the plaza a floor taking half the speed of a lying point).
Cosmetic state `KitState.ru_cloth` (fixed arrays, ~2 KB; no heap), no data-file change (`DATA_FORMAT.md` untouched), no new knob (the hem
spring reads Ichigo's / Yamamoto's `*YA-HEM-*`). The zero body (`rukia-zero`, the black shihakusho) is not given the hem: it has none in
the Shikai either. Tests: `bankai_ribbon_chain_stays_finite_on_the_plaza`, `rukia_bankai_cloth_allocates_nothing`.

### 18.9 Absolute zero group 2: J4 and the SA installed, J5 held back (2026-12-20, DEVLOG §932)

The user (2026-12-20): 「繼續」 (group 2 of §18.4's plan), then 「先裝，之後補刀尖冰霜特效」 (R29).
- `ru-z-j4` (accepted from round 2, cell b0_a0, audit score 1.0) replaces the borrowed `ru-s-enbu`; `ru-z-sa` (round 2, b0_a1, with
  `skip.reach` L2, R29) replaces the borrowed `ru-spin`. `clip_speed` unchanged (J4 1.375, SA 0.786): the sheets were compiled against it.
  Sources in `docs/research/rukia-awaken-anim/accepted/ru-z-j4/` and `ru-z-sa/` (sheet + strip).
- `art_rukia_zero_j_reach` now walks J1-J4 (art vs edge 1.364 / 1.257 / 1.296 / 1.256 against 1.3, all inside ±0.15 m); the SA stays out
  of it until the L2 tip frost carries its last ~0.8 m.
- J5 (`ru-z-j5`) is not installed and keeps its borrowed clip: the best cell (round 1, b1_a3) raises to 1.92 m, slows the raise and
  peaks on the hit (1.41 m), but its cut does not cross her body (the f14 tip +0.10 m on her right, the end +0.82 m right). Two cells
  failed on that diagonal. Director unblock (DEVLOG §933): the side is a measure line now (`tip_side`, audit 0d3404f5: f14 ≤ 0, f17–f22 ≤ −0.35 m), and the cut's second half comes from `ru-z-j1` f12–f16 (its tip −0.07 → −0.60 m, 0.72 → 0.24 m high).
- Gates: check-data PASS (checksum 8e33ee4c585fd01d → f8f6840708e73901, clips 456 → 458); duel-data / duel-look / duel-app tests 0
  failed (`fk.rs` Rukia's unkeyed clips 56 → 58); `rukia` + `gate` tests pass, the fixture unchanged; alloc test, clippy (host and
  wasm32) clean; draw 2 OK + 137 RETIRED, allocs 0; page-smoke all pass. Presentation only: no match test.

### 18.10 Groups 2–6 installed: zero J5, 凍觸, 氷震, the Bankai stances and the release clips (2026-12-20, DEVLOG §933–§938)

The user (2026-12-20): 「繼續」. Installed from the pipeline (sources in `docs/research/rukia-awaken-anim/accepted/<clip>/`):
- zero `ru-z-j5` (§18.9's block undone by `tip_side`, DEVLOG §933); 凍觸 `ru-z-n1a`, `ru-z-n1b`, `ru-z-n1c`, AS1 `ru-z-as1`; 氷震 `ru-z-n2a`,
  `ru-z-n2b`, `ru-z-n2c`, AS2 `ru-z-as2`. Each move's clip switched from its borrowed Shikai clip; `clip_speed` unchanged (the sheets are
  compiled against it). J5's drawn tip 1.458 m against its 1.5 m edge (`art_rukia_zero_j_reach` now walks J1-J5).
- The Bankai's pointer stances `ru-b-stance-1/2/3` (kits.json `bankai.core.stances`; they borrowed the Shikai's and zero's), measured where
  the blade sits (stance 1: the tip beyond her right foot; 2: level at shoulder height at him, 1.50 m ahead; 3: the hand by the shoulder
  at 1.23 m, the blade slanting down to 0.93 m); `apart` joints 0.16-0.24 m, tips 0.96-2.34 m.
- `ru-hakka-in` (23 f, = `BANKAI_INVULN`): the move plays it (it played `ru-s-stance-3`); RU-HAKKA-CINE plays its f0-9 at 0.375 (24 f)
  then holds, its f9-11 snap under the white-out (f46-48) then holds, and the new `ru-hakka-slide` from f126 (it played `ru-hakka`).
- Audit changes that came out of the reviews: measure kinds `tip_side` / `side` / `forward` / `tip_speed` and the tip's `part_y`; the
  hit timed on the row's `striker` (a palm strike was timed on the blade); the brief's sheet carries the row's `striker`, `skip` and a
  stance's `measure`. Row changes: as2's rip moved to the spike (L2); as1's aim side 0–0.25 → 0–0.3 m; stance-3's tip forward ≥ 1.15 m.
- Left: groups 5 and 7–10 (静止 + AS3/AS3b, the Bankai NA, 霞の柱, 白霞の波, 風化); the L1 / L2 / L4 looks.

## 19. Her play, second look (2026-12-23)

The user: 「你能再幫我改善露琪亞的遊戲性設計嗎？」, 「你先看一下放置在歷史 branch 中的原版露琪亞玩法，在思考要怎麼進行修改」.

**What she really plays** (NORMAL, 40 matches against each of the other four (the one brain: three, the halt below cut its Yamamoto run); `duel-tools arena` on the branch `wip-one-stage2`, `--moves 1`;
per match, today's CPU / the one brain, which looks for what pays):

| | today's CPU | the one brain |
|---|---|---|
| Time in the Shikai / absolute zero / the Bankai | 128 / 228 / **0.2 s** | 30 / 70 / **0 %** |
| The six switch routes, starts (18 moves) | **1.0** | **0** |
| AS1 among her AS, Shikai / zero | 80 / 84 % | 81 / 83 % |
| Wins against K / I / H | 2.5 / 22.5 / 2.5 % | 55 / 92.5 / 77.5 % |

- **The Bankai is out of reach**: a match in zero pays about 100 SP segments x −12 against 273; only a new pointer cools (+33 net), and
  J1-J2 > AS1 keeps writing pointer 1.
- **The switch routes have no window**: they open when the awakening gauge has been full once, which is when she awakens and loses them.
- **The numbers are not the fault**: played for what pays, the same kit wins; so no damage buff.
- The frost slows and leads to nothing: no decision hangs on it.

**What the old Rukia had and the port dropped** (DUEL_RUKIA, DUEL_RUKIA_TYBW §4): the Shikai built frost layers on him and each string's end
burst its own number for its own benefit; absolute zero was a wager (colder: slower, stronger; guarding and blocked blades cooled her, a Hoho
+50, acting and time warmed her). The core system has no guard, so the cooling lost its source.

**Found on the way**: the Bankai running out with a J latched halted the game (`kit_next` "a latched link"); fixed, `rukia.rs`
`the_bankai_runs_out_with_a_link_latched`.

### 19.1 Decided (the user, 2026-12-23: 「照你建議的處理」, to the lead's three questions)

| # | Question | Decision | Replaces |
|---|---|---|---|
| R30 | Both old cores back on the two buttons: the frost layers (Shikai) and the cold wager (absolute zero)? | yes; absolute zero first, then the Shikai | the frost that only slows; §15.1's cooling |
| R31 | The Shikai's switch routes open while he carries frost | yes | R11 「一樣要滿過一次」 (a full gauge still opens them too; the 1.15x gauge stays) |
| R32 | Holding J in absolute zero cools her | yes | R24 「沒有，純騙時機」 (no damage or guard break: only the cold) |

R1 and R6 stand: a new pointer cools, SP warms a little, the bottom is the Bankai.

### 19.2 The rules to build (every number a knob for play)

**Absolute zero, the cold wager** (`Gauges.meter`, 0-273; `rukia/state.rs`):

| Event | Cold | Was |
|---|---|---|
| A cancel (相消) she takes part in, once an exchange | +30 | 0 |
| A Hoho she makes | +20 | 0 |
| J held past its tell, a step | +0.7 (at most 42 a hold) | 0 |
| AS writes a new pointer / a temporary switch | +45 / +55 | same |
| An SP segment paid | -4 | -12 |
| Time, a second (not in a cinematic) | -3 | 0 |
| A hit she takes | -0.1 x its damage | 0 |

Rungs keep their SP and Kikon factors, and add at -18 / -50 / -150: her walk and run x 0.95 / 0.88 / 0.80; an opponent within 4 m who moves
away from her x 0.85 / 0.75 / 0.65. The target is one or two Bankais a match (counted by `duel-tools arena --moves 1`); the lead tunes.

**The Shikai, frost layers on him** (0-3, in her `Rus`):
- Built by an NS or switch segment that lands: +1 a segment; the pillar of 月白 (`ru-n3b`) +2. A J hit adds none and restarts the thaw.
- Thaw: one layer every 150 steps without a new one. His walk and run x 0.85 / 0.70 / 0.55 (the circle's and 氷縛's x0.7 stay; the slowest
  counts).
- Burst by a landed AS: **AS1 one layer**: +20 damage, and she leaps back 2.5 m in place of the rope's pull; **AS2 up to two**: +10
  flash step a layer; **AS3's second hit all**: +35 damage a layer. No layer: as today.
- With a layer on him the temporary switch is open. Her awakening leaves the layers to thaw; the awakened moves neither add nor burst.
- To be drawn (the lead): the layers on his body and in the HUD.

### 19.3 As built (2026-12-23; approved after the playtest: 「可以」)

Every row of §19.2 at its first number: `rukia/state.rs` (consts, pure rules), `rukia/hooks.rs`. Two new generic hooks, off for every other
kit: `self-speed-mult`, `switch-open`. Tests: `rukia.rs`, a row a test with its negative case (duel-sim 409 / 0).
- Choices of detail: a full gauge does not warm (the Bankai would never start); an AS1 whose SP is held for the Kikon spends the layer and
  keeps the rope; a burst's bonus is base damage, scaled with the hit; the layers are read off the landing hit, so a cancel or a whiff gives none.
- **Measured** (NORMAL, 40 matches against each of the other four; today's CPU / the one brain): **Bankais a match 2.05 / 1.07** (before
  ~0.02), switch routes started 6.5 / 0.06 (before 1.0 / 0), wins K 17.5, I 55, H 10, Y 67.5 % / 77.5, 95, 82.5, 100 % (before 2.5, 22.5, 2.5, 35 /
  55, 92.5, 77.5, -). The one brain hardly switches and AS1 stays four fifths of the AS: the CPUs' share, not the rules'.
- `cvc --check` 88 / 193 / 224 equal; `gate-rows-2113.txt` re-pinned, Rukia's pairings only.
- **Full gates** (2026-12-23): tests 673 / 0, clippy 0 / 0 / 0, draw 2 OK + 137 retired (BAD 0, allocs 0), replay 83 OK, page-smoke and page-log all rows.
- **Drawn**: ice on his legs, a height a layer (shins, over the knees, the thighs), single crystals standing off its edge
  (`draw/flakes.rs` `rime`, still: ice does not flow); a burst throws its shards out (`rime_burst`, read off `Rus.burst_t` / `burst_n`); her plate:
  FROST and three crystals (`hud/plate.rs` `frost`, kinds 8-11), pulsing white at three. New look key `victim-draw`. With PAINT FLAKES off
  the body shows none, the plate still counts. Debug 85010-85013.

## 20. Her reach and each state's own motion (the user, 2026-12-25; proposal, waits for 「可以」)

The user: 「露琪亞跟利捷的攻擊動作也要調整，目前每個狀態的獨特性都沒有很好的展現，而且像露琪亞許多招式的範圍都太大的」 (Lille's half: DUEL_LILLE_CORE §16).

### 20.1 What is wrong (measured 2026-12-25: every move's clip through `duel-tools clip-fk`, `anim.py cell`'s reach check)

- **The hit reaches past the picture.** Her blade draws 1.4–1.75 m and her palm 0.4–1.05 m, but the hit volumes go to 2.0–3.5 m. The J strings
  agree (±0.1 m). Worst: 蒼火墜 3.5 against 0.4 (its blast is an effect), AS3 3.4 against 0.6, the Bankai's AS2 3.5 against 1.25, 凍触 2.0 / 2.0 / 2.4 against
  1.0 / 0.7 / 1.05. R16 had chosen effects to carry the difference; this ruling replaces it: **the hit comes down to the picture.**
- **Her spells cover the arena.** 白雷 8 m, everything of pointer 3 7 m, the Bankai's waves 8 / 9 / 10 m and up to 5.8 m wide, where the other
  fighters' melee segments mostly end at 1.4–3.0 m and a wave is a thin line.
- **The states share bodies.** 32 clips for 75 moves; `ru-spin` alone plays in eight moves over all three forms. The Bankai has **no attack clip
  of its own** (19 of 19 borrowed from the Shikai), absolute zero's pointer 3 and AS3 borrow five. The clip plan approved in §18.4 (R18 「每招各自新做」,
  R26 「可以」) stopped after group 6; groups 5 and 7–10 were never drawn.

### 20.2 Reach, old → new (m)

Rule: a cut or a palm hits what it draws (±0.15, `art.rs`, no more skips for her); a spell keeps a band its pointer can be known by.

| Form | Move | Old | New |
|---|---|---|---|
| Shikai | SA | 2.2 | 1.6 |
| | 1 鬼道: 白雷 / 蒼火墜 / 六杖光牢 | 8 / 3.5 / 7 | 6 / 2.4 / 5 |
| | 2 斬術: a / b / c | 2.0 / 2.2 / 2.2 | 1.65 / 1.5 / 1.6 (the glides of 3 m stay) |
| | 3 斬魄刀: 月白 / its pillar / 白漣 | 7, r 1.4 / at the circle / 7, half width 1.9 | 4.5, r 1.2 / at the circle / 5, half width 1.2 |
| | AS1 / AS2 / AS3 > b | 5 / 2.0 / 3.4 > 3.4 | 3.5 / 1.5 / 2.0 > 2.4 (白刀's ice blade is drawn that long) |
| | the six switch routes | 1.8–8 | the same moves' new numbers: cuts 1.5–1.65, 白刀 2.4, rope 3.5, spells 4.5–6 |
| Zero | SA | 2.2 | 1.6 |
| | 1 凍触: a / b / c, AS1 | 2.0 / 2.0 / 2.4, 2.4 | 1.2 / 1.2 / 1.4, 1.4 (the 2 m glide of a stays: she has to touch him) |
| | 2 氷震: crack / spikes / quake, AS2 | 5.5 / 6, r 1.5 / r 4.0, 2.6 | 4.5 / 4.5, r 1.2 / r 3.0, 1.5 |
| | 3 静止: a / b / c, AS3 > b | 2.2 / 2.4 / 6, 3.0 > 3.0 | 1.7 / 1.7 / 4.5, 1.8 > 2.4 |
| Bankai | SA | 2.6 | 1.9 (the long ice blade) |
| | 1 霞の柱: a / b / c, AS1 | r 2.6 / 2.8 / 3.4, 2.6 | r 2.0 / 2.2 / 2.8, 1.9 |
| | 2 白霞の波: a / b / c (half width), AS2 | 8 / 9 / 10 (2.3 / 2.6 / 2.9), 3.5 | 5 / 6 / 8 (1.2 / 1.5 / 2.0), 2.0 |
| | 3 風化: a / b / c, AS3 > b | 2.4 / 2.6 / 3.2, 3.4 > 3.4 | 1.9 / 1.9 / 2.2, 2.0 > 2.2 |

J strings, S / A / R, damage and SP prices stay. Every route's links are probed afterwards with scripted scenes (a shorter reach can lose the
opponent a hit pushed away); a link that breaks gets a glide, not its old reach back.

### 20.3 One body a state

| State | The one thing to see | Body | Blade | Rhythm |
|---|---|---|---|---|
| Shikai 袖白雪 | a dance | low hips, always turning, one move flows into the next | one hand, circles; the ribbon draws the curve | even, no stops |
| ↳ 1 鬼道 | the left hand | stands square, the blade out of the way behind her | not used | chant, then a snap |
| ↳ 2 斬術 | the feet | shunpo runs, ends behind or beside him | level, trailing | fast, fast, still |
| ↳ 3 斬魄刀 | the ground | crouches, draws on the plaza, rises with the ice | point-down | slow, then up |
| Absolute zero | she does not move | upright and still, one joint moves a strike, no spin | hangs; the palm works | stillness, one beat |
| Bankai 白霞罸 | size and brittleness | tall, on her toes, never crouches; the sleeves and hem finish the move | two hands, whole vertical and level lines of the long blade | slow, and frozen on the hit |

Work: the Bankai's 19 and 静止's five clips are the approved plan's rows (`docs/research/rukia-awaken-anim/`), rewritten where they still read as the
Shikai; the Shikai gets new ones for pointer 2 (3), SA (1) and the switch segments that repeat another move's motion (about 9), 13 in all.

