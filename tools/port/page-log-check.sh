#!/usr/bin/env bash
# Bevy port M3a Task 10 (+ Task 11's row 3; rows up to 18 since M5 Task 6): the Rust page's console against the frozen page's (docs/bevy/M3A_NOTES.md §10, §11).
#   tools/port/page-log-check.sh [RUST_DIST] [FROZEN_DIST] [SECS] [KEY_SECS]   (dist/rs-release, build/oracle/frozen-dist, 60, 36)
# (every row at --fixed-dt 16.666667 but row 4's 8.333333: run's DT)
# 1. Both pages under `run.mjs --fixed-dt 16.666667 --size 640x360`, Module._debug_cmd(2005) at virtual 1.0 s, SECS virtual seconds:
#    the combat log (`[tick] ...`) and HASH-LOG's state hash lines (`duel hash t=...`) are the same, line for line, up to the last tick
#    both reached (the run's end can split a frame). The Rust page runs with `?stills&log` (the title boot with the frozen page's title
#    frames: run.mjs's alignment, the default page runs none since Task 9b's fix round 1;
#    combat log and hash lines printed); the frozen page prints both after any debug command. At least 300 combat lines and 4 hash
#    lines must be compared.
# 2. Review Focus 5 (M4b Task 8, M4b-R1: nobody refused): the Rust page started as Kenpachi vs Yamamoto (`?p2=yamamoto`; until M4b
#    Task 6 it stopped there as unported) plays the match: its `duel match seed ... KENPACHI vs YAMAMOTO NORMAL` line, no
#    `game-frame:` halt line and no `not ported yet` line, no rendering error, the frames done rising between virtual 8 s and 10 s (the fight
#    drawn). The frozen page has no URL start, so this row runs the Rust page only.
# 3. Ruling R28, the keyboard end to end: run.mjs's key steps play a human Kenpachi against a thinking NORMAL Ichigo on both pages for
#    KEY_SECS virtual seconds; the same lines as row 1 are equal, with at least 5 P1 key-driven lines and 2 hash lines among them (below).
# 4. Ruling R32: the same at 120 Hz (`--fixed-dt 8.333333`) on a scene whose result depends on the frame rate (below).
# 5. M3b Task 8, the saved data: one script changes SETTINGS (HAND, CAMERA, VOLUME) and a CONTROLS binding (P1 ATTACK -> K) through
#    the menus on the frozen page, then on the Rust page (each run a fresh profile and origin: run.mjs); each page's `soulduel.*`
#    localStorage, read back at the end, holds the same keys and values. Then the Rust page started from the frozen run's storage
#    (run.mjs RUN_STORAGE) boots with them (ONEHAND-INIT's `duel page:` line), plays them: J (unbound now) makes no P1 move, K does,
#    and the pause's CAMERA row flips the saved SIDE to BEHIND (`duel camera CAMERA  BEHIND`).
# 6-8. M3b Task 9b (M3B_NOTES §9b): the shell's scripts on both pages, tests/scripts/duel-flow.json (the menus by keyboard), duel-mobile
#    and duel-touch (--mobile at 390x844, DPR 1), Hisagi's picks played as written since M4a Task 10 (below); the combat log and hash
#    lines (cut as row 1) and the LOG-MSG lines `duel -> ...` / `duel match seed ...` / `duel probe ...` (whole) equal (M3b-R2).
# 9. Ruling R31: row 3's play for 60 s, past the NORMAL Ichigo's full-sim rollouts (the first at tick 377), equal.
# 10-13. M4a Task 10 (M4A_NOTES §10): Hisagi's own scripts, unmodified, on both pages: duel-hisagi-bankai (his forms by keyboard, the bind,
#    the probe lines), duel-hisagi-kin and duel-hisagi-ns2 (KIN's lines; §30's per-tick `duel trace` lines, cut by tick as the combat
#    lines), a human Hisagi in the ranged mode (debug 83048) against a thinking NORMAL Ichigo (2105) for 60 s with row 9's key rounds (Review
#    Focus 4: a human Hisagi's play on both pages; no rollout runs here, measured at zero: M4A_NOTES §10.4, Task 12 checks whether
#    the frozen build ever runs one against a human Hisagi), duel-switch-routes
#    and duel-shikai-dswitch.
# 14-16. M4b Task 8 (M4B_NOTES §8): Yamamoto's own scripts, unmodified (their shots dropped), on both pages: duel-yama-core and
#    duel-yama-blaze (his Shikai's NS / AS, heat, 爆炎, the probe lines), duel-yama-bankai and duel-yama-k4-kikon (the Bankai, its marks,
#    a Kikon cinematic played), duel-yama-s5-kikon and duel-yama-sp30 (the Shikai's Kikon cinematics, SP on the gauge, 87448 / 87449).
# 17-18. M5 Task 6 (M5_NOTES §6): PRACTICE played on the page, its own scripts unmodified (their shots dropped) with Task 1's flags
#    (build/oracle/pages/INDEX.json): duel-practice (MODE -> SETTINGS -> PRACTICE by keyboard, the dummy's rows, GAUGES, CAMERA, the HP /
#    KONPAKU rows, RESET POSITION, the P1 AWAKEN row) at 640x360 for 62 s, and duel-practice-fs-phone (the handheld PRACTICE scene 2506,
#    FLASH STEP's row by keyboard, NS1 x3 per level) at --mobile 390x844 DPR 1 for 55.1 s. The same lines as row 1 and the LOG-MSG lines
#    with PRACTICE's own (`duel practice ...`, `duel setting ...`, `duel camera ...`: MSGRE) equal.
# The Rust page runs under the startup heap gate 128 MB (116.6 until 2026-12-22; DEVLOG §929) (M4b-R2: 112.6 + 4, Yamamoto's meshes; page-smoke's, run.mjs's default since
# M6), the frozen page under its own 110 (run.mjs's default before M6).
# ROWS="6 9" runs only those rows (a rerun of a row that timed out under load).
# The frozen dist must be the frozen browser build (index.wasm sha256 e35032a7..., as tools/port/stills.py and oracle/gen.py check).
# Both runs are bounded (timeout); logs stay in the tmp dir. Exit 0 = every row passes.
set -uo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
rust=$(realpath -m "${1:-$root/dist/rs-release}"); frozen=$(realpath -m "${2:-$root/build/oracle/frozen-dist}"); secs=${3:-60}; ksecs=${4:-36}
sha=$(sha256sum "$frozen/index.wasm" 2>/dev/null | cut -c1-8)
[ "$sha" = e35032a7 ] || { echo "page-log-check: $frozen/index.wasm is ${sha:-missing}, not the frozen build e35032a7" >&2; exit 2; }
mkdir -p /tmp/claude-1000; tmp=$(mktemp -d /tmp/claude-1000/page-log.XXXXXX); fails=0
row() { if [ "$2" = 0 ]; then echo "PASS $1"; else echo "FAIL $1 (logs: $tmp)"; fails=$((fails + 1)); fi; }
clean() { ! grep -qE 'DeviceLost|Caught rendering error|engine fatal:|panicked' "$tmp/$1.log"; }
# The Rust page runs with `lisp` added to its query: the user's rulings off (DIVERGENCES §1, `Rulings`), the frozen page's play
run() { local n=$1 dist=$2 heap=(--max-heap 110) q=${RUN_QUERY:-}; shift 2
  if [ "$dist" = "$rust" ]; then heap=(--max-heap 128); q=${q:+$q&lisp}; q=${q:-?lisp}; fi   # (run.mjs's default since DEVLOG §929; was M4b-R2's 116.6)
  RUN_QUERY=$q timeout 1500 node "$root/tools/run.mjs" "$dist" --size "${SIZE:-640x360}" --fixed-dt "${DT:-16.666667}" --timeout 1400 "${heap[@]}" "$@" > "$tmp/$n.log" 2>&1; }

# ROWS="6 8": only those rows (a rerun of a row that timed out under load); all by default
want() { [ -z "${ROWS:-}" ] || [[ " $ROWS " == *" $1 "* ]]; }
# both pages at once on one script (each wait is on its own PID), then their combat log and hash lines below the last tick both reached,
# and their LOG-MSG lines `duel -> ...` / `duel match seed ...` (M3b-R2) whole. The two are compared as two streams: within one frame
# the Rust page prints the frame's LOG-MSG lines before its combat lines, the frozen page in the order they were made (DIVERGENCES §4)
pair() {   # NAME SCRIPT SECS [run.mjs args]: sets ef er d nc nh np nm
  local n=$1 sc=$2 se=$3; shift 3
  run "$n-frozen" "$frozen" --script "$sc" --secs "$se" "$@" & local pf=$!
  RUN_QUERY='?stills&log' run "$n-rust" "$rust" --script "$([ -f "${sc%.json}.rust.json" ] && echo "${sc%.json}.rust.json" || echo "$sc")" --secs "$se" "$@" & local pr=$!
  wait $pf; ef=$?; wait $pr; er=$?
  local f lf lr cut
  # (and Hisagi's §30 scenes' per-tick `duel trace t N` lines, M4a Task 10: log-msg lines made in the step, in order with the combat lines)
  for f in frozen rust; do grep -E '^\[ *[0-9]+\] |^duel hash t=|^duel trace t ' "$tmp/$n-$f.log" > "$tmp/$n-$f.lines"; done
  # the last tick both reached: a combat line's [tick], a hash line's t=, a trace line's t
  last() { sed -nE 's/^\[ *([0-9]+)\].*/\1/p; s/^duel hash t=([0-9]+).*/\1/p; s/^duel trace t ([0-9]+).*/\1/p' "$tmp/$1.lines" | tail -1; }
  lf=$(last "$n-frozen"); lr=$(last "$n-rust"); cut=$(( ${lf:-0} < ${lr:-0} ? ${lf:-0} : ${lr:-0} ))
  # (only the last match's lines are cut: a script that plays several matches restarts the tick at each, so an earlier match's lines
  # are whole on both pages; the last match begins after the last line whose tick is lower than the line before's)
  for f in frozen rust; do
    awk -v c="$cut" 'function tick(l) { if (l ~ /^duel hash t=/) sub(/^duel hash t=/, "", l); else if (l ~ /^duel trace t /) sub(/^duel trace t /, "", l); else sub(/^\[ */, "", l); split(l, a, /[^0-9]/); return a[1] + 0 }
      NR == FNR { t = tick($0); if (FNR > 1 && t < p) seg = FNR; p = t; next }
      { if (FNR < seg || tick($0) < c) print }' "$tmp/$n-$f.lines" "$tmp/$n-$f.lines" > "$tmp/$n-$f.cut"
  done
  nc=$(grep -c '^\[' "$tmp/$n-frozen.cut"); nh=$(grep -c '^duel hash' "$tmp/$n-frozen.cut"); np=$(grep -cE '^\[ *[0-9]+\] P1 (move|step|hoho|roll)' "$tmp/$n-frozen.cut")
  nt=$(grep -c '^duel trace' "$tmp/$n-frozen.cut")
  echo "  frozen: $(wc -l < "$tmp/$n-frozen.lines") lines to tick $lf; rust: $(wc -l < "$tmp/$n-rust.lines") lines to tick $lr; compared below tick $cut: $nc combat ($np P1 moves, steps, Hoho and rolls), $nh hash, $nt trace"
  # (the probe lines, `duel probe ...`: a command's, made on its frame, whole; M4a Task 10)
  # (rows 17-18 add PRACTICE's lines: MSGRE)
  for f in frozen rust; do grep -E "${MSGRE:-^duel (->|match seed|probe) }" "$tmp/$n-$f.log" > "$tmp/$n-$f.msgs"; done
  nm=$(wc -l < "$tmp/$n-frozen.msgs"); nq=$(grep -c '^duel probe' "$tmp/$n-frozen.msgs")
  echo "  LOG-MSG lines: frozen $nm ($nq probe), rust $(wc -l < "$tmp/$n-rust.msgs")"
  { diff "$tmp/$n-frozen.cut" "$tmp/$n-rust.cut"; diff "$tmp/$n-frozen.msgs" "$tmp/$n-rust.msgs"; } > "$tmp/$n-diff.txt"; d=$?
  [ -s "$tmp/$n-diff.txt" ] && d=1 && head -6 "$tmp/$n-diff.txt" | sed 's/^/  /'
  # a run that timed out fails the row (run.mjs exits 1 on its TIMEOUT), whatever its lines
  [ $ef = 0 ] && [ $er = 0 ] && clean "$n-rust" && ! grep -q 'game-frame:' "$tmp/$n-rust.log"
}

if want 1; then
# 1. the logs
printf '[{"at":1.0,"eval":"Module._debug_cmd(2005)"}]' > "$tmp/fight.json"
pair fight "$tmp/fight.json" "$secs"
[ $? = 0 ] && [ $d = 0 ] && [ "$nc" -ge 300 ] && [ "$nh" -ge 4 ]
row "2005 for $secs s: combat log and hash lines equal to the frozen page's" $?
fi

if want 2; then
# 2. a Yamamoto pick from the URL plays: started, not stopped, not refused, drawn
printf '[{"at":8.0,"eval":"Module._frames_done()"},{"at":10.0,"eval":"Module._frames_done()"}]' > "$tmp/yama.json"
RUN_QUERY='?p2=yamamoto' run yamamoto "$rust" --script "$tmp/yama.json" --secs 10.5 --shot "$tmp/yamamoto.png"; e=$?
d8=$(grep '^\[eval\]' "$tmp/yamamoto.log" | sed -n 1p | tr -dc 0-9); d10=$(grep '^\[eval\]' "$tmp/yamamoto.log" | sed -n 2p | tr -dc 0-9)
echo "  $(grep '^duel match seed' "$tmp/yamamoto.log" | head -1); $(grep -c 'game-frame:\|not ported yet' "$tmp/yamamoto.log") stop / refusal lines; frames done at 8 s / 10 s: ${d8:-none} / ${d10:-none}"
[ $e = 0 ] && clean yamamoto && grep -qE '^duel match seed [0-9]+ VS-CPU KENPACHI vs YAMAMOTO NORMAL$' "$tmp/yamamoto.log" \
  && ! grep -q 'game-frame:\|not ported yet' "$tmp/yamamoto.log" && [ "${d10:-0}" -gt "${d8:-0}" ]
row "?p2=yamamoto: Kenpachi vs Yamamoto starts and plays, nothing stopped or refused" $?
fi

if want 3; then
# 3. the keyboard end to end (ruling R28): a human Kenpachi (P1, run.mjs's key steps) against a thinking NORMAL Ichigo: 2501 (human
# Kenpachi vs an idle Ichigo, seed 1, cinematics skipped) then 2105 (the CPU's brain on). Four 8 s rounds of W held 3 s with two J, Shift+J
# (the SP), A held 2 s, Space. It proves the keyboard path's parity on the page. (M3a read "no full-sim rollout before tick 2099" from
# the log, which names no job; row 9's native replay counts them: Ichigo's first rollout runs at tick 377, inside this row too. The held
# keys inside rollouts are also proven natively: duel-app tests/game.rs rollout_reads_the_held_keys, vs-cpu-ichigo's live trace,
# DIVERGENCES §1; row 9 plays the same rounds for 60 s, ruling R31.) The same
# lines as row 1, below the last tick both reached, with at least 5 P1 moves, steps or wake-up rolls among them (a roll is a direction
# held as he gets up; Ichigo's strings eat most presses: 7 below the cut in the frozen run).
# (Its 58 steps over 36 s were cut from 182 when every run.mjs step left the Bevy page one more update per frame, M3A_NOTES §11; since
# run.mjs wraps cancelAnimationFrame the page keeps one update per frame and row 9 plays 7 rounds for 60 s in about 5-6 minutes.)
python3 -c '
import json
s = [{"at": 1.0, "eval": "Module._debug_cmd(2501)"}, {"at": 1.2, "eval": "Module._debug_cmd(2105)"}]
k = lambda t, key, d: s.append({"at": round(t, 3), "key": key, "down": d})
def tap(t, key): k(t, key, True); k(t + 0.05, key, False)
for c in range(4):
    b = 2 + 8 * c
    k(b, "KeyW", True); tap(b + 1.0, "KeyJ"); tap(b + 1.6, "KeyJ"); k(b + 3.0, "KeyW", False)
    k(b + 3.2, "ShiftLeft", True); tap(b + 3.3, "KeyJ"); k(b + 3.6, "ShiftLeft", False)
    k(b + 4.0, "KeyA", True); k(b + 6.0, "KeyA", False); tap(b + 6.3, "Space")
print(json.dumps(sorted(s, key=lambda x: x["at"])))' > "$tmp/keys.json"
pair keys "$tmp/keys.json" "$ksecs"
# (thin margins, 7 key-driven lines and 3 hash lines against 5 and 2: the run is deterministic under --fixed-dt, so they only move
# when the script, KEY_SECS or the frozen build changes; then re-count from the frozen log)
[ $? = 0 ] && [ $d = 0 ] && [ "$np" -ge 5 ] && [ "$nh" -ge 2 ]
row "keyboard VS CPU for $ksecs s: combat log and hash lines equal to the frozen page's" $?
fi

if want 4; then
# 4. ruling R32 (the final review's I2): one game frame per browser frame, checked where the frame rate changes the sim. A played
# cinematic's DURING forms run once per drawn frame (DIVERGENCES §1): KEN-Z-KIKON1's victim looks round over cinematic frames 108-122
# and keeps the last drawn frame's yaw after it. At 120 Hz the frozen page draws every cinematic frame; a page on a 60 Hz grid draws two
# of three (whole-ms 16 / 17 ms frames: 0, 1, then 2 steps) and leaves another yaw. Both pages under --fixed-dt 8.333333: 84000 (the
# sealed-form scene) at 1.0588 s puts the match's tick 0 on a frame phase where the yaw differs, 84006 (the 鈴 Kikon, played) at 9.0 s,
# for 22 s; the hash lines at t=600 and 1200 carry the victim's yaw (363 at 120 Hz; the grid's 355). The same lines as row 1 equal.
printf '[{"at":1.0588,"eval":"Module._debug_cmd(84000)"},{"at":9.0,"eval":"Module._debug_cmd(84006)"}]' > "$tmp/r120.json"
DT=8.333333 pair r120 "$tmp/r120.json" 22
[ $? = 0 ] && [ $d = 0 ] && [ "$nh" -ge 1 ] && grep -q '^duel hash t=600 ' "$tmp/r120-frozen.cut"
row "120 Hz: a Kikon's DURING yaw, combat log and hash lines equal to the frozen page's" $?
fi

if want 5; then
# 5. the saved data (see the header)
python3 -c '
import json
s = []
def tap(t, key): s.append({"at": round(t, 2), "key": key, "down": True}); s.append({"at": round(t + 0.05, 2), "key": key, "down": False})
t = 1.0
for key, gap in [("Enter", 0.4)] + [("ArrowDown", 0.25)] * 4 + [("Enter", 0.35),        # TITLE -> MODE -> SETTINGS
        ("ArrowDown", 0.3), ("Enter", 0.3),                                               # HAND: RIGHT -> LEFT
        ("ArrowDown", 0.25), ("ArrowDown", 0.3), ("Enter", 0.3),                          # CAMERA: BEHIND -> SIDE
        ("ArrowDown", 0.25), ("ArrowDown", 0.25), ("ArrowDown", 0.3), ("Enter", 0.4),     # VOLUME: 5 -> 0
        ("Escape", 0.3), ("ArrowDown", 0.3), ("Enter", 0.3)] + [("ArrowDown", 0.25)] * 4 + [   # MODE -> CONTROLS, the ATTACK row
        ("Enter", 0.3), ("KeyK", 0.4), ("Escape", 0.4)]:                                  # capture, K, back to MODE
    tap(t, key); t += gap
s.append({"at": round(t + 0.2, 2), "eval": "JSON.stringify(Object.keys(localStorage).filter(k => k.startsWith(\"soulduel.\")).sort().map(k => [k, localStorage.getItem(k)]))"})
print(json.dumps(s))' > "$tmp/save.json"
run save-frozen "$frozen" --script "$tmp/save.json" --secs 10 & pf=$!
RUN_QUERY='?stills' run save-rust "$rust" --script "$tmp/save.json" --secs 10 & pr=$!   # (?stills: run.mjs's frames, as the frozen page's)
wait $pf; ef=$?; wait $pr; er=$?
for f in frozen rust; do grep '^\[eval\]' "$tmp/save-$f.log" | tail -1 > "$tmp/save-$f.store"; done
echo "  frozen storage: $(grep -o "soulduel\.[a-z.0-9]*" "$tmp/save-frozen.store" | wc -l) soulduel.* items"
python3 -c '
import json, sys
st = dict(json.loads(json.loads(open(sys.argv[1]).read().split(" ", 1)[1])))
want = {"soulduel.handlr": "1", "soulduel.camera": "2", "soulduel.volume": "1", "soulduel.bind.4": "11"}   # (K: *bind-keys* place 10, code 11)
assert all(st.get(k) == v for k, v in want.items()) and sum(k.startswith("soulduel.bind.") for k in st) == 32, st
json.dump(st, open(sys.argv[2], "w"))' "$tmp/save-frozen.store" "$tmp/storage.json"; es=$?
# the Rust page from the frozen storage: VS CPU from the menus, the intro skipped; J taps, a mark, K taps, a mark; Esc, CAMERA, Enter
python3 -c '
import json
s = []
def tap(t, key): s.append({"at": round(t, 2), "key": key, "down": True}); s.append({"at": round(t + 0.05, 2), "key": key, "down": False})
s.append({"at": 0.9, "eval": "Module._debug_cmd(2107)"})   # (the combat log on, as the draw key'"'"'s controls scene: no state it changes)
for t in [1.0, 1.4, 1.8, 2.2, 2.6, 3.8]: tap(t, "Enter")
for t in [7.0, 7.4, 7.8, 8.2, 8.6]: tap(t, "KeyJ")
s.append({"at": 9.2, "eval": "\"J done\""})
for t in [9.6, 10.0, 10.4, 10.8, 11.2]: tap(t, "KeyK")
s.append({"at": 11.8, "eval": "\"K done\""})
tap(12.0, "Escape")
for t in [12.4, 12.7, 13.0, 13.3]: tap(t, "ArrowDown")
tap(13.7, "Enter")
print(json.dumps(sorted(s, key=lambda x: x["at"])))' > "$tmp/saved.json"
RUN_STORAGE="$tmp/storage.json" RUN_QUERY='?stills&log' run saved-rust "$rust" --script "$tmp/saved.json" --secs 14.5; e3=$?
moves() { sed -n "/$1/,/$2/p" "$tmp/saved-rust.log" | grep -cE '^\[ *[0-9]+\] P1 move'; }
nj=$(moves '^duel -> BATTLE' '^\[eval\] "J done"'); nk=$(moves '^\[eval\] "J done"' '^\[eval\] "K done"')
echo "  rust storage equal: $(cmp -s "$tmp/save-frozen.store" "$tmp/save-rust.store" && echo yes || echo NO); from the frozen storage: $(grep '^duel page:' "$tmp/saved-rust.log"); P1 moves by J $nj, by K $nk; $(grep '^duel camera' "$tmp/saved-rust.log")"
[ $ef = 0 ] && [ $er = 0 ] && [ $es = 0 ] && [ $e3 = 0 ] && clean save-rust && clean saved-rust && cmp -s "$tmp/save-frozen.store" "$tmp/save-rust.store" \
  && grep -qx 'duel page: coarse NIL hand LEFT settings (0 0 2 2 1 0 0 0 0 0 0 0)' "$tmp/saved-rust.log" && [ "$nj" = 0 ] && [ "${nk:-0}" -ge 1 ] \
  && grep -qx 'duel camera CAMERA  BEHIND' "$tmp/saved-rust.log"
row "saved data: the same soulduel.* storage as the frozen page's, and the Rust page plays the frozen page's saved camera and binding" $?
fi

# 6-8. the shell's own scripts (M3b-R2): tests/scripts/duel-flow.json (the menus by keyboard), duel-mobile.json and duel-touch.json
# (--mobile at 390x844, DPR 1: touch emulation, (pointer: coarse), ONE-HAND), on both pages; their shots dropped (no file written). Since
# M4a Task 10 their picks of Hisagi are played as written (M3b moved them to Kenpachi while ruling M3b-R1 refused him): flow's KeyD at
# 10.6 s on SELECT (P1: Ichigo -> Hisagi), the touch scripts' SELECT taps at 195,600 (Hisagi's card on the Lisp menus) and duel-mobile's
# MODE tap at 195,451 (it lands on SELECT's Hisagi card too). Flow still gets a 2106 at 1.0 s (nothing on the Rust page: DIVERGENCES §2;
# the frozen page prints its combat log after any debug command), duel-touch its 2505 / 2105 (below).
shell_script() {   # NAME: writes $tmp/NAME.json
  python3 - "$root/tests/scripts" "$tmp" "$1" <<'PY'
import json, sys
src, tmp, name = sys.argv[1:]
def load(n): return [s for s in json.load(open(f"{src}/{n}")) if "shot" not in s]
# (SELECT is a paper scroll since DEVLOG §958: a tap on an old card confirms there, so the touch rows leave SELECT alone on both pages and
# start their fight by 2505; the taps in the fight are played as written)
def no_select(st, a, b): return [s for s in st if not ("touch" in s and a <= s["at"] < b)]
if name == "flow":
    st = load("duel-flow.json") + [{"at": 1.0, "eval": "Module._debug_cmd(2106)"}]
    # (Lille stands between Ichigo and Hisagi on the Rust page's SELECT since DEVLOG §967: one more KeyD there reaches the same pick)
    more = st + [{"at": 10.8, "key": "KeyD", "down": True}, {"at": 10.86, "key": "KeyD", "down": False}]
    json.dump(sorted(more, key=lambda s: s["at"]), open(f"{tmp}/flow.rust.json", "w"))
elif name == "mobile":
    st = no_select(load("duel-mobile.json"), 9.9, 14.0) + [{"at": 13.0, "eval": "Module._debug_cmd(2505)"}]
else:
    # (duel-touch's taps leave SELECT up with Hisagi picked on both pages, no match starts: its fight is the touch scenes' 2505 (VS CPU
    # one-handed, Ichigo vs Kenpachi) at 11.9 s and 2105 at 11.92 s, as touch-fight-h keys it; not a pick of his moved)
    st = no_select(load("duel-touch.json"), 8.5, 11.9) + [{"at": 11.9, "eval": "Module._debug_cmd(2505)"}, {"at": 11.92, "eval": "Module._debug_cmd(2105)"}]
json.dump(sorted(st, key=lambda s: s["at"]), open(f"{tmp}/{name}.json", "w"))
PY
}
if want 6; then
shell_script flow
pair flow "$tmp/flow.json" 30
[ $? = 0 ] && [ $d = 0 ] && [ "$nm" -ge 14 ] && [ "$nc" -ge 10 ] && grep -qx 'duel match seed [0-9]* VS-CPU HISAGI vs KENPACHI HARD' "$tmp/flow-frozen.msgs"
row "duel-flow (the menus by keyboard): LOG-MSG lines, combat log and hash lines equal to the frozen page's" $?
fi
if want 7; then
shell_script mobile
SIZE=390x844 pair mobile "$tmp/mobile.json" 48 --mobile --dpr 1
[ $? = 0 ] && [ $d = 0 ] && [ "$nm" -ge 15 ] && [ "$nc" -ge 20 ]
row "duel-mobile (touch, ONE-HAND): LOG-MSG lines, combat log and hash lines equal to the frozen page's" $?
fi
if want 8; then
shell_script touch
SIZE=390x844 pair touch "$tmp/touch.json" 40 --mobile --dpr 1
[ $? = 0 ] && [ $d = 0 ] && [ "$nm" -ge 6 ] && [ "$np" -ge 12 ] && [ "$nh" -ge 3 ]
row "duel-touch (the thumb deck's gestures): LOG-MSG lines, combat log and hash lines equal to the frozen page's" $?
fi

# 9. ruling R31's page-side check: row 3's play run past the CPU's first full-sim rollouts. Row 3's 8 s rounds, 7 of them, for 60 s
# (run.mjs's cancelAnimationFrame wrap keeps the Bevy page at one update per frame: about 5-6 minutes of wall time). The NORMAL
# Ichigo's MCTS jobs and their rollouts (in which the stand-in brain reads the human's held keys: DIVERGENCES §1) fall below the cut:
# duel-app tests/game.rs `row_9_runs_rollouts` replays this script natively through `Game` and counts them.
if want 9; then
python3 -c '
import json
s = [{"at": 1.0, "eval": "Module._debug_cmd(2501)"}, {"at": 1.2, "eval": "Module._debug_cmd(2105)"}]
k = lambda t, key, d: s.append({"at": round(t, 3), "key": key, "down": d})
def tap(t, key): k(t, key, True); k(t + 0.05, key, False)
for c in range(7):
    b = 2 + 8 * c
    k(b, "KeyW", True); tap(b + 1.0, "KeyJ"); tap(b + 1.6, "KeyJ"); k(b + 3.0, "KeyW", False)
    k(b + 3.2, "ShiftLeft", True); tap(b + 3.3, "KeyJ"); k(b + 3.6, "ShiftLeft", False)
    k(b + 4.0, "KeyA", True); k(b + 6.0, "KeyA", False); tap(b + 6.3, "Space")
print(json.dumps(sorted(s, key=lambda x: x["at"])))' > "$tmp/roll.json"
pair roll "$tmp/roll.json" 60
[ $? = 0 ] && [ $d = 0 ] && [ "$np" -ge 12 ] && [ "$nh" -ge 5 ] && [ "$nc" -ge 370 ]
row "keyboard VS CPU for 60 s, past the CPU's rollouts: combat log and hash lines equal to the frozen page's" $?
fi

# 10-13. Hisagi's own scripts, unmodified (M4a Task 10, M4A_NOTES §10): the same lines as row 1 (with §30's `duel trace` lines in the
# tick stream) and the LOG-MSG lines (with the probe lines) equal. Each row's minimum counts are the frozen run's (deterministic under
# --fixed-dt: they move only with the script or the frozen build).
hscript() { python3 -c 'import json, sys; json.dump([s for s in json.load(open(sys.argv[1])) if "shot" not in s], open(sys.argv[2], "w"))' "$root/tests/scripts/$1.json" "$tmp/$1.json"; }
if want 10; then
# 10. duel-hisagi-bankai (507 steps): his forms by keyboard (83011-83031's scenes, 2510-2512), the bind (83012-83016), 83900's probe lines
hscript duel-hisagi-bankai
pair bankai "$tmp/duel-hisagi-bankai.json" 77
[ $? = 0 ] && [ $d = 0 ] && [ "$nq" -ge 118 ] && [ "$nc" -ge 310 ]
row "duel-hisagi-bankai: his forms by keyboard, the bind, the probe lines equal to the frozen page's" $?
fi
if want 11; then
# 11. duel-hisagi-kin (KIN's probe lines, 83040-83047) and duel-hisagi-ns2 (§30's per-tick trace lines, 83048-83070)
hscript duel-hisagi-kin; hscript duel-hisagi-ns2
pair kin "$tmp/duel-hisagi-kin.json" 32.5
[ $? = 0 ] && [ $d = 0 ] && [ "$nq" -ge 78 ] && [ "$nc" -ge 99 ]; e1=$?
pair ns2 "$tmp/duel-hisagi-ns2.json" 33.5
[ $? = 0 ] && [ $d = 0 ] && [ "$nt" -ge 1332 ]; e2=$?
[ $e1 = 0 ] && [ $e2 = 0 ]
row "duel-hisagi-kin and duel-hisagi-ns2: KIN's probe lines and the per-tick trace lines equal to the frozen page's" $?
fi
if want 12; then
# 12. Review Focus 4, the human seat as Hisagi: debug 83048 (a human Hisagi in the ranged mode) then 2105 (the NORMAL Ichigo's brain on),
# row 9's key rounds for 60 s: a human Hisagi's play, his held keys and the CPU's answers, equal on both pages. The NORMAL Ichigo runs no
# rollout here (measured at zero: duel-app tests/game.rs row_12_human_hisagi_runs_no_rollout, M4A_NOTES §10.4), so the stand-in brain in
# his seat is not checked by this row; Task 12 checks whether the frozen build ever runs one against a human Hisagi
python3 -c '
import json
s = [{"at": 1.0, "eval": "Module._debug_cmd(83048)"}, {"at": 1.2, "eval": "Module._debug_cmd(2105)"}]
k = lambda t, key, d: s.append({"at": round(t, 3), "key": key, "down": d})
def tap(t, key): k(t, key, True); k(t + 0.05, key, False)
for c in range(7):
    b = 2 + 8 * c
    k(b, "KeyW", True); tap(b + 1.0, "KeyJ"); tap(b + 1.6, "KeyJ"); k(b + 3.0, "KeyW", False)
    k(b + 3.2, "ShiftLeft", True); tap(b + 3.3, "KeyJ"); k(b + 3.6, "ShiftLeft", False)
    k(b + 4.0, "KeyA", True); k(b + 6.0, "KeyA", False); tap(b + 6.3, "Space")
print(json.dumps(sorted(s, key=lambda x: x["at"])))' > "$tmp/hroll.json"
pair hroll "$tmp/hroll.json" 60
[ $? = 0 ] && [ $d = 0 ] && [ "$np" -ge 20 ] && [ "$nc" -ge 399 ]
row "a human Hisagi (83048) against a thinking NORMAL Ichigo for 60 s: combat log, hash and trace lines equal to the frozen page's" $?
fi
if want 13; then
# 13. duel-switch-routes (the switch routes 83645 / 83660 / 83725, 83900's probes, 2107) and duel-shikai-dswitch (83809 / 83810, 2107)
hscript duel-switch-routes; hscript duel-shikai-dswitch
pair sroutes "$tmp/duel-switch-routes.json" 53
[ $? = 0 ] && [ $d = 0 ] && [ "$nq" -ge 198 ] && [ "$nc" -ge 185 ]; e1=$?
pair dswitch "$tmp/duel-shikai-dswitch.json" 17
[ $? = 0 ] && [ $d = 0 ] && [ "$nh" -ge 2 ]; e2=$?
[ $e1 = 0 ] && [ $e2 = 0 ]
row "duel-switch-routes and duel-shikai-dswitch: combat log, hash and probe lines equal to the frozen page's" $?
fi

# 14-16. Yamamoto's own scripts, unmodified (M4b Task 8, M4B_NOTES §8): the same lines as rows 10-13 equal. Each row's minimum counts
# are the frozen run's (deterministic under --fixed-dt).
if want 14; then
# 14. duel-yama-core (his Shikai's NS1-NS3, J1-J3 > AS3, NS3a > SA and its held Kikon) and duel-yama-blaze (heat from a hit and a
# Kikon, 87500 / 87540 / 87600's heat, GOKUEN's entry, its Reishi drain at 87710, a free NS1a)
hscript duel-yama-core; hscript duel-yama-blaze
pair ycore "$tmp/duel-yama-core.json" 36.5
[ $? = 0 ] && [ $d = 0 ] && [ "$nc" -ge 95 ] && [ "$nh" -ge 2 ] && [ "$nq" -ge 12 ]; e1=$?
pair yblaze "$tmp/duel-yama-blaze.json" 22.5
[ $? = 0 ] && [ $d = 0 ] && [ "$nc" -ge 18 ] && [ "$nh" -ge 1 ] && [ "$nq" -ge 11 ]; e2=$?
[ $e1 = 0 ] && [ $e2 = 0 ]
row "duel-yama-core and duel-yama-blaze: his Shikai, heat and 爆炎 equal to the frozen page's" $?
fi
if want 15; then
# 15. duel-yama-bankai (the awakening from the Shikai, the Bankai's NS and AS3, the marks by the pointer, J1-J4 > AS4 held: the Kikon) and
# duel-yama-k4-kikon (the three Bankai AS Kikons held, each cinematic played; 2101, then the K.O. from 2 Konpaku)
hscript duel-yama-bankai; hscript duel-yama-k4-kikon
pair ybankai "$tmp/duel-yama-bankai.json" 28
[ $? = 0 ] && [ $d = 0 ] && [ "$nc" -ge 72 ] && [ "$nh" -ge 1 ] && [ "$nq" -ge 20 ]; e1=$?
pair yk4 "$tmp/duel-yama-k4-kikon.json" 57.5
[ $? = 0 ] && [ $d = 0 ] && [ "$nc" -ge 88 ] && [ "$nh" -ge 6 ] && [ "$nq" -ge 32 ]; e2=$?
[ $e1 = 0 ] && [ $e2 = 0 ]
row "duel-yama-bankai and duel-yama-k4-kikon: the Bankai and its Kikon cinematics played, equal to the frozen page's" $?
fi
if want 16; then
# 16. duel-yama-s5-kikon (the Shikai's three Kikon cinematics held and played, 爆炎's, the soul break at 87801) and duel-yama-sp30 (NS2's
# hit and whiff, the ring, the Bankai's south NS: the bind, the topples, the shatter; 87448 / 87449's consing lines)
hscript duel-yama-s5-kikon; hscript duel-yama-sp30
pair ys5 "$tmp/duel-yama-s5-kikon.json" 81.5
[ $? = 0 ] && [ $d = 0 ] && [ "$nc" -ge 134 ] && [ "$nh" -ge 10 ] && [ "$nq" -ge 38 ]; e1=$?
pair ysp30 "$tmp/duel-yama-sp30.json" 37.5
[ $? = 0 ] && [ $d = 0 ] && [ "$nc" -ge 82 ] && [ "$nh" -ge 2 ] && [ "$nq" -ge 28 ]; e2=$?
[ $e1 = 0 ] && [ $e2 = 0 ]
row "duel-yama-s5-kikon and duel-yama-sp30: the Shikai's Kikon cinematics and SP on the gauge, equal to the frozen page's" $?
fi

# 17-18. PRACTICE on the page (see the header); the minimum counts are the frozen run's (the key's logs: build/oracle/pages; the hash counts below the cut: the last tick's line falls at it)
prx='^duel (->|match seed|probe|practice|setting|camera) '
if want 17; then
hscript duel-practice
MSGRE=$prx pair practice "$tmp/duel-practice.json" 62
[ $? = 0 ] && [ $d = 0 ] && [ "$nm" -ge 38 ] && [ "$nc" -ge 43 ] && [ "$nh" -ge 6 ] && [ "$(grep -c '^duel practice' "$tmp/practice-frozen.msgs")" -ge 24 ]
row "duel-practice: MODE's PRACTICE, the pause's rows by keyboard, RESET POSITION, equal to the frozen page's" $?
fi
if want 18; then
# (`nh -ge 1` is the frozen run's own count below the cut, its floor and ceiling at once; the cut files' diff, `d = 0`, still fails any hash
# line the Rust page misses or adds)
hscript duel-practice-fs-phone
MSGRE=$prx SIZE=390x844 pair pfsphone "$tmp/duel-practice-fs-phone.json" 55.1 --mobile --dpr 1
[ $? = 0 ] && [ $d = 0 ] && [ "$nm" -ge 21 ] && [ "$nc" -ge 52 ] && [ "$nh" -ge 1 ] && [ "$(grep -c '^duel practice' "$tmp/pfsphone-frozen.msgs")" -ge 14 ]
row "duel-practice-fs-phone: the handheld PRACTICE's FLASH STEP row, equal to the frozen page's" $?
fi

[ $fails = 0 ] && echo "page-log-check: all rows pass ($tmp)" || echo "page-log-check: $fails row(s) failed ($tmp)"
exit $((fails > 0))
