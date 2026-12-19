#!/usr/bin/env bash
# Bevy port M0 Task 3 (+ M3a Task 9: a drawn fight): the duel-app page's contract (docs/bevy/BEVY_PORT.md §3 "Browser") under
# tools/run.mjs.
#   tools/port/build-web.sh duel-app dist/rs-release [release|web-dev]; tools/port/page-smoke.sh [DIST]   (DIST: dist/rs-release, what deploy-pages.sh publishes)
#   ROWS="6 8" tools/port/page-smoke.sh DIST: only those rows (row 1, the wall clock, fails at a load average above about 27: rerun it
#   alone before calling it a failure). Rows 6-9 (M3b Task 9b): the wasm magic, the ready watchdog, unfocused pacing, ?stills' early
#   commands. Row 14 (M4a Task 10): a canvas scrolled out of view is no focus loss (M4a-R11); row 15: a page hidden and shown again
#   pauses; row 16 (M5 Task 7): five pads, the fifth dropped, no frame of lag; row 17 (M5 Task 10): taps outside the viewport keep the keyboard; row 18: a real window loss still pauses
# run.mjs exits 0 on a lost device, a Bevy rendering error and the page's own `engine fatal:` (docs/bevy/M0_NOTES.md §1), so
# every row but ?nogpu and the hook's also fails on any of them in its log. Exit 0 = every row passed; logs and stills stay in the tmp dir.
set -uo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd); dist=$(realpath -m "${1:-$root/dist/rs-release}")
mkdir -p /tmp/claude-1000; tmp=$(mktemp -d /tmp/claude-1000/page-smoke.XXXXXX); fails=0
row() { if [ "$2" = 0 ]; then echo "PASS $1"; else echo "FAIL $1 (logs: $tmp)"; fails=$((fails + 1)); fi; }
# the startup heap's gate (run.mjs --max-heap, its default since M6; 110 before, the frozen page's): 116.6 MB (M4b-R2: 112.6 + 4, Yamamoto's meshes,
# M4B_NOTES §5.5; 113.3 before: M4a-R2, 109.3 + 4, Hisagi's 85 meshes, M4A_NOTES §6.4); never above 128.0
heap=128   # (2026-12-20, the user: 「可以超過上限」, DEVLOG §929; was 116.6)
run() { local n=$1; shift; timeout 600 node "$root/tools/run.mjs" "$dist" --max-heap "$heap" "$@" > "$tmp/$n.log" 2>&1; }   # bounded wait
clean() { ! grep -qE 'DeviceLost|Caught rendering error|engine fatal:' "$tmp/$1.log"; }

# ROWS="6 8": only those rows (a rerun under load); all by default
want() { [ -z "${ROWS:-}" ] || [[ " $ROWS " == *" $1 "* ]]; }

if want 1; then
# 1. wall clock, 8 s: exit 0, one startup: line, at least 2 perf: lines
run wall --secs 8; e=$?
[ $e = 0 ] && clean wall && [ "$(grep -c '^startup:' "$tmp/wall.log")" = 1 ] && [ "$(grep -c '^perf:' "$tmp/wall.log")" -ge 2 ]
row "wall 8 s: exit 0, one startup:, >= 2 perf:" $?
fi

if want 2; then
# 2. Module._debug_cmd(2005) at virtual 1.0 s starts the CPU fight (DEBUG-COMMAND logs `debug cmd 2005`, nothing stops it); by virtual
# 16.9 s at least 900 frames were drawn, submitted and finished on the GPU (Module._frames_done(): M0's device-loss check, which
# died at ~700-900 frames, M0_NOTES §1). M3b Task 8 fix round 1: at virtual 0.5 s `navigator.getGamepads` is made to throw (a
# SecurityError, as under a denied `gamepad` Permissions Policy: an Artifact in a cross-origin iframe); the page reads no pad from then
# on, as emscripten's emscripten_sample_gamepad_data does, and its frames go on (no exception, the 900 frames, the game's frame counter
# Module._raf_frames up by at least 800 between 2 s and 16.85 s: a throw before index.html's raf_tick would stop it, the game frozen)
cat > "$tmp/debug.json" <<'JSON'
[{"at":0.5,"eval":"navigator.getGamepads = () => { throw new DOMException('gamepad denied', 'SecurityError'); }, 'stubbed'"},{"at":1.0,"eval":"Module._debug_cmd(2005)"},{"at":2.0,"eval":"Module._raf_frames()"},{"at":16.85,"eval":"Module._raf_frames()"},{"at":16.9,"eval":"Module._frames_done()"}]
JSON
run debug --size 640x360 --fixed-dt 16.666667 --timeout 1200 --script "$tmp/debug.json" --secs 17; e=$?
done_n=$(grep '^\[eval\]' "$tmp/debug.log" | tail -1 | tr -dc 0-9)
r2=$(grep '^\[eval\]' "$tmp/debug.log" | sed -n 3p | tr -dc 0-9); r17=$(grep '^\[eval\]' "$tmp/debug.log" | sed -n 4p | tr -dc 0-9)   # (the game's frame counter)
echo "  frames done at virtual 16.9 s: ${done_n:-none}; browser frames counted at 2 s / 16.85 s: ${r2:-none} / ${r17:-none}; $(grep '^perf:' "$tmp/debug.log" | tail -1)"
[ $e = 0 ] && clean debug && grep -qx '\[eval\] "stubbed"' "$tmp/debug.log" && grep -qx 'debug cmd 2005' "$tmp/debug.log" && ! grep -q 'game-frame:' "$tmp/debug.log" && [ "${done_n:-0}" -ge 900 ] && [ "${r17:-0}" -ge $(( ${r2:-0} + 800 )) ]
row "fixed-dt 2005 with getGamepads throwing: debug cmd 2005, >= 900 frames done" $?
fi

if want 3; then
# 3. two fixed-dt stills of the drawn fight at virtual 6 s are byte-identical (the settle waits on Bevy's frames: index.html). With
# `?stills`, the harness's boot: since ruling R32 the default page's first frame is the renderer's first ready one, whose virtual frame
# moves by a frame or so between runs under a loaded SwiftShader (the pipelines compile on the wall clock), so its frames before 2005
# (and the fx clock they carry) are not fixed; `?stills` runs the title frames since the clock started (game.rs `Game::refresh`)
printf '[{"at":1.0,"eval":"Module._debug_cmd(2005)"}]' > "$tmp/fight.json"
RUN_QUERY='?stills' run shot-a --size 640x360 --fixed-dt 16.666667 --timeout 600 --script "$tmp/fight.json" --secs 6 --shot "$tmp/a.png"; ea=$?
RUN_QUERY='?stills' run shot-b --size 640x360 --fixed-dt 16.666667 --timeout 600 --script "$tmp/fight.json" --secs 6 --shot "$tmp/b.png"; eb=$?
[ $ea = 0 ] && [ $eb = 0 ] && clean shot-a && clean shot-b && grep -q '^startup:' "$tmp/shot-a.log" && grep -q '^startup:' "$tmp/shot-b.log" && cmp "$tmp/a.png" "$tmp/b.png"
row "fixed-dt fight stills a.png == b.png" $?
fi

if want 4; then
# 4. no WebGPU (?nogpu): the page's fatal path prints `engine fatal:`
RUN_QUERY='?nogpu' run nogpu --secs 4
grep -q 'engine fatal:' "$tmp/nogpu.log"
row "?nogpu: engine fatal:" $?
fi

if want 5; then
# 5. review I4: the page's console hook shows the overlay (not a black or frozen canvas) on each line that means rendering stopped. The
# lines are logged from a script step through the page's own console (no test code in the page): each eval hides the overlay, logs the
# line and reads the overlay's display back
probe() { printf '{"at":%s,"eval":"(document.getElementById(\\"fatal\\").style.display = \\"none\\", console.%s(\\"%s\\"), document.getElementById(\\"fatal\\").style.display)"}' "$1" "$2" "$3"; }
{ printf '['; probe 3.0 error 'Caught rendering error: Validation Error (probe)'; printf ,
  probe 3.1 error 'Quitting the application due to Validation RenderError (probe)'; printf ,
  probe 3.2 log 'render: pipeline 3 failed: probe'; printf ,
  probe 3.3 error 'Caught DeviceLost error: Unknown probe'; printf ']'; } > "$tmp/hook.json"
run hook --size 640x360 --script "$tmp/hook.json" --secs 3.5
[ "$(grep -c '^\[eval\] "block"' "$tmp/hook.log")" = 4 ]
row "the overlay shows on a rendering error, Bevy's quit, a failed pipeline and a lost device" $?
fi

if want 6; then
# 6. M3A_NOTES §11 carry (the final review's #7): a host that answers the missing index.gzip.wasm with 200 and a page (not gzip, not
# wasm: no `00 61 73 6d` magic) gets index.wasm loaded instead, not that body handed to init. A copy of the dist whose index.gzip.wasm
# is an HTML page: the page starts (one startup:, no engine fatal:)
mkdir -p "$tmp/nogz"; for f in "$dist"/*; do ln -s "$f" "$tmp/nogz/"; done
rm "$tmp/nogz/index.gzip.wasm"; echo '<!doctype html><title>404</title><p>not here' > "$tmp/nogz/index.gzip.wasm"
timeout 600 node "$root/tools/run.mjs" "$tmp/nogz" --max-heap "$heap" --secs 10 > "$tmp/nogz.log" 2>&1; e=$?
[ $e = 0 ] && clean nogz && [ "$(grep -c '^startup:' "$tmp/nogz.log")" = 1 ]
row "index.gzip.wasm answered by a page: index.wasm loads, the page starts" $?
fi

if want 7; then
# 7. the ready watchdog counts only seconds in which the browser drew a frame (M3A_NOTES §11's re-review minor): wall clock, the page's
# requestAnimationFrame stubbed at 0.3 s (before the wasm is up: no frame ever runs, as in a hidden tab or a throttled iframe), so the
# renderer is never ready and raf_frames never moves (no startup: line); at 38 s (30 s past the wasm's start) no overlay is shown. Rows
# 10 and 11 drive its firing and its keeping an earlier overlay
cat > "$tmp/watch.json" <<'JSON'
[{"at":0.3,"eval":"window.requestAnimationFrame = () => 0, 'stubbed'"},{"at":38.0,"eval":"document.getElementById('fatal').style.display"}]
JSON
run watch --size 640x360 --script "$tmp/watch.json" --secs 38.5; e=$?
echo "  overlay at 38 s: $(grep '^\[eval\]' "$tmp/watch.log" | tail -1)"
[ $e = 0 ] && grep -qx '\[eval\] "stubbed"' "$tmp/watch.log" && ! grep -q 'engine fatal:' "$tmp/watch.log" && [ "$(grep '^\[eval\]' "$tmp/watch.log" | tail -1)" = '[eval] ""' ] \
  && ! grep -q '^startup:' "$tmp/watch.log"   # (the renderer never started: else the stub came too late and the row tests nothing)
row "the ready watchdog: no overlay while no browser frame runs" $?
fi

if want 8; then
# 8. unfocused pacing (M3A_NOTES §11's re-review minor): a 120 Hz screen (--fixed-dt 8.333333) keeps a Bevy update, so a rendered
# frame, per refresh after the canvas loses focus (winit's blur; WinitSettings' unfocused_mode Continuous, not game()'s 1/60 s timer):
# between virtual 3 s and 6 s the frames finished on the GPU grow by at least 90 % of the browser frames counted. The window's loss is
# stubbed first (`document.hasFocus` false: run.mjs's focus emulation keeps it true, and index.html swallows a canvas blur while the
# document holds the focus, M5 Task 10 fix round 1), so the blur reaches winit
cat > "$tmp/blur.json" <<'JSON'
[{"at":1.0,"eval":"Module._debug_cmd(2005)"},{"at":2.0,"eval":"(document.hasFocus = () => false, document.getElementById('bevy').dispatchEvent(new FocusEvent('blur')), 'blurred')"},{"at":3.0,"eval":"[Module._raf_frames(), Module._frames_done()].join(' ')"},{"at":6.0,"eval":"[Module._raf_frames(), Module._frames_done()].join(' ')"}]
JSON
run blur --size 640x360 --fixed-dt 8.333333 --timeout 1200 --script "$tmp/blur.json" --secs 6.2; e=$?
read -r r3 d3 <<< "$(grep '^\[eval\]' "$tmp/blur.log" | sed -n 3p | tr -dc '0-9 ')"; read -r r6 d6 <<< "$(grep '^\[eval\]' "$tmp/blur.log" | sed -n 4p | tr -dc '0-9 ')"
echo "  browser frames 3 s -> 6 s: ${r3:-?} -> ${r6:-?}; frames done: ${d3:-?} -> ${d6:-?}"
[ $e = 0 ] && clean blur && grep -qx '\[eval\] "blurred"' "$tmp/blur.log" && [ $(( (${d6:-0} - ${d3:-0}) * 10 )) -ge $(( (${r6:-0} - ${r3:-0}) * 9 )) ] && [ $(( ${r6:-0} - ${r3:-0} )) -ge 300 ]
row "unfocused at 120 Hz: a frame per refresh" $?
fi

if want 9; then
# 9. `?stills`' early commands apply at their arrival frame (M3A_NOTES §11's re-review minor): 2005 at virtual 0.02 s and 2107 (the
# state hash line) at 0.06 s, both before the renderer is ready (frames done 0 at 0.06 s); the frozen page applies them in browser
# frames 2 and 4, so 2107's line is the match's at tick 1 (the frozen page's line), not at tick 0 (both in the first ready frame)
cat > "$tmp/early.json" <<'JSON'
[{"at":0.02,"eval":"Module._debug_cmd(2005)"},{"at":0.06,"eval":"Module._debug_cmd(2107)"},{"at":0.061,"eval":"Module._frames_done()"}]
JSON
RUN_QUERY='?stills&log' run early --size 640x360 --fixed-dt 16.666667 --timeout 600 --script "$tmp/early.json" --secs 2; e=$?
echo "  frames done at 0.06 s: $(grep '^\[eval\]' "$tmp/early.log" | tail -1); $(grep -m1 '^duel hash' "$tmp/early.log" | cut -c1-40)"
[ $e = 0 ] && clean early && grep -qx '\[eval\] 0' "$tmp/early.log" && grep -m1 '^duel hash' "$tmp/early.log" | grep -q '^duel hash t=1 '
row "?stills: commands before the renderer is ready apply at their arrival frames" $?
fi

if want 10; then
# 10. the watchdog fires after 30 seconds of browser frames with the renderer never ready (M3A_NOTES §11; the review's I2): wall clock,
# at 0.3 s requestAnimationFrame passes only index.html's `tick` (the browser-frame counter moves; winit's callback, wasm-bindgen's
# `real`, never runs, so Bevy never updates and the renderer is never ready); by 38 s the overlay says so
cat > "$tmp/wfire.json" <<'JSON'
[{"at":0.3,"eval":"(() => { const o = window.requestAnimationFrame.bind(window); window.requestAnimationFrame = cb => cb.name === 'tick' ? o(cb) : 0; return 'stubbed'; })()"},{"at":38.0,"eval":"[document.getElementById('fatal').textContent, Module._raf_frames() > 100].join(' | ')"}]
JSON
run wfire --size 640x360 --script "$tmp/wfire.json" --secs 38.5; e=$?
echo "  overlay at 38 s: $(grep '^\[eval\]' "$tmp/wfire.log" | tail -1)"
[ $e = 0 ] && grep -qx '\[eval\] "stubbed"' "$tmp/wfire.log" && ! grep -q '^startup:' "$tmp/wfire.log" \
  && [ "$(grep '^\[eval\]' "$tmp/wfire.log" | tail -1)" = '[eval] "Cannot start: the renderer did not start in 30 s | true"' ]
row "the ready watchdog fires after 30 s of browser frames without the renderer" $?
fi

if want 11; then
# 11. the watchdog keeps an earlier overlay (M3A_NOTES §11; the review's I2): as row 10, and at 1.0 s a rendering error logged through the
# page's console (row 5's probe); at 38 s the overlay still shows the error, not the watchdog's line
cat > "$tmp/wkeep.json" <<'JSON'
[{"at":0.3,"eval":"(() => { const o = window.requestAnimationFrame.bind(window); window.requestAnimationFrame = cb => cb.name === 'tick' ? o(cb) : 0; return 'stubbed'; })()"},{"at":1.0,"eval":"console.error('Caught rendering error: Validation Error (probe)'), 'probed'"},{"at":38.0,"eval":"[document.getElementById('fatal').textContent, Module._raf_frames() > 100].join(' | ')"}]
JSON
run wkeep --size 640x360 --script "$tmp/wkeep.json" --secs 38.5; e=$?
echo "  overlay at 38 s: $(grep '^\[eval\]' "$tmp/wkeep.log" | tail -1)"
[ $e = 0 ] && grep -qx '\[eval\] "probed"' "$tmp/wkeep.log" && ! grep -q '^startup:' "$tmp/wkeep.log" \
  && [ "$(grep '^\[eval\]' "$tmp/wkeep.log" | tail -1)" = '[eval] "Cannot start: Caught rendering error: Validation Error (probe) | true"' ]
row "the ready watchdog keeps an earlier overlay" $?
fi

if want 12; then
# 12. the plain default page (no query; the lead's ruling, Task 9b fix round 1): it boots to the title and its first ready update runs
# one frame (no catch-up of the frames before the renderer was ready: `page: first frame at browser frame N: 1 frame(s)`), then 2005
# at virtual 2.0 s plays (no stop, the GPU finishes frames between 3 s and 6 s)
cat > "$tmp/plain.json" <<'JSON'
[{"at":2.0,"eval":"Module._debug_cmd(2005)"},{"at":3.0,"eval":"Module._frames_done()"},{"at":6.0,"eval":"Module._frames_done()"}]
JSON
run plain --size 640x360 --fixed-dt 16.666667 --timeout 600 --script "$tmp/plain.json" --secs 6.2; e=$?
f3=$(grep '^\[eval\]' "$tmp/plain.log" | sed -n 2p | tr -dc 0-9); f6=$(grep '^\[eval\]' "$tmp/plain.log" | sed -n 3p | tr -dc 0-9)
echo "  $(grep -m1 '^page: first frame' "$tmp/plain.log"); frames done 3 s / 6 s: ${f3:-?} / ${f6:-?}"
[ $e = 0 ] && clean plain && grep -qE '^page: first frame at browser frame [0-9]+: 1 frame\(s\)$' "$tmp/plain.log" && grep -qx 'duel -> TITLE' "$tmp/plain.log" \
  && grep -qx 'debug cmd 2005' "$tmp/plain.log" && ! grep -q 'game-frame:' "$tmp/plain.log" && [ "${f6:-0}" -ge $(( ${f3:-0} + 150 )) ]
row "the default page: the title, one frame at the first ready update, then a fight" $?
fi

if want 13; then
# 13. a stray error leaves the running game alone (the final review's I3): after 2005 starts a fight, a `throw` from an injected
# script's timer, a rejected promise and a `Script error.` ErrorEvent (an in-app browser's script) show no overlay and the frames go on
# (run.mjs exits 1 on the throw and the rejection it reports: both are checked as seen); a failure after the start is worded as a stop
# ("THE GAME STOPPED\n... — reload to try again.", the frozen shell's veil; before the start "Cannot start", rows 10 / 11)
cat > "$tmp/stray.json" <<'JSON'
[{"at":2.0,"eval":"Module._debug_cmd(2005)"},{"at":3.0,"eval":"(setTimeout(() => { throw new Error('stray (probe)'); }, 0), Promise.reject(new Error('rejected (probe)')), dispatchEvent(new ErrorEvent('error', { message: 'Script error.' })), 'injected')"},{"at":3.5,"eval":"Module._frames_done()"},{"at":5.0,"eval":"[document.getElementById('fatal').style.display, Module._frames_done()].join('|')"},{"at":5.1,"eval":"(console.error('Caught rendering error: Validation Error (probe)'), document.getElementById('fatal').textContent)"}]
JSON
run stray --size 640x360 --fixed-dt 16.666667 --timeout 600 --script "$tmp/stray.json" --secs 5.3
d35=$(grep '^\[eval\]' "$tmp/stray.log" | sed -n 3p | tr -dc 0-9); o5=$(grep '^\[eval\]' "$tmp/stray.log" | sed -n 4p)
d5=$(echo "$o5" | sed 's/.*|//' | tr -dc 0-9)
echo "  frames done 3.5 s / 5 s: ${d35:-?} / ${d5:-?}; overlay at 5 s: $o5; after the start: $(grep '^\[eval\]' "$tmp/stray.log" | sed -n 5p)"
grep -q '^EXCEPTION:.*stray (probe)' "$tmp/stray.log" && grep -q '^EXCEPTION:.*rejected (probe)' "$tmp/stray.log" && grep -qx '\[eval\] "injected"' "$tmp/stray.log" \
  && [ "$(echo "$o5" | cut -c1-9)" = '[eval] "|' ] && [ "${d5:-0}" -ge $(( ${d35:-0} + 60 )) ] && ! grep -q 'game-frame:\|DeviceLost' "$tmp/stray.log" \
  && grep '^\[eval\]' "$tmp/stray.log" | sed -n 5p | grep -q '^\[eval\] "THE GAME STOPPED\\nCaught rendering error: Validation Error (probe) — reload to try again\."$'
row "a stray error, a rejected promise and Script error. after the start leave the game running; a stop after the start says so" $?
fi

if want 14; then
# 14. ruling M4a-R11: a canvas scrolled out of view in a visible page is no focus loss. winit's web `Occluded(true)` comes from
# `visibilitychange` and also from its IntersectionObserver; the page counts it only when `document.visibilityState` is "hidden"
# (bridge.rs page_hidden, input.rs window_lost). After 2501 starts a human Kenpachi's fight (a focus loss pauses a fight with a human
# in it; 2005's CPU vs CPU would not show one), at 2.0 s the page is made scrollable with a tall spacer under the canvas and scrolled
# past it; the canvas is out of view (its bottom above the viewport), the page still "visible"; the match tick (2107's hash lines at
# 2.5 s and 5.5 s) goes on by at least 150 ticks (a pause would hold it) and the GPU finishes frames. Headless Chrome's
# IntersectionObserver does report the scroll: on the dist before the ruling (Task 7's) the row fails, the tick held (61 -> 61)
cat > "$tmp/scroll.json" <<'JSON'
[{"at":1.0,"eval":"Module._debug_cmd(2501)"},{"at":2.0,"eval":"(() => { for (const e of [document.documentElement, document.body]) { e.style.overflow = 'auto'; e.style.height = 'auto'; } const d = document.createElement('div'); d.style.height = '4000px'; document.body.appendChild(d); scrollTo(0, 3000); return 'scrolled'; })()"},{"at":2.5,"eval":"[document.visibilityState, Math.round(document.getElementById('bevy').getBoundingClientRect().bottom), Module._frames_done()].join(' ')"},{"at":2.5,"eval":"Module._debug_cmd(2107)"},{"at":5.5,"eval":"Module._debug_cmd(2107)"},{"at":5.5,"eval":"Module._frames_done()"}]
JSON
RUN_QUERY='?stills&log' run scroll --size 640x360 --fixed-dt 16.666667 --timeout 600 --script "$tmp/scroll.json" --secs 6; e=$?
read -r vis bot f25 <<< "$(grep '^\[eval\]' "$tmp/scroll.log" | sed -n 3p | tr -d '"' | cut -d' ' -f2-)"
f55=$(grep '^\[eval\]' "$tmp/scroll.log" | tail -1 | tr -dc 0-9)
t1=$(grep -o '^duel hash t=[0-9]*' "$tmp/scroll.log" | sed -n 1p | tr -dc 0-9); t2=$(grep -o '^duel hash t=[0-9]*' "$tmp/scroll.log" | sed -n 2p | tr -dc 0-9)
echo "  at 2.5 s: visibility ${vis:-?}, canvas bottom ${bot:-?} px; match tick ${t1:-?} -> ${t2:-?}; frames done ${f25:-?} -> ${f55:-?}"
[ $e = 0 ] && clean scroll && grep -qx '\[eval\] "scrolled"' "$tmp/scroll.log" && [ "$vis" = visible ] && [ "${bot:-1}" -le 0 ] \
  && [ "${t2:-0}" -ge $(( ${t1:-0} + 150 )) ] && [ "${f55:-0}" -ge $(( ${f25:-0} + 150 )) ] && ! grep -q 'game-frame:' "$tmp/scroll.log"
row "a canvas scrolled out of view in a visible page: no pause, the match runs on (M4a-R11)" $?
fi

if want 15; then
# 15. a page hidden and shown again without a blur pauses (the final review's I2; Task 10 fix round 1): a hidden tab runs no update, so
# the hide reaches the game at the first update after the show, when the page is visible; index.html's `visibilitychange` listener
# latched it (bridge.rs page_went_hidden) and that update reads it. Headless Chrome cannot hide its only page, so the row hides it in the
# page: `document.visibilityState` / `hidden` made "hidden", a `visibilitychange` dispatched, then "visible" and a second one, in one
# script step (no update between: the hidden tab's case). After 2501 starts a human Kenpachi's fight, the hide at 2.0 s; the match tick
# (2107's hash lines at 2.5 s and 5.5 s) stands (the pause) and the page draws on. On the dist before the latch the row fails (the tick
# runs on)
cat > "$tmp/hide.json" <<'JSON'
[{"at":1.0,"eval":"Module._debug_cmd(2501)"},{"at":2.0,"eval":"(() => { const set = v => { Object.defineProperty(document, 'visibilityState', { configurable: true, get: () => v }); Object.defineProperty(document, 'hidden', { configurable: true, get: () => v === 'hidden' }); document.dispatchEvent(new Event('visibilitychange')); }; set('hidden'); set('visible'); return 'hidden and shown'; })()"},{"at":2.5,"eval":"Module._debug_cmd(2107)"},{"at":2.5,"eval":"Module._frames_done()"},{"at":5.5,"eval":"Module._debug_cmd(2107)"},{"at":5.5,"eval":"Module._frames_done()"}]
JSON
RUN_QUERY='?stills&log' run hide --size 640x360 --fixed-dt 16.666667 --timeout 600 --script "$tmp/hide.json" --secs 6; e=$?
f25=$(grep '^\[eval\]' "$tmp/hide.log" | sed -n 4p | tr -dc 0-9); f55=$(grep '^\[eval\]' "$tmp/hide.log" | sed -n 6p | tr -dc 0-9)
t1=$(grep -o '^duel hash t=[0-9]*' "$tmp/hide.log" | sed -n 1p | tr -dc 0-9); t2=$(grep -o '^duel hash t=[0-9]*' "$tmp/hide.log" | sed -n 2p | tr -dc 0-9)
echo "  match tick ${t1:-?} -> ${t2:-?}; frames done ${f25:-?} -> ${f55:-?}"
[ $e = 0 ] && clean hide && grep -qx '\[eval\] "hidden and shown"' "$tmp/hide.log" && [ -n "$t1" ] && [ "$t1" = "$t2" ] \
  && [ "${f55:-0}" -ge $(( ${f25:-0} + 150 )) ] && ! grep -q 'game-frame:' "$tmp/hide.log"
row "a page hidden and shown again without a blur: the pause opens (its hide latched), the page draws on" $?
fi

if want 16; then
# 16. M5 Task 7: five pads (a stubbed `navigator.getGamepads` returning W3C indices 0-4, all connected and standard); the page copies
# indices 0-7 since M6 Task 7, and index 4 appears with platform.c's PF_NPAD 4 slots all taken, so it is never opened (pf_pad_added runs
# once per GAMEPAD_ADDED: the frozen page logs `gamepad 0` .. `gamepad 3` and no `gamepad 4`; duel-sim `fifth_pad_after_unplug`). On the title, pad 4's A at 3.0 s is no press (no `duel ->` line before 4.0 s); pad 0's A at 4.0 s
# opens MODE in the browser frame that first read it (no frame of lag: index.html's tick runs before winit's callback in each refresh,
# so the frame reads this refresh's copy, as SDL samples the pads inside the frame). Times are run.mjs's virtual clock (one value per
# refresh): the stub logs when it first returns a press, a console wrapper when `duel ->` arrives
cat > "$tmp/pads.json" <<'JSON'
[{"at":0.5,"eval":"(() => { window.__pad = -1; window.__seen = false; const mk = i => ({ id: 'probe pad ' + i, timestamp: 0, connected: true, index: i, mapping: 'standard', axes: [0,0,0,0], buttons: Array.from({length: 17}, (_, j) => ({ pressed: j === 0 && window.__pad === i, value: j === 0 && window.__pad === i ? 1 : 0 })) }); navigator.getGamepads = () => { const g = [0,1,2,3,4].map(mk); if (window.__pad >= 0 && !window.__seen) { window.__seen = true; console.log('pads: pad ' + window.__pad + ' A first read at ' + performance.now().toFixed(3)); } return g; }; const c = console.log.bind(console); console.log = (...a) => { c(...a); const t = a.join(' '); if (t.startsWith('duel ->')) c('pads: ' + t + ' at ' + performance.now().toFixed(3)); }; return 'stubbed'; })()"},{"at":3.0,"eval":"(window.__seen = false, window.__pad = 4, 'pad 4 A')"},{"at":3.5,"eval":"(window.__pad = -1, 'up')"},{"at":4.0,"eval":"(window.__seen = false, window.__pad = 0, 'pad 0 A')"},{"at":4.5,"eval":"(window.__pad = -1, 'up')"}]
JSON
run pads --size 640x360 --fixed-dt 16.666667 --timeout 600 --script "$tmp/pads.json" --secs 5; e=$?
r4=$(grep -m1 '^pads: pad 4 A first read at' "$tmp/pads.log" | awk '{print $NF}'); r0=$(grep -m1 '^pads: pad 0 A first read at' "$tmp/pads.log" | awk '{print $NF}')
mo=$(grep '^pads: duel -> ' "$tmp/pads.log" | awk '{print $NF}' | tr '\n' ' ')
echo "  pad 4 A read at ${r4:-?}, pad 0 A read at ${r0:-?}; duel -> lines after the stub at: ${mo:-none}"
[ $e = 0 ] && clean pads && grep -qx '\[eval\] "stubbed"' "$tmp/pads.log" && [ -n "$r4" ] && [ -n "$r0" ] \
  && [ "$(grep -c '^pads: duel -> ' "$tmp/pads.log")" = 1 ] && grep -qx "pads: duel -> MODE at $r0" "$tmp/pads.log"
row "five pads: index 4 is no pad, pad 0's press acts in the frame that read it" $?
fi

if want 17; then
# 17. M5 Task 10 fix round 1: a pointer outside the canvas keeps the keyboard (SDL's emscripten keyboard listens on the window, winit's
# on the canvas: a tap below a 640x360 viewport moved the focus to the body and J stopped reaching the game; duel-ichigo-portrait). An
# idle fight (2500), two taps at CSS (350, 400) under the viewport, then J at 3.5 s: P1 moves (`P1 move`), the canvas still holds the
# focus, and no focus loss (a FOCUS_LOST in a battle opens the pause, and P1 would not move)
cat > "$tmp/offtap.json" <<'JSON'
[{"at":1.0,"eval":"Module._debug_cmd(2500)"},{"at":2.5,"touch":"start","x":350,"y":400},{"at":2.55,"touch":"end","x":350,"y":400},{"at":2.8,"touch":"start","x":350,"y":400},{"at":2.85,"touch":"end","x":350,"y":400},{"at":3.5,"key":"KeyJ","down":true},{"at":3.58,"key":"KeyJ","down":false},{"at":4.5,"eval":"document.activeElement.id"}]
JSON
RUN_QUERY='?stills&log&lisp' run offtap --size 640x360 --fixed-dt 16.666667 --timeout 600 --script "$tmp/offtap.json" --secs 5; e=$?
echo "  $(grep -m1 'P1 move' "$tmp/offtap.log" || echo 'no P1 move'); focus: $(grep '^\[eval\] "' "$tmp/offtap.log" | tail -1)"
[ $e = 0 ] && clean offtap && grep -q '^\[ *[0-9]*\] P1 move ' "$tmp/offtap.log" && grep -qx '\[eval\] "bevy"' "$tmp/offtap.log"
row "taps outside the viewport keep the keyboard: J moves P1, the canvas keeps the focus" $?
fi

if want 18; then
# 18. M5 Task 10 fix round 2: a real window loss still reaches winit (the other half of row 17's guard): in a human fight (2501),
# `document.hasFocus` stubbed false and a canvas blur: FOCUS_LOST, the battle's pause, so the match tick holds between the two hash lines
# (2107 at 2.5 s and 5.5 s); index.html's listener passes a blur the document's own focus went with
cat > "$tmp/realblur.json" <<'JSON'
[{"at":1.0,"eval":"Module._debug_cmd(2501)"},{"at":2.0,"eval":"(document.hasFocus = () => false, document.getElementById('bevy').dispatchEvent(new FocusEvent('blur')), 'blurred')"},{"at":2.5,"eval":"Module._debug_cmd(2107)"},{"at":5.5,"eval":"Module._debug_cmd(2107)"}]
JSON
RUN_QUERY='?stills&log&lisp' run realblur --size 640x360 --fixed-dt 16.666667 --timeout 600 --script "$tmp/realblur.json" --secs 6; e=$?
ts=$(grep -o '^duel hash t=[0-9]*' "$tmp/realblur.log" | cut -d= -f2 | tr '\n' ' ')
echo "  hash ticks at 2.5 s / 5.5 s: ${ts:-none}"
read -r t1 t2 <<< "$ts"
[ $e = 0 ] && clean realblur && grep -qx '\[eval\] "blurred"' "$tmp/realblur.log" && [ -n "${t1:-}" ] && [ "${t1:-x}" = "${t2:-y}" ]
row "a real window loss still pauses: a canvas blur with the document's focus gone holds the match tick" $?
fi

[ $fails = 0 ] && echo "page-smoke: all rows pass ($tmp)" || echo "page-smoke: $fails row(s) failed ($tmp)"
exit $((fails > 0))
