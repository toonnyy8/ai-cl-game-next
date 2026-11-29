# M4b notes: Yamamoto

## 2. YSS, the Shikai, heat and 爆炎 (Task 2)

### 2.1 What is ported

- `rs/duel-sim/src/yama/`:
  - `state.rs`: YSS (`Yss`, its 9 slots in the Lisp's order; `ys` attaches as YS does, `yss` reads without attaching) and the pure rules
    of yama.lisp 402-494 (YA-BEARING-POINT … YA-AS4-KONPAKU) and YA-TOPPLE-DIR (767).
  - `heat.rs`: YAMA-SEG-X, YAMA-DMG-MULT (every branch: the hazard's frozen :x, AS4's marks, 東's garb), YAMA-NS-START, YAMA-PART,
    YAMA-HEAT-GAIN!, YAMA-HIT, YAMA-CANCEL, YAMA-SEG-HEAT, YAMA-HEAT-BACK!, YAMA-BURN!, YAMA-FREE-P, YAMA-TICK, YAMA-BLAZE-IN!.
  - `fire.rs`: YAMA-FIRE-HW, YAMA-FIRE, YAMA-HZ (:step and :touches, the topple's :ya-fall line included), YAMA-WAVE-FIRE,
    YAMA-COLUMN-FIRE, YAMA-LIVE-HZ, YAMA-RING-AT / -FIRE / -SNAP, YAMA-DOME-FIRE, YAMA-NADE-SPLIT.
  - `cine.rs`: the step events of the Shikai's three Kikon cinematics (YAMA-SHIRANUI-CINE, YAMA-ENNETSU-CINE, YAMA-NADEGIRI-CINE; 爆炎
    plays the same three): CINE-PLACE at f0 (6 / 3 / 2 m) and 撫斬's YAMA-TURN-BACK at f44. Every other AT form and every DURING is a look.
  - `debug.rs`: 87000-87419, 87460-87479, 87490, 87500-87600, 87700-87899, 87900 (YAMA-PROBE-LINE), 87901's sim side; the Bankai's,
    the looks' and the cinematics' numbers stop `unported!`; any other number logs "no debug command" as the Lisp; every command ends
    with the probe line (its YS attaches P1's YSS).
  - `mod.rs`: `REG` (in `kit::REGISTRY`): the base and blaze tables (YAMA-TICK, YAMA-HIT, YAMA-CANCEL, YAMA-DMG-MULT); the Bankai's table
    with YAMA-DMG-MULT and `unported!` entries for YAMA-BK-TICK, YAMA-BK-HIT, YAMA-KIKON-N; the 7 move hooks; `YAMA-HZ`; the 6 look
    symbols his :hooks name. YAMA-BANKAI-ENTER and the Bankai moves' hooks stay unresolved (Task 3).
- `Match.yss` (snapshot by `match_clone!`, cleared by `destroy`, so a new match's fighter starts without one). The B line prints YSS's
  9 slots when attached, `:ABSENT` otherwise: he has **no :hash hook** (`kits.json` names none for any of his forms; the Lisp H line
  prints nothing of his), so YSS appears at the first YS (an NS segment's frame 0, a gain / refund / burn attempt, a fire, the probe
  line), not every step as Hisagi's HSS does.
- `HzData::Ya(YaData)`: his fire's plist, one shape per spawner in the Lisp's key order (`Fire` `(:hot :x :heat :mark :garb)` plus the
  topple's `(:level :tower-garb)`; `Wave` `(:hot :x :heat :track :mark)`), Copy (no allocation at a spawn). `HazardKind` gains
  `YA-COL`, `YA-RING`, `YA-DOME`, `YA-FALL`. `look::Event::Hellfire` (YAMA-BLAZE-IN!'s `(emit :hellfire e)`).
- Generic sides: AHEAD and MOVE-PARAM moved to `fighter/` (fighter.lisp's; ichigo re-exports them, as `pull_opp_to`); `knobs.rs` his 18
  knobs (all in tuning.json: no extraction needed); `debug.rs` routes 87000-87999.
- `:sp-free` (爆炎's free NS / AS) and the cancel hook's site were already generic (core_sim.rs CORE-START!, CORE-CANCEL-HOOK!): nothing to add.

### 2.2 FIND-MOVE's 7 names

The frozen image answers `(eq (find-move n) (kit-move (find-kit :yamamoto :bankai) n))` T for all 7 names with a `var/` copy (E-J2,
E-J3, E-J4, E-AS1, E-AS2, E-AS2B and E-N1C; base reaches 1.59 / 1.71 / 1.52 / 1.60 / 1.60 / 2.00 / 4.50), and the entry pose's
FIND-MOVE is 爆炎's own. `kit::find_move` already gives `yamamoto/bankai/NAME` (M4a Task 3's rule): checked by
`tests/yamamoto.rs` `find_move_his_names`. YA-REACH-COPY's level 1 / 2 are `var/ya-reach-copies/NAME#0` / `#1`.

### 2.3 Params audit (M1 T3, M4A_NOTES §12.4's carry)

Every :params key his hooks read, over every Yamamoto move of moves.json: the f32 fields (`speed width range kb track near far radius`)
hold float tokens only, the integer fields (`dmg delay life hits ring-dmg stun mark garb level dmg-2 steal-fs sp-cost`) integers only. No
integer token in a float field.

### 2.4 The gate (Step 4): his 34 rows, brainless, also `--snap`

`NAMES="<every cvc-*y* / cvc-y* / *yamamoto* trace>" tools/port/replay-gate.sh --allow-unported`, and again with `--snap`: the same 34
rows both ways, no DIVERGED, no SNAP-UNP. Task 1 had already added the HARD / EASY rows and the two vs traces to the key: they are in.
Each stop is the step his awakening runs SET-FORM's :enter-hook (the trace's `P… AWAKEN` / `ZANKA NO TACHI` lines at that tick).

| trace | result | stop step (tick) |
|---|---|---|
| cvc-hy-s1 / -s2 / -s3 | UNPORTED YAMA-BANKAI-ENTER | 6604 (6304) / 6188 (5888) / 7136 (6836) |
| cvc-hy-s1-hard | UNPORTED YAMA-BANKAI-ENTER | 10108 (9808) |
| cvc-iy-s1 / -s2 / -s3 | UNPORTED YAMA-BANKAI-ENTER | 10125 (9825) / 6995 (6695) / 6325 (6025) |
| cvc-iy-s1-hard | UNPORTED YAMA-BANKAI-ENTER | 9782 (9482) |
| cvc-ky-s1 / -s2 / -s3 | UNPORTED YAMA-BANKAI-ENTER | 6515 (6215) / 8616 (8316) / 6430 (6130) |
| cvc-ky-s1-hard | UNPORTED YAMA-BANKAI-ENTER | 7309 (7009) |
| cvc-yh-s1 / -s2 / -s3 | UNPORTED YAMA-BANKAI-ENTER | 10802 (10502) / 6562 (6262) / 7219 (6919) |
| cvc-yh-s1-hard | UNPORTED YAMA-BANKAI-ENTER | 6862 (6562) |
| cvc-yi-s1 / -s2 / -s3 | UNPORTED YAMA-BANKAI-ENTER | 9921 (9621) / 8468 (8168) / 12141 (11841) |
| cvc-yi-s1-hard | UNPORTED YAMA-BANKAI-ENTER | 6231 (5931) |
| cvc-yk-s1 / -s2 / -s3 | UNPORTED YAMA-BANKAI-ENTER | 7648 (7348) / 5802 (5502) / 8410 (8110) |
| cvc-yk-s1-easy / -hard | UNPORTED YAMA-BANKAI-ENTER | 7145 (6845) / 4973 (4673) |
| cvc-yy-s1 / -s2 / -s3 | UNPORTED YAMA-BANKAI-ENTER | 9150 (8850) / 10005 (9705) / 7563 (7263) |
| cvc-yy-s1-hard | UNPORTED YAMA-BANKAI-ENTER | 9124 (8824) |
| vs-yamamoto / vs-cpu-yamamoto | UNPORTED YAMA-BANKAI-ENTER | 6624 (6324) / 8753 (8453) |
| cvctag-hy / -iy / -ky / -yh / -yi / -yk / -yy (Task 1's, recorded while this task ran: the full 103-row run below) | UNPORTED YAMA-BANKAI-ENTER | 7136 / 8563 / 7057 / 6462 / 9921 / 4557 / 7186 |
| trial-yamamoto-core | **OK** | 3049 ticks |
| trial-yamamoto-blaze | **OK** | 3199 ticks |
| trial-yamamoto-sp30 | UNPORTED YAMA-BANKAI-ENTER | 1 (0: its first trial's `E form 0 :BANKAI`) |
| trial-yamamoto-bankai | UNPORTED YAMA-BANKAI-ENTER | 1 (1) |

Before this task every one of them stopped at its first Yamamoto step (YAMA-TICK at step 301, YAMA-NS-START / YAMA-TICK /
YAMA-BANKAI-ENTER at step 1). Every trace of the key brainless with `--allow-unported` (85 before, 103 after Task 1's additions): every
row without him is OK both times (vs-hisagi-mirror, new, OK), his 40 stop at YAMA-BANKAI-ENTER, his two trials are OK; no DIVERGED.

### 2.5 Deviations

- **The Shikai's three Kikon cinematics' step events are ported here** (the lanes give `yama/cine.rs` to Task 3), as M4a Task 3 did for
  Hisagi's: without them 20 of the 30 match rows stop at YAMA-SHIRANUI-CINE / -ENNETSU-CINE / -NADEGIRI-CINE before the awakening, and
  trial-yamamoto-core at its NADEGIRI Kikon (step 1809). `CineName::Yama(YaCine)` is the one new line in `cine.rs`; duel-look's
  `kits.rs` takes it with two no-op arms (`// look:` Task 7).
- **The replay's E-line comparison now keeps the combat log lines only** (`duel-tools/src/replay.rs`, RP-DRIVE's
  `(remove-if-not #'tr-log-p …)`, which the port had left out): his trials send `E cmd 87411` … and every 87xxx command prints a
  `duel probe yamamoto` log-msg line, which the recorder never keeps as an e line. No earlier trace sent a command that prints one.
- `look::Event::Hellfire` makes duel-look's FEEDBACK-SYSTEM match one arm longer: a no-op arm in `fx/feedback.rs` (`// look:` Task 6).
- `tests/fighter.rs` `awaken_command_without_p` tested the stub path of a kit not registered with Yamamoto's; every live kit is
  registered now, so it uses a copy of his Shikai under the retired Rukia's name (the same path, the same `unported!`).
- The core.lisp checks over `*FORMS*` (86, 137, 259 / 260 / 658) now walk his Shikai and 爆炎 too (the plan's "his base and blaze
  forms"), though the frozen `*FORMS*` never listed him: 86 and 137 hold on his data; 658 needs his kit exempt from the :kikon move,
  as Kenpachi's is (he has no O rush).

### 2.6 Gates (Step 5)

| gate | result |
|---|---|
| `tools/port/replay-gate.sh` (also `--snap`) | 47 OK / 47 OK |
| `tools/port/replay-gate.sh --live` (also `--snap`) | 48 OK / 48 OK |
| `duel-tools cvc --check $ORACLE/cvc-tag.txt` | 88 lines equal |
| `duel-tools cvc --pairs kh,hk,hi,ih,hh --check $ORACLE/cvc-tag-h.txt` | 193 lines equal |
| `duel-tools draw --check --exact`, the 95 pinned scenes | 94 exact, cine-ic-kessa-getsuga's fxa 3.73e-9 (the same with `main`'s binary); 0 allocations |
| `tools/port/replay-gate.sh --wasm` / `--wasm --live` | 47 OK / 48 OK |
| `ORACLE=… cargo test --release --workspace --no-fail-fast` | 444 passed, 1 failed, 3 ignored: the failure is duel-look `tests/mesh.rs` `meshes_match_key`'s file count (130 scenes in `$ORACLE/draw` since Task 1's new scenes, against its 95), independent of this code; new: `tests/yamamoto.rs` 8, `replay.rs` `yamamoto_bench_allocs` (0 allocations up to the awakening in cvc-yk-s1, -yy-s1, -yh-s1) |
| `cargo clippy --workspace --all-targets` (also `--release`; duel-sim / -data / -look / -app on wasm32 with build-web.sh's RUSTFLAGS) | 0 warnings |
