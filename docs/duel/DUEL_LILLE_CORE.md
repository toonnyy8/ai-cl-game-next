# SOUL DUEL: Lille Barro on the core system (2026-12-25)

Status: **playable, all three forms, on `main`** (approved after the playtest: the user, 2026-12-25, 「順暢，體驗都不錯 請繼續」, DEVLOG §967). As built: §14, §15.
Still stand-ins, listed there: the nine Kikon cinematics (three a form), some stances and shots shared between pointers, his own CPU reads.

Lille (利捷·巴羅) is roster 6 (kit `barro`; slot 5 stays reserved for the first Lille). He was retired with the old system
(2026-11-12) and his code is on the branch `retired-kits`. He comes back as a core kit in the Rust game, as Rukia did
(`DUEL_RUKIA_CORE`, the precedent for every step below).

## 1. The requests (the user, verbatim)

> 請幫我將利捷·巴羅移植到目前的系統，要盡可能用新系統重現人物原來的風格特色，因此你可能需要新增充足的動畫、設計新的機制來還原風格。 (2026-12-22, DEVLOG §951; the user said 「停止」 after the lead had only read the old records)

> 下一步請幫我將利捷巴羅移植到當前系統中 (2026-12-25)

**§951's counter-proposal (an original sniper instead of Lille, 2026-12-22) is superseded**: the user named Lille twice. He is ported
himself, with his extracted look; the lead only keeps the old kit's play where the new system can say it.

## 2. What exists

His last code is `retired-kits`, from the old system (K / L / U / I / O buttons, the stance, ASSIST). The last design state is
`DUEL_LILLE_V3` (R1–R24, §29–§32, 2026-10-26); the old Lille (DUEL_LILLE, V1) was removed 2026-10-13.

| Part | Where (`retired-kits:duel/lisp/`) | Size | Carries over? |
|---|---|---|---|
| Bodies, weapons, props | `lille-art.lisp` | 58 KB: 4 `defbody`, 31 `defweapon` | **Yes**, as data (the spike, §3). |
| Poses and clips of the base form and Jilliel | `lille-clips.lisp` | 77 KB: 17 `defpose`, 13 `defclip`, 43 `defstrike` | **Yes**, as data; re-timed to the new moves' frames afterwards. |
| Lille II's clips (the stance, the owl's twins, the recall) | `barro-art.lisp`, `barro-draw.lisp` | 160 KB + 112 KB: 166 `defpose`, 64 `defstrike`, 6 `defclip` | **Yes**, as data. |
| Look functions (wings, aim line, reticle, owl, halo) | `lille-draw.lisp`, `barro-draw.lisp` | 17 + 21 `defun-fast` | **Hand port** to `duel-look` (`draw/barro/`), only what the new rules still draw. Visual code: written by the main session (AGENTS.md roles). |
| Cinematics | `lille-cine.lisp` | 25 KB: 4 `defcine` | **As storyboards**; Kikons are per pointer on the core system (DUEL_CORE §5b), so most need new boards. |
| Rules | `barro.lisp` | 139 KB: 5 `defkit`, 38 moves | **No.** Redesigned (§4–§6). |
| CPU | `barro-ai.lisp`, `docs/research/lille-ai-drsi/`, `lille2-ai-drsi/` | 69 KB | **No.** The generic core CPU plays any core kit; his own reads come after the rules freeze. The one brain (DUEL_AI_ONE) then plays him on the page. |
| Canon | `docs/research/tybw-characters/notes/lille_barro.md`, `lille_barro_model_sheet.md` | | Yes, as is (chapter numbers unchecked, the file says so). |
| Rust today | `kits.json` roster slot 6 `barro` (retired), `Character::Barro` | | Slot and enum stay; the kit, bodies, clips, poses, weapons have no rows. |

## 3. The art spike (branch `lille-art`, a Sonnet lane)

Same method as Rukia's (`DUEL_RUKIA_CORE` §3.1): the M0 extractor on `lisp-archive`'s prebuilt image evaluates his art files after
load; Yamamoto's rows are the byte-identical control. Gates: cvc 88 / 193 / 224, draw 2 OK + 137 RETIRED, tests, clippy, check-data;
costs: gzip wasm, startup heap (cap 128 MB; §950 measured 118.6 MB; Rukia's doc puts a kit's meshes at ~4 MB). The result goes into
`tools/port/lille-extract/RESULT.md` and then here.

### 3.1 The spike's result (2026-12-25, branch `lille-art` 3397a52f, held; checked by the lead)

- Method: `tools/port/lille-extract/` (the variant takes env `LILLE_ART`, a colon-separated list, load order `lille-art`, `lille-clips`, `barro-art`,
  `barro-draw`; only data forms evaluated). The prebuilt image is 32-bit: it needs the 32-bit host ECL (`ecl-emscripten-host/bin/ecl`), not
  `/usr/local/bin/ecl`. No stubs, no form errored. Control (no extra files) is byte-identical to the data before Rukia's spike.
- Rows added (additions only, checked by diff): bodies 4 (`lille`, `lille-jilliel`, `lille-jilliel-kin`, `lille-shin`), weapons 31, poses 183,
  clips 126, `tables.json` `grip_clips` + `br-f2`. Checksum `d7f574ce1b7be7fe` → `3afd4f88ce777f00`; two test pins moved (`data.rs`, `fk.rs`: `lb-` / `br-`
  clips without a key).
- Gates (the agent's; the lead re-ran `check-data` PASS and `cvc --check` 88): tests 673 / 0 / 8, clippy 0, cvc 88 / 193 / 224, draw 2 OK + 137 RETIRED with
  `allocs 0`, page-smoke all rows. Play unchanged.
- **Cost**: gzip wasm +169 KB; startup heap **116.4 → 122.9 MB (+6.5 MB) although nothing reads the rows**: the baked weapon vertices make
  `weapons.json` 2.36 → 4.96 MB, embedded and parsed at startup. About 5 MB are left under the 128 MB cap, and building his meshes would add ~4 MB
  (an estimate), so batch 1 **must** cut it: (a) rebuild weapon vertices at load from hand-ported builders instead of baking, (b) parse / build
  only the kits in play, or (c) raise the cap (the user's call: 「可以超過上限」 was said for Rukia, DEVLOG §929). **Decided R6 (§7): (b), 「出場時在載入」.** Batch 1 builds it: Lille's weapon and mesh rows stay as embedded bytes and are parsed / built when a match, PRACTICE or the viewer first needs the kit; the startup heap must return to about 116 MB, quoted before and after. Check the first frame of a match for a hitch.
- Not ported (batch work, `RESULT.md`): 42 look `defun-fast`, 4 `defcine`, 4 `defsound`, the look tables (`*lb-stretch*`, `*lb-no-conv*`,
  `*lb-sweep-clips*`), `*lb-strike-points*` and `*lb-butt*` (typed by hand for the FK test), `mesh_ids`, the `PORTED` entry, kit / move rows.

## 4. The ledger: what the old Lille did, and what it becomes (AGENTS.md "a replacement keeps what it replaces")

Built from `DUEL_LILLE_V3`'s last state and its user words. K / L / U / I / O are unbound in the core system and a core kit never guards
(DUEL_CORE §2.1's audit), so every row that used one is "maps" or "can't".

| # | Old behaviour (the user's words where he gave them) | Core system | Status |
|---|---|---|---|
| L1 | Base form: the man with the rifle Diagramm; J1 SHOBI-UCHI, J2 KAESHI, J3 JUKO-TSUKI (the rifle as a club, the muzzle cross jabbed up) | the NA string | carries (clips) |
| L2 | The bold K string, gun-kata (V3 R16–R19): K1 sweep, K2 overhead, K3 REI-KYORI muzzle pressed in and fired | no K: becomes the AS / the cleave pointer (§5) | **maps** |
| L3 | L enters the 狙撃構え stance; in it L L 回收 / K K 高攻 / J J 回復 and their follow-ups that spend the special resource (R2: 「架勢用 L 進入（兩個相同的符號代表連擊）」) | the three strings become the three pointers' jobs (§10): 1 loads, 3 spends for damage, 2 restores and spends for more | **maps** |
| L4 | The snipe: charged L, levels at 30 / 60 / 90 f, a whiff recovers for 42 f (§32: 「請提高利捷狙擊打空時的硬質破綻，並提高蓄力的時間」) | an SP hold on the snipe's segment (R2) | **maps**, decided |
| L5 | 萬物貫通: shots pass guard and hurt only the guard gauge (decision 2: 「穿防但只削防禦槽」); reach the whole arena, farther = more damage 40–120 (decision 10: 「全場，越遠傷害越高」) | no guard exists. R3: instant lines; R5: his lines can be cancelled (相消), and a cancel costs him white HP (§7.2) | **maps, decided (R3, R5)** |
| L6 | The left eye: 3 pips of brief intangibility, the 3rd fills the awakening (decision 7: 「做：3 格眼，用完第 3 格補滿覺醒槽」); V2 dropped it | the BLUE burst opens the eye (R4, §7.1) | **maps, decided** |
| L7 | Special resource: base pips (cap 3), awakened wings (cap 8, a lit blade each), loaded by hits, spent by follow-ups (V3 §3.1) | a kit meter (Rukia's cold gauge is the precedent) | **maps** |
| L8 | SP1 / SP2 read the special count (0–3 / 4–7 / 8 wings → SANREN's 3 / 3 / 5 shots, SP2's charge) | SP segments read the meter | **maps** |
| L9 | Awakening = Jilliel: eight wings, 24 muzzles, afloat; EN (ranged) and KIN (melee) styles | the awakened form (`core` of its own) | **maps** (EN / KIN become pointer themes, §5) |
| L10 | The burst owl: a burst in an awakened form turns him into the owl until it ends; one buff set ×1.5 damage, ×1.1 taken; the owl's stance K ×1.75, KL ×2, 裁きの光明 100 (R1, R2, R23, R24: 「梟頭的基礎倍率全改成 1.5，梟頭架勢 K1 / K2 / K3 改為 ×1.75，梟頭 KL1～KL3 改為 ×2」) | a third form entered by the burst | **maps** |
| L11 | The one spend-all: the 8-wing volley, tiers 30 / 70 / 160 / 300 / 480 (×1.5 for the owl) | the owl's Kikon-class segment | **maps** |
| L12 | The 4-wing armour: a hit during his own attack spends 4 wings (owl 2) and the move goes on | a kit hook in the hit path, default off | **maps** (shared hook) |
| L13 | Trompete (SP2, 120) can be reflected; a reflect breaks the halo and seals SP2 (decision 9: 「反射成功還會打斷他的形態」) | a cancel by the right class returns it | **maps**, details at §6 |
| L14 | The awakened stance's L > K spends wings and ignores the combo scaling (§31: 「利捷（覺醒）的架勢 L > K 之後再按 L 消耗翼打出的追加傷害連段不受減免補正影響」) | `unscaled` on those segments | **maps** |
| L15 | Colours: Jilliel a muted jade, the owl Senjumaru's low-saturation gold #B89A5A (decision 11) | the look | carries |
| L16 | The look decisions: the wings read as eight weapons, not arms (19), translucent, 3 segments each (27, 32); the owl's two ㄇ-shaped legs (20, 26); a floating form uses `:lift` (33) | the look | carries; the wings in paint flakes (R10) |
| L17 | The four cinematics (Kikon, revival, owl reveal, judgement) and the revival at ≤ 4 Konpaku (decision 16, dropped by R1) | storyboards | **maps**; the revival stays dropped (R1) |
| L18 | His CPU's snipe holds (`*br-ai-snipe-hold*` 34 / 64) and the learner | core CPU + one brain | **maps** |

Dropped by the user earlier and not brought back: MUJITTAI (R1: 「U 變成普通防禦」), the ground traces and TENSHIN's dash (R1 / R2), the
owl's revival (R1), the ASSIST routes.

## 5. First pointer sketch (asked as Q1; the full tables are §10)

Each pointer is one theme: its stance, NS, AS n and Kikon share it (DUEL_CORE §5b). Three themes per form, as the old Lille's three
plays: the long shot, the close gun, the rifle as a club.

| Pointer | Base (the man) | Jilliel (the wings) | The owl (the burst) |
|---|---|---|---|
| 1 | **狙擊 Snipe**: kneeling aim, a quick shot, then a charged shot (hold: 30 / 60 / 90 f), a long whiff. Kikon: the arena-wide shot | **翼射 Wing lines**: lit wings fire lines (SANREN's 3, 5 at 8 wings); EN's stance | **裁き Judgement chops**: 裁きの光明 waves (100) |
| 2 | **槍鬥 Gun-kata**: HOSHA's leap with three shots, TAISHA's back-slide, the moving snap; the stance Step shoots | **翼刃 Wing blades**: KIN's cuts, the crossing, the rise; the armour | **爪 Claws**: the owl's rakes and dive |
| 3 | **重揮 Cleave**: Diagramm swung like a great sword (K1 sweep, K2 overhead, K3 muzzle press and fire) | **審判 Verdict**: NIJUSHI-KO's ring and beam; the spend-all of the wings | **喇叭 Trompete**: the fist at the beak, the reflectable blast; the full volley |

## 6. Questions for the user (asked 2026-12-25, AskUserQuestion)

1. **Q1** the three base pointer themes. 2. **Q2** the charged snipe's input. 3. **Q3** 萬物貫通 with no guard. 4. **Q4** the left eye.

## 7. Decisions (the user, 2026-12-25)

| # | Question | Answer (verbatim) | Offered, not taken |
|---|---|---|---|
| R1 | The three base pointer themes | 「狙擊／槍鬥／重揮」 (the lead's recommendation): 1 snipe, 2 gun-kata, 3 cleave | snipe / gun-kata / 蓄翼; the user's own split |
| R2 | The charged snipe's input | 「狙擊段的 SP 按住」: hold SP on the snipe's segment; the phone holds in the SP zone; J stays a tap | a J hold; tiers by taps |
| R3 | 萬物貫通 with no guard | 「瞬間射線，只能閃避」: his rifle shots and wing lines are instant lines (no travel time); a Step / Hoho off the line, or a hit before the active frame, answers them. **Amended by R5**: they are not uncancellable | pierce a cancel too (needs the user's 2026-11-12 symmetry rule changed); pierce only at range |
| R4 | The left eye | 「常態藍色爆氣會睜眼進入無敵時間，要睜眼三次後才能覺醒，不然就算覺醒槽滿也不能覺醒。」 | revive as a plain awakening condition; keep it dropped; only in Jilliel |
| R5 | R3 amended (the user, 2026-12-25, after reading the pointer tables) | 「槍擊和翼射改成相消會扣白血，只要沒再受傷，白血就會隨時間恢復」 | R3's "no class cancels": replaced; his lines are judged by the triangle like any move |
| R6 | The heap (§3.1): how to stay under 128 MB | 「出場時在載入」: the art of a kit is parsed and built only when that kit is in a match (or the art viewer), not at startup | rebuild the weapon vertices at load from ported builders; raise the cap |
| R7 | Confirm §7.1 (the eye) and §7.2 (white Reishi; real damage turns the outstanding white into real, reading A) | 「你之前的理解沒錯」 (2026-12-25, answering the lead's three open points; read as covering §7.1 and §7.2; §10 was not named and stays open) | reading B (damage only pauses the recovery) |
| R8 | §12.4's four points (the snipe's held 60 f shot knocks down; +40 % per spent pip; NA three links; §10.2 / §10.3 Jilliel and the owl tables) | 「可以」 (2026-12-25): §12 and §10 approved as written; the awakened and owl segment tables are written next (§13), batch 1 builds the base form | changes first |
| R9 | §13.3's four points | 「都按你建議的」 (2026-12-25): the owl enters with **no cinematic**; the armour works on **every** attack with ≥ 4 wings (the owl 2), pointer 2 at half price; the volley **as the old kit**; Jilliel lasts by the shared awakening rule. **The lead's error**: the question called the old volley ×2. It was ×1.5 (720 at 8 wings, V3 §30); ×2 was KL1–KL3's. Built at ×1.5, told to the user | the reveal `:lb-o-reveal` once a match |
| R10 | The awakened wings' look (the user, unasked, 2026-12-25) | 「然後覺醒後的羽翼我希望能改成顏料片的形式展現」: Jilliel's and the owl's wings are built from **paint flakes** (STYLE_OIL §5), not the old glass / rim meshes. Kept from the old wings: eight blades, three holes each, three segments that lag and bend, see-through enough for the fight to show, a loaded wing bright and a spent one dim. The `lb-wing-*` meshes are then never built | – |
| R11 | The lead's mandate for the night | 「我睡覺的這段時間就麻煩你自行安排並推進工作進度了」 (2026-12-25): the lead orders the batches and picks the open looks itself; no deploy, and no push before the playtest | – |

### 7.1 R4 in the lead's words (confirmed, R7)

- A **BLUE burst** is the victim's burst out of a hit or a blocked string (DUEL_DESIGN "Burst modes"; it burns one flash-step cell). In his
  **base form**, every BLUE burst also **opens his left eye**: he is **invincible for a short time** [G: 40 f] after the burst, and the eye
  count goes 0 → 1 → 2 → 3 for the round.
- **PRACTICE asks for the gauge only** (the user, 2026-12-25: 「在練習模式時請解鎖利捷的覺醒限制」; `barro::hooks::awaken_gate`); the blue burst
  still opens the eye there.
- **Awakening needs both**: the awakening gauge full **and** the eye opened three times. With the gauge full and fewer than three
  openings Mod+P does nothing (the HUD shows the eye count beside the awakening gauge; the READY label waits for the third).
- After the third opening the eye **stays open** until the round ends (canon: ch. 645–646 「三次後才能一直睜開」), and the count resets with the
  round [G].
- Example: round 1, he is caught in Kenpachi's string and bursts BLUE: the eye opens (1 of 3), he cannot be hit for 40 f. He does it twice more
  in the round (each costs a cell and two bars). With the gauge full he can now awaken; had he been hit only twice, he could not.
- Risks to watch in the playtest: a Lille who is rarely comboed stays in his base form (canon-faithful: pressure unlocks him), and the CPU
  must learn to burst BLUE on purpose (the generic CPU's burst rule, then his own read).

### 7.2 R5 in the lead's words (confirmed, R7; the numbers stay [G])

「白血」 is a recoverable part of the Reishi bar (the health bar; the game has none today, so this is a new gauge state on him).

- **When**: a cancel (相消) in which one of **his instant lines** takes part: the rifle shots, the snipe, Jilliel's wing lines (the owl's
  chops count as wing lines; Trompete has its own reflect rule, L13). The cancel itself stays the symmetric no-damage bounce of
  DUEL_CORE §2.1; the line is judged by the triangle like any other segment.
- **What he loses**: a share of what the cancelled line would have dealt [G: 50 %], taken off his Reishi at once and held as **white**. It
  cannot start a Soul Break by itself: white damage stops at 1 Reishi [G].
- **Recovery**: after a quiet time without real damage [G: 2 s] the white returns to the bar at a steady rate [G: 5 % of the bar a second]
  until none is left.
- **Hurt again**: any real damage while white is outstanding **turns all of it into real damage** [G] and the wait starts over. (The other
  reading, that the white is only paused, makes a cancel almost free; asked below.) A burst or an awakening does not clear it.
- **Shown**: the Reishi bar draws the white as a pale band beside the red fill, draining into the bar as it returns.
- Example: his snipe (90) meets Kenpachi's NS and cancels. He is at 800 Reishi: 800 → 755 with 45 white. If Kenpachi does not hurt him
  for 2 s, 45 returns over about a second; if Kenpachi hits him for 60 a moment later, the 45 is real too (800 → 695).

## 8. Rust places that assume he has no kit (the checklist, from `DUEL_RUKIA_CORE` §3.3; each changes with batch 1)

`duel-app/src/page.rs` (`?p1=barro` a bad value), `kits.json` `retired` and tuning `*RETIRED*` (`barro` out; `lille` stays), SELECT's
card count and order on the paper scroll (`menu_geom::NC`, `*LM-CARD-ORDER*`), `duel-tools cvc` `PAIRS`, the debug range (his old Lisp
ranges 82000–82399 and 39020 are free in Rust), `tools/port/stills.py` scenarios, `duel-sim/tests/kit.rs` and `fq.rs`, `debug/scenes.rs`
(START-GATE rows that halt as a retired kit starts), `mcts.rs`' catch-all row, `kit::Hooks` for `barro`, the manual's roster chapter.

## 9. Gates

There is no answer key for a core Lille (the frozen build's Lille is the old system's). Everyone else stays byte-identical: cvc 88 / 193 /
224, draw 2 OK + 137 RETIRED with `allocs 0`, stills 137, page-smoke 18/18, replay 83 / 99. Any shared hook he needs (the armour, the
line hit) defaults off. His own rows are Rust against Rust: `cargo test -p duel-sim --test barro`, trial rows, a `docs/bevy/ref/cvc-barro.txt`
after the rules settle. No balance gates (the user, 2026-10-29).

## 10. The pointer tables (the lead's proposal, 2026-12-25; the base column's themes are R1, everything else waits for 「可以」)

Pointer jobs follow DUEL_CORE §3: 1 heavy damage / long reach (Kikon Konpaku −1), 2 "equal", 3 the finisher (Soul Break +2). The three
old stance strings (R2) become the pointers' jobs, so no two routes do the same thing (R1: 「盡量避免不同手段的效果同質化」):

| Pointer | Job in the special resource (pips in the base, wings awakened) |
|---|---|
| 1 | **loads**: each hit or block +1 (+2 within 3 m); the third segment +1 more (R2's L L 回收) |
| 2 | **restores**: each hit gives flash step and the SP gauge back; a segment may spend 1 for more (R2's J J 回復 > K K) |
| 3 | **spends**: high damage; its later segments each spend 1 for ×3 (15 → 45, R2's K K 高攻 > J J) |

Resource cap 3 pips (base) / 8 wings (awakened and the owl); the SP segments' prices and the SP1 / SP2 reads by count (V3 §3.4) come in
the segment tables. Every shot is an **instant line** (R3), its aim drawn in the opener's startup (S ≥ 14, the tell); a cancel of one costs him white Reishi (R5, §7.2).

### 10.1 The base form: the man with Diagramm (R1)

| Pointer | Theme | Stance | NS (a > b > c) | AS n | Kikon |
|---|---|---|---|---|---|
| 1 狙擊 | the long line, patience; 萬物貫通 | 狙撃構え: kneeling, the rifle levelled (`:lb-kamae`) | a the snap shot (`:lb-snap`) > b **the snipe**: hold SP to charge (30 / 60 / 90 f, R2), instant line, a whiff recovers 42 f > c the second shot, the cap | AS1: a shot off the string, drains him (AS1's job; low damage, loads pips) | the arena-wide shot: the farther the more damage (40–120, decision 10), `:lb-aim` > `:lb-fire` |
| 2 槍鬥 | gun-kata: close, moving, "equal" | low crouch, the rifle at the hip | a HOSHA: the 5 m leap with three short shots (`:lb-k-hosha`) > b TAISHA: the 3 m back-slide and one mid shot (`:lb-k-taisha`) > c SANREN: three turning shoulder shots (`:lb-sanren`) | AS2: HIRENKYAKU: the low back-slide, then a shot that launches (`:lb-hiren`) | a run of stance Steps that shoot, the last at point blank (`:lb-k-dash`) |
| 3 重揮 | Diagramm as a great sword; the finisher | the rifle held two-handed behind (Monster Hunter's great sword, R8) | a JUSHIN-NAGI the flat sweep (`:br-f1`) > b FURIOROSHI overhead (`:br-f2`) > c REI-KYORI: the muzzle pressed in and fired (`:br-f3`) | AS3: the cleave and the point-blank shot, the high damage | the full swing and the muzzle blast |

NA: J1 SHOBI-UCHI, J2 KAESHI, J3 JUKO-TSUKI (the rifle as a club), the clips `:lb-q1` / `:lb-q2` / `:br-jab`; AS by press [1, 2, 3] unless the
segment table says otherwise. SA: the stance Step's snap shot in an NS gap.

**The eye (R4)**: a BLUE burst in the base form opens the left eye: 40 f of invincibility [G], eye +1 (§7.1). Three openings and a full
awakening gauge are both needed for Mod+P.

### 10.2 Jilliel, the awakening (the Vollständig)

| Pointer | Theme | Stance | NS (a > b > c) | AS n | Kikon |
|---|---|---|---|---|---|
| 1 翼射 | the wings fire X-Axis lines (EN) | afloat, the eight wings fanned, upright (`:lb-oe`-style EN stance) | a EN wing cast (`:lb-e-q1`) > b the other wing (`:lb-e-q2`) > c both wings crossed onto the line (`:lb-e-q3`) | AS1: SANREN's three lines, five at 8 wings | the judgement: 24 muzzles fire (`:lb-w-judge-*`) |
| 2 翼陣 | the wings as a moving armour (KIN), the 4-wing armour | pitched forward, the wings back (`:lb-w-stance`) | a 旋 the full turn (`:lb-w-f1`) > b 逆旋 (`:lb-w-f2`) > c 昇翼 the rising cleave (`:lb-w-f3`) | AS2: 十字, both wings crossed down, launches (`:lb-w-q3`) | the wings whirl round him, the last sweep launches |
| 3 審判 | NIJUSHI-KO: the ring and the beam | the wings ringed round him | a the ring charges (`:lb-w-nijushi`'s first half; wings cut the charge) > b the beam, fixed 90 | AS3: the ring and beam at point blank | the ring beam across the arena |

NA: the wing cuts J1–J3 (`:lb-w-q1` / `q2` / `q3`). Jilliel's hits load wings; the 4-wing armour is on pointer 2's segments and any move
started with ≥ 4 wings (a hit that would stagger him spends 4 and the move goes on).

### 10.3 The owl (the burst owl; a burst in an awakened form, R1 of V3)

| Pointer | Theme | Stance | NS (a > b > c) | AS n | Kikon |
|---|---|---|---|---|---|
| 1 裁き | 裁きの光明: three chops, a golden line each (100, ×1.5) | upright, afloat, the wings wide (`:lb-oe-stance`) | a chop (`:lb-oe-sabaki` 1) > b chop 2 > c chop 3 | AS1: the three-chop line | the chopping arm sends thin golden waves across the city |
| 2 爪 | the claws: rakes and the dive | pitched on the ㄇ legs (`:lb-o-stance`) | a 右爪撕 (`:lb-o-q1`) > b 左爪撕 > c 雙爪剪 / the dive (`:lb-o-f3`) | AS2: 掠爪 / 回爪, ×1.75 | the dive |
| 3 喇叭 | Trompete and the one spend-all volley | the fist raised to the beak | a the golden trumpet forms (60 f) > b Trompete blasts (120; **reflectable**: a cancel by the opponent's matching class returns half and breaks the halo, sealing it, decision 9) | AS3: the full volley, every wing, 30 / 70 / 160 / 300 / 480 | the trumpet over the city (`:lb-o-trompete`) |

All numbers in §10 are starting values for play ([G]). The segment tables (frames, reach, damage, the pip prices, SP costs, reactions) are
written after 「可以」 on these.

## 11. Asked with these tables (2026-12-25)

1. Is §10's whole set right (Jilliel's pointer 2 as an armoured advance, pointer 3 as the ring; the owl's)? 2. §7.1's reading of the eye (40 f, three per
round, the eye stays open after the third, resets each round). 3. The pointer jobs in the resource table (1 loads, 2 restores, 3 spends). 4. §7.2's reading of R5: after real damage, the outstanding white becomes real (recommended) or is only paused.

## 12. The base form's segment table (proposal, 2026-12-25; the base column's themes are decided, R1)

Calibrated as Rukia's (§11 there): NA J1 S 14 (the tell), J2 S 7–8, J3 S 8–12; NS openers S 18–22, links S 12–16, enders 80–110 with R 30–34; AS1
S 10 with a steal; SA S 8–16. Old frames and clips (`DUEL_LILLE_V3` §1, `barro.lisp`) are kept where the core's tells allow; every number is
a knob for play. **Line**: an instant line (R3): the hit lands on its first active frame along the muzzle's aim, nothing travels; a Step / Hoho
off the line before that frame answers it, and a cancel (相消) costs him white Reishi (R5). SP prices come from `sp::sp_cost` at build.
Pips: cap 3; "+n" is the load, "spend" the follow-up's cost; a spent pip adds **+40 %** damage to its segment [G].

### 12.1 NA, SA, the Breaker

| Move | S / A / R | Dmg | Reach | React | Motion (clip) |
|---|---|---|---|---|---|
| J1 SHOBI-UCHI | 14 / 3 / 12 | 26 | 1.5 | flinch | the rifle reversed, the plank swung up (`:lb-q1`; S 8 → 14 for the tell) |
| J2 KAESHI | 7 / 3 / 13 | 22 | 1.5 | flinch | the plank's backhand (`:lb-q2`) |
| J3 JUKO-TSUKI | 12 / 3 / 20 | 28 | 1.6 | stagger | the muzzle cross jabbed up (`:br-jab`) |
| SA (in an NS gap) | 10 / 2 / 20 | 30 | line 8 m | stagger | the snap shot from the hip (`:lb-snap`; a Step keeps sliding, V9i); +1 pip |

### 12.2 The three NS routes and their AS

| Pointer | Seg. | Move | S / A / R | Dmg | Reach | React | Pips | Answer |
|---|---|---|---|---|---|---|---|---|
| 1 狙擊 | a | the snap (`:lb-snap`) | 18 / 2 / 22 | 30 | line 8 m | flinch | +1 | Step off the line before f18; a cancel |
| | b | **the snipe**: hold SP to charge; release fires (`:br-sk-l1`, `:br-sk-lc`) | 16 + charge / 2 / 22; a whiff recovers 42 | tap 60; held 30 f 90; held 60 f 120 (the hold ends at 90 f) | line, the whole arena | stagger; the held 60 f shot knocks down | +1 (+2 within 3 m) | Step off the aim line (drawn while he charges); a cancel; hitting him in the charge |
| | c | the second shot, the cap (`:br-sk-l1s`) | 12 / 2 / 30 | 90 | line 12 m | knockdown | +1 | as a |
| | AS1 | a shot off the string; steals 30 flash step (AS1's job) | 10 / 2 / 24 | 30 | line 6 m | flinch | +1 | a cancel |
| 2 槍鬥 | a | HOSHA: a 5 m leap, three short shots (`:lb-k-hosha`) | 18 / 10 / 16 | 3 × 16 | 3 m bullets after the leap | flinch | restores: +10 flash step a hit | a side Step; melee at its landing |
| | b | TAISHA: a 3 m back-slide, one mid shot (`:lb-k-taisha`) | 16 / 2 / 24 | 60 | line 6 m | stagger | spend 1: +20 flash step more, +40 % | a Step; a cancel |
| | c | SANREN: three turning shoulder shots (`:lb-sanren`) | 12 / 22 / 24 | 3 × 30 | line 8 m | knockdown | spend 1: +40 % | a Step; a cancel |
| | AS2 | HIRENKYAKU: the 6 m low back-slide, then the shot (`:lb-hiren`) | 20 / 2 / 30 | 70 | line 12 m | launch | restores | a Step |
| 3 重揮 | a | JUSHIN-NAGI: the barrel swept flat (`:br-f1`) | 18 / 4 / 21 | 48 | 2.05, arc 150 | stagger | none | melee: a Step back |
| | b | FURIOROSHI: raised, brought down (`:br-f2`) | 20 / 4 / 24 | 52 | 2.05, arc 100 | stagger | spend 1: +40 % | melee |
| | c | REI-KYORI: the muzzle pressed in, fired (`:br-f3`) | 21 / 5 / 34 | 100 | 2.15 point blank | knockdown | spend 1: +40 % | melee; a cancel |
| | AS3 | the cleave, then the point-blank shot | 10 / 3 / 14 > 20 / 5 / 34 | 60 > 110 | 2.1 | stagger > knockdown | spend 1 on the second: +40 % | melee |

Stances (DUEL_CORE §5b): 1 `:lb-kamae`, kneeling, the rifle levelled; 2 a low crouch, the rifle at the hip; 3 the rifle two-handed behind him.
Only a route's last segment knocks down (DUEL_CORE); the snipe's held 60 f knockdown is the exception to settle at build (a held shot is its own
route end).

### 12.3 The Kikons

| Pointer | Kikon | Storyboard (D, from the old clips) |
|---|---|---|
| 1 | BANBUTSU KANTSU | `:lb-aim`, the scope, the hush; the line across the whole arena; the farther the opponent, the more it hurts (40–120) |
| 2 | a run of stance Steps that shoot | three Hirenkyaku slides from three sides, the last shot at point blank |
| 3 | the full swing | the rifle raised, the swing, the muzzle pressed in and the blast |

### 12.4 Asked with this table

1. The snipe's held 60 f shot knocking down although it is not the route's end. 2. Pips: cap 3, +40 % per spent pip. 3. Whether NA stays three links
(five like Rukia's can come later). 4. The two tables of Jilliel and the owl (§10.2, §10.3) are still not approved: the segment tables of the awakened
forms wait for them.

## 13. The awakened forms' segment tables (approved: the user, 2026-12-25, R9; built after the base form, batches 2 and 3)

Calibrated as §12; frames and clips from `DUEL_LILLE_V3` §1, numbers from V3 §29–§30 where they exist. Damage is the **base** number; a form's
multiplier (Jilliel ×1.0, the owl ×1.5 dealt, ×1.1 taken, R24) is the kit's `mult`. Wings: cap 8, the base's pips carry in as wings (V3 §3.1),
loaded as the pips are (+1, +2 within 3 m), spent as the pips are (+40 % a wing on the segment). Lines are instant (R3), judged by the triangle,
and a cancel of one costs white Reishi (R5).

**How the forms are reached** (the user's own, V3 R1, carried): Mod+P awakens into Jilliel when the awakening gauge is full **and** the eye has
opened three times (R4); a **burst** in an awakened form turns him into the owl until the burst ends, then back to Jilliel; the base form's
burst stays plain. No revival, no MUJITTAI (R1).

**The 4-wing armour** (V3 §3.5, shared hook, default off): in Jilliel and the owl, a hit that would stagger him during his own attack
spends 4 wings (the owl 2) and the move goes on; he takes the damage. Fewer wings: the hit lands as usual. Pointer 2's segments carry it for
half the price (2 wings; the owl 1) [G]. Breaker, Kikon and throws ignore it.

### 13.1 Jilliel: NA, SA, the routes (`lb-w-*`, `lb-e-*`)

| Move | S / A / R | Dmg | Reach | React | Motion (clip) |
|---|---|---|---|---|---|
| J1 左斬 | 14 / 3 / 12 | 26 | 1.9 | flinch | the right wing cut right to left (`:lb-w-q1`) |
| J2 右斬 | 7 / 3 / 13 | 26 | 1.9 | flinch | the mirror (`:lb-w-q2`) |
| J3 十字 | 12 / 3 / 20 | 32 | 1.9 | stagger | both wings crossed down (`:lb-w-q3`) |
| SA | 10 / 2 / 20 | 30 | line 8 m | stagger | a wing line thrown from the gap (`:lb-e-q1`) |

| Pointer | Seg. | Move | S / A / R | Dmg | Reach | React | Wings |
|---|---|---|---|---|---|---|---|
| 1 翼射 | a | EN wing cast (`:lb-e-q1`) | 18 / 2 / 16 | 30 | line 8 m | flinch | +1 |
| | b | the other wing (`:lb-e-q2`) | 14 / 2 / 16 | 30 | line 8 m | flinch | +1 |
| | c | both wings crossed onto the line (`:lb-e-q3`) | 16 / 3 / 30 | 2 × 45 | line 10 m | knockdown | +1 |
| | AS1 | SANREN: three lines, **five at 8 wings**; steals 30 flash step (`:lb-e-sanren`) | 10 / 22 / 24 | 3 × 30 (5 × 30) | line 8 m | flinch | +1 |
| 2 翼陣 | a | 旋: the full turn, the right wing sweeping (`:lb-w-f1`) | 17 / 4 / 21 | 46 | 2.2, arc 150 | stagger | armour 2 |
| | b | 逆旋: the counter-spin (`:lb-w-f2`) | 20 / 4 / 24 | 46 | 2.2, arc 150 | stagger | armour 2 |
| | c | 昇翼: the rising cleave and the landing (`:lb-w-f3`) | 21 / 5 / 34 | 100 | 2.3, arc 90 | knockdown | armour 2 |
| | AS2 | 十字 at speed: both wings crossed down, the launch | 12 / 3 / 24 | 60 | 2.2 | launch | armour 2 |
| 3 審判 | a | the ring charges round him; wings cut the charge: 8 wings no charge, 4–7 half (`:lb-w-nijushi`'s first half) | 24 / 0 / 16 | – | – | – | spends 1 |
| | b | NIJUSHI-KO: the beam, fixed damage (the old SP2 90) | 16 / 6 / 30 | 90 | line 20 m | knockdown | +40 % a wing spent |
| | AS3 | the ring and beam at point blank | 10 / 3 / 14 > 20 / 6 / 34 | 60 > 110 | 2.2 / line 20 m | stagger > knockdown | spend 1 on the second |

Stances: 1 afloat, the eight wings fanned upright (`:lb-oe-stance`'s Jilliel twin, `:br-to-en`); 2 pitched forward, the wings back
(`:lb-w-stance`); 3 the wings ringed round him. Kikons: 1 the judgement, 24 muzzles fire across the arena (`:lb-w-kikon`, `:lb-w-judge-*`);
2 the wings whirl round him and the last sweep launches; 3 the ring beam across the arena (NIJUSHI-KO). Colour: a muted jade (L15).

### 13.2 The owl (`lb-o-*`, `lb-oe-*`; the burst form)

Dealt ×1.5, taken ×1.1. **Pointer 2's segments deal ×1.75 in place of ×1.5.** A wing comes back every 2 s (`*br-owl-wing-every*` 120), the armour costs 2 (R24:
「梟頭的基礎倍率全改成 1.5，梟頭架勢 K1 / K2 / K3 改為 ×1.75，梟頭 KL1～KL3 改為 ×2」); the old KL ×2 belonged to the K > L follow-ups, which have no segment here, so it is not
carried (R9); the wing-spending segments ignore the combo scaling
(§31: 「…追加傷害連段不受減免補正影響」).

| Move | S / A / R | Dmg | Reach | React | Motion (clip) |
|---|---|---|---|---|---|
| J1 右爪撕 | 14 / 3 / 12 | 22 | 1.9 | flinch | the right claw tears (`:lb-o-q1`) |
| J2 左爪撕 | 7 / 3 / 13 | 22 | 1.9 | flinch | the mirror (`:lb-o-q2`) |
| J3 雙爪剪 | 12 / 3 / 20 | 27 | 1.9 | stagger | both claws shear (`:lb-o-q3`) |
| SA | 10 / 2 / 20 | 30 | line 8 m | stagger | a claw cast (`:lb-oe-q1`) |

| Pointer | Seg. | Move | S / A / R | Dmg | Reach | React | Wings |
|---|---|---|---|---|---|---|---|
| 1 裁き | a | a chop, a golden line (`:lb-oe-sabaki` 1) | 18 / 2 / 22 | 40 | line 10 m | flinch | +1 |
| | b | chop 2 | 14 / 2 / 22 | 40 | line 10 m | flinch | +1 |
| | c | chop 3 | 16 / 3 / 32 | 66 | line 12 m | knockdown | +1 |
| | AS1 | 裁きの光明: the big chop, a thin golden wave (`:lb-o-chop`) | 16 / 3 / 24 | **100** | line 14 m | stagger | loads |
| 2 爪 (×1.75) | a | 掠爪: the raking claw (`:lb-o-f1`) | 17 / 4 / 21 | 46 | 2.2, arc 150 | stagger | armour 1 |
| | b | 回爪: the return rake (`:lb-o-f2`) | 20 / 4 / 24 | 46 | 2.2, arc 150 | stagger | armour 1 |
| | c | 俯衝: the dive (`:lb-o-f3`) | 21 / 5 / 34 | 66 | 2.4 | knockdown | armour 1 |
| | AS2 | a rake that launches | 12 / 3 / 24 | 60 | 2.2 | launch | armour 1 |
| 3 喇叭 | a | the golden trumpet forms over him (`:lb-o-trompete`'s first half; can be cancelled or hit) | 30 / 0 / 10 | – | – | – | – |
| | b | **TROMPETE**: the blast down the line; **reflectable** (L13) | 30 / 30 / 40 | 120 | line 20 m wide | knockdown | – |
| | AS3 | **the full volley**: every wing spent; tiers 0 / 1–2 / 3–4 / 5–7 / 8 wings = 30 / 70 / 160 / 300 / 480 (the owl's ×1.5 on top: 720 at 8, as the old kit dealt); the one spend-all (`:br-o-recall`, `:br-o-rc0 … rc4`) | 6 / 8–44 / 44–50 | by tier | line 20 m | knockdown | spends all |

**Trompete's reflect (L13, decision 9: 「反射成功還會打斷他的形態」)**: if the opponent's segment cancels Trompete (the triangle's cancel), half
its damage returns to him and **his halo breaks**: Trompete is sealed for the rest of that owl form. The halo is drawn behind him and gone after.
Stances: 1 upright, afloat, the wings wide (`:lb-oe-stance`); 2 pitched on the ㄇ legs (`:lb-o-stance`); 3 the fist raised to the beak. Kikons: 1
the chopping arm sends waves across the city; 2 the dive; 3 the trumpet over the city (`:lb-o-trompete`). Colour: Senjumaru's low-saturation
gold #B89A5A (L15).

### 13.3 Asked with these tables (answered: R9)

1. **The owl's entry**: no cinematic (V3: 「No cinematic (`:lb-o-reveal` a candidate flourish)」) or the reveal (`:lb-o-reveal`, 2 s) once a match. 2. The armour on every attack
with ≥ 4 wings, half price on pointer 2 (§13 intro). 3. Whether the full volley's ×2 on the spend follows R24's 「KL ×2」 (it is the owl's
wing-spending follow-up). 4. How long Jilliel lasts: the core's awakening rule as the other kits' (the form until the round ends, or the awakening's timer), unless the user says otherwise.

## 14. The base form as built (2026-12-25; approved after the playtest)

**Sim** (`duel-sim/src/barro/`, batches 1 and 1b): §12's 19 moves; the lines are `ranged` windows that hit on their first frame along the
muzzle's aim, judged by the triangle; pips on `Gauges.meter`; the snipe a Hold phase. Where the spec was silent:
- **The charge is no Kikon hold** (R2: the holds must read apart): once the snipe fires, the old hold counts for nothing, the 90 f cap's
  included; SP let go, pressed again and held as it lands is the Kikon. A Step pressed while charging does nothing.
- A pip is spent on the segment's first frame, whiff or not. TAISHA's +20 flash step only with a pip. Pips survive a Kikon reset.
- **White Reishi**: half of what the cancelled window would really have dealt (a snap: 6), once a cancel; the 2 s wait counts from the first white or
  the last real damage; back at 5 % of the bar a second. **The eye** (count kept through Kikon resets, cleared by a new match). New default-off hooks:
  `burst`, `awaken-gate`. The generic CPU opens the eye 0–3 times a match.
- Kit `mult` 1.0 (§12's numbers as they are; the old kit had 1.3): under the generic CPU he loses 9 of his 11 pairings at seed 7. Left for the playtest.

**Looks** (`duel-look/src/draw/barro.rs`): the aim light through every shot's startup with the scope's glint; the snipe's reticle, gathering
light and a flash at 30 / 60 f (with a click, `lb-lock`); the crack (`lb-crack`) and the whole line at once, torn flakes along it, the 60 f one
with rings; the kick. HUD: three rounds and three eyes (`hud/barro.rs`), the white Reishi a pale jade band on the bar. SELECT's sixth card
(貫), pointer seals 狙 / 槍 / 揮: new glyphs by `tools/port/font-add.py` (the old glyphs keep their places). Manual chapter.

**R6**: his weapons, poses, clips and body specs are the art pack `art-barro.json`, parsed when he first stands on a stage (SELECT included):
startup heap back to 116.4 MB.

**Awakened looks ready for §13** (`draw/barro_wings.rs`, R10): eight chained blades in flakes, holes bare, loaded bright / spent dark, the front pair at the
rig's hands; halos. Not seen in play yet.

**Stand-ins, open**: stances 2 and 3 share `lb-stance`; HOSHA, TAISHA, AS1, AS3 a play the old stance's shots (`br-sk-*`); the three Kikon cinematics
are the generic one; his CPU reads; the phone's look.

## 15. JILLIEL and the owl as built (2026-12-25; approved after the playtest)

Sim and data by the lane `lille-b2` (50aefa02, 6ef721cd, 1f5f1225), looks by the lead. Forms `barro/jilliel` and `barro/shin`; 17 moves
`lbw-*`, 19 `lbo-*`; hooks in `rs/duel-sim/src/barro/`; tests `rs/duel-sim/tests/barro_awakened.rs` (10) and `barro_alloc.rs`; debug
82040 JILLIEL at 3 m, 82041 at 8 m, 82042 the owl, 82050–82058 the wings 0–8.

What the build decided where §13 was silent:
- The owl's ×1.5 dealt and ×1.1 taken are the kit's `mult` / `taken` (its `core.mult` stays 1.0); pointer 2's ×1.75 goes through `dmg-mult`.
- The wing armour holds from frame 0 through the active frames while the wings cover its price (4, pointer 2 half; the owl 2 and 1);
  breakers, unguardables and a Kikon go through it.
- Pointer 3 `a` skips 23 startup frames at 8 wings, 12 at 4–7 (its clip jumps there: to be looked at); its wing is spent on `b`.
- Any burst in JILLIEL makes the owl at once, without a cinematic (R9); he turns back when the burst ends and his move is over.
- A sealed Trompete press does nothing and gives its SP back. The volley picks its tier by the wings at the press, skips the combo
  scaling and spends every wing on frame 1.
- He holds no weapon in either form (`"weapon": ""`; a name the data does not have stopped the page's draw).

Looks: JILLIEL plays in the column of the anime's episode 35 (`lille-jilliel`: two points at the top, the face in a round window, round
holes, two prongs below), not the old `-kin` body with stumps for legs: the lead's call under R11. The owl has its S neck, ruff, long
arms, the robe's tongues and four stilts, all on the pelvis (they do not walk). The wings are the paint-flake blades of R10. Models:
DEVLOG §964. His art loads the frame his match starts, before the intro reads it (`Scene::load_art_in_play`).

Stand-ins left: the owl's chops on `lb-oe-q1..q3`, AS2 on `lb-oe-f1`; JILLIEL's AS3 shares `lb-w-nijushi`; pointer 3's stance is
pointer 2's; the three Kikons on the generic cinematic; intro and win are the base form's. (The awakening has its own cinematic since DEVLOG §966:
`LB-JILLIEL-CINE`, 204 f.)

## 16. Each state's own motion (the user, 2026-12-25; proposal, waits for 「可以」)

The user: 「露琪亞跟利捷的攻擊動作也要調整，目前每個狀態的獨特性都沒有很好的展現，而且像露琪亞許多招式的範圍都太大的」 (Rukia's half: DUEL_RUKIA_CORE §20).

What is wrong (every move's strike frame side by side, 2026-12-25):
- **Base**: the same standing aim in six of 19 moves (the quick shot, the snipe's three levels, the finishing shot, SA; `br-sk-l1` plays in four),
  an upright one in two more (AS2, 三連). The three pointers cannot be told apart by the body.
- **Jilliel**: the body is a post; pointer 1's three casts and pointer 3's three moves are one upright figure with a wing out.
- **The owl**: the three chops end in one upright pose, the four volley tiers are one pose; nothing says owl but the head.
- Reach: his cuts are near what is drawn, but AS3 (2.1 against 1.4–1.55) and the last 重揮 (2.15 against 1.4): the hits come down to 1.6 or the clip
  steps in. The awakened forms' numbers cannot be measured by the rifle's tip; they are measured at the wing's and claw's points when redrawn.

| State | The one thing to see | Body | Rhythm |
|---|---|---|---|
| Base, 1 狙擊 | a shooting range | each shot its own posture: **kneeling** quick shot > **prone, bipod down** for the charge > **rises off one knee** for the finisher | long stillness, one kick |
| Base, 2 槍鬥 | never stands still | hops, slides and turns about the rifle; fires from the hip, under the arm, over the shoulder; never through the scope | quick, uneven |
| Base, 3 重揮 | the weight | the rifle held by the barrel as a great club; the whole body swings after it | slow up, sudden down |
| Jilliel 神の裁き | no arms, no steps | the column tilts and turns as **one piece**, like a bell; only the wings strike: 1 one wing at a time points and fires, 2 all eight as blades round the turning column, 3 the wings lock into a dial and he hangs dead still | smooth, unhurried |
| The owl | a bird of prey | hunched, the neck leads and the head stays fixed on him while the body moves; 1 the chop drops the whole shoulder, a different arm and height each, 2 leaps, lands on the claws, tears backward, 3 the fist to the beak, chest swelling | dead still, then a twitch |

Work: base about 9 clips and two stances, Jilliel about 8 and one stance, the owl about 9 and one stance.

