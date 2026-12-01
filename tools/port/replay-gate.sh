#!/usr/bin/env bash
# The replay gate (docs/bevy/M1_NOTES.md §5, M2_NOTES.md §9) through `duel-tools replay`, 4 at a time. Prints "name status first-step" rows.
# Exit 0 when every trace is OK (with --allow-unported: OK or UNPORTED). ORACLE defaults to this checkout's build/oracle.
# Default: M1's 22 brainless gate traces (18 + the 4 scripted outcome traces, docs/bevy/M0_NOTES.md §4), and M4a's 25 with Hisagi
# (docs/bevy/M4A_NOTES.md §4): his 15 cvc traces, the 5 cvctag-h, and the trials trial-sp-kits-kenpachi / -ichigo / -hisagi,
# trial-sp-costs, trial-sp-xch-r4: 47; and M4b's 32 with Yamamoto (docs/bevy/M4B_NOTES.md §3): his 21 cvc traces, the 7 cvctag-y, and the
# trials trial-yamamoto-core / -blaze / -sp30 / -bankai: 79; and M5's 4 masher traces (masher-p1 / -p2 / -both / -p1-yk, M5_NOTES §1): 83.
# --live: M2's 20 with the brains thinking: the 15 cvc gate traces and cvc-ki-s1-hard / -easy (KI seed 1 at HARD / EASY) `--live`, vs-cpu /
# vs-learn / vs-cpu-ichigo `--live --inject-side 0` (the human P1 injected; vs-cpu-ichigo's NORMAL Ichigo queues MCTS jobs against him).
# Since M4a Task 5 also Hisagi's 28: the 15 cvc, the 5 cvctag-h, the five pairings' seed 1 at HARD and HK's at EASY (`--live`), and
# vs-hisagi / vs-cpu-hisagi (`--live --inject-side 0`): 48; since M4b Task 4 also Yamamoto's 39 (docs/bevy/M4B_NOTES.md §4): the 21 cvc,
# the 7 cvctag-y, the seven pairings' seed 1 at HARD and YK's at EASY (`--live`), and vs-yamamoto / vs-cpu-yamamoto / vs-hisagi-mirror
# (`--live --inject-side 0`): 87; since M5 the 4 masher traces (`--live`) and the 8 PRACTICE ones (practice-*, `--live --inject-side
# 0`: P1 is the human; brainless they cannot run, PRACTICE-STEP writes the dummy's brain; M5_NOTES §1): 99 in all.
# --wasm: every row through the wasm32-wasip1 build under node (tools/port/replay-wasm.mjs) instead of the native binary.
# --snap: every 40 battle ticks a
# snapshot (into the slot the last one used), a 40-step rollout on the live match, and the restore from it (M1_NOTES §5; the outcome line
# stays first).
# A rollout cut short by an `unported!` path fails its row even with --allow-unported, since its value was wrong: a --snap rollout's
# (SNAP-UNP) and a CPU rollout's (MC-FULL-STEP's / STRAT-ROLL's: CPU-UNP). NAMES (env): other trace names instead of the set's.
set -u
cd "$(dirname "$0")/../.."
allow=0; live=0; wasm=0; extra=()
for a in "$@"; do
  case "$a" in
    --allow-unported) allow=1 ;;
    --snap) extra+=(--snap 40) ;;
    --live) live=1 ;;
    --wasm) wasm=1 ;;
    *) echo "usage: $0 [--live] [--wasm] [--snap] [--allow-unported]"; exit 2 ;;
  esac
done
ORACLE=${ORACLE:-$PWD/build/oracle}
if [ $wasm = 1 ]; then
  (cd rs && cargo build -q --release -p duel-tools --target wasm32-wasip1) || exit 1
  cmd=(node --no-warnings tools/port/replay-wasm.mjs) # (node:wasi's ExperimentalWarning would be the first line)
else
  (cd rs && cargo build -q --release -p duel-tools) || exit 1
  cmd=("$PWD/rs/target/release/duel-tools" replay)
fi
cvc="cvc-kk-s1 cvc-kk-s2 cvc-kk-s3 cvc-ki-s1 cvc-ki-s2 cvc-ki-s3 cvc-ik-s1 cvc-ik-s2 cvc-ik-s3 cvc-ii-s1 cvc-ii-s2 cvc-ii-s3
     cvctag-ii cvctag-ik cvctag-kk"
if [ $live = 1 ]; then
  hl="cvc-kh-s1 cvc-kh-s2 cvc-kh-s3 cvc-ih-s1 cvc-ih-s2 cvc-ih-s3 cvc-hk-s1 cvc-hk-s2 cvc-hk-s3 cvc-hi-s1 cvc-hi-s2 cvc-hi-s3
      cvc-hh-s1 cvc-hh-s2 cvc-hh-s3 cvctag-kh cvctag-hk cvctag-hi cvctag-ih cvctag-hh
      cvc-hk-s1-hard cvc-kh-s1-hard cvc-hi-s1-hard cvc-ih-s1-hard cvc-hh-s1-hard cvc-hk-s1-easy vs-hisagi vs-cpu-hisagi"
  yl="cvc-yk-s1 cvc-yk-s2 cvc-yk-s3 cvc-ky-s1 cvc-ky-s2 cvc-ky-s3 cvc-yi-s1 cvc-yi-s2 cvc-yi-s3 cvc-iy-s1 cvc-iy-s2 cvc-iy-s3
      cvc-yh-s1 cvc-yh-s2 cvc-yh-s3 cvc-hy-s1 cvc-hy-s2 cvc-hy-s3 cvc-yy-s1 cvc-yy-s2 cvc-yy-s3
      cvctag-yk cvctag-ky cvctag-yi cvctag-iy cvctag-yh cvctag-hy cvctag-yy
      cvc-yk-s1-hard cvc-ky-s1-hard cvc-yi-s1-hard cvc-iy-s1-hard cvc-yh-s1-hard cvc-hy-s1-hard cvc-yy-s1-hard cvc-yk-s1-easy
      vs-yamamoto vs-cpu-yamamoto vs-hisagi-mirror"
  m5l="masher-p1 masher-p2 masher-both masher-p1-yk practice-hi practice-hk practice-ih practice-ik practice-ki practice-kk practice-ko
       practice-rollout"
  names=${NAMES:-"$cvc cvc-ki-s1-hard cvc-ki-s1-easy vs-cpu vs-learn vs-cpu-ichigo $hl $yl $m5l"}
else
  hs="cvc-kh-s1 cvc-kh-s2 cvc-kh-s3 cvc-ih-s1 cvc-ih-s2 cvc-ih-s3 cvc-hk-s1 cvc-hk-s2 cvc-hk-s3 cvc-hi-s1 cvc-hi-s2 cvc-hi-s3
      cvc-hh-s1 cvc-hh-s2 cvc-hh-s3 cvctag-kh cvctag-hk cvctag-hi cvctag-ih cvctag-hh
      trial-sp-kits-kenpachi trial-sp-kits-ichigo trial-sp-kits-hisagi trial-sp-costs trial-sp-xch-r4"
  ys="cvc-yk-s1 cvc-yk-s2 cvc-yk-s3 cvc-ky-s1 cvc-ky-s2 cvc-ky-s3 cvc-yi-s1 cvc-yi-s2 cvc-yi-s3 cvc-iy-s1 cvc-iy-s2 cvc-iy-s3
      cvc-yh-s1 cvc-yh-s2 cvc-yh-s3 cvc-hy-s1 cvc-hy-s2 cvc-hy-s3 cvc-yy-s1 cvc-yy-s2 cvc-yy-s3
      cvctag-yk cvctag-ky cvctag-yi cvctag-iy cvctag-yh cvctag-hy cvctag-yy
      trial-yamamoto-core trial-yamamoto-blaze trial-yamamoto-sp30 trial-yamamoto-bankai"
  names=${NAMES:-"$cvc trial-ki-ai-kenpachi trial-ki-ai-ichigo trial-sp-xch-r3
         scr-counter-stance-break scr-bursts-chain-cut scr-blocked-guard-crush-back scr-draw $hs $ys
         masher-p1 masher-p2 masher-both masher-p1-yk"}
fi
out=$(mktemp -d)
pids=()
for n in $names; do
  row=()
  if [ $live = 1 ]; then
    row=(--live)
    case "$n" in vs-* | practice-*) row+=(--inject-side 0) ;; esac  # (PRACTICE's P1 is the human: M5 Task 1, M5_NOTES §1)
  fi
  timeout 3600 "${cmd[@]}" "$ORACLE/traces/$n.trace" "${row[@]}" "${extra[@]}" > "$out/$n" 2>&1 &
  pids+=($!)
  if [ ${#pids[@]} -ge 4 ]; then wait "${pids[0]}"; pids=("${pids[@]:1}"); fi
done
for p in "${pids[@]}"; do wait "$p"; done
ok=1
for n in $names; do
  line=$(head -1 "$out/$n")
  case "$line" in
    "replay OK"*) st=OK ;;
    "replay UNPORTED"*"in a --snap rollout"*) st=SNAP-UNP; ok=0 ;;
    "replay UNPORTED"*"in a rollout from tick"*) st=CPU-UNP; ok=0 ;;
    "replay UNPORTED"*) st=UNPORTED; [ $allow = 1 ] || ok=0 ;;
    "replay DIVERGED"*) st=DIVERGED; ok=0 ;;
    *) st=ERROR; ok=0 ;;
  esac
  step=$(grep -o 'step [0-9]*' <<<"$line" | head -1)
  printf '%-28s %-9s %s   %s\n' "$n" "$st" "${step:-"-"}" "$line"
done
rm -rf "$out"
[ $ok = 1 ]
