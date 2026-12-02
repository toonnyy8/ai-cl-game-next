---
name: duel-move-modules
description: Use when designing, restating or restructuring a fighter's move set under SOUL DUEL's core system — NA strings, NS segments, AS n segments, the SA in an NS gap, the SP pointer, the Kikon hold, a wave's Kikon, a charge that powers a string, clones that replay — or when the user writes shorthand like 「NS[1] … NS[3]」「AS1=1 AS2=2 AS3=3」「SP → A」, asks for 「動作模組」 per pointer or form, or a segment gets skipped, a route stops connecting, or a press reads wrong.
---

# Move sets as core modules

## Overview
From Ichigo's rework on the core system (`docs/duel/DUEL_CORE.md` §2–§6, DEVLOG §410–§445; code since M6: `rs/duel-sim/src/core.rs`
pure, `core_sim.rs`, `kit.rs` (`kit_class`, `kit_core_move`, `core_segments`), `ichigo/`; the Lisp originals are on `lisp-archive`) and Hisagi's Bankai (DUEL_HISAGI §28: two modes, a property carried by
class, `:as-ptr`). Core principle: **one grammar for every fighter (NA / NS / AS / SA
judged by the triangle), written as data in the kit's `core` (`rs/duel-data/data/kits.json`, with its class table `cls`) and the moves' `params`
(`moves.json`; the Lisp's `:core` plist and `:params`; the class table and the SP prices the Lisp computed at load are data too, each
form's `cls` and `sp` maps: a new segment needs its rows there); each pointer one theme across its NS, its AS
and its Kikon; each segment one press.** Evidence, the encoding and the bug classes: `reference.md`. A new fighter: `duel-character`; a
change after a playtest: `duel-character-rework`; the CPU: `duel-character-cpu`; the clips: `duel-motion-style`. The old system's grammar
(stance > JJ / KK > LL, SP2, the O ender, Lille's segment tables) is in git: `git show e55304e:skills/duel-move-modules/SKILL.md`.

## The grammar (DUEL_CORE §2–§3, §5b)
| Class | Started by | Segments | Rule |
|---|---|---|---|
| NA | J from neutral | the J string (Ichigo: five) | each link needs a hit or a cancel |
| NS n | SP from neutral, n = the pointer | up to 3, one SP press each, hit or not | the rhythm goes on until a press is missed |
| AS n | SP after an attack hit | n segments (`:as-by-press`: J1-2 → AS1, J3-4 → AS2, J5 → AS3) | ends the combo; writes the pointer n; only the last segment knocks down / launches |
| SA | J in an NS gap (after the segment's active frames) | one, then the J string goes on (`SA :q J2`) | a segment may name its own SA (`:params :sa`) |

The triangle judges a hit only while the defender is in a classed move's startup or active frames; a hazard (a wave, a KESSA clone's replay) is judged with the class of the segment that fired it (since 2026-11-13, DUEL_SP §6: a cancel removes it and refunds its owner, a beaten wave is spent).
A cancel is a mutual no-damage bounce with a slow motion, and it is symmetric: both fighters' moves count as landed (links, AS, SP /
Hoho cancels open for both; the side still in its startup only from its own first hit frame; DUEL_CORE §2.1, the user 2026-11-12:
「相消不該有所謂的攻擊方與受擊方，是一個平等的狀態」). No Hoho starts while the exchange a cancel opened is open, either side, until both
are back in neutral (`core::core_hoho_open_p`; DUEL_CORE §2.1.2, the user 2026-11-14: 「在相消的過程不該能進行閃步」). **Pointer n's stance, NS, AS n and Kikon cinematic share one theme** (the user,
2026-10-28, DUEL_CORE §5b).

**SP** (DUEL_SP, 2026-11-13): every NS and AS segment pays from the flash-step gauge when it starts, at a price from its damage (the segment's hit
windows summed, else a wave's `params` `dmg`, else 0; x 0.4, rounded to 5, clamped 10-60, x the kit's `core` `sp-cost-mult`;
`params` `sp-cost` overrides: `duel_sim::sp::sp_cost`). The Lisp computed it at kit registration; the Rust build reads it as data, the
form's `sp` map in `kits.json` (`kit::kit_sp_cost`). So a new or retuned segment's damage needs its price written into that map
(computed with `sp_cost`), `duel-tools repin-data`, DUEL_DESIGN §5.1's table updated, and `rs/duel-sim/tests/sp.rs`'s `sp_table`
updated. A short gauge
scales the damage (x0.5 + 0.5 paid / cost); at 0 a route's first NS segment still starts (x0.5), a later one is refused (the press is
eaten), an AS never is; a cancel refunds once; a burst makes them free. A setup segment with no hit of its own costs the minimum 10, a
wave's Kikon strike nothing. Prove a route's costs and refusals with a scripted scene and the `SP` log lines (the key's `trial-sp-*` traces cover the shipped
kits: `tools/port/replay-gate.sh`).

## ⚠ Restate before building (a segment table, then AskUserQuestion)
| Pointer | Theme | Stance | NS segments (S, hit, reaction) | Its SA | AS n segments | Kikon cinematic |
|---|---|---|---|---|---|---|

Then ask what the table can't show:
- **Scope of a carried effect**: which presses it covers (「應該只包含 NS3 之後接的 J 跟 AS」, not "the next NS"). Restate "replays
  the body's J and SP" as a list of move classes and get a yes.
- **Which pointer an AS's Kikon uses**: the pointer before the AS writes it (§435 tried the written one; reverted 2026-11-07, DEVLOG §615).
- **Direction of a timing change**: 「按住判定時間拉長」 could be more lenient or stricter (asked: 「打中後要多按住幾幀」). Ask which way.
- **Hold or tap per press, and the phone**: a tap fires on the lift in neutral and on the press inside a move (still 40 ms, `press-ms`, so a flick is no press; §444); the SP zone
  is the upper half; a hold is judged where?
- **What ends a route**: every segment that something can follow must not knock down (§443).

## The recipe
1. **Openers carry the tells**: NA1 and every NS first segment S ≥ 14 (Ichigo: NA1 14, NS 22 / 20 / 18), the anticipation held; links keep
   their speed. Author the clip at the new S (the move's `clip_speed`; the Lisp's `:clip-s` = S).
2. **A stance per pointer** (`core` `stances`) so the opponent reads the next NS before it starts.
3. **Segments chain by `params` `ns-next`**; a latched press starts the next one once the current segment's active frames are over
   (an SA also at once after the segment took part in a cancel: DUEL_CORE §2.1.1).
   Anything a segment spawns late (a clone's swing, a wave) must land before that earliest start.
4. **AS n = n segments**, the last one the knockdown / launch; the AS steals / launches / hurts by pointer (1 / 2 / 3).
5. **Waves**: a hazard beats every class at range; to let it Kikon, give its segment `params` `kikon-strike` (a strike move the owner
   flash-steps in with, classed as its segment).
6. **Carry-overs as fighter state set at a move's start** (`core_sim::core_note_start`): the charge × (`params` `charge-mult`) from the charged SA
   through the string; the Kikon hold (the fighter's `sp_held`); the SP pointer of the strike (`sp_ptr`).
7. **Pin in host tests** (`rs/duel-sim/tests/triangle.rs`, the port of the Lisp's `triangle.lisp`): every class tag, tells ≥ 14 f, each wave segment's strike (same class, cap
   ≥ 40), stance by pointer, no shared strike across classes, no knockdown / launch on a segment that something follows.
8. **A property carried along a route** (Hisagi's chain tip ×1.71) needs a rule for each class. Ask with a table, Class | own read |
   carried from:
   - NS b / c carry it on if the hit before was a tip, else use their own;
   - an AS takes the last hit's;
   - an SA always uses its own;
   - a J link takes the hit before it.
   Every hit becomes the last read, a whiff leaves the read before it, and neutral clears it (§28.7).
9. **A route shorter or longer than `as-by-press`**: give the moves `params` `as-ptr` n (read by `core_sim::core_next_as`), so the AS
   follows the move he is in, not the press count (聚's SA > J2 > J3 → AS1 / 2 / 3, §28.20). Default off; the other pairings' CPU-match
   lines (`duel-tools cvc --check`) prove it.
10. **Two modes in one form** (ranged / bind) are two kits that an AS switches between. `gauges::set_form` clamps the pointer to the new kit's
    NS count. The HUD labels each pointer by form plus tag (散 / 聚, 鎌 / 絞) and hides an unused third seal.

## Red flags
- One move used by an NS and an AS: the class table tags it once; make a copy per class (§437).
- An on-frame earlier than a copy's `enter` (it never runs, §431).
- A mid-route segment that knocks down (the SA after it whiffs, §443).
- A delayed effect (a lagged clone swing) later than the next segment's start: a quick press eats it (§443).
- A hold read on the hit frame of a move faster than a tap (AS3 at 8 f): judge it after the hitstop (§440–§441).
- Counting hazards by their data struct (a clone's strikes carry the clone's data): identify by hook (§438).
- A clash hook that fires every step two moves overlap: key it on both moves' start ticks (`fighter-cls-t`), so it fires once an
  exchange (「只算一次」, §28.6).
- A frame change (+3 S / R for a mode) without re-probing its AS pairs: the combo broke silently (§28.22). See `duel-character-rework`'s
  regressions.
