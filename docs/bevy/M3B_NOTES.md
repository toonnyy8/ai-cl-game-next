# M3b notes: the shell in the Rust port

The working notes of M3b (the plan: `docs/bevy/plans/2026-11-28-m3b-shell.md`). Each task adds its section; the draw key itself is in
`M3A_NOTES.md` §1, the answer key's table in `M0_NOTES.md` §4.

## 1. The shell key (Task 1)

M3a's draw-key recorder, widened so the later tasks can check the menus, the HUD, sound, touch and saving against the frozen build. The
same native image runs scripted devices and page values. It runs the real mixer and records the mixer's call stream and mixed PCM, and
it records every read of a human vpad.

```sh
python3 tools/port/oracle/gen.py draw [NAME...]   # build the image if stale, run every scene twice, write the key, check it
python3 tools/port/oracle/gen.py draw --check     # only the check
```

### Files

| Path | What |
|---|---|
| `tools/port/oracle/stubs-draw.c` | the recorder. **Its header is the format and the device semantics** (authoritative). New: `DRAW_KEYS`, `DRAW_TOUCH`, `DRAW_PAD`, `DRAW_PAGE`, `DRAW_FOCUS`, `DRAW_VIEW`, `DRAW_CSS`, `DRAW_AU`, `DRAW_AU_FRAMES` |
| `tools/port/oracle/sdl-audio-shim.h` | the SDL3 audio calls `engine/c/audio.c` makes, as no-op macros (a dummy stream, `au_open` succeeds), so the real mixer is `#include`d |
| `tools/port/oracle/draw.lisp` | the human vpad (`DRAW_VPAD`) and the float traps off (below); its header lists its lines and the `.vpad` format |
| `tools/port/oracle/draw-scenes.json` | 17 shell scenes, the `devices` vocabulary, the new commands' meanings, the fixed inputs restated |
| `tools/port/oracle/gen.py` | `draw`: the device lists into the environment (`draw_devices`), the run.mjs scripts into frames (`script_steps`), `.au` / `.vpad` compared between the two runs, the new INDEX fields, the new checks (`au_read`, `au_expected`) |
| `build/oracle/draw/<scene>.au` | every scene (61): per keyed frame the `au_*` calls and the mixed PCM |
| `build/oracle/draw/<scene>.vpad` | every scene with a human side (56): each read of a human vpad |

### Formats (summaries; the headers win)

- **`.bin`**: unchanged (`SDDRW1`). Its header's width / height are the scene's starting viewport (`DRAW_W` / `DRAW_H`) even when
  `DRAW_VIEW` changes it later.
- **`.au`** (`stubs-draw.c`): `"SDAU1\0\0\0"`, `u32 48000`, `u32 256`, `u32 n_loads`, `u32 n_frames`; then per `au_load` call `i32 slot,
  i32 n_samples`; then per keyed frame: `u32 frame`, `u32 n_calls`, the calls (`u8 op` and its arguments), `u32 n`, `2n` f32 (L R).
  - Op 1 `au_play`: `i32 slot, f32 gain, f32 pan, f32 pitch, i32 loop, i32 bus, i32` returned voice id (−1: none).
  - Op 2 `au_stop`: `i32 id, i32 fade`.
  - Op 3 `au_gain`: `i32 id, f32 g`.
  - Op 4 `au_set_volume`: `i32 bus, f32 v`.
  - Op 5 `au_load`: `i32 slot, i32 n_samples`. The samples themselves are the look key's `build/oracle/sound/<key>.f32` (51 sounds).
  - The brief had no call count before the calls; `u32 n_calls` is added so a reader can find the PCM. The load table in the header is
    added so a play's slot can be checked even when frame 0 (where the loads land) is not keyed.
- **The audio rule** (INDEX `audio_rule`, and per scene `audio_rule.clock`): after each `r_frame`, keyed or not, the mixer runs
  `n = lround((double)raw_dt · 48000)` frames. `raw_dt` is the f32 that frame's `pf_pump` wrote to `f[11]`: the stub's clock, or the page
  clock for `"dt": "page"`. `au_mix` runs in chunks of `AU_CHUNK` 256. The `au_*` calls between two `r_frame`s belong to the later frame,
  so startup's (the 51 loads and the first volume) belong to frame 0. On the stub's clock `n` is 800 every frame. On the page clock it is
  0 for frame 0, then 768 or 816 (whole-ms dts of 16 or 17 ms).
- **`.vpad`** (`draw.lisp`): `"SDVPD1\0\0"`, then 24 bytes per read: `u32 frame`, `u32 *match-tick*`, `u32 side` (0 P1-READER, 1
  P2-READER), `u32 buttons` (bit i = `DOWNS[i]` in `*vpad-actions*` order: mod quick flash sig guard breaker kikon step awaken), `f32 sx`,
  `f32 sy`.
  - **The read site.** `fighter.lisp` P1-READER / P2-READER: the vpad's READER, called once a sim step by PILOT-SYSTEM's
    VPAD-BEGIN-STEP!, or on a step without a sim frame (intro, cinematic, hitstop, slow motion) by `main.lisp` PILOT-READ.
  - `draw.lisp` wraps both through `(setf fdefinition)` before SG-INIT. SPAWN-FIGHTER evaluates `#'p1-reader` at the spawn, through
    the symbol: a wrapped reader was confirmed to be the one stored. Each read is recorded right after it, so the record is what the side
    read, before the step's systems consume or clear anything.

### Devices and page values (each one a `Scene` input, recorded in INDEX)

Per scene, INDEX has `devices.env` (the exact environment strings the stub got), `devices.keys` / `touch` / `pad` / `script_cmds` (the
resolved lists), `devices.dropped_steps`, `page`, `focus`, `view`, `css`, `all_cmds` (the scene's own commands and its script's, in frame
order), `audio_rule`, `page_sets` and `inputs_read` (the fixed inputs as the image read them, at the start and at the end). Once per
INDEX: `key_map`, `pad_map`, `press_frames` (5), `tap_frames` (3) and `audio_rule`. **Later tasks read `all_cmds` and `devices.env`**: `cmds`
is the scene's own list only, and a script scene has none.

- **Frames.** Frame F = the `r_frame` count, as `DRAW_FRAMES`. An event listed for F is applied in frame F's `pf_pump`, in list order.
  A focus loss in the same frame is applied before the frame's key and touch events.
- **Keys.** `DRAW_KEYS` `F:SC:down|up`. DOM codes go to SDL3 scancodes by `gen.py KEYMAP` (INDEX `key_map`; `SDL_scancode.h`: A-Z
  4-29, digits 30-39, Enter 40, Escape 41, Space 44, arrows 79-82, Numpad1-9 89-97, Numpad0 98, NumpadEnter 88, ShiftLeft 225). A down
  sets `pf_key_down` and, for that frame, `pf_key_pressed` (platform.c's `pf_kdown`). No repeats are sent.
- **Fingers.** `DRAW_TOUCH` `F:ID:start|move|end|cancel:X:Y`, in CSS px. The stub runs SDL3's emscripten path, then platform.c's.
  - SDL3 emscripten, `Emscripten_UpdateTouchFromEvent`: `x = (float)((double)(float)X / (css_w − 1))`, y likewise.
  - SDL's `SDL_SendTouchMotion`: a move that changes neither x nor y is dropped, and a move of an unknown finger is a FINGER_DOWN. An end
    sends a MOTION first if the finger moved, then the UP.
  - platform.c: its slot table (10 slots, a 64-event queue with its overflow rule), and `pf_touch_copy`'s `x · (float)pf_width`.
  - **The ms field** is the previous pump's clock. run.mjs holds the page at the step's time, SDL stamps the event there, and the next
    frame reads it. It is 0 for frame 0.
  - `css_w` / `css_h` come from `DRAW_CSS` (or `DRAW_W / DPR`). touch-fight-dpr needs it: 1024 / 2.625 is not 390.
- **Pad.** `DRAW_PAD` `F:B:down|up` uses SDL gamepad buttons (INDEX `pad_map`: a 0, b 1, x 2, y 3, back 4, start 6, lb 9, rb 10, dpad
  11-14, lt 16, rt 17).
  - While the list is non-empty, pad 0 is connected from the start (`pf_pad_count` 1).
  - `pf_pad_pressed` is down now and not down at the previous pump.
  - LT / RT also set axis 4 / 5, and `f[7]` / `f[8]`, to 1. There is no stick.
- **Page values.** `DRAW_PAGE` `K=V` serves `pf_page_get`. Every other code answers 0.
  - `pf_page_set` prints `draw: page-set F K V` into the log (INDEX `page_sets` counts them).
  - A set of a SETTINGS code (10-20), a binding (20000-20199) or a slot (30-69) is read back, as pwa.js's localStorage would be.
  - The learning tables (100+, 40000+) are not stored. Code 1 (back gestures since the last ask) is one-shot, as pwa.js's `get(1)`:
    its value is answered once, then 0 (fix round 1; no scene sets it yet).
  - A malformed list, a field over 31 characters, an item over 255 or a 513th `au_load` exits 7: the stub never cuts silently (fix
    round 1).
- **Focus.** `DRAW_FOCUS` `F`: platform.c's FOCUS_LOST. `pf_focus_lost` is 1 for that frame, every key is released, and the touch slots
  are cleared with a cancel-all event (type 4, slot −1, this pump's clock). SDL's own finger list is kept, as the browser's is.
- **Viewport.** `DRAW_VIEW` `F:CSSW:CSSH:DPR`: `pf_width = lroundf(CSSW · DPR)`, as SDL3 emscripten's
  `SDL_GetWindowSizeInPixels`. `pf_density = DPR`, and the touch mapping's client size becomes CSSW × CSSH.
- **Scripts → frames** (`script_steps`). A run.mjs step at virtual second t acts in frame `F0 + floor(60 t) − floor(60 t0)`. F0 is the
  scene's `script_frame0` (default 60), and t0 is the script's first step. The page holds at t after `floor(60 t)` frames, and the next
  frame reads the step.
  - Key and touch steps become keys and touch events, and `Module._debug_cmd(n)` becomes a command.
  - Shots are dropped, and so are other evals (listed in `dropped_steps`). The insets script's `gamePage.testInsets = [47, 34]` is the
    scene's page values 3 = 47, 4 = 34, 5 = 0, 6 = 0 instead.
  - The press and tap shorthands are 5 and 3 frames: the scripts hold keys 0.08 s and tap 0.05 s.

### The float traps (a finding)

The native image stopped (`engine_fatal`, exit 3) on SELECT's first frame with FLOATING-POINT-INVALID-OPERATION. The cause is
`lhud-menu-geom.lisp` LM-SELECT-GEOM!: every card's weight is still 0 on the screen's first frame, so `(/ (aref weights k) sum)` is 0/0.
The C backtrace runs LM-SEL-LAYOUT ← LM-SELECT-SPOT ← MENU-CAMERA ← GAME-FRAME.

wasm never traps: the frozen page computes NaN there and goes on. So `draw.lisp` turns ECL's float traps off (`(ext:trap-fpe t nil)`
before SG-INIT), and the native image then follows the browser's float semantics. A scene that never raised a trap computes the same
with the traps off. Every M3a scene was such a scene, since a trap would have stopped it, and Step 2 below confirms it bit for bit.

**For Task 4 / 5:** SELECT's first-frame geometry is NaN in the frozen build. Rust's f32 `0.0 / 0.0` is NaN too, so port it as it is.
NaN never reached a keyed array (the check found none).

### Step 2: the old key unmoved

The 44 M3a scenes, regenerated with the widened stub and image and no device variables: **every `.bin` is byte-identical to its pin in
`docs/bevy/oracle-index.json`**, and meshes.json is unchanged (sha1 `ed3d3fec…`). They now also have a `.au` and, 40 of them, a `.vpad`.
The four without one are the CPU-vs-CPU scenes battle-2005, battle-2006, portrait-2005 and page-turbo-ik.

Including `engine/c/audio.c` makes `au_alive` real, so the music is no longer restarted on every PLAY-MUSIC. It makes `play-sfx` draw
`au_rng` for its pitch jitter, and the sound bank is synthesized at startup. None of this reaches a drawn array. The mixer's noise stream
`au_rng` (stubs.c's definition is kept; audio.c's copy is renamed away) is never the sim's or the cosmetic stream, and `rng_start` is
still `0x9e3779b9` everywhere. Startup still takes ~2.5 s.

### The scenes (17 new; every command checked in DUEL_GAMEPLAY "Debug commands" and the code; meanings in INDEX `commands`)

| Scene | Viewport, page | What runs | Keyed |
|---|---|---|---|
| `menus` | 1280x720 | the looks gate's `menus` steps (title, MODE, SETTINGS, CONTROLS, CPU VS CPU's SELECT cycling P1's four fighters); then VS PLAYER (P1 Enter, P2 Numpad 1: `match seed 13016 VS-PLAYER`), its intro skipped, the pause's TITLE; CPU VS CPU through SELECT's three confirms (`20183 CPU-CPU`), the intro skipped, the pause's TITLE; SETTINGS with each of the seven shown rows stepped left then right (14 `duel setting` lines, all back to their defaults), BACK | every 3rd of 0-2100 |
| `pause` | 1280x720 | 2505, Esc (paused at 60), Down ×3 (TITLE), Up (CHARACTER SELECT), Enter: SELECT at 140 | every 2nd of 0-240 |
| `results-0` / `-1` / `-2` | 1280x720 | 2401 / 2402 / 2403 (P1 wins / P2 wins / a draw): the K.O. skipped by Enter at 60, RESULTS, Down ×k, Enter at 280: REMATCH (a new match, seed 4683) / CHARACTER SELECT / TITLE | every 2nd of 0-420 |
| `controls` | 1280x720 | MODE's CONTROLS, ATTACK row, P1 KEY: Enter then K (`duel bind P1 QUICK KEY K`, the 32 binding page-sets, 20004 = 11), Esc; VS CPU from the menus, the intro skipped; K presses attack (the vpad's quick bit), J no longer does | every 3rd of 0-960 |
| `settings-saved` | 1280x720; 11=1 14=2 16=1 20=3 | HAND LEFT, CAMERA SIDE, PERFECT HINT OFF, VOLUME 2 (master 0.25) as saved (onehand-init's `duel page … settings (0 0 2 2 1 0 0 0 0 0 2)`); VS CPU from the menus, the fight | every 3rd of 0-900 |
| `focus` | 1280x720 | 2505, 2105 (P2's CPU on); D held 250-400; the focus lost at 300 (paused there: `*match-tick*` stops at 299; D released by the focus loss), Esc at 360 resumes | every 2nd of 0-480 |
| `touch-menus` | 390x844, 0=1 | the looks gate's `mobile` steps (since Task 7's pre-review fix its three SELECT taps on Kenpachi's card, §7), taps and commands (2105, 2393, 11060, 2100 ×2, 2440 / 2443 / 2444 / 2446, 74007, 2209 → RESULTS) | every 3rd of 0-1500 |
| `touch-fight` | 390x844, 0=1 | `tests/scripts/duel-touch.json` (82 touch events; since Task 7's pre-review fix its three SELECT taps on Kenpachi's card, §7), plus 2505 at 360 and 2105 at 361 (below): 20 gestures, 9 moves of the one-handed deck in a fight | every 2nd of 0-2040 |
| `touch-fight-dpr` | 1024x2216 DPR 2.625 (CSS 390x844), 0=1 | the same; the same gestures and moves, its own `.bin` and `.vpad` | every 2nd of 0-2040 |
| `touch-hold` | 390x844, 0=1 | 2505 one-handed; finger 0 down on the pad at 60 and dragged 80 px right by 72 (the vpad: step held, stick x 1), held through Esc's pause (90) and RESUME (150); finger 1 on the pad's high half 170-180 (a second finger), finger 0 lifted at 190; finger 0 down again at 210 and dragged right by 222 (the vpad live again); 2209 at 240 (the K.O. cinematic and the match end with finger 0 down and dragged); during KO-CINE finger 0 moved out of the deck and lifted there (300 / 303); RESULTS (Review Focus 2; fix round 1: the second finger used to come after RESUME and release everything, so no live read reached the cinematic) | every 2nd of 0-560 |
| `insets` | 390x844, 0=1 3=47 4=34 5=0 6=0 | `tests/scripts/duel-mobile-insets.json` as it is: its 2700 probes and 2701 / 2702, 2395, cinematics 11030 / 11100 / 35030 / 16010 released by 2100 ×2, 2209 → RESULTS, 2704 | every 3rd of 0-2460 |
| `reduced` | 1280x720, 7=1 | Enter (MODE), Esc (title), 2495 at 180 (the intro played: the card, READY / 斬; BATTLE at 480), 84094 at 600 (KAITENZAN played through) | every 3rd of 0-840 |
| `rotate` | 390x844, 0=1 | 2505 one-handed; the view to 844x390 at 400 (ROTATE TO PORTRAIT pauses: `*match-tick*` stops at 399) and back at 700; Esc at 760 resumes (Review Focus 5) | every 2nd of 0-840 |
| `pad` | 1280x720 | pad only: Start (MODE), dpad down / up, B (title), A (MODE), A (SELECT), A ×3 (match seed 6016), Start skips the intro; X ×3 (quick), dpad right held, A (step), Y (awaken), LT held + X (mod + quick), Start pauses, Start resumes | every 3rd of 0-900 |
| `sound` | 640x360 | the title's music from frame 0, Enter (MODE), Enter (SELECT: the same track), 2005 at 300 (CPU vs CPU seed 5): its first 30 s | `.au` every frame 0-2100; `.bin` every 30th |

Every scene ran twice in fresh processes, and all three files were byte-identical between the runs.

**Deviations from the brief, with reasons:**
1. **results: 2401 / 2402 / 2403, not 2400 / 2401 / 2402.** 2400 is god mode. The RESULTS review is LM-RESULTS-SCENE 2401+k: k 0 P1
   wins, 1 P2 wins, 2 a draw, and k 3 is SELECT with Hisagi. There is one scene per k, and each takes a different row (k = the number of
   Downs), so all three outcomes and all three rows are keyed.
2. **pause: Down ×3, then Up.** VS CPU's pause rows are RESUME, RESTART, CHARACTER SELECT, TITLE, CAMERA, so Down ×3 lands on TITLE. The
   scene presses Down ×3 as the brief says, then Up, then Enters on CHARACTER SELECT, as the brief intends.
3. **touch-fight: 2505 at 360 and 2105 at 361 added.** `duel-touch.json`'s SELECT taps (195, 600) were written for the HTML menus. On
   the frozen Lisp menus a tap picks the card under it and never confirms. The looks gate's own `mobile-intro.png` (the frozen page)
   still shows SELECT with Hisagi picked, so without a command no fight starts and the deck's gestures act on SELECT. 2505 starts the
   fight one-handed (Ichigo vs Kenpachi, his CPU off), and 2105 turns that CPU on so that the script's own 2105 at 13.0 s idles it as
   written. The menu taps before it are kept, as the frozen page sees them.
4. **touch-menus and insets are run as the scripts are**, including their menu taps on today's Lisp menus. touch-menus' SELECT taps pick
   cards, as the frozen page's stills show, and its commands start the fights. insets' early taps land on SETTINGS rows: they set CAMERA
   SIDE and press RESET LEARNING (`duel fq reset`). 2395 starts its fight.
5. **touch-hold drags.** A finger held still on the pad changes nothing on the vpad: a rest is not a button. So finger 0 drags right (a
   held stick and Step), and finger 1 lands on the pad's high half instead of the O chip, which the core system no longer has.
6. **menus: 2107 at frame 1** (also in controls, settings-saved and pad). It writes a hash line and turns the combat log on, so the
   presses show in the log. It draws nothing.
7. **The audio scene's music.** The title and SELECT play the same track (`:music-title`, flow.lisp GO-TITLE / GO-SELECT), and 2005's
   intro then switches tracks. The `.au` of frames 0-2100 has every SFX path of a CPU fight's first 30 s.

### Checks (`gen.py draw --check`, added)

- Every `.au` frame's `n` equals the audio rule's. `au_expected` recomputes `raw_dt` from the stub's clock (`(Uint64)(F · 50/3 · 1e6)`
  differences) or from the page clock, in f32 as the C does.
- Every play's slot is in the load table.
- No NaN in a mix.
- A `.vpad` exists, with its pinned sha1, for every scene whose log has a `duel match seed … VS-CPU|VS-PLAYER|PRACTICE` line. The
  `.vpad` must also be well formed.
- The `.au` / `.vpad` sha1s match INDEX.
- The fixed-inputs uniqueness check now covers only the scenes without devices, since a page scene reads its own (`coarse T`,
  `one-hand T`, scene-scale-cap 0.84 at DPR 2.625).

The result is `[oracle] draw check: 61 scenes, 10897 frames, 404.9 M floats, 670 named meshes, 12927 .au frames (637 plays); PASS`.

### Sizes and times

| | Scenes | Keyed frames | `.bin` | `.au` | `.vpad` |
|---|---|---|---|---|---|
| M3a's | 44 | 3860 | 615 MB (unchanged) | 25 MB | 0.35 MB |
| shell | 17 | 7037 | 1005 MB | 58 MB | 0.22 MB |
| all | 61 | 10897 | 1620 MB | 83 MB | 0.56 MB |

INDEX `total_bytes` is 1704 MB. The largest scenes are touch-fight and touch-fight-dpr (158 MB each, 1021 frames), insets (119 MB) and
menus (102 MB). `gen.py draw` takes ~70 s for the whole key (6 processes, 2.6-4.2 s a scene, twice), plus ~2.3 min to build the image
when stale. Nothing was thinned: the brief's every-2nd / every-3rd rates are kept.

### Findings for later tasks

- **SELECT draws Hisagi's and Yamamoto's bodies and weapons** (meshes 1-4, 12-15, 31-75, 218-255) in `menus`, `touch-menus` and
  `touch-fight`, where P1's pick cycles past them or a tap picks Hisagi. Ruling M3b-R1 leaves those 3D bodies undrawn in the port (M4),
  so a comparison of those SELECT frames must mask those dq records until M4.
- **One more in-scope mesh is drawn**: `*BODIES*{:ICHIGO-KESSA}.EXTRAS[22][1]` (id 398, in `insets`: 2395's KESSA). The workspace test
  `rs/duel-look/tests/mesh.rs` counted 44 `.bin` files and 277 drawn in-scope meshes. It now counts 61 and 278, and the float comparison
  of the new mesh passes. This is the only Rust change in this task.
- **The page writes.** `controls` saves all 32 binding codes at once (`save-bindings`), 20004 = 11 (K's index in `*bind-keys*`, + 1).
  `menus` saves the 14 SETTINGS steps. `touch-*` set 0 (the wake lock) when a battle starts.
- **A focus loss during a cinematic pauses it too.** In `focus` the CPU's Kikon (KEN-Z-KIKON1-CINE) is frozen at its frame 75 from 300
  to 360.
- **The menu seeds** (M3b-R2: `floor(now-ms) mod 100000` on the stub's clock): menus 13016 / 20183, results-0 4683, controls 10350,
  settings-saved 3683, pad 6016. The page's seeds are Task 9's question.

## 2. The paint engine (Task 2)

`rs/duel-look/src/hud/`: the engine layer the Lisp HUD draws through, ported by hand, each function naming its source. `paint.rs`
(engine/lisp/paint.lisp: the vertex, the pen, PAINT-FONT-INIT, GLYPH-FIND, the glyph quad, the runs, the UI clock), `shapes.rs`
(paint-shapes.lisp: the state stack, polygons with the cut and the analytic AA fan, boxes, ellipses, strokes, radial fans, patterns,
PATH-POINTS), `text.rs` (text.lisp: aligned runs, tabular digits, paragraphs, vertical columns), `layout.rs` (layout.lisp: the frame's
units, clamp, anchors, splits, stacks, WRAP-LINES with kinsoku), `tween.rs` (tween.lisp), `hot.rs` (hot.lisp). Host checks:
`rs/duel-look/tests/hud_engine.rs`; 0 allocations: duel-app `tests/alloc.rs` `paint_engine_allocates_nothing`.

### The interfaces Task 3 calls

- **`Paint::new(&Data)`**: the font from `duel_data::HUD_METRICS` (new: `hud-font/metrics.bin`, `include_bytes!`, outside the checksum),
  the kinsoku strings and `*TEXT-SMALL-CSS/BOLD/SOFT*` from tuning.json, `*paint-cs*` (doubles from `pi`), then PAINT-RESET.
- **The streams**: every emitter takes `&mut FrameOut` and writes `hb`, or `hk` while `Paint::back` is set (WITH-PAINT-BACK).
  `FrameOut::begin` empties both (BEGIN-FRAME); there is no `Paint::clear`. The drop rule is `draw::frame::stream_room` (STREAM-ROOM-P,
  now shared by the fx, ui and paint streams; caps 16 x 32768 and 16 x 8192 floats); a shape that does not fit is skipped whole, with
  no count (WITH-HUD-VERTS keeps none).
- **The caller's inputs**: `Paint::density` (`pf_density()`, the small-text weight) each frame; `Paint::clock_advance(dt)` with the
  frame's unclamped dt, read back as `Paint::ui_clock`; reduced motion as the last argument (`rm`) of every tween call.
- **State**: `reset`, `push`, `pop`, `xform` (PAINT-XFORM!), `transform(ox, oy, Xf { .. })` (PAINT-TRANSFORM!'s keywords), `opacity`,
  `scissor`, `dots`, `stripes`, `pattern_off`, `clip(x0, y0, x1, y1, gy0, gy1, aa)`, `grad`, `centre`. `xf`, `sc`, `pat`, `pen` are pub.
- **Shapes**: `rect`, `poly(pts, c0, c1)`, `rbox` (PAINT-BOX!: `box` is a Rust keyword), `ellipse(.., Ell { thick, feather, frac, ccw })`,
  `stroke(pts, width, col, frac, round)`, `radial(cx, cy, rx, ry, stops)`, `path_points(d, segs)` (init time; it allocates).
- **Counts are slice lengths.** `poly`, `stroke` and `radial` take the point count from `pts.len() / 2` (`stops.len() / 5`) where the
  Lisp takes N / NSTOPS apart from the buffer: pass `&buf[..2 * n]`, never a whole preallocated scratch (e.g. lhud-plate.lisp's `*lhud-seg*`).
- **Text**: `pen(x, y, size)` returns `&mut Pen` with the keyword defaults set (`.spacing() .edge() .soft() .skew() .outline()`); `text`,
  `measure` (into `pen.width`), `int`, `measure_int`, `int_tab`, `measure_int_tab`, `text_aligned(.., Align)`, `paragraph(.., width,
  lh, Align)`, `measure_paragraph -> lines`, `vertical`, `measure_vertical`, `line_baseline`, `tab_cell`; `font.ascent / descent / find`.
  Measuring takes no stream.
- **Layout**: `Lay::frame(w, h, dpr, st, sb, sl, sr)` is a value (the `*lay*` vector) with `u css vw vh inset safe portrait menu_form`;
  `css_clamp`, `lay_anchor`, `lay_mirror`, `lay_split`, `lay_stack`, `wrap_lines`, `wide_char_p`, `fl_floor`, `fl_round`.
- **Tween**: `ease`, `make_tween(keys, TweenOpts)` (load time), `tween_progress`, `tween_value`, `TweenSlots` (`watch`, `restart`),
  `Transitions` (`value`, `to`). **Hot**: `Hot::begin_frame`, `add(id, x0, y0, x1, y1, &paint.xf)`, `hit`, `focus_step`.

### Checks

- The Lisp files run **121 + 9 checks** (`hud-engine-test: 121 checks, ALL PASS`; `paint-shapes-test: ALL PASS`, 9). The plan's "74" counts
  something else: the file has 89 `(check` forms, and its `curve` macrolet expands 11 of them into 33. All 130 are ported with the same
  values and tolerances in 7 tests (each asserts its section's count: 30 + 11 + 33 + 25 + 9 + 13, and 9), plus one test of the real font,
  the vertex counts, the back layer and the drop rule at the cap. No check needs Task 3: nothing is `#[ignore]`d.
- **The emitters against the frozen Lisp, bit for bit** (a scratch harness, not committed): the six engine files loaded as source on the
  host ECL, with CL stand-ins for their C inlines (`f-min` / `f-max` as musl's, `f-sqrt`, `f-sin`, `f-cos`, `i->f`, `f->i`,
  `%paint-px`, `with-small-text`'s `pf_density()`, a STREAM-BUFFER struct), drew one scene through every emitter (a gradient rect, a
  cut polygon with an AA mask, a star under a skewed rotated transform with stripes and opacity, a box and a ring arc under PAINT-XFORM!,
  round and butt strokes with a fraction, two radial fans, skewed outlined dotted text, the display tier, a scissored run, integers,
  tabular digits, a centred wrapped paragraph, a vertical column, an end-aligned run, the back layer); the Rust port drew the same:
  **15,264 `hb` floats, 96 `hk` floats and the pen equal bit for bit**. The glyph table (8,343 floats), the face metrics, the tab cells,
  two paragraphs' breaks and widths and the SOUL path are bit-equal too.

### Findings

- **The paragraph cache is gone.** TEXT-LAYOUT caches breaks per string (EQ) / face / width / spacing; they are a pure function of those,
  and no caller changes a string in place (`paint-paragraph` / `paint-measure-paragraph` in `duel/lisp/lhud-*.lisp` take constants and
  model strings). So `Paint` lays a paragraph out again each call into preallocated scratch: the same lines, 0 B in steady state (the
  scratch grows only past the longest paragraph seen). `*TEXT-CACHE-MAX*` is unread.
- **PATH-POINTS' arc is double** by contagion from `pi`, and the native key's `pi` is an 80-bit long-float: a rotated, scaled arc
  (`M2 3A10 6 30 1 0 30 4`) differs from the host ECL by one float in ten (29.9769 vs 29.976902), as DIVERGENCES §3's long-float `pi` row
  (the port agrees with wasm). The SOUL path's arc (no rotation) is bit-equal. Lines and cubics are single-float; numbers are read as
  doubles, then narrowed.
- **The float traps** to check first if Task 3's `hb` drifts: `fl-round` is `floorf(x + 0.5)` (not ECL ROUND); `f-clamp` is
  `f_min(f_max(x, lo), hi)` with musl's fminf / fmaxf; `%paint-px` is the C `1 / sqrtf(fmaxf(fabsf(ad - bc), 1e-12f))`; the radial fan's
  cos / sin are doubles narrowed; every n-ary `+` / `*` folds left as written.
- `duel_sim::math::atan2_d` (CL ATAN of two doubles) is new; nothing in the sim calls it.

## 3. The battle HUD (Task 3)

`rs/duel-look/src/hud/`: the Lisp battle HUD on Task 2's paint engine, ported by hand, each function naming its source. `data.rs`
(lhud-data.lisp: the tables, read from tuning.json's `*LHUD-…*`, and their lookups), `model.rs` (lhud-model.lisp: the model, the per-side
derived strings, the palette `Pal` and the named animations `Tweens` from tuning.json's `+C-…+` / `*LH…*`, the helpers), `geom.rs`
(lhud-geom.lisp), `plate.rs`, `clock.rs`, `fx.rs` (the layer fades, the combo, the move name, the prompt, the touch ink), `overlay.rs` (the
dimmed scene, the intro card, READY / 斬, the finish, the pause and its pointer), `battle.rs` (`Hud`: the state, LHUD-FRAME, LHUD-SYSTEMS,
LHUD-DRAW, LHUD-CANVAS-GRADE!), `webhud.rs` (webhud.lisp's model writer, with the kits' HUD hooks). Host checks `rs/duel-look/tests/lhud.rs`;
0 allocations: duel-app `tests/alloc.rs` `hud_frames_allocate_nothing`.

### How a frame reaches the HUD

- **The model is written at FLOW-UPDATE's end, read at HUD-DRAW.** WEBHUD-SYNC is FLOW-UPDATE's last form, before GATE-UPDATE and the
  steps, every frame (turbo too). It is the new `LookSink::flow_sync(&Match)` hook (`duel-sim` look.rs, called by `flow::frame` right
  after `flow_update`; default no-op, so the tools and the sim are unchanged). `Scene` implements it: `hud.web.sync(&mut hud.model, m,
  cine.caption, portrait)`. Task 5 puts the screens (FLOW-SCREENS) before it, inside `flow_update`.
- **WEBHUD-REFUSED! / WEBHUD-BREAK!** run in the sink's feedback pass (`fx/feedback.rs`, `:refused` with an SP command and `:sp-break`).
- **HUD-DRAW's order in `draw_frame`** (unless turbo): AURA-CAP-UPDATE, the canvas part (`hud_canvas`), `Paint::clock_advance(rdt)` (the
  frame's unclamped dt), `Hud::frame` (LHUD-FRAME: the layout, the density, the hot boxes), `Hud::draw` (LHUD-DRAW), then
  LHUD-CANVAS-GRADE! into `post.grade_desat` (`p[8]`, the M3a carry: the paused scene's grayscale .9 on a .5 s ease-out, outside a
  cinematic; checked by the alloc test, which ends on `p[8]` = 0.9). LHUD-MENU-DRAW is Task 5's.
- The UI clock starts at 0 on frame 0 (startup runs no HUD-DRAW), as the key's.

### Interfaces (what Tasks 4 / 5 / 7 call)

- `Scene.hud: hud::Hud<'d>`: `p: Paint` (the engine), `hot: Hot`, `lay: Lay`, `model: HudModel` (`v: [i64; 200]` = `*hud-sent*`,
  `s: [String; 64]` = `*hud-strs*`, `put_str`), `web: Web` (webhud's state; `sync`, `refused`, `brk`), `sides` (the derived strings),
  `reduced` (`*reduced-motion*`: page get 7) and `insets_lr` (page get 5 / 6): **Task 7 sets these two** from its page values (LHUD-FRAME
  asks the page only when the window size changed); `mouse` (Task 5's pointer).
- `Hud::frame(w, h, dpr, safe_top, safe_bot)`, `Hud::draw(&mut FrameOut)`, `Hud::canvas_grade(cine) -> Option<f32>`. The brief's
  `battle_draw(&mut Paint, &Match, &HudModel, &View)` became these methods: the views read only the model and their own state (never
  `Match`), and need `&mut FrameOut` and the HUD's state.
- `Hud::pause_pointer(mouse, pressed, tap, &mut [(cmd, arg); 5]) -> n`: LHUD-PAUSE-POINTER's commands (1 the cursor to a row, 2 confirm)
  for **Task 5** to apply as WEBHUD-PAUSE-CMD / UI-PRESS-CMD, before the screens.
- `Hud::touch_ink(&mut FrameOut)` (LHUD-FX) and `Hud::fx_update`'s ink adds are ported; **Task 7** draws the deck (lhud-deck.lisp: LHUD-DECK,
  LHUD-DIAL, LHUD-RING, LHUD-PLATE-LINE, the clock tab, LHUD-DECK-UPDATE in the systems where `battle.rs` marks it) and WEBHUD-DECK. Until
  then a deck frame (`*one-hand*` in portrait) reports `look_unported` ("the phone's deck"), and `sync` with `*one-hand*` reports the
  deck's model.
- **Task 5**: WEBHUD-PAUSE's rows come from flow.lisp PAUSE-ITEMS, `*pause-dirty*` and `*menu*` (V17), which the screens own. Until then
  `sync` writes zero rows (a new V19 serial when the pause opens) and the cursor 0: the page's Esc pause shows 止 and the empty strip
  instead of stopping (DIVERGENCES §2, temporary).
- **Task 8**: the prompt's key cap reads `*P1-DEFAULT-BINDINGS*` / `*P2-…*` through BIND-LABEL (`Web::new`); the live bindings and
  PAD-CONNECTED-P (no pads yet: the keyboard's labels) replace them.
- `Paint::with_back(|p| …)` is WITH-PAINT-BACK's scope (`Paint::back` is private now); the hb / hk caps are `hud::paint::HB_FLOATS` /
  `HK_FLOATS`, used by `FrameOut::default` too.

### Kit hooks

`webhud.rs` `webhud_tag`: ICHIGO-HUD-TAG (BUNSHIN x0..x3 by his live clones, counted over `m.hazard` without a list), ICHIGO-HUD-LABEL
("BUNSHIN"), KEN-HUD-LABEL (the current kit's own meter name: KAIHO in the Shikai; the Bankai forms have none, so no tag). Kit meters inherit
the base form's when empty (an empty `Meter` is NIL). Hisagi's / Yamamoto's hooks (HS-HUD-TAG, HS-BK-HUD-TAG, YAMA-BK-TAG, their meter
labels) and Yamamoto's heat strip (LHUD-HEAT) report `look_unported` (M4). AT-STAKE's old-kit branch (KIKON-WORTH) is not ported: every
kit in kits.json has `:core`.

### Checks

- **`duel-tools draw --check` on all 44 M3a scenes: equal, `hb` / `hk` included, bit for bit** (largest error 0 in every array;
  52,143,984 `hb` floats; `hk` is empty in every one of them, as in the key). 0 allocations in every commandless frame and in `draw_frame`
  on every frame from 1 (battle-2005's 7,124 frames and battle-2006's KESSA awakening and clone counts included).
- **Host checks**: lhud-geom.lisp's 58 and lhud-charset.lisp's 5 (`tests/lhud.rs`; the charset test reads the frozen `duel/lisp/lhud-*.lisp`
  tag forms, the port's own string literals in `src/hud/*.rs` instead of webhud / webui.lisp's, and the kits' texts from duel-data), plus one
  check that an extracted animation is MAKE-TWEEN's output bit for bit.
- **`hud_frames_allocate_nothing`**: debug 2519's busiest frame and more, forced into the model every frame after the sync: 0 allocations
  in 298 frames.

### Scenes: checked here and left

- `duel-tools draw` now reads INDEX `all_cmds` and the scene's own `inputs_read`, and **refuses (exit 2) a scene with `devices`, `page`,
  `view`, `focus` or `from_*`** (Task 1 review I-2). Every one of the 17 shell scenes has one of these, so none is checked here (no
  frame-prefix exception):

| Scene | Needs | Left for |
|---|---|---|
| `menus`, `controls`, `pause`, `results-0` / `-1` / `-2`, `sound` | keys (and the menus, the cut, the pause rows) | Task 5 |
| `focus` | a key and a focus loss | Task 5 |
| `settings-saved` | keys and saved settings | Tasks 5 / 8 |
| `pad` | the pad | Task 8 |
| `touch-menus`, `touch-fight`, `touch-fight-dpr`, `touch-hold`, `insets`, `rotate`, `reduced` | touches, page values, a viewport change, reduced motion | Task 7 |

- What no key checks yet: `hk` (0 floats in every keyed scene: only the paint shapes' test card and the transparent scene fill it), the
  pause view, `p[8]`, `with_back`, the touch ink and every portrait-with-deck path.

### Findings

- Everything matched on the first run, which says the engine layer (Task 2) is exact: no float trap of §2 fired.
- **The model's strings are compared by content, not EQ** (`put_str` writes only when they differ; `model_update` remakes the derived
  strings when the label, tag, roster or callout text changed). The derived strings are pure functions of them, so the views are the same.
  One edge differs in principle: WEBHUD-SIDE re-sends a callout when the string object changed even with fewer frames left; two different
  callout literals with equal text in a row would re-send in the Lisp and not here (no data does this).
- The derived strings and the pause rows are written into `String`s reserved at load (64-96 bytes): a longer text grows one once.
  The vertical name column keeps at most 24 words per line (`ov_w`), the tag at most 7 segments (`Segs`), as the Lisp's data needs.
- `lhud-shapes.lisp` (debug 2509's shapes card), the card and its phase-1c rows (2518) and 2519's flame A/B are debug views: not ported.
  `lhud-charset.lisp` is the bake's data (no runtime part): its check is `tests/lhud.rs`, there is no `charset.rs`.
- `duel_sim::math::f_atan2` (atan2f) and `f_floor` (floorf) are new (the deck's angle, the touch ink's, F-FLOOR+).

## 4. The HUD in the renderer (Task 4)

`rs/duel-app/src/render/hud.rs` (new: render.c `r_hud_atlas_new` and r_frame's RP_HUD draws: the baked SDF atlas, the paint stream's two
vertex buffers, their draw), `rs/duel-app/assets/shaders/hud.{vert,frag}.wgsl` (engine/shaders/' copied unchanged), `pipes.rs` (RP_HUD,
RP_COMP_AO), `copy.rs` / `frame.rs` (the counts, the passes), `duel_data::HUD_ATLAS` (new: `hud-font/atlas.r8`, `include_bytes!` next
to `HUD_METRICS`, outside the checksum; duel-data stays embedded, M3A_NOTES §9).

### The split (step 1)

M3a's 660-line `render/mod.rs` (the M3A_NOTES §11 carry) is now one job per file:

| File | Job |
|---|---|
| `mod.rs` | the plugin, the resources, the page's counters (`ready`, `frames_done`, `count_frames`) |
| `copy.rs` | render.c's copy pass: `extract_frame`, `copy_frame`, `Mirror` |
| `gpu.rs` | r_init and r_targets: `Gpu`, `Targets`, `init_gpu`, `prepare` (the meshes' load, the pipelines, the targets, READY) |
| `frame.rs` | r_frame's passes: `duel_frame`, `pipe_of`, the queue and batch draws, `fs_pass` |
| `hud.rs` | the paint stream's atlas, buffers and draw |

The split was a pure move, committed apart. A web-dev page built before it and one built after rendered `stills.py --twice cvc-ik
cine-ko`: all 12 Rust stills are byte-identical between the two builds (`cmp`), and each build's two renders are byte-identical too.

### The pass (render.c's order)

- **RP_HUD** (slot 19, paint.lisp PAINT-INIT): hud.vert / hud.frag, layout `#x4444` (64-byte vertices), swapchain target, no depth,
  alpha blend, no cull. Its groups are RP_UI's (`Kind::Ui`: 1 the size S, 2 an atlas and its sampler), but the atlas is sampled
  **linear** (render.c binds `r_linear` for the SDF, `r_nearest` for ui.lisp's 5x7 font).
- **RP_COMP_AO** (slot 20, paint-shapes.lisp PAINT-SHAPES-INIT): `fs_comp_a` with blend 4 (premultiplied over), the composite's 8
  floats. DEFS now has every slot of render.c's enum (27).
- **The atlas** uploads once in `init_gpu` (R8Unorm, metrics.bin's 1024 x 2048, asserted equal to the file's length).
- **The copy**: `Mirror.nhb` / `nhk` in vertices, clamped to render.c's R_HUD_VERTS 32768 / R_HUDB_VERTS 8192; `nhk` is 0 unless the
  scene is transparent (`p[22]`), as r_frame zeroes it before the upload.
- **The composite pass**: with a back layer, hk draws first into the cleared swapchain, then the scene goes premultiplied over it
  (RP_COMP_AO in place of RP_COMP_A). Then the UI, then hb. S is written whenever any of the three 2D streams is drawn (M3a wrote it
  only with the UI).
- A pipeline that fails to build logs `render: pipeline N failed: …` through `prepare`'s existing loop over DEFS (the overlay's hook).
- `index.html` is unchanged: the HUD sizes from `p[6]` / `p[7]`, the window's physical size.

### Stills (step 3)

`stills.py cvc-ik fx-a cine-ko --twice`, web-dev build, against the frozen dist. cine-ko is added to the brief's two scenarios because
the ko stills' shade is there. Every Rust still is byte-identical over its two renders (24 of 24). Before is M3A_NOTES §9 (and the
pre-split build of step 1, which reproduced those numbers exactly):

| still | SSIM before → after | max | px | what is left |
|---|---|---|---|---|
| cvc-ik intro | 0.7800 → **0.9998** | 103 | 2008 | M3a's ~2,000 px edge residue only |
| cvc-ik start | 0.8204 → **0.9998** | 103 | 2008 | the same |
| cvc-ik w0-0 | 0.8063 → **0.8917** | 236 | 84709 | the speed lines and sparks (the title state, Task 5) |
| cvc-ik w1-0 | 0.2724 → **0.3969** | 245 | 117961 | the same; full-screen speed lines dominate |
| cvc-ik w1-1 | 0.7800 → **0.9039** | 227 | 22040 | the title state |
| cvc-ik w2-0 | 0.2779 → **0.3595** | 243 | 144024 | the impact frame's speed lines |
| cvc-ik w3-0 | 0.2258 → **0.2765** | 246 | 157869 | speed lines |
| cine-ko soul-break-030 | 0.9996 → 0.9996 | 180 | 2012 | the edge residue |
| cine-ko soul-break-090 | 0.9993 → 0.9993 | 102 | 2024 | the edge residue |
| cine-ko ko-012 | 0.9006 → **0.9999** | 63 | 2008 | closed: the K.O. shade and 決着 now draw |
| cine-ko ko-060 | 0.8867 → **0.9993** | 194 | 2019 | closed |
| cine-ko results | 0.4086 → 0.4086 | 242 | 230399 | RESULTS is LHUD-MENU-DRAW (Task 5): the frozen side shows the screen, Rust the fight |
| fx-a hud-battle | (no M3a row) 0.9991 | 107 | 2027 | the edge residue |
| fx-a hud-0, -3, -4, -7, smear-a, smear-b, meteor, guard-break, sig, sp2 | (no M3a row) 0.72-0.82 | 239-245 | 60k-217k | the scenario's debug 2440 (the HUD's handheld states, 2440-2447: the plan's Task 9) is unported on the Rust side (`STOPPED: unported debug 2440`, the fight left where it was), so these frames show another scene; the HUD draws on both sides |
| fx-a ichigo-clones | (no M3a row) 0.9203 | 233 | 15951 | not examined (after the stop above) |

- **No cvc-ik still dropped**; every one rose.
- **The HUD itself is pixel-equal.** In intro, start, w1-1, ko-012 and ko-060, the rows 0-109 (the HUD's band) differ in 864 px. Those
  are the same pixels as the ~2,000 px residue of every M3a still (`soul-break-030` before this task too). That residue is the image's
  one-pixel border (rows 0 and 359, columns 0 and 639: 1,996 px) plus 12 px in columns 1-2 / 637-638 next to the corners: the page's
  edge, not the HUD. So the frozen hb, ported bit for bit
  (§3), draws the same pixels through the same WGSL, and no anti-aliasing difference shows.
- **The ko stills' darker floor (M3A_NOTES §9) is closed**: 0.90 / 0.89 → 0.9999 / 0.9993.

### Checks

- `cargo test -p duel-app`: all pass. New: `pipes::slots_are_the_enum` now wants all 27 slots, the 64-byte layout, and
  `copy::hud_back_layer_only_through_a_transparent_scene`. `tests/alloc.rs` `page_cpu_half_allocates_nothing` now also asserts that the
  copy counted the paint stream: 0 allocations in 3,599 frames, all 3,599 with hb.
- What no scene checks: **the hk draw**. RP_HUD and RP_COMP_AO both build (READY waits on every DEFS pipeline, and page-smoke passes),
  but hk is empty in every keyed scene (§3) and no still has a transparent frame. So hk drawn into the cleared swapchain, with the scene
  blended premultiplied over it, has run nowhere. It follows render.c line for line; the first scene with a transparent frame checks it.

## 5. The screens and the menus (Task 5)

The game's screen flow moves into duel-sim, in FLOW-SCREENS' slot (ruling R30's hook). The menus are drawn by the Lisp menus' port in
duel-look, so the page boots to the title (ruling M3b-R5) and the menus lead to every mode.

### Files

| Path | What |
|---|---|
| `rs/duel-sim/src/screens/{mod,select,set}.rs` | flow.lisp's screens (split by screen: SELECT in select.rs, SETTINGS and CONTROLS in set.rs): FLOW-SCREENS (TITLE, MODE, SETTINGS, CONTROLS, SELECT, the battle's pause, RESULTS, an intro / finish skip), MENU-NAV, CYCLE, SELECT-UPDATE, CONTROLS-UPDATE, PAUSE-KEYS / -LABEL / -DO (no PRACTICE rows: M5), SETTINGS-STEP, onehand.lisp SET-SETTING / SAVE-BINDINGS, webui.lisp WEBUI-COMMAND / UI-PRESS-CMD; the `ScreenInput` trait, `Screens` (the screens' state on `Match.scr`), `UiCmds`, `Msg` (the LOG-MSG lines) |
| `rs/duel-sim/src/keys.rs` | `Keys`: the keyboard by SDL scancode (down, pressed this frame, the focus loss, the window's shape, the page clock), read by the screens (`ScreenInput`) and the human pilots' vpads (`PilotInput`, VPAD-READ! over `Match.binds`) |
| `rs/duel-sim/src/control.rs` | `Bindings` (`*bind-pair*`: REBIND's swap rule, BIND-CODE), ONE-HAND-ON-P |
| `rs/duel-sim/src/flow.rs` | FLOW-UPDATE's order; `FrameInput` (`PilotInput + ScreenInput`); SET-FLOW's cursor and log line; GAME-FRAME's idle clips; `raw_elapsed`, `PageClock::elapsed` (ELAPSED-TIME) |
| `rs/duel-look/src/hud/menu.rs`, `menu_parts.rs` | lhud-menu.lisp: `Menu` (the state), the systems, the pointer, the wash / world, the rails, the cut, LM-ZOOM!, `Hud::menu_draw` (LHUD-MENU-DRAW); the shared devices (key cap, shape glyphs, brush, seal, torn paper, slab) in menu_parts.rs |
| `rs/duel-look/src/hud/menu_front.rs`, `menu_set.rs`, `menu_select.rs` | lhud-menu-front / -set / -select.lisp: TITLE, MODE, RESULTS and the rows; SETTINGS, CONTROLS; SELECT (the back layer, the front, `select_spot`) |
| `rs/duel-look/src/hud/menu_geom.rs`, `menu_data.rs`, `webui.rs` | lhud-menu-geom.lisp (pure), lhud-menu-data.lisp's tables with the menus' palette, animations and paths (tuning.json), webui.lisp's model (`Ui`: V k, the queue, WEBUI-SYNC) |
| `rs/duel-look/src/draw/camera.rs` | MENU-CAMERA (`menu_camera`, `MenuShot`) |
| `rs/duel-tools/src/draw.rs` | drives a scene's keys, focus losses and saved SETTINGS; ruling M3b-R1's mask |
| `rs/duel-app/src/{game,input,main,page}.rs` | the title boot, the keyboard by scancode (`input::scancode`), the mouse and the focus loss, the LOG-MSG lines, OPEN-MANUAL |
| `rs/duel-look/tests/lhud_menu.rs`, `rs/duel-sim/tests/screens.rs` | the host checks (below) |

### FLOW-UPDATE's order and the two hooks

`flow::flow_update` runs, once a frame and never in a rollout:
1. `(incf *ft* rdt)` unless paused;
2. WEBUI-COMMANDS / WEBHUD-COMMANDS: `LookSink::ui_commands(&Match, &mut UiCmds)`, the new hook (default: none). `Scene` drains the menus'
   queue (`Ui::take`, WEBUI-COMMANDS' rule: commands of another screen dropped, one press a frame) and runs LHUD-PAUSE-POINTER while the
   pause is up. The screens apply them (`screens::ui_commands`): the look side only reads the match;
3. FLOW-SCREENS on the frame's `ScreenInput`;
4. the screens' immediate looks applied (`LookSink::frame`), then WEBUI-SYNC / WEBHUD-SYNC (`LookSink::flow_sync`);
5. `*ui-press*` cleared.

Task 3's carry M1 is solved by a serial: PAUSE-DO bumps `Match.scr.pause_rows`, and `Web::sync` writes the rows again when it moved or
the pause opened (WEBHUD-PAUSE's `*pause-dirty*`, which flow_sync's `&Match` cannot clear). The rows are PAUSE-ITEMS', the cursor V17 is
`*menu*`: DIVERGENCES §2's temporary pause row is closed.

`ScreenInput` is the devices, not the brief's predicates: `key_pressed(scancode)`, `pad_pressed(button, pad)`, `back_press`, `tap`,
`focus_lost`, `touch_pause`, `portrait`, `now_ms`. The screens compute CONFIRM-P, BACK-P, PAUSE-P, MENU-UP-P ... from them as flow.lisp
does, so the touch deck and the pads (Tasks 7 / 8) only supply devices, and CONTROLS' capture walks `*bind-keys*` in order. Every method
defaults to no press: the headless tools are unchanged (the gates below).

### Findings

- **A screen's looks are immediate.** A START-MATCH from SELECT or RESULTS starts the intro cinematic inside FLOW-UPDATE. Its caption must
  be the Scene's before WEBHUD-SYNC reads it, or the intro's name column copies the last caption (the first intro after a menu drew its
  reading one 1.5u column off: hb[384] in results-0, controls, settings-saved). So `flow_update` applies the queued immediate calls
  before the syncs, as the Lisp makes them at once.
- **The idle clips are decided before the steps.** GAME-FRAME advances the fighters' clips by RDT when `(sim-running-p)` is false *before*
  ADVANCE-SIM. Deciding it in the drawer (after the frame's steps) advanced them on the frame a K.O.'s skip reached RESULTS (dq at
  results-0 frame 60). They are `LookEvent::AnimAdvance` calls from `flow::frame`'s no-step branch.
- **SELECT's first frame:** the card weights are still 0, so LM-SELECT-GEOM! divides 0 by 0 and the spot is NaN; FL-ROUND of it is 0 in
  Rust, INT_MIN in the native key, and `(max 1 …)` makes both 1. Equal (pause frame 140, results-1 frame 280).
- **The title's ash is stepped and never drawn** (`*lm-ash*` has no reader): ported as state, with its LCG.
- **`*scene-transparent*`** is SELECT's (WEBUI-SYNC): no stage draw, the canvas keeps its alpha (`p[22]`); without it the cosmetic RNG
  ran the stage's ash and diverged.
- **A rollout's LOG-MSG lines** are muted on both sides: rollout.lisp WITH-ROLLOUT binds `*log-mute*`, and the port's lines are looks,
  which a rollout never pushes.
- **The music** goes out as `SoundReq::Music { key, fade }` / `MusicStop { fade }` in `Scene.sounds` for Task 6 (PLAY-MUSIC's FADE: 0.3
  by default, START-MATCH's 0.2; GO-RESULTS' MUSIC-STOP 1.0); the player keeps `*music*` and MUSIC-PLAYING-P.
- Debug 2107 (a state hash line into the log) and 2401-2404 (LM-RESULTS-SCENE: the K.O. into RESULTS, 2404 SELECT with Hisagi) are
  ported; the shell scenes send them.

### Scenes: `duel-tools draw --check --exact`, every array

| Scene | Frames | Result |
|---|---|---|
| `menus` | 701 | equal; on the 24 SELECT frames with Hisagi or Yamamoto on the plaza, 1,116 dq records of their meshes masked and their FX / flame records (22,680 fxa / fxb / ft floats) left out as one contiguous run per stream and frame (M3b-R1, below) |
| `pause`, `results-0`, `results-1`, `results-2` | 121, 211 x 3 | equal (the pause rows, RESULTS' three outcomes, REMATCH / SELECT / TITLE) |
| `controls`, `settings-saved`, `focus` | 321, 301, 241 | equal (K rebound and fought with; saved SETTINGS; the focus loss's pause) |
| `sound` | 71 | equal (its draw frames; the mixer is Task 6's) |
| `page-nozarashi`, `page-ko`, `page-turbo-ik` | 92, 14, 21 | equal, now with their title frames' menus in hb |
| the 44 M3a scenes | | equal, as before |

0 allocations in every commandless, pressless frame of every scene, and in `draw_frame` from frame 1. Left for later tasks: `touch-*`,
`insets`, `rotate`, `reduced` (Task 7), `pad` (Task 8): `undriven_scenes_are_refused`.

**The masking** (the ruling: Hisagi's and Yamamoto's SELECT bodies are M4's). `duel-tools draw` drops the key's dq records of meshes
owned by their kits (`:body`, `:weapon`, `:intro-weapon`) and the `*SHADOW-MESH*` record drawn right after one of them (their shadow).
Their looks also draw FX and flame records with no owner; these are drawn with the body, in fighter order, so on such a frame ours must
be the key with exactly one contiguous run removed per stream (the longest common prefix and suffix cover ours, both compared float by
float). That held on all 24 frames, so Kenpachi's and Ichigo's FX and flames there are still compared.

**The hk path** (WITH-PAINT-BACK, `p[22]`, RP_COMP_AO): SELECT's back layer is the first keyed `hk`. It is equal, bit for bit, in
`pause`, `results-1`, `controls`, `settings-saved` (Ichigo and Kenpachi on the plaza) and `menus` (1,058,496 hk floats there).

### Checks

- `rs/duel-look/tests/lhud_menu.rs`: tests/duel-rules/lhud-menu.lisp's 51 check forms (57 checks: its fit loop runs three window sizes),
  same values and tolerance (0.2 CSS px).
- `rs/duel-sim/tests/screens.rs`: `screens_run_in_flow_screens_slot` (Review Focus 1: a command on the press's frame acts first; the
  pause stops `*ft*` from the frame after the press (the screen effects' timers stopping a frame after the press is shown by `pause`
  and `focus` being equal on every array, fu / p included); RESULTS confirms on exactly the first frame past 2.5 s; `*ft*` is 0 after a rematch
  and after an intro skip), `unported_pick_is_refused` (M3b-R1: PRACTICE on MODE, Hisagi on SELECT: `:back`, the screen stays, one line).
- duel-sim `screens::tests` (the scancodes are tuning.json's, CYCLE, REBIND's swap), `keys::tests` (VPAD-READ!, presses, the focus loss).
- duel-app `tests/alloc.rs` `menu_frames_allocate_nothing`: TITLE, MODE, SETTINGS (a row stepped), CONTROLS, SELECT cycled (its back
  layer drawn), the fight, the pause's TITLE: 0 allocations in 1,466 pressless frames, the cut included.

### Stills (`stills.py menus cine-ko --keys --twice`, release build, against the frozen dist)

`--keys` is new: the looks gate's `menus` scenario walks the menus by keys (stills.py drops key steps by default, Task 9's choice for
the cvc scenarios). Every Rust still is byte-identical over its two renders.

| still | SSIM | max | px | what is left |
|---|---|---|---|---|
| menus select-0 (Ichigo) | **1.0000** | 39 | 2008 | the image's edge residue only (M4 §4): **the hk draw** (SELECT's back layer into the cleared swapchain, the transparent scene premultiplied over it, RP_COMP_AO) matches the frozen page |
| menus select-3 (Kenpachi) | **1.0000** | 66 | 2013 | the same |
| menus select-1 (Hisagi), select-2 (Yamamoto) | 0.9748, 0.9645 | 207, 225 | 8795, 10946 | their bodies are not drawn (M3b-R1, M4) |
| menus title, mode, settings, controls | 0.9982-0.9991 | 46-222 | 5229-6058 | the menus are pixel-equal; the 3D plaza behind them is not: the title's orbit reads ELAPSED-TIME, which is platform.c's seconds since `pf_init` on the frozen page and the page clock's since load on the Rust page, so the orbit stands at a slightly other angle (edges of the moon, the ruins and the fighters). The page clock's origin is Task 9's (as ruling M3b-R2's seed) |
| cine-ko results | 0.4086 → **0.9999** | 60 | 2033 | closed: RESULTS is drawn |
| cine-ko soul-break / ko | 0.9993-0.9999 | | ~2,010 | unchanged (the edge residue) |

### Carries

- **MANUAL** logs `duel manual` and opens `manual.html`, which the Rust dist does not ship yet: build-web.sh's copy of duel/web's page
  files is Task 8's (the plan's file list), until then the row leaves the game for a 404.
- **The prompt's key cap** reads the default bindings (Task 3's `Web::new`); after a CONTROLS rebind the vpad follows, the label not
  yet (Task 8, with the pads' labels). No keyed frame shows it (controls is equal).
- **The title's orbit** (above): ELAPSED-TIME's origin on the page, Task 9.

## 6. Sound (Task 6)

engine/lisp/audio.lisp's toolkit and play API, duel/lisp/sounds.lisp's bank and engine/c/audio.c's mixer, ported into
`rs/duel-look/src/audio/`, and the page's audio device into index.html. Every sound equals the key bit for bit, the mixer's output
equals the key's PCM bit for bit, and the game's frames make the key's call stream.

### Files

| Path | What |
|---|---|
| `rs/duel-look/src/audio/synth.rs` | audio.lisp's toolkit: engine.h `au_rand` (`AuRng`, seeded 0x9E3779B9), the oscillators, envelopes, AU-RENDER, AU-SVF! / -ONEPOLE! / -DRIVE! / -DELAY! / -REVERB! / -FOLD, the elements (noise, whoosh, ping, thump, taiko, gong, shaku, saws), AU-SANITIZE! / -FINISH! |
| `rs/duel-look/src/audio/bank.rs` | the 51 DEFSOUND bodies in slot order (sounds.lisp's 45, then ichigo-look.lisp's 6: duel/MANIFEST's order), `Bank::step` = AUDIO-INIT-SOUND (body, sanitize, finish unless it loops, normalize to its peak) |
| `rs/duel-look/src/audio/music.rs` | sounds.lisp's two music loops (slots 43, 44), apart from bank.rs for its size |
| `rs/duel-look/src/audio/mix.rs` | audio.c: `Mixer` (`play` / `stop` / `alive` / `gain` / `set_volume` / `mix`, `fill` = au_cb's 256-frame chunks), the optional call recorder (`Call`, the `.au` ops) |
| `rs/duel-look/src/audio/play.rs` | `Player`: PLAY-SFX, PLAY-SFX-AT, START-LOOP / STOP-LOOP, the volumes, MUSIC-PLAY / -STOP / -PLAYING-P, flow.lisp PLAY-MUSIC's `*music*`, feedback.lisp's `*hums*`, cinema.lisp SILENCE / SILENCE-END, APPLY-SETTINGS' volume (`settings_volume`); `drain` plays a frame's `Scene.sounds` |
| `rs/duel-look/src/audio/key.rs` | the shell key's `.au` reader (stubs-draw.c's format), `same_calls`, the audio rule's frame count |
| `rs/duel-look/src/scene.rs`, `fx/feedback.rs` | `SoundReq::At` carries its listener (`ear`), `SoundReq::Volume` (SET-SETTING's APPLY-SETTINGS, from `Msg::Setting`) |
| `rs/duel-app/src/bridge.rs` | the page's mixer (a static: the export cannot reach the World), `audio_fill(frames) -> *const f32`, `audio_memory()`, `frames_mixed()` |
| `rs/duel-app/src/{game,main,page}.rs`, `web/index.html` | the bank before the first frame, sounds while they fit in 25 ms of an update (`Game::audio_step`, main.c STARTUP_FRAME_MS), `startup:` after the first game frame (`page::mark_started`), each frame's sounds after it (`Game::play_sounds`), the `perf:` line's `au-frames-mixed`; the ScriptProcessorNode, the silence timer and the unlock listeners |
| `rs/duel-tools/src/draw.rs` | `duel-tools draw` also replays the scene's sound and compares each keyed frame of `<scene>.au` (calls and PCM, bit for bit) |
| `rs/duel-look/tests/audio.rs` | the four tests below |

### Float order and the C math (findings)

- **The noise stream is one.** `au_rng` feeds the 51 syntheses in slot order and then PLAY-SFX's pitch jitter, so the Player takes the
  bank's final state (`sound.au` frame 60's first jitter, 1.0439612865447998, is the stream's first draw after the bank).
- **CL's argument order is kept** wherever a draw sits in an argument (`(au-mix! b (au-fnoise .. (au-rrange ..)) (au-rrange ..) ..)`:
  the noise samples come between the two rranges); multi-argument `*` / `+` fold left.
- **powf(x, 0)**: AU-SWEEP, a glide and a swept AU-SVF! call powf with y = 0 on their first sample. `cl::musl_powf` leaves musl's
  `zeroinfnan(y)` branch out; `synth::powf` adds y = 0 → 1 (also ECL's EXPT of a zero exponent, `expt_zero`, for AU-MIDI's A4).
- `expf` is `cl::expf` (musl's; the `libm` crate's differs); `sinf`, `tanf`, `tanhf`, `floorf`, `sqrtf` are the `libm` crate's, equal to
  musl's on all 51 sounds. AU-MIDI's EXPT of two positive singles is powf (expt.d `ecl_expt_float`).
- **The listener is the camera when the sound is asked for.** SFX-AT reads `*camera*` (its position and forward, the last drawing's)
  during the step; the Player plays after the draw, when the camera has moved. So the request carries `ear` = (x, z, CL ATAN of
  (−fx, −fz): a double atan2 rounded to single). Zeroing it fails `sound` at frame 601, the fight's first positional sound.
- **The volume calls.** APPLY-SETTINGS calls SET-MASTER-VOLUME at boot (after the loads, before the title's music: `Player::boot`) and on
  every SET-SETTING, whatever the row; `Msg::Setting` marks the latter in the look stream, so duel-sim is untouched. The value is the
  VOLUME row's fifth column (`settings_volume`, `m.settings`: Task 8's saved settings land there).
- `*au-ok*` gates PLAY-SFX: before the bank is loaded nothing plays and nothing draws from the stream. The page runs no frame before
  (the frozen page's startup steps all precede START).

### The SDL3 emscripten device (Step 3)

Read from `vendor/sdl3-webgpu/lib/libSDL3.a`'s EM_ASM strings (SDL_emscriptenaudio.c) and measured on the frozen page
(`build/oracle/frozen-dist`, sha256 e35032a7, run.mjs eval of `Module.SDL3`):

| | The frozen page |
|---|---|
| Node | `audioContext.createScriptProcessor(frames, 0, channels)`, connected to the destination; each `onaudioprocess` runs the device's iteration (au_cb pulls `frames` from the 48 kHz stream, `au_mix` in 256-frame chunks) |
| Buffer | **2048 frames** (`scriptProcessorNode.bufferSize`; SDL's `SDL_GetDefaultSampleFramesFromFreq(48000) * 2`) |
| Rate | **48000 Hz** (`audioContext.sampleRate` on the test machine; SDL opens the context at the device's rate and resamples the 48 kHz stream) |
| Suspended (autoplay) | if the context is suspended when the device opens, a `setInterval` of `frames / sampleRate` s (42.7 ms) runs the callback into a silence buffer: the mixer mixes, the output is thrown away, nothing is queued; the timer calls `audioContext.resume()` once `navigator.userActivation.hasBeenActive`; the first `onaudioprocess` clears it |
| Unlock | audio.c `au_install_unlock`: `keydown`, `pointerdown`, `touchend` (capture) resume a context that is not running |
| A hidden tab | the browser throttles the timer (and stops rAF, so no frame asks for sounds): the mixer falls behind the clock, no queue grows |

The Rust page (index.html `startAudio`, after the wasm is up) is that device: a ScriptProcessorNode(2048, 0, 2) pulling
`wasm.audio_fill(2048)` (a pointer into `wasm.audio_memory()`, de-interleaved into the two channels), the same silence timer and the
same unlock listeners. **Deviation:** the context is created with `{ sampleRate: 48000 }`, so the browser resamples instead of SDL's
stream (the mixer's output is the same 48 kHz either way).

### Checks

- `cargo test --release -p duel-look --test audio` (needs `$ORACLE`):
  - `bank_matches_key`: the 51 sounds against `sound/<key>.f32`, bit for bit, from one stream.
  - `mixer_matches_key`: `sound.au` (every frame of 0-2100 keyed, the whole stream) replayed into the Mixer: each play returns the
    recorded voice id, each frame's 800 mixed frames equal the key's PCM bit for bit.
  - `play_calls_match_key`: the game's frames for `sound` and `menus` (keys and commands, the stub's clock, the Player draining each
    frame, the audio rule) make each keyed frame's calls and PCM, bit for bit. menus keys every 3rd frame and drops the calls of the
    others, so its PCM can only come from the game, not from a replay of its `.au`.
  - `suspended_context_does_not_queue` (Review Focus 3; fix round 1): 10 s of a battle's sounds (a positional sfx every 4th frame,
    the music looping) asked for at 60 Hz while SDL's silence timer pulls 2048 frames every buffer's time (output dropped), then the
    resume. Each one-shot is followed by its clock age (samples of page time since it was asked for): one still playing must stand
    at `age x step` (within the one buffer the pulls lag the clock), one whose age is past its end must be gone; at most `AU_NV` voices.
    The mutation, no pulls while suspended (a page that would queue the voices and burst them on the unlock), must fail it, and does
    (a voice alive 470,400 samples after its play, past its 72,000).
- `duel-tools draw --check <scene>.bin` compares the scene's `.au` too: **53 drivable scenes, their sound equal** (calls and PCM bit for
  bit on every keyed `.au` frame: 8,279 frames, 513 plays); the run goes on to the `.au`'s last keyed frame, and a run that misses one
  fails. The 8 scenes refused for touch / pad / viewport / page values are Tasks 7 / 8's. 0 allocations in 39,226 counted frames, the
  Player's drain and the mix included.
- `rs/duel-app/tests/alloc.rs` `sound_path_allocates_nothing`: a CPU fight's frames, each frame's sounds played and the page's
  callback (`audio_fill`, 2048 frames) on the page's mixer: 0 allocations.

### The page

`tools/port/build-web.sh duel-app dist/rs-m3b-t6` from the final code: page-smoke 5/5 (1,007 frames done at virtual 16.9 s, as
M3a's), page-log-check 4/4. The `perf:` line's `au-frames-mixed` rises with the page's callbacks; no audio error (Chrome warns that
ScriptProcessorNode is deprecated, as on the frozen page).

- **Startup (fix round 1).** The bank runs in main.c's budget: sounds while they fit in `STARTUP_FRAME_MS` (25 ms) of an update, at
  least one (main.rs `drive`); under run.mjs's virtual clock, which stands still within a frame, the whole bank runs in one update, as
  the frozen page's whole startup does. `startup:` is printed once startup is done: the renderer ready, the bank loaded, the first game
  frame run (`page::mark_started`), the point main.c's `m_heap_log` prints it (its init steps done: the last DEFSOUND, then START);
  M3a's 12-update `WARM_FRAMES` is gone. Wall-clock startup (run.mjs `startup done`): **2.6 s** after navigation (the frozen page:
  3.25 s).
- **The startup heap** (the controller's ruling: the frozen page's `startup:` heap against the Rust page's at the same point):

  | | `startup: heap` | its wasm memory |
  |---|---|---|
  | frozen dist (e35032a7) | **76.0 MB** (ECL's GC heap) | 128.0 MB |
  | Rust dist, wall clock (3 runs) | **106.4 MB** (the wasm memory: Rust has no separate heap figure) | 106.4 MB |
  | Rust dist, `--fixed-dt` | 105.5 MB | 105.5 MB |

  The Rust figure is above the frozen one, so the gate stays at run.mjs's 110 MB (a concern, reported). First measured at 118.1 MB:
  the music loops held every scratch buffer to their end and AU-FOLD / AU-REVERB! made a second buffer of the sound's length. Now
  each scratch buffer is made at its first use and freed after its last, AU-FOLD folds in place and AU-REVERB! runs its combs and
  allpasses in one pass per sample (the same float operations in the same order: all 51 sounds still bit for bit). M3a's figure, 89.5
  MB, was taken 12 updates in, before any of this.
- **A known difference, not compared:** SDL3 opens the device paused (`SDL_OpenAudioDeviceStream`, SDL_audio.h) and audio.c resumes it
  only in AUDIO-INIT-END, so the frozen page's `au_frames_mixed` starts after the bank; the Rust page's callbacks mix silence from
  `startAudio` on.

## 7. The touch deck and the phone values (Task 7)

The one-thumb controls (engine/lisp/touch.lisp, duel/lisp/onehand.lisp, lhud-deck.lisp, webhud.lisp WEBHUD-DECK, HUD-STICK), the core
system's touch branches (core-sim.lisp's five `// port: touch stub` sites) and the page values a phone reports, driven in `duel-tools
draw` by the key's fingers, page codes and viewport changes, and on the page by Bevy's touches.

### Files

| Path | What |
|---|---|
| `rs/duel-look/src/touch/touch.rs` | touch.lisp: the recogniser (`Touch`, `GestureConfig`), plain data and pure steps |
| `rs/duel-look/src/touch/onehand.rs` | onehand.lisp: DECK-LAYOUT / DECK-UPDATE (`Deck`, `*scene-scale-cap*`), APPLY-SETTINGS' recogniser part, ONEHAND-FRAME's recogniser part, TOUCH-READ-BEGIN, TOUCH-BUTTON, SWITCH-FLICK-P, RV-READY-P |
| `rs/duel-look/src/touch/mod.rs` | `PageValues`; `Fingers` (SDL3 emscripten's finger events and platform.c's slots and queue, shared by the page and the tool); `TouchDeck`, the frame's device (`Keys` + the deck): `PilotInput` (ONEHAND-FRAME as `poll`, P1-READER) and `ScreenInput` (TAP-P, TOUCH-PAUSE-P, `*back-press*`) |
| `rs/duel-sim/src/thumb.rs` | `Match.thumb`: what the sim and the look read of the deck, written only by the device |
| `rs/duel-look/src/hud/deck.rs` | lhud-deck.lisp (LHUD-DECK-UPDATE, LHUD-DECK, LHUD-FACE, LHUD-DIAL, LHUD-RING) and lhud-plate.lisp LHUD-PLATE-LINE |
| `rs/duel-look/src/hud/clock.rs` | LHUD-CLOCK's clock tab (the pause chip) |
| `rs/duel-look/src/hud/webhud.rs` | WEBHUD-DECK (V4-V13, V30-V43) |
| `rs/duel-look/src/canvas.rs` | HUD-STICK (ui.lisp %RING) and ichigo.lisp ICHIGO-DECK (KESSA's dots); Hisagi's :deck hook is `look_unported` (M4) |
| `rs/duel-tools/src/draw_dev.rs` | the tool's devices (keys, fingers, focus, page codes 0 / 1 / 3-7 / 10-20, `view`, `css`) and the human vpad recorder |

### How a frame reads the thumb

- **The slot.** The Lisp runs ONEHAND-FRAME in GAME-FRAME after the frame's debug commands and SCREEN-FX-UPDATE, before FLOW-UPDATE.
  `PilotInput::poll` (default: nothing) is called there in `flow::frame`. TouchDeck's poll: the back gesture (code 1), DECK-UPDATE (its
  key: the window, the density, the hand, the mode, codes 3 / 4 and UI-SCALE with `*ui-min-css*`), the recogniser's flags from P1's
  state (rest-up-ok, up-hoho with PERFECT-UP-P, press-tap), 爆's hold, TOUCH-POLL, TOUCH-TAKE! outside a running match, the gesture's
  combat log line, then `Match.thumb`.
- **`Match.thumb`** carries CORE-TOUCH-SP-P (`sp`) to the sim and the deck's snapshot (rect, line, chips, glyph, origin, chip 7) to the
  look (WEBHUD-DECK at the frame's sync, HUD-STICK after the steps, the menus' tap). TOUCH-ACTIVE-P, the origin and the line move only in
  the poll, so `sp` is the Lisp's live recogniser in every step and rollout of the frame. P1's read rewrites it (a Burst spends the
  contact: the stick's resting ring).
- **P1's read** (P1-READER): TOUCH-READ-BEGIN, then VPAD-READ! with the keyboard's inputs ORed with TOUCH-BUTTON's (in the vpad's
  order) and the stick `(0 + touch-sx) + dir`, as `(+ (pad-lx 0) (touch-sx *touch*))` makes it (a `-0.0` from `touch-sy` becomes
  `+0.0` there, and the `.vpad` compare would see it). TOUCH-BUTTON only reads, so its four answers are taken before the vpad is lent
  out (`Vpad::read`, input.lisp VPAD-READ!, is generic now; `Keys::read_vpad_with` passes the extra inputs).
- **Rollouts.** The stand-in brain calls P1-READER in a rollout (DIVERGENCES §1's leak), so `rollout_read` is the whole read,
  TOUCH-TAKE! included: a rollout read takes the live recogniser's pulses, as the Lisp's does.
- **FIGHTER-SP-HELD** is `SpHeld { No, Rearm, Held }` (NIL, :REARM, T; the trace's B line prints them so). CORE-NOTE-START! starts an
  NS / AS segment :REARM for P1 on the thumb pad; CORE-HOLD-STEP holds it on a new SP-zone touch and returns T that step (fighter.lisp's
  OR stops there); CORE-CONFIRM-FRAMES is `*core-kikon-confirm-touch*` (:DASH = KIKON-FOLLOW-WAIT: knob `OrDash`) for P1 one-handed.
- **ONE-HAND-EFFECTIVE-P** in the debug commands (2500-2505, 2495, 2504) reads `Settings.portrait`, the window's shape the driver writes
  before each frame. On the tools' 640x360 / 1280x720 windows with no coarse pointer it is NIL, as before.
- **The page values**: code 0 at ONEHAND-INIT (`TouchDeck::init`), code 1 each frame (one-shot: `end_frame` zeroes it), codes 3 / 4
  in DECK-UPDATE and the scene's safe insets, codes 5 / 6 / 7 by the HUD when the window's size changes (LHUD-FRAME's cache:
  `Hud::frame`'s `PageValues`). `*scene-scale-cap*` is DECK-UPDATE's (`min(1, sqrtf(1.6e6 / (w h)))` with a coarse pointer or one hand:
  0.8397019 at 1024x2216, the key's `inputs_read`); the driver puts it in `SceneInputs` before the draw.

### The tool

- `draw --check` drives fingers (`devices.env`'s DRAW_TOUCH strings, checked against `devices.touch`), page codes 0, 1, 3-7 and 10-20,
  `view` and `css`, in the stub's pump order (the view, a focus loss, the keys, the fingers stamped with the previous pump's clock;
  TOUCH-NOW the pump's `f[10]` x 1000).
- Refused (exit 2): the pad (Task 8), page codes past 20 (the bindings: Task 8), a `from_*` key other than `from_script` /
  `from_looks` (review M2), a dropped script step other than insets' `gamePage.testInsets` (its values are the page codes 3-6 from the
  start).
- `inputs_read` (review M3): every entry is read; the fixed inputs must agree between them, and the run's own start and end readings
  (the scale cap and one-hand live) must be the key's set.
- **The human vpad**: when the key has `<scene>.vpad`, every read of a human side (P1-READER / P2-READER, rollouts included) is
  compared as it is made, record by record, byte for byte (frame, `*match-tick*`, side, the buttons' bits, the stick's bits), and the
  whole run must make every one of the key's reads. All 56 scenes with a `.vpad` are compared.
- A frame after a finger event is left out of the allocation count too: the menus queue a tap's press at the draw and the screens take
  it the next frame (a SELECT entry, a card's respawn).
- **The touch scenes' SELECT taps** (the lead's ruling on M3b-R1, pre-review): `duel-touch.json` and the looks gate's `mobile` tap
  195,600 on SELECT, where the Lisp menus put Hisagi's card, and M3b-R1 refuses his confirm, so those keys could not be compared whole.
  gen.py's new scene key `touch_xy` ([F0, F1, x, y]: the script's touch events in frames F0..F1 at x y instead) moves the three SELECT
  taps of touch-fight, touch-fight-dpr and touch-menus to 195,230, Kenpachi's card: P1 picks Kenpachi, confirms him, P2 confirms his
  own. Those three scenes were re-keyed from the frozen image (`gen.py draw touch-menus touch-fight touch-fight-dpr`); every other key
  file is byte-identical (`.bin` / `.au` / `.vpad` / meshes.json sha1s compared before and after), and the three `.vpad`s are too.
  touch-menus' match now starts from SELECT (`duel match seed 1 VS-CPU KENPACHI vs ICHIGO NORMAL`).

### Scenes (`duel-tools draw --check --exact`)

| Scene | Result |
|---|---|
| `touch-hold` | equal, every array and 328 vpad reads (Review Focus 2) |
| `rotate` | equal, every array and 479 vpad reads (Review Focus 5: ROTATE TO PORTRAIT, the relayout both ways) |
| `reduced` | equal, every array and 660 vpad reads (code 7: the HUD's transitions at their ends) |
| `touch-fight`, `touch-fight-dpr` | equal, every array, every frame (1,021 keyed frames), the sound (1,021 `.au` frames, 35 plays) and all 1,680 vpad reads |
| `touch-menus` | equal, every array and the 81 vpad reads, to frame 801 (268 keyed frames: the taps through the menus, SELECT on Kenpachi, the intro skipped by a tap, the fight); debug 2100 at 804 is Task 9's (carried) |
| `insets` | frames 0-68 equal, every array; debug 2700 (a page probe) at 69 is Task 9's (carried) |
| `pad` | refused (Task 8) |
| the other 56 | equal, as before, now with their `.vpad` compared |

0 allocations in every compared scene's commandless, pressless frames and in `draw_frame` from frame 1. The portrait band and the
scene scale at a real DPR (M3a's carry) are proven by touch-fight-dpr (1024x2216 at 2.625: `fu` and `dq` equal): camera.rs needed no
change.

### Debug commands

2495 (LHUD-SCENE with the intro: `reduced`), 2106 (`*perf-log*`'s toggle: no state the sim or the draw reads) and 2393 (P1 and P2
2.2 m apart, the vpads cleared; refused as unported without fighters) are ported here, ahead of Task 9's list, because the touch
scenes send them before their fights.

### Checks

- `rs/duel-look/tests/touch.rs`: tests/touch-test.lisp's 95 check forms, same rows and values (100 checks run: the routes' form six
  times, as the Lisp prints).
- duel-sim `vpad::tests::device_read_is_injection`: input-test's device section (7 checks; the file's 33 all ported now).
- duel-tools `draw_dev::tests::unresolved_sources_are_refused` (review M2: a `from_*` INDEX does not resolve, a dropped step, the pad,
  a binding code: exit 2); duel-look `touch::tests::fingers_as_sdl_and_platform` (SDL's and platform.c's finger rules).
- `rs/duel-tools/tests/draw.rs`: `touch_vpad_matches_key`, `touch_released_across_pause_and_cine`, `rotate_mid_match_relayouts`,
  `phone_values_scenes_match`; `undriven_scenes_are_refused` keeps `pad`.
- duel-app `tests/alloc.rs` `touch_battle_frames_allocate_nothing`: a one-handed fight at 390x844 with a coarse pointer through the
  page's path (taps in both zones, flicks, a rest and a drag, 爆, the pause chip, Esc): 0 allocations in 1,799 frames with the deck drawn.
- Sim gates: replay 22 OK, `--live` 20 OK, `cvc --check` 88 lines equal.

### Left

- The page's touches go through `Keyboard::touch` (Bevy's `TouchInput`, CSS px over the window's client size, stamped at the page
  clock; since §11 through `Game::touch`, stamped from the clock's origin); the page values stay the defaults until Task 8's bridge (pwa.js's `gamePage`) fills `TouchDeck.page`, and the wake lock
  (`TouchDeck.wake`) is its to send. Whether the frozen page's SDL also synthesizes a mouse click from a touch (SDL_HINT_TOUCH_MOUSE_EVENTS)
  is Task 9's page parity to see (duel-touch's row).
- `*auto-render-scale*` (a coarse pointer turns it on; r_timing's GPU-time ladder): not ported, the render scale stays 1 (the key's).
- **Carried to Task 9:** debug 2700 (insets is compared to frame 68) and debug 2100 (touch-menus is compared to frame 801), both on
  Task 9's list; once they land, those two scenes can be compared whole.

## 8. Saving, CONTROLS and the pads (Task 8)

The saved SETTINGS, CONTROLS bindings and learned tables through the frozen page's own `gamePage` protocol (duel/web/pwa.js, shipped
unchanged), the page values a phone reports, and the gamepads as the frozen page's SDL3 maps them (ruling M3b-R3).

### Files

| Path | What |
|---|---|
| `rs/duel-sim/src/settings.rs` | onehand.lisp's page half: ONEHAND-INIT's reads (`init`, its `duel page: …` line), SETTING-FROM-PAGE, APPLY-SETTINGS' camera, SET-SETTING, LOAD-BINDINGS / SAVE-BINDINGS (moved from screens/set.rs), BIND-PAGE-KEY / BIND-FROM-CODE, the page codes |
| `rs/duel-sim/src/pads.rs` | platform.c's pad state (`Pads`: pf_pad_update's dead zones, LT / RT as buttons 16 / 17, PAD-PRESSED per pump, pf_pad_added's slots), PAD-BUTTON, and SDL3 emscripten's map of a `navigator.getGamepads()` entry (`W3cPad` -> `SdlPad`: the joystick backend's button / hat / trigger handling, the `default,*` gamepad mapping, SDL_GetGamepadButton / -Axis's ranges) |
| `rs/duel-sim/src/cpu/{mod,fq}.rs` | `Search.page_io` (`PageIo`: pf_page_get / pf_page_set): PAGE-GET / PAGE-SET go to the page bridge when set, else the map; `Search.learn` gone (below) |
| `rs/duel-sim/src/control.rs` | `Bindings.pb` (each row's pad button as platform.c's index) and `Bindings.extra` (the defaults' second pad input: both players' awaken `(:pad :back)`, which CONTROLS never touches) |
| `rs/duel-sim/src/keys.rs` | `Keys::read_vpad_with` ORs each row's pad buttons on pad SIDE (P1-DOWN-P / P2-DOWN-P) and takes the stick |
| `rs/duel-look/src/touch/mod.rs` | `TouchDeck.pads`: `ScreenInput::pad_pressed`, P1-READER's stick `(+ (pad-lx 0) (touch-sx))`, P2-READER (pad 1, its stick); `PageValues.render_scale` deleted |
| `rs/duel-look/src/hud/webhud.rs` | KEY-PROMPT's cache: the prompt's keys per side x device from the live `Match.binds`, made again only when they change; the pad's names when PAD-CONNECTED-P (`Scene.pads`) |
| `rs/duel-look/src/hud/menu.rs` | `pad_pressed`: LM-INPUT-STEP's pad branch (`MenuInput.pad`) |
| `rs/duel-app/src/bridge.rs` | the page half (`page_get` / `page_set` over `globalThis.gamePage`, wasm-bindgen `js_namespace` with `catch`; natively a per-thread map; `PAGE_IO`) and the pads half (`pads_buffer`, `read_pads`) |
| `rs/duel-app/src/game.rs` | `Game::on_page` (the page's game: `Search.page_io` set, ONEHAND-INIT over the bridge); each frame run on the page: codes 1, 3-6, 7 and the pads; the wake lock (set 0) on a change; `Scene.pads`, `MenuInput.pad` |
| `rs/duel-app/src/main.rs` | the page's game is `Game::on_page`; MODE's MANUAL is `gamePage.set(1, 1)` (pwa.js opens manual.html) |
| `rs/duel-app/web/index.html` | `<!--@HEAD@-->` (head.html's manifest, meta tags and pwa.js before the game), `viewport-fit=cover` (the frozen shell's: env(safe-area-inset-*) needs it), the rAF tick's raw `getGamepads()` copy |
| `tools/port/build-web.sh` | for duel-app: duel/web's files (pwa.js, sw.js, manifest.webmanifest, the four icons, manual.html) beside index.html, head.html spliced in, sw.js's `@FILES@` / `@VERSION@` filled as build.sh fills them, after the gzip, but for one rule: `index.wasm` is left out of `@FILES@` (the lead's ruling, fix round 1: index.gzip.wasm ships and is what the page loads; the Artifact cannot carry the 39 MB index.wasm, and one missing file makes `cache.addAll` reject, so the app would never install; DIVERGENCES §2) |
| `tools/run.mjs` | `RUN_STORAGE=FILE`: localStorage items put in place before the page's scripts (a run started from another run's storage) |
| `tools/port/page-log-check.sh` | row 5, the saved data |
| `rs/duel-tools/src/draw{,_dev}.rs` | the pad (DRAW_PAD, as stubs-draw.c), the saved page codes 10-20 and 20000-20199 into `Search.page`, then `settings::init` (the tool's own settings loop gone); nothing is refused for a missing driver now |

### The page protocol

- **One store, two backends.** The sim's PAGE-GET / PAGE-SET (`cpu::fq::page_get` / `page_set`) were already the fq tables' (M2). With
  `Search.page_io` set (the page's game), each call goes to `gamePage` at once, in the order the sim makes it: pwa.js commits an fq
  table on `set(base, n)` after its entries, so the order is the protocol. Without it (the tools, the tests, `Game::new`) the map is the
  page, as before: the replay and cvc gates do not change.
- **ONEHAND-INIT** (`settings::init`, START-GAME before GO-TITLE): `*coarse*` (get 0, the device's: `TouchDeck::init`), every SETTINGS
  row through SETTING-FROM-PAGE (a value naming no option, 0 included: the row's default), APPLY-SETTINGS' camera, LOAD-BINDINGS
  (side, row, key then pad: REBIND swaps, so the order is the Lisp's; a code checked against the list's length before it becomes an
  index, so 257 is junk, not key 1). Its line `duel page: coarse NIL hand LEFT settings (0 0 2 2 1 0 0 0 0 0 2)` is settings-saved's
  `.log`'s line; the page prints it. The bank's volume is read after it (`audio_step`).
- **APPLY-SETTINGS' other parts** are the look side's and already read `Match.settings`: HAND, tap split, flick (the deck's poll), the
  VOLUME (`Msg::Setting`, the boot), PERFECT HINT (canvas). The three ASSIST rows (AUTO GUARD / COMBO / BREAK) keep their places and
  are read by nothing, as in the frozen Lisp.
- **LEARNING CPU** (a port bug found here): FQ-ATTACH! reads `(setting :learn)`, `*setting-ix*` itself; the port read `Search.learn`,
  a field nothing ever set, so LEARNING CPU OFF did nothing. It now reads the row (`Settings::learn_on`); the default is ON, as before,
  so no gate moves.
- **Each frame run on the page**: get 1 (one-shot in pwa.js: asked once per frame run, never in an update that runs no frame), 3-6,
  7; the wake lock `set(0, 0|1)` when ONEHAND-FRAME's `*wake*` changes (from NIL); MANUAL `set(1, 1)`. `set_str` (pf_page_set_str)
  has no caller in duel/lisp: not ported.
- **`PageValues.render_scale`** was never fed: pwa.js has no such code, and `*render-scale*` moves only by `*auto-render-scale*`'s
  GPU-time ladder (a coarse pointer turns it on). The field is deleted; the ladder is DIVERGENCES §2's temporary row.
- **The page codes** (`settings::PG_*`, onehand.lisp's defconstants) are the protocol's numbers, written once in settings.rs with their
  Lisp names, as set.rs had them (10 + i, 20000); they are not tuning data, so no re-extraction (the pin stays 3ddcd77c9a34edf5).
- **Saved data is per origin (ruling M3b-R4).** The Rust page speaks the frozen protocol unchanged, so on one origin a player's SETTINGS,
  bindings and learned tables carry over between the two builds. Each Artifact is its own origin, though: the Rust playtest page does
  not see what the Lisp playtest page saved, and starts from the defaults (for the lead to tell the user).

### The pads (ruling M3b-R3)

- **The chain**, as the frozen page's SDL3 builds it (SDL-webgpu@971edb04, the commit vendor/ is built from):
  `navigator.getGamepads()` -> emscripten's joystick (a "standard" pad of 16+ buttons: the d-pad W3C 12-15 a hat, up over down and left
  over right in the update; the triggers 6 / 7 axes 4 / 5 from their analog values `(Sint16)(32767 (2v - 1))` when the browser gives 4
  axes (Chrome), else its axes 4 / 5 (Firefox); the other buttons in order) -> the `default,*` mapping (`a:b0 b:b1 back:b6 … start:b7
  x:b2 y:b3`) -> SDL_GetGamepadButton / -Axis (a trigger's -32768..32767 onto 0..32767 in floats) -> platform.c pf_pad_update (0.2 radial
  stick dead zone, +Y up; 0.05 trigger dead zone; LT / RT past 0.5 are buttons 16 / 17).
- **W3C -> platform.c button**: 0-3 -> 0-3 (A B X Y), 4 -> 9 (LB), 5 -> 10 (RB), 6 / 7 -> 16 / 17 (LT / RT), 8 -> 4 (Back), 9 -> 6
  (Start), 10 / 11 -> 7 / 8 (the sticks), 12-15 -> 11-14 (the d-pad), 16 -> 5 (Guide). `pad_map_is_sdls` reads the mapping string out of
  vendor/sdl3-webgpu/lib/libSDL3.a and the enums out of vendor's SDL_gamepad.h; the joystick backend's reindexing is code, not data, so
  the test writes it from SDL_sysjoystick.c (vendor/ holds only the headers and the library).
- **Slots** (pf_pad_added): a new pad takes the lowest free slot and keeps it until it is unplugged; pads appearing in one frame take
  slots in their W3C order (SDL takes them in event order). Pad 0 is P1's, pad 1 P2's (P1-DOWN-P / P2-DOWN-P); the menus read any.
- **Transport**: index.html's rAF tick copies each pad's raw state into `bridge::pads_buffer` (4 records of 62 f64: no allocation on
  either side, no web-sys feature, no wasm-bindgen snippet file to publish); the frame maps it.
  A `getGamepads` that throws (a SecurityError under a denied `gamepad` Permissions Policy: an Artifact in a cross-origin iframe) turns
  the pads off for good, as emscripten's emscripten_sample_gamepad_data does (libhtml5.js), and the tick always counts the frame and
  re-arms (fix round 1; page-smoke row 2 makes it throw at 0.5 s and wants its 900 frames).
- **What reads them**: the screens (PAD-PRESSED: `ScreenInput::pad_pressed`, CONTROLS' pad capture), the human vpads (each row's
  CONTROLS button, the awaken row's `(:pad :back)`, the d-pad rows into the stick's directions, the left stick added: P1's before the
  touch stick, as `(+ (pad-lx 0) (touch-sx *touch*))`), LM-INPUT-STEP (`MenuInput.pad`) and WEBHUD-PROMPT (the pad's key names while
  the side's pad is connected).
- **Not ported**: SDL's joystick-level filters (an axis held at its first value until it moves 409 units, events dropped while the
  window has no keyboard focus, a Windows unmapped pad's axis-9 hat): DIVERGENCES §2.

### Scenes (`duel-tools draw --check --exact`)

| Scene | Result |
|---|---|
| `pad` | equal, every array and frame (301 keyed), the sound (301 `.au` frames, 15 plays) and all 509 vpad reads; removing `MenuInput.pad` fails it at frame 60 (hb), the prompt's pad names at frame 522 (hb) |
| `controls` | equal, every array, 340 vpad reads (driven since Task 5; now through settings.rs's saves) |
| `settings-saved` | equal, every array, 680 vpad reads (now loaded by `settings::init`, the tool's own loop gone) |
| the other 58 | equal as before (insets to 68, touch-menus to 801: Task 9's) |

`controls` and `settings-saved` passed before this task (Task 5 drove their keys and the tool read codes 10-20 itself), so the brief's
step 1 RED for them could not fail; `pad` was refused (exit 2). The prompt's rebind label is not in any key (no keyed frame shows an SP
prompt after the rebind), so a host test pins it.

### Checks

- `rs/duel-sim/tests/settings.rs`: `saved_settings_roundtrip` (every row and binding moved and saved, read back by a fresh boot; the
  boot line for nothing saved and for settings-saved's page), `saved_junk_reads_as_default` (Review Focus 4: past the options, negative,
  257 for a u8 trap, 2^20; a range check made after the cast fails it).
- `rs/duel-sim/tests/pads.rs`: `pad_map_is_sdls` (each W3C standard button against vendor's mapping string and enums; PAD-BUTTON and
  screens' `pad::*` against the header), `pad_axes_hat_and_slots` (the stick and trigger arithmetic, the hat's precedence, PAD-PRESSED,
  the slots).
- duel-look `webhud::tests::prompt_keys_follow_rebinds`; duel-tools `saved_and_pad_scenes_match`; duel-app `tests/alloc.rs`
  `page_bridge_and_pads_allocate_nothing` (the page's game, the bridge's per-frame reads and `read_pads` with a pad playing a human
  Kenpachi, Start's pause: 0 allocations in 1,799 frames).
- `tools/port/page-log-check.sh` row 5 (the frozen and the Rust page's `soulduel.*` after the same SETTINGS / CONTROLS changes: 35
  items, equal; the Rust page from the frozen storage: `duel page: coarse NIL hand LEFT settings (0 0 2 2 1 0 0 0 0 0 0)`, J 0 P1 moves,
  K 3, `duel camera CAMERA  BEHIND`).
- MODE's MANUAL on the Rust dist: `duel manual`, then the page is `/manual.html` ("SOUL DUEL NEXT 說明"), no 404 (a one-off run.mjs run;
  run.mjs's virtual clock then times out on manual.html, which has no GPU device to start it).
- Gates: workspace 348 passed / 0 failed / 3 ignored; replay 22 OK, `--live` 20 OK, `cvc --check` 88 lines; `draw --check --exact` 61
  of 61 scenes (insets to 68, touch-menus to 801, kessa-getsuga at the 1e-5 tolerance as before); page-smoke 5/5 (startup 105.6-106.5
  MB, peak 106.8 MB, under the 110 gate); page-log-check rows 1, 2, 4, 5 PASS. Row 3 timed out on wall time (run.mjs `--timeout
  1400`) twice, its lines equal as far as it got (ticks 1618, 1363 of 2099; empty diffs), on a machine at load average 30-60 from
  another user's training job; Task 7's dist (`dist/rs-m3b-t7-fix`, before this task) run the same way at the same time timed out too
  (tick 1449, empty diff), so the timeout is the load's, not this task's. To rerun on a quiet machine.

### Left

- The pads are proven against the key (`pad`: one pad, its buttons) and natively (the map, the stick, the slots); no run.mjs row presses
  a real `navigator.getGamepads()` pad (headless Chrome has none). A pad on a phone or desktop is the user's playtest.
- The wake lock (set 0) goes out only with a coarse pointer (pwa.js ignores it otherwise): no desktop row sees it; the code path is
  `Game::frame`'s, checked by reading.

## 9a. The page's parity, part 1: the debug commands and run.mjs (Task 9a)

Task 9's Steps 1 and 2. Steps 3-5 (page-log-check rows 6-9, the page's carries in index.html / main.rs, the startup measure) are Task
9b's, after Task 8.

### The commands (`rs/duel-sim/src/debug.rs`; the in-scope scripts' set recomputed at c547453b)

`looks_scenarios()` and `tests/scripts/{duel-flow,duel-mobile,duel-mobile-insets,duel-touch,duel-touch-left}.json` send 45 distinct
commands; at the base 16 of them had no arm (2100, 2305, 2306, 2308-2310, 2440, 2443, 2444, 2446, 2447, 2700-2702, 2704, 74007).
Every one now has one:

| Command | Lisp | Covered by |
|---|---|---|
| 2100 | `*skip-cines*` toggled, SKIP-CINE when it turns on (two in a row release a held cinematic) | host `debug_2100_toggles_skip_cines`; keyed: touch-menus (804, 807), insets |
| 2106 | `*perf-log*` (render.c's `perf:` line): a no-op here, the Rust page's own `perf:` line runs always (DIVERGENCES §2) | host `debug_2106_and_2107` (the state hash unchanged) |
| 2107 | the state hash line while P1 lives (ported in M3a) | host `debug_2106_and_2107` (the line, and none without P1); keyed: menus, controls, settings-saved |
| 2305, 2306, 2308, 2309, 2310 | FORCE-SPECIAL 5 / 6 / 8 / 9 / 10: Kenpachi vs an idle Ichigo at 7 / 3.5 / 4 / 5 / 5 m, FORCE-CMD `sp1` (the Shikai's: NIL, nothing starts), `breaker` into P2's held guard, `sig`, `sp1`, `sp2` | host `force_special_scenes` (the move each starts, 2306's guard). No draw key scene sends them (fx-a's stills: the looks gate) |
| 2393 | the fighters 2.2 m apart, vpads cleared (ported in Task 7) | host `debug_2393_places_or_refuses`; keyed: touch-fight(-dpr), touch-menus, insets |
| 2401-2404 | LM-RESULTS-SCENE (ported in Task 5). **The plan's "2400-2402 / 2403 Hisagi" is one off**: in debug.lisp 2400 is `*god*`, 2401-2403 are the three outcomes, 2404 is SELECT with P1 Hisagi; no in-scope script sends any of them | keyed: results-0/1/2; 2404: host `debug_2404_selects_hisagi` and duel-sim `tests/screens.rs` `results_scene_hisagi_refused` (M3b-R1: the confirm plays `:back`, logs `duel: HISAGI is not ported yet (M4)` once, SELECT stays) |
| 2440-2449 | LHUD-REVIEW, whole (k 0-9; the scripts send 0, 3, 4, 6, 7) | host `lhud_review_states`; keyed: touch-menus (0, 3, 4, 6) |
| 2700, 2701, 2702, 2704 | PORTRAIT-TEST: 1 / 3 PLACE 24 / 1 m, 2 P2 4 m to P1's left facing him; 0 and 4 are the drawer's (below) | host `portrait_tests`; keyed: insets whole, and `portrait_probe_lines_match_key` |
| 74007 | ICHIGO-TEST 7 (`*ichigo-tests*` row 7, read from duel-data's tuning.json `*ICHIGO-TESTS*` when the command runs: KESSA with 3 `:debug` clones 8 m from Kenpachi; the other rows stay unported) | host `ichigo_test_7_three_clones`; keyed: touch-menus |
| 2495 | LHUD-SCENE with the intro (ported in Task 7) | keyed: reduced |

- **FORCE-CMD** goes through `fighter::try_kit_command`, TRY-COMMAND's T clause taken out of `Cmd::Q`'s arm (Q calls it with `q`: the
  replay and cvc gates are unchanged). The other FORCE-SPECIAL k (retired kits', 7 / 11 / 13 / 14 / 65, the no-op k) and the narrower
  ranges inside 2300-2399 (2320-2329, 2390-2391) stay unported; 2393 without fighters is refused by its own arm (the Lisp's PLACE errors),
  never handed to FORCE-SPECIAL.
- **ICC-SRC `:debug`**: `ichigo::clones::Src::Debug`; ICHIGO-NS-CLONE-P is a `member` of `:ns-a :ns-b`, so `ns_clone_p` now tests
  those two (it was `is_some`). No gate trace makes a debug clone: replay / cvc unchanged.
- **The portrait probes** (`rs/duel-look/src/draw/probe.rs`): 2700 and 2704 are `LookEvent::PortraitProbe` / `PortraitConsing`, run at
  the frame's `frame_begin` (the debug commands' place: the camera as the last frame left it). Their lines are `Msg::FrameLine`,
  `Msg::FrameBoxes`, `Msg::PortraitConsing` (plain data, formatted by `Display` when the page prints them). FRAME-PROBE-STEP runs at the
  end of `draw_frame` inside SLOW-DRAW (the drawn places), counting only (0 allocations). `Band` carries `*band*` [2] / [3] (`hb`, `pt`)
  now. 2704 runs %PORTRAIT-CAMERA (split out of `duel_camera_portrait` as `portrait_camera`, behaviour unchanged) and %PORTRAIT-DOLLY
  100 times each on the live camera state, as the Lisp does: the key's next boxes line shows it (`eye -3.70 2.00 5.43`). Its bytes are
  the port's 0, not ECL's 312 / 808 (DIVERGENCES §2). `*text-min*` stays 1000 / NIL: only debug-hud's words (2104, turbo) note a glyph
  size, and the port draws neither.
- **`draw --log`** (duel-tools) prints the frames' LOG-MSG lines after the result: `portrait_probe_lines_match_key` compares insets'
  14 probe lines with the key's insets.log, line for line.

### Carries closed

- **insets and touch-menus whole** (`phone_values_scenes_match`, every array, every frame, every vpad read): insets 821 keyed frames,
  929 vpad reads, 11 sound plays; touch-menus 501 keyed frames, 719 vpad reads, 9 plays. Both 0 allocations in commandless frames and in
  `draw_frame` from frame 1.
- **Debug 2509, 2518, 2519** (the paint shapes' card, the HUD's still mode, its consing line): no in-scope script sends them; left
  unported (a `debug N` stop) for whoever needs them.
- **fx-a's 2440-2447**: ported (above). fx-a is a looks-gate scenario, not a draw-key scene; its stills come with Task 9b's page runs.

### Carried

- **The title orbit's clock origin** (§5 "Carries"): the draw tool feeds ELAPSED-TIME from the stub's clock (`flow::raw_elapsed`), and
  every keyed scene with title frames (menus, controls, settings-saved, insets, touch-menus, touch-fight, reduced, rotate) is equal
  bit for bit, so no keyed scene shows a drift. The drift is the page's (`Game`'s `PageClock` origin against platform.c's `pf_init`):
  index.html / main.rs, Task 9b's files. Not touched here. (Its `?stills` part is fixed on branch bevy-m3b-rng, `PageClock::
  after_startup`; the default page's: §9b.)

### run.mjs (Step 2)

- **The wrap.** `requestAnimationFrame` returns run.mjs's own handle, kept in a map to the browser id of the callback's latest
  re-queue (the hold re-queues a callback every browser frame while the virtual clock stands); `cancelAnimationFrame(h)` cancels that id.
  Before, winit's cancel (it cancels and re-requests its frame on every input event) named the first id only, so each key step left one
  more live callback: one more Bevy update per frame (M3A_NOTES §11 "The harness's cost").
- **The frozen side unchanged.** The frozen page never cancels.
  - The 83 looks-gate stills rendered from the frozen dist (`tests/style-gates.py looks FROZEN FROZEN --once`, into this worktree's
    build/style) with the old run.mjs and with the new are byte-identical to each other and to `build/oracle/stills`, 83 of 83.
  - Row 1's frozen run (2005 at 1.0 s, 60 s, 640x360, `--fixed-dt 16.666667`): two runs with the old run.mjs and one with the new have
    the same 463 lines but `[run] startup done N s` (wall time).
- **The harness's cost, gone.** M3a's first keyboard script (182 steps over 56 s: 2501, 2105, then W / J / Shift+J / A / Space;
  page-log-check row 3 before it was cut to 58 steps), on this worktree's release page with `?stills&log`, 640x360, `--fixed-dt
  16.666667`, `--timeout 1400`:
  - old run.mjs: the `perf:` windows climb 63.5 → 244.5 → 692 → … → 3,844.5 "fps" (11 windows), and the run times out at virtual 22.4
    s after 1,400 s of wall time; its 168 combat and hash lines are a prefix of the frozen page's.
  - new run.mjs: all 29 windows at 60.0 fps, virtual 60 s in 323 s of wall time; 464 combat and hash lines to tick 3512, equal to the
    frozen page's run of the same script line for line. (Whether a CPU rollout runs inside it is row 9's to show: Task 9b, §9b.)
- **The page rows with the new run.mjs.** page-log-check rows 1-4 pass (row 1: 410 combat + 5 hash lines to tick 3212; row 3: 268 + 3 to
  2099; row 4: 2 + 1 to 1200). page-smoke: rows 2-5 pass; row 1 (wall clock, 8 s, at least 2 `perf:` lines) failed three times on a
  machine at load 27-50 (other agents' headless Chromes: frames at 7-10 fps, so only one 2 s window fits after a 4-5 s startup); the old
  run.mjs fails it the same way under the same load, and row 1 never installs the wrap (it runs without `--fixed-dt`). A 14 s wall run
  with the new run.mjs: exit 0, one `startup:`, 4 `perf:` lines. A fourth page-smoke run at load 19-23 passed 5/5.

### Gates (after the change)

- `ORACLE=… cargo test --release --workspace`: 352 passed, 0 failed, 3 ignored.
- `tools/port/replay-gate.sh` 22 OK; `--live` 20 OK; `duel-tools cvc --check cvc-tag.txt`: 88 lines equal.
- `draw --check --exact` on every keyed scene: 60 OK (cine-ic-kessa-getsuga at the tolerance, as before), `pad` refused (Task 8).

## 9b. The page's parity, part 2: the page rows, the page's carries, the startup (Task 9b)

Task 9's Steps 3-5, on Task 8's page bridge and Task 9a's run.mjs. The plan's rows 5-8 are **rows 6-9** (the lead's ruling: Task 8
took row 5, the saved data). Release dist `dist/rs-m3b-t9b`; frozen dist `build/oracle/frozen-dist` (e35032a7).

### page-log-check rows 6-9 (`tools/port/page-log-check.sh`)

Both pages, `--fixed-dt 16.666667`, the Rust page with `?stills&log`. The combat log and hash lines are compared below the last tick
both reached (only the last match's lines are cut: a script that plays several matches restarts the tick), and the LOG-MSG lines
`duel -> ...` / `duel match seed ...` whole (M3b-R2), as **two streams**: within one frame the Rust page prints the frame's LOG-MSG
lines before its combat lines, the frozen page in the order they were made (DIVERGENCES §4's row; rows 1-5 now check the LOG-MSG
stream too, and pass). `ROWS="6 9"` runs only those rows.

| row | script | compared, equal |
|---|---|---|
| 6 | duel-flow.json (640x360), the KeyD at 10.6 s (SELECT, P1: Ichigo -> Hisagi) -> KeyA (Ichigo -> Kenpachi; the KeyD at 22.4 s is the second match's difficulty, NORMAL -> HARD, and stays: fix round 1), a 2106 at 1.0 s (the frozen page prints its combat log after any command) | 14 LOG-MSG lines (two matches through the menus, seeds 11400 and 23200, the second VS CPU HARD: the row checks it), combat lines below the cut |
| 7 | duel-mobile.json (`--mobile`, 390x844, DPR 1), the taps at 10-13 s (195,451 / 195,600: SELECT's Hisagi card on the Lisp menus) moved to 195,230, Kenpachi's card | 15 LOG-MSG lines (three matches, a RESULTS), 22 combat + 1 hash |
| 8 | duel-touch.json (the same), the SELECT taps at 9-11 s moved to 195,230, and the draw key's 2505 / 2105 at 11.9 / 11.92 s (draw-scenes.json touch-fight) | 6 LOG-MSG lines, 128 combat (14 P1 moves, steps, Hoho) + 4 hash to tick 1664 |
| 9 | row 3's play (2501, 2105, W / J / Shift+J / A / Space) for 7 rounds, 60 s | 382 combat (14 P1) + 5 hash to tick 3535; about 5-6 minutes of wall time |

- **The scripts' Hisagi.** As written, flow and mobile pick Hisagi on the frozen page; the Rust page refuses him (M3b-R1), so the logs
  part at SELECT. The rows move those picks to Kenpachi, as the draw key's touch scenes do. A SELECT montage (stills at 9.6-14.3 s on
  both pages, the final taps) shows the same screen at every still: mobile's CPU 1 / CPU 2 / READY at the same times, touch's P1 / CPU /
  READY and the fight.
- **A page stop found and fixed.** duel-flow as written stopped the Rust page at MODE: Hisagi's card up on SELECT, then Esc. The plaza
  keeps the last cursor's fighter on MODE and TITLE, and DRAW-FIGHTER's M3b-R1 rule ("not drawn on SELECT") stopped on any other
  screen. `draw/fighter.rs` now leaves him undrawn on every menu screen (TITLE, MODE, SETTINGS, CONTROLS, SELECT); duel-app
  `tests/game.rs` `hisagi_on_the_plaza_after_select_is_not_a_stop` (RED at the base: `stopped: a Yamamoto / Hisagi fighter's look
  (M4) (flow Mode)`). DIVERGENCES §2's DRAW-FIGHTER row says so.
- **Touch and the mouse (the lead's ruling 5).** The frozen page's SDL may make a mouse click of each tap (SDL_HINT_TOUCH_MOUSE_EVENTS);
  the Rust page makes none. Whether or not it does, rows 7 and 8 (every tap a touch under touch emulation) are equal, and the SELECT
  montage shows the same screens: nothing these scripts reach acts on such a click. Nothing ported (DIVERGENCES §2's pointer row).
  Rows 7 and 8 run at DPR 1 (as the looks gate's mobile); the draw key's touch-fight-dpr covers DPR 2.625.
- **Row 9's rollouts.** The log names no MCTS job, so duel-app `tests/game.rs` `row_9_runs_rollouts` replays row 9's script natively
  through `Game` as run.mjs drives the page (a step at virtual t in the frame after the last one not past t, the renderer ready at
  browser frame 15). Its combat and hash lines equal the page's, 390 of 390, and it counts Ichigo's full-sim rollouts: the first at
  match tick 377, 14 rollouts in 7 jobs by tick 3541 (no strategy-layer rollout). So the row plays past them, the held keys read inside
  them included (DIVERGENCES §1). **M3a's "no rollout inside row 3" was wrong**: row 3's 36 s are row 9's first rounds, past tick 377.

### The page's carries (Step 4), each with a page-smoke row

page-smoke rows 6-9 (`tools/port/page-smoke.sh`; `ROWS=` as above), each RED on the base build and green after:

| carry | change | row, base -> now |
|---|---|---|
| the wasm magic | index.html uses a non-gzip `index.gzip.wasm` body only if it starts `00 61 73 6d`; otherwise index.wasm | 6, a dist copy whose index.gzip.wasm is an HTML page: `engine fatal: CompileError: ... expected magic word 00 61 73 6d, found 3c 21 64 6f` -> one `startup:`, no fatal |
| the ready watchdog | counts only seconds in which `raf_frames()` moved; stops if an overlay is already shown | 7, wall clock, `requestAnimationFrame` stubbed at 0.3 s (no frame ever runs, no `startup:`): the overlay at 38 s `block` ("did not start in 30 s") -> none |
| unfocused pacing | `WinitSettings { focused_mode: Continuous, unfocused_mode: Continuous }` (main.rs; `game()`'s unfocused 1/60 s timer folded refreshes) | 8, `--fixed-dt 8.333333`, the canvas blurred at 2 s: frames done 297 -> 476 over 360 browser frames (half) -> 354 -> 714 over 360 |
| `?stills`' early commands | `debug_cmd` stamps its arrival (`now_ms`; index.html's queue before the wasm is up, `debug_cmd_at`); `Game::rdt_of` sets which commands frame I of the catch-up applies (those that arrived half a browser frame before it), `Game::frame` applies only those | 9, 2005 at 0.02 s and 2107 at 0.06 s, both before the renderer is ready (frames done 0): 2107's hash line `t=0` -> `t=1`, the frozen page's line |

- Rows 10 and 11 (fix round 1) drive the watchdog's firing and its keeping an earlier overlay; row 12 the plain default page (below).
- Host test `game::tests::an_early_command_applies_at_its_arrival_frame` (RED with the cut off: 2005 at frame 1 of 15). The catch-up
  frame times it assumes, `now - (n - i) * now / raf`, hold for bevy-m3b-rng's `PageClock::after_startup` catch-up too (n = raf - 1,
  the same spacing); after that merge (99c3dfc9) the host test and page-smoke row 9 pass again (`t=1`; the frozen page's own run of the
  script logs `duel hash t=1`).

### The title orbit and the default page (the lead's ruling 4 and note)

The `?stills` part is bevy-m3b-rng's (`PageClock::after_startup`). The default page (no query) takes the same catch-up: main.rs sets
`title_catch_up` unless the dev shortcut `?p1=..` starts a match. Shown: duel-flow (the KeyA version) shot at 3.0 s (title) and 26.0 s
(the intro) on the frozen page, the Rust page with `?stills` and the Rust page with no query: the two Rust pages' stills are
byte-identical, and both meet the frozen page's at SSIM 0.9987 (title: the 17 ms orbit offset) and 0.9995 (intro). So the default page
carries the same extra dt-0 first frame and ELAPSED-TIME origin, and the rng branch's fix covers it unchanged; only the dev shortcut's
first frame is a plain dt-0 one. The catch-up's model (the startup inside the clock's first browser frame, `now_ms / raf` a browser
frame) is run.mjs's: on a live page `now_ms` counts from navigation and `raf` from the rAF loop's start (after the download and the
compile), so the catch-up's frame times there are a spread, not the frozen page's frames. For the lead.

**The lead's ruling (fix round 1, the review's I3).** R32's "no load backlog" holds for players; M3b-R5's alias had put the default page
on the catch-up (since Task 5, 654e9bb4): a live page ran up to 900 frames in one update after a slow load, its ELAPSED-TIME shifted by
the load. Now the title catch-up runs only under `?stills` (`Params.stills`; main.rs `title_catch_up = params.stills &&
params.start.is_none()`). The default page (and the dev shortcut) boots to the title with no catch-up: its first ready frame runs alone,
at dt 0, and starts the clock (`Game::refresh`: `PageClock::after_startup` at that frame's page time, so ELAPSED-TIME 0 there; host
test `one_frame_per_refresh_and_no_load_backlog` asserts it). The page logs the first update's size once (`page: first frame at browser
frame N: K frame(s)`). Every harness row that needs run.mjs's frame alignment loads the Rust page with `?stills` (page-log-check's pair
rows already did; row 5's two Rust runs now do; stills.py did); the rows that only count frames or read the console (page-smoke 1, 2,
5-8, 10, 11) stay on the default page, and page-smoke row 12 checks the plain default page: the title, `1 frame(s)` at the first ready
update, then a fight.

### The mobile stills (the lead's ruling 6)

`stills.py mobile` on the base build of this task (Task 8's bridge in): hud-0 0.9996, hud-3 0.9988, hud-4 0.9996, hud-6 0.9992,
ichigo-clones 0.9995, deck-ichigo 0.9994 (0.7837-0.8054 in §10). The other 8 unchanged (mode 0.9972, select 1.0000, cine 0.9980,
results 0.9999; the 4 M4 stills as before). Sheets: build/port/stills-9b/.

### Startup to the first battle frame (Step 5)

Wall clock (no `--fixed-dt`; run.mjs, 640x360, SwiftShader), Enter every 0.25 s from 0.5 s: TITLE, MODE's VS CPU, SELECT's picks and
START (Ichigo vs Kenpachi NORMAL), Enter again skips the intro. Seconds after navigation, three runs each, sequential, load average
15-17:

| page | `startup:` line | `duel -> INTRO` | `duel -> BATTLE` |
|---|---|---|---|
| frozen | 2.44, 2.45, 2.50 | 4.01, 4.01, 4.02 | 4.26, 4.26, 4.27 |
| Rust | 2.11, 2.14, 2.33 | 3.27, 3.28, 3.54 | 3.51, 3.51, 3.76 |

The frozen page's `startup:` line ends its startup steps (the title is the next frame); the Rust page's follows its first game frame.
The menu walk includes the Enter cadence's wait (up to 0.25 s a screen).

### Stale text fixed

game.rs `Game::refresh`'s NOW_MS paragraph (run.mjs's uncancellable callback is gone) and its "players never get it" sentence (the
default page boots to the title since M3b-R5); page-log-check row 3's "few steps on purpose" and "no rollout before tick 2099"
comments; DIVERGENCES §1's rollout row (the page-side check is row 9); §9a's title orbit moved from "Carries closed" to "Carried".

### Gates

- `ORACLE=… cargo test --release --workspace`: 361 passed, 0 failed, 3 ignored (358 + `an_early_command_applies_at_its_arrival_frame`,
  `row_9_runs_rollouts`, `hisagi_on_the_plaza_after_select_is_not_a_stop`).
- replay-gate 22 OK; `--live` 20 OK; `cvc --check`: 88 lines equal.
- `draw --check --exact` on all 61 keyed scenes: 61 OK (cine-ic-kessa-getsuga at the tolerance, as before).
- page-smoke 9/9 (startup heap 105.6-106.8 MB, under 110); page-log-check rows 1-9 PASS (load average 17-27 during the runs).
- **Fix round 1** (on 99c3dfc9, bevy-m3b-rng merged; dist `rs-m3b-t9b-fix1`): workspace 362 passed, 0 failed, 3 ignored; replay 22,
  `--live` 20, cvc 88; `draw --check --exact` 61/61; page-smoke 12/12 (row 1, the wall clock, failed once at load 23-28 with three
  other jobs running and passed alone at 20); page-log-check rows 1-9 PASS (row 6's second match HARD on both pages).
  - Rows 10-12 fail without the code they test: row 10 with the watchdog removed from index.html (overlay `""` at 38 s), row 11 with its
    overlay guard removed (`Cannot start: the renderer did not start in 30 s`, the probe overwritten), row 12 on the build before the
    ruling (no `page: first frame` line; the catch-up ran). The same script on the new build with `?stills` logs `page: first frame at
    browser frame 7: 6 frame(s)`, the default page `... 7: 1 frame(s)`.
  - `row_9_runs_rollouts` now pins the frozen page's 5 hash lines of row 9 and its 390-line count (the review's Minor 8).
  - The console-order row moved from DIVERGENCES §2 to a new §4, "Port choices on paths every run reaches" (Minor 7).

## 10. The stills sheet (Task 10)

`tools/port/stills.py` now renders M3b's eight scenarios by default: menus, cvc-ii, cvc-ik, cine-ken, cine-ko, cine-ichigo, fx-a and
mobile. The script's key and touch steps are kept on both sides; `--keys` is gone, keys are always kept. mobile runs at 390x844 with
the looks gate's own `--mobile --dpr 1`. cvc-kh, cvc-hk and cvc-yk are listed as skipped (M4, ruling M3b-R1). Stills that show Hisagi
or Yamamoto carry `M4 (...)` in stills.tsv's new `note` column. The frozen dist defaults to `$ORACLE/frozen-dist`.

```sh
ORACLE=/media/8tsp/projects/ai-cl-game-next-bevy/build/oracle python3 tools/port/stills.py --twice   # release dist/rs-m3a at 158e1c6d
```

**The count:** 61 stills in 8 scenarios: menus 8, cvc-ii 7, cvc-ik 7, cine-ken 5, cine-ko 5, cine-ichigo 3, fx-a 12, mobile 14.
cvc-ik has no `pause` still; it is cvc-kh's, the first seed.

**The frozen side, checked:** the 61 frozen stills rendered here are byte-identical to `$ORACLE/stills`, 61 of 61. stills.py and the
looks gate therefore run the same scripts, sizes and flags.

**`--twice`:** all 61 Rust stills are byte-identical over two renders, fx-a and mobile included (they are new to the page).

**The M4 marks, against the brief.** The brief says "select-2 / select-3". The frozen page's SELECT cycle is Ichigo, Hisagi, Yamamoto,
Kenpachi, so the M4 stills are **select-1 (Hisagi) and select-2 (Yamamoto)**; select-3 is Kenpachi at 1.0000, as in §5's table.

In mobile, the taps at (195, 600) pick HISAGI for P1 and for the CPU on the frozen page. Its intro, neutral, close and paused stills
are SELECT / READY with Hisagi. The port refuses him (`duel: HISAGI is not ported yet (M4)`, three times in the Rust log), so those
four are M4. Debug 11060 starts a Kenpachi-Ichigo match on both pages, and the later stills are not a cascade of the refusal: both logs
read `duel match seed 1 VS-CPU KENPACHI vs ICHIGO NORMAL`.

### SSIM (61 stills; 34 at 0.98 or above, 27 under)

At 0.98 or above: menus title / mode / settings / controls 0.9982-0.9991 (the title orbit's clock origin, §5), select-0 / select-3
1.0000; cvc intro / start 0.9991-0.9998; cine-ken nozarashi-096, bankai-030 and bankai-120 0.9987-0.9988; cine-ko 0.9993-0.9999;
ichigo-awaken-020 / 060 1.0000 / 0.9981; fx-a hud-battle, hud-0/3/4/7 and ichigo-clones 0.9991-0.9994, meteor 0.9920, guard-break
0.9822, sig 0.9839, sp2 0.9848; mobile mode 0.9972, select 1.0000, cine 0.9980, results 0.9999. Each is the edge residue of
~2,000 px, or a few debris pieces (below).

Under 0.98:

| still | SSIM | cause |
|---|---|---|
| menus select-1, select-2 | 0.9748, 0.9645 | M4 (Hisagi, Yamamoto not drawn) |
| mobile intro, neutral, close, paused | 0.9243, 0.6777, 0.5136, 0.5392 | M4 (P1 and CPU Hisagi on the frozen page; the port stays on SELECT) |
| mobile hud-0, hud-3, hud-4, hud-6, ichigo-clones, deck-ichigo | 0.7837-0.8054 | **Task 8 (the page bridge's coarse pointer)**, below |
| cine-ken ken-nozarashi-026 | 0.8277 | known: DIVERGENCES §3 (the held pose) |
| cvc-ii w0-0, w1-0, w1-1, w2-0, w3-0 | 0.3789, 0.2441, 0.9468, 0.3625, 0.8867 | **the cosmetic RNG's content** (new finding, below) |
| cvc-ik w0-0, w1-0, w1-1, w2-0, w3-0 | 0.4228, 0.2426, 0.8665, 0.3923, 0.2446 | the same |
| cine-ken ken-bankai-080 | 0.9593 | the same (the debris over Kenpachi's head) |
| cine-ichigo ichigo-awaken-110 | 0.9520 | the same (the camera shake's offset, the dust puffs) |
| fx-a smear-a, smear-b | 0.8641, 0.9718 | the same (smear-a: the shake's offset over the whole stage and the debris; smear-b: the debris only) |

**The mobile HUD stills: the coarse pointer (Task 8).**
- The frozen page logs `duel page: coarse T hand RIGHT ...`: pwa.js's `gamePage` get 0, `(pointer: coarse)` under `--mobile`. With
  it, ONE-HAND-ON-P (choice 0: coarse and portrait) turns the one-thumb deck on: SP / ATK, the 爆 button, the slanted P1 bar and the
  PAUSE box.
- The Rust page's `PageValues.coarse` stays false. main.rs's `SceneInputs` has `coarse: false`, and input.rs says the page values
  come "through Task 8's bridge". So the Rust stills show the desktop HUD's flat bars over the same fight.
- The top halves (the opponent's bar, the stage, both fighters) are equal. The native key's touch-menus scene (DRAW_PAGE 0=1,
  coarse) is equal bit for bit (§9a), so the deck itself is ported.
- Not chased: the bridge is Task 8's file.

**The cosmetic RNG's content: a new finding (frozen page against the native key; the Rust page equals the key).** Resolved 2026-11-29, below ("The chase"): the key's page clock
started one frame early; the text here is the finding as first written.
- What differs:
  - the speed lines (a different radial pattern, not a rotated one);
  - the debris rocks and sparks;
  - the camera shake's offset.
  
  The HUD, the timers, the gauges and the fighters' poses are the same. M3a's table (M3A_NOTES §9) had the same speed lines at
  0.24-0.28 and put them down to "the title state (M3b)". M3b's title is in now, and the stills did not move.
- **The sim is the same.** cvc-ik on the Rust page with `?stills&log`: its 846 combat lines are the frozen page's, line for line,
  and every still falls between the same two log lines on both pages.
- **Not the keys.** cvc-ik and cvc-ii rendered with the key steps removed (M3a's way) on both pages give the same picture: w1-0
  0.397 / 0.392, w2-0 0.360 / 0.310, w3-0 0.276 / 0.868. cine-ken, cine-ichigo and fx-a have no key steps at all.
- **Not the title's frame count.** cvc-ik on the Rust page with every event moved by -2, -1, +1 and +2 frames (that many title frames
  more or fewer) leaves the w stills at 0.13-0.48.
- **The Rust page's cosmetic RNG equals the native key.**
  - A scratch build logged `Scene.cos.state()` after every frame, cine-ken's script under `?stills`. Its state equals
    `page-nozarashi`'s key (its `.bin`, `u32 rng_state` per keyed frame) at all 92 keyed frames 239-330. The command applies at frame
    239 in both.
  - That run's renderer was ready at browser frame 7, not 15. A native replay of the same script through `Game` (page_clock.rs's
    model, ready at 15) gives the same 92 states. The title catch-up's spread does not move the stream.
  - **At a still that differs:** the same scratch build ran cvc-ik with its keys removed. Its commands applied at
    `page-turbo-ik`'s frames (2005 at 239; 2102 at 383, 386, 395, 403, 430, 446, 455), and its state equals that key's at all 21
    keyed frames 440-460.
    - w2-0 is shot after frame 451, inside that window. Its picture is byte-identical to the uninstrumented no-keys render, which
      the frozen page's w2-0 meets at SSIM 0.36.
    - At w2-0 the Rust page therefore holds the key's cosmetic state and the key's draw arrays, and the frozen page draws something
      else.
  - Given equal states and draw arrays equal to the key (`draw --check --exact`), the Rust page draws the key's picture. The
    difference is therefore between the frozen wasm page and the native key that records it.
  - This is DIVERGENCES §3's class: the key equals the port, the frozen page differs.
- **Ruled out by reading:**
  - no reseeding of `rng_state` outside `rng_seed`; the duel calls only SIM-RND-SEED;
  - no C caller of `rng_float` but engine.h;
  - no `rnd01` in the sounds, the HUD (`lhud-*`, webui), onehand or main;
  - the key's "startup draws nothing" holds for the same Lisp;
  - the page's `gamePage` codes: the key's page-nozarashi.log prints the frozen page's own `duel page: coarse NIL hand RIGHT settings
    (0 1 2 2 0 0 0 0 0 0 5)`.
- **Candidates not checked:**
  - a page input the key lacks: MSAA 4 on the page, 1 in the key;
  - an `rnd01` consumer on a page-only branch;
  - a native-vs-wasm float difference in a function whose result decides how many `rnd01` draws a frame makes (an emission count:
    `n-of`, M3A_NOTES §4).
  
  The frozen page's `rng_state` cannot be read without a new frozen build, which the freeze forbids. The next step would be a key
  scene recorded at MSAA 4.
- Carried to the lead: no Rust change, since the port agrees with its key.

**The chase (2026-11-29): two causes, both fixed.** Evidence in `.superpowers/sdd/2026-11-28-m3b-shell/task-10-rng-chase.md`.

1. **The page clock started one frame early (the RNG, the shake, nozarashi-026's pose, the title orbit).**
   - Under run.mjs the frozen page's whole startup, `pf_init` with it (platform.c: `pf_t0 = pf_tprev = now`), runs in the virtual
     clock's first browser frame. Its first RUN-FRAME is the second browser frame's: dt 16 ms, ELAPSED-TIME from `pf_t0`. A step at
     virtual T s lands in frame `floor(T x 1000 / 16.666667) - 1`: cine-ken's 4.0 s command in frame 238.
   - The key's page scenes (stubs-draw.c `DRAW_DT=page`) and the `?stills` boot ran a title frame more, the first at dt 0, and the
     command in frame 239. That frame takes draws from the cosmetic stream, so every later `rnd01` value was another one; the
     cinematics sat a frame apart (DIVERGENCES §3's nozarashi-026) and the title's orbit 17 ms (Task 9b's carry).
   - Measured with an instrumented scratch copy of the frozen page (a log line per RUN-FRAME; its stills byte-identical to the
     frozen ones): the native image on the page's schedule equals the page's (tick, dt, `rng_state`) at 661 of 661 frames (cine-ken)
     and 491 of 491 (cvc-ik, keys and turbo). MSAA, a page-only `rnd01` caller (there is none) and native-vs-wasm floats in an
     emission count are ruled out by that equality.
   - Fixed: `PageClock::after_startup` (flow.rs), `Game::refresh`'s catch-up (`raf - 1` frames), and **the three page scenes
     re-recorded on the page's schedule** (stubs-draw.c's `DRAW_DT=page`: first pump at vt 33.33, `prev` and the ELAPSED-TIME origin
     at 17 ms; draw-scenes.json: commands and keyed frames one earlier; gen.py's `au_expected`; `duel-tools draw`'s clock). A full
     `gen.py draw` with the new stub: the other 58 scenes' `.bin` / `.au` / `.vpad` and meshes.json byte-identical, pins updated
     (docs/bevy/oracle-index.json `page_clock_note`). The new page-nozarashi key holds the instrumented frozen page's `rng_state` at
     92 of 92 keyed frames (0 of 92 before).
2. **CL `MOD` of singles: x87 in the key, wasm on the page (the shard spikes after a few hits).**
   - With the RNG equal, four w stills still differed (cvc-ik w1-0 0.949, w2-0 0.916, w3-0 0.877, cvc-ii w1-0 0.981). A hash of
     each array per frame on both pages: `fu`, `p`, `dq` and `fxa` equal at 496 of 496 frames, `ft` different in 53. At the first
     (frame 385) one block of 408 vertices differs: a hit stamp's fan, its seed lane 3.8600006 on the frozen page and 3.8600016 on
     the Rust page and in the key.
   - STAMP's seed is `(mod (+ seed 7.31) 40.0)`. ECL's `ecl_floor2` returns `p*n - q*n`: the native libecl (x87) keeps both
     products in the 64-bit mantissa and rounds once, the wasm libecl rounds each to a single first. They part at the first wrap
     past 40, the 6th stamp; the two forms give the two observed seeds exactly, and the next two (11.17, 18.48) too. The spikes are
     hashed from the seed, so they are other spikes.
   - Fixed: `cl::mod_f32` takes the page's form in a wasm build and the key's in a native one (DIVERGENCES §3, ruling R26: the
     page is the truth; the host ECL cannot record the wasm form). Its callers are looks only (the stamps' and splashes' seeds,
     KEN-FOREST's petals).

SSIM, Task 10 → after both (release build, `stills.py cvc-ii cvc-ik cine-ken cine-ko cine-ichigo fx-a menus --twice`: 47 stills,
all byte-identical twice, **every one at the ~2,008 px edge residue** but menus select-1 / select-2, M4):

| still | Task 10 | now |
|---|---|---|
| cvc-ii w0-0, w1-0, w1-1, w2-0, w3-0 | 0.3789, 0.2441, 0.9468, 0.3625, 0.8867 | 0.9996, 0.9987, 0.9995, 0.9998, 0.9995 |
| cvc-ik w0-0, w1-0, w1-1, w2-0, w3-0 | 0.4228, 0.2426, 0.8665, 0.3923, 0.2446 | 0.9996, 0.9998, 0.9994, 0.9989, 0.9990 |
| cine-ken ken-nozarashi-026, ken-bankai-080 | 0.8277, 0.9593 | 0.9992, 0.9999 |
| cine-ichigo ichigo-awaken-110 | 0.9520 | 0.9998 |
| fx-a smear-a, smear-b, meteor, guard-break, sig, sp2 | 0.8641, 0.9718, 0.9920, 0.9822, 0.9839, 0.9848 | 0.9992-0.9995 |
| menus title, mode, settings, controls | 0.9982-0.9991 | 1.0000 |
| cine-ko (5 stills) | 0.9993-0.9999 | 0.9998-1.0000 |

Not re-rendered: mobile (Task 8's coarse pointer and M4).

**Left for others:**
- Task 8: the coarse pointer (6 mobile stills); the prompt's key caps are equal in every still here.
- Task 9b: the title orbit's clock origin (menus 0.998). Closed by the chase above (ELAPSED-TIME from `pf_t0`: menus 1.0000).
- M4: 6 stills, and 3 scenarios skipped.

The sheets are in build/port/stills/ (`<scene>-<still>.png`: Lisp | Rust | diff x4; stills.tsv).

## 11. Closing M3b (Task 11, 2026-11-29)

`rs/` (clippy's lints and `#![forbid(unsafe_code)]`, commit 402df898, plus duel-app `tests/game.rs`'s three lints in 36d50f7b), `rs/duel-sim/src/flow.rs` + `rs/duel-app/src/{game,input,main}.rs`
(the finger stamp, commit 36d50f7b), and the docs: this section, BEVY_PORT §7, DIVERGENCES §2, docs/README.md.

**Result.** M3b is done. The Rust page is the whole game for Kenpachi and Ichigo: the HUD, the menus and screens, the sound, the touch
deck and the phone's values, saving, CONTROLS and the pads, and every debug command the in-scope scripts send. Every keyed frame of the
61 draw scenes equals the answer key (60 bit for bit, cine-ic-kessa-getsuga within 2.05e-7: the native key's long-float `pi`,
DIVERGENCES §3), with its sound bit for bit and 0 allocations a frame. On the page, nine scripts' combat log, hash and LOG-MSG lines equal
the frozen page's. Hisagi and Yamamoto (M4) and PRACTICE (M5) stay refused (ruling M3b-R1, DIVERGENCES §2).

### The numbers (BEVY_PORT §6.4; the frozen build `build/oracle/frozen-dist`; M3A_NOTES §11's table, re-measured on the final tree)

| measure | frozen Lisp | Rust release, opt-level 3 (M3b's final tree) | M3a's close (M3A_NOTES §11) |
|---|---|---|---|
| native sim with both CPUs on, steps/s (cvc-kk-s1 / cvc-ki-s1 / cvc-ii-s1) | 144,046 / 117,702 / 75,275 | 916,734 / 806,284 / 554,727 (**6.36 / 6.85 / 7.37×**; the gate is 3×) | 928,777 / 810,909 / 552,595 (6.46 / 6.82 / 7.15×) |
| wasm32 sim (node, `replay-wasm.mjs --live --bench`), steps/s | (none) | 628,534 / 562,637 / 377,720 | 636,612 / 559,285 / 374,917 |
| headless frame time, SwiftShader 1280x720, wall clock (`perf:` windows of 2 s, the first, which holds the load, left out) | `stats:` fps, not comparable (its loop does not wait for the GPU: M3A_NOTES §11) | a fight (debug 2005, the CPU-CPU match, HUD and sound on) 41.8-55.4 ms (18.1-23.9 fps); the title (the plaza, the menu HUD) 57.0-61.7 ms (16.2-17.6 fps); load average 14-21 | the VS fight 36.0-49.8 ms, no HUD |
| startup: the `startup:` line, seconds after navigation (640x360, wall clock, 3 runs each, load 11-19) | 2.60, 2.62, 3.00 (at its title) | 2.45, 2.65, 2.81 (after its first title frame) | frozen 2.47, Rust 2.46 (`?stills`) |
| startup to the first battle frame: Enter every 0.25 s from 0.5 s (TITLE, MODE's VS CPU, SELECT, START, the intro skipped), `duel -> BATTLE` | 4.27, 4.28, 4.79 | 4.27, 4.51, 4.78 | §9b (load 15-17): frozen 4.26-4.27, Rust 3.51-3.76 |
| peak heap: the wasm memory (`perf:` line; it never shrinks) | 128.0 MB (M3A_NOTES §11) | 106.8 MB at the end of a 24 s fight and at the end of page-smoke row 1; 106.7 MB on the title (page-smoke's startup budget 110 MB) | 89.6 MB |
| `index.wasm` / `index.gzip.wasm` | 11,899,490 / 3,761,550 B | 39,320,662 / 10,421,905 B (under the Artifact's 15 MB) | 37,316,478 / 9,348,870 B |
| allocations per frame | (Lisp: 1,410-12,585 B consed a frame) | 0: `draw --check` in all 61 scenes (every frame after the command frame, and `draw_frame` from frame 1); duel-app's alloc tests (the CPU fight, the VS page with keys, the one-handed touch battle) | 0 |

- **The sim** moved by under 1.5 % against M3a's close on every trace and in both builds (noise: one process's 11 runs spread 3-6 %),
  as the profile above predicts (M3b added ~5 k instructions to the whole loop). The Lisp moved 0.2-2.6 % against M3a's session.
- **The startup to the first battle frame** is set by the Enter cadence: both pages reach INTRO on the same 0.25 s beat in all three
  runs (4.00-4.02 s, 4.02-4.28 s, 4.51-4.52 s), so the menus' frames do not show in it. §9b's Rust figures (3.51-3.76 s) were measured on fbc40ce0, before
  Task 9b's fix round 1 took the default page off the title catch-up; not re-attributed. This run's `startup:` lines are 0.1-0.5 s later
  than §9b's on both pages. The difference between the
  two pages is under the measure's grain (one 0.25 s beat).
- **The wasm** grew 2.0 MB (gzip 1.07 MB) since M3a: M3b's code (the HUD, the menus, the sound, the touch deck, saving) and the HUD's SDF
  atlas, embedded in duel-data (`include_bytes!`); not broken down further.
- **The frame time** is GPU-bound under SwiftShader: the HUD's pass adds to M3a's figure; the title costs more than the fight here (not broken
  down). The page's real speed is the phone's (the user's playtest).
- **The peak heap** grew 17.2 MB since M3a (M3b's HUD, sound and menus; Task 6 measured 106.4 MB at startup; not broken down further):
  the ruled like-for-like comparison is the frozen page's 128.0 MB wasm memory (Task 6's ruling), and run.mjs's startup budget of 110 MB holds.

### The ~5 % sim loss since M2 (Step 2: profiled)

A profile ran in parallel with Tasks 8-10, against M2 (e21a3a05), M3a (8dc3d100) and M3b (c547453b). It used callgrind on the timed loop
(`--toggle-collect=duel_sim::flow::frame`; `perf` is not allowed on this machine) and an interleaved, pinned wall clock.
- **At opt-level 3 (shipped) HEAD runs +1.4-1.6 % instructions against M2** (KK 3,979.3 M → 4,041.5 M Ir over 11 runs), within noise
  on the wall clock (each trace's fastest run −1 to −2 %).
- **What the 1.5 % is:**
  - the look queue, about 1 % (`Match::look`'s pushes ~0.5 %, measured by muting them; the sim work done only to feed looks,
    SLOW-SNAPSHOT's slot scan and `kit_of` for look payloads, ~0.45 %);
  - `cl::musl_powf` no longer inlined into `expt2` (y = 2.0) since duel-look calls it too, 0.3-0.4 %;
  - the fq arena (Task 10's pool), 0.06 %.
- **Ruled out:** the counting allocator (≤ 0.01 %: the loop allocates nothing), the snapshots, the no-op look hooks (M3b's `flow_sync` /
  `ui_commands`: ~5 k Ir in the whole loop).
- **The rest of M3A_NOTES' 5 %** (450,895 → 429,671 on KK at "z") was the M3a "z" binary's code layout (+11-17 % I1 misses against M2's
  with the same instruction mix; HEAD at "z" runs more instructions than M3a and is back within ~1 % of M2) and cross-session noise (the
  frozen Lisp itself moved 1-3 % between the two sessions with no source change).
- **Not applied (the lead's ruling):** the `musl_powf` inline fix (an `#[inline(always)]` body that `expt2` calls with y = 2.0,
  bit-exact by construction): 0.3 % at 6.4-7.4× the Lisp does not pay for a codegen change in a determinism-critical function this late.
  Carried to M4 as optional (it reruns replay, `--live`, `--wasm` and `--cvc` if applied). A headless `wants_looks()` flag for the look
  queue (~1 %) is a new interface for little: noted, not planned.

### Code health (the lead's two items)

**`cargo clippy --workspace --all-targets` at zero warnings**, also with `--release`, and `duel-app` / `duel-look` / `duel-sim` /
`duel-data` for `wasm32-unknown-unknown` with build-web.sh's `RUSTFLAGS` (the page's own cfg paths). The gates below prove nothing moved.
Before: 57 diagnostics (33 of them deny-level `approx_constant` errors that stopped the lint before duel-app and duel-tools), then 6 more in
duel-app and 2 in duel-look's tests once those compiled.

Local allows, each with its one-line reason in the code:

| lint | where | reason |
|---|---|---|
| `approx_constant` | 25 functions in duel-look (cine/ichigo, cine/ken, draw/ichigo, draw/ken, fx/crack, fx/feedback, fx/hazard, fx/shapes, fx/stamps, hud/plate) | the Lisp's literals as written (6.2832, 3.1416, 1.5708, 0.5236, 1.0472, 6.28, 3.14 ...): none is the f32 constant's value, and the CL float rules keep them |
| `excessive_precision` | `portrait_camera` (draw/camera.rs); duel-sim cl.rs test `mod_f32_both_libecls_on_the_stamp_seed` | the Lisp's `0.0087266462` as written; the key's and the page's floats as printed, to the bit |
| `too_many_arguments` | plate.rs `meters`, `seal_row`; duel-app pipes.rs `d` (the pipeline table's const constructor) | ports of the Lisp's signatures / one row of the table; the codebase's existing convention (rig.rs, canvas.rs, ...) |
| `type_complexity` | canvas.rs `tris_clip` | the two cut cases' closures take the triangle sink as a `dyn FnMut` |
| `match_overlapping_arm` | none: rewritten (below) | |
| `manual_clamp` | touch.rs `hi_at_p` | the Lisp's compares in their order (flow.rs's existing `(CL MIN / MAX, in their order)` precedent) |
| `module_inception` | `touch::touch` | engine/lisp/touch.lisp's port, named after it |
| `new_without_default` | duel-app pipes.rs `Layouts::new` | built once by the GPU setup; no `Default` user |
| `needless_range_loop` | duel-look tests/fk.rs | `k` also names the matrix cell in the message and the key's index |
| `dead_code`, `clippy::all` | spikes/m0a (crate level) | the M0a spike, kept as measured (M0A_SPEED.md): not linted |

Code edits, each evaluation-equal:
- cine/mod.rs `camera_side`: a cast of an `f32` to `f32` dropped;
- hud/data.rs `marks`: the explicit lifetime elided (the same signature);
- hud/model.rs: two tuple-of-unit expressions split into four statements (the same calls in the same order);
- hud/webhud.rs: the intro's `match c.cf { ..120, ..225, ..250, _ }` written as `..120, 120..225, 225..250, _` (an integer, first match
  wins: the same arms); a single-arm `match` on `burst_ok_p` as `if let` (the same pattern, the same early return);
- duel-app render/frame.rs: `&**dst` → `dst` (auto-deref, the same reference);
- tests: duel-look audio.rs's return type as a `type` alias; duel-app tests/game.rs an unneeded `mut`, an unused binding `_`, and
  `extend(drain(..))` → `append` (the same lines in the same order).

**`#![forbid(unsafe_code)]`** at the top of duel-sim's, duel-look's and duel-data's lib.rs: none had any `unsafe` (checked by grep before).
duel-app keeps its commented web-boundary `unsafe` (the pads buffer, the audio memory).

### The finger stamp (the ledger's carry from the RNG chase: not moot, fixed)

- **What reads it.** TOUCH-NOW is `(* 1000f0 (aref *input* 10))`, ELAPSED-TIME in ms (platform.lisp TOUCH-POLL), and touch.lisp's clock
  compares it with the events' stamps: the press-tap (`now - t0 >= press-ms` 40), the flick window, the rest (`now - pt >= tap-ms` 120,
  the resting thumb's guard) and the chip holds (`now - chip-t >= hold`). Taps on a lift compare stamp with stamp.
- **The frozen page** stamps a finger `ts - pf_t0` and counts ELAPSED-TIME `now - pf_t0` (platform.c:39, :130): one origin, no offset.
- **The Rust page** stamped the absolute `page_ns(now_ms)` while TOUCH-NOW counted from the page clock's origin. Under `?stills` the origin
  is one browser frame (the 17 ms the chase saw); on the default page it is the first ready frame (Task 9b's fix round 1), i.e. the whole
  load. A thumb held still on a phone rested **3,125 ms** after it went down after a 3 s load, instead of 120 ms; the press-taps and the
  chip holds (爆, the pause tab) were as late.
- **The fix** (duel-app and one `PageClock` method): `PageClock::stamp_ns(now_ms)` is `page_ns(now_ms) - origin` (0 before the clock
  starts: an event during the load counts from the first frame); `Game::touch` stamps with it and calls `Keyboard::touch`, which now takes
  the stamp; main.rs's focus loss uses it too. `Fingers` and `duel-tools draw` are unchanged: the key's scenes with fingers are not
  `"dt": "page"` scenes, so their stamps and ELAPSED-TIME both count from the stub's clock at 0 (no page scene has a finger).
- **Test** duel-app `tests/game.rs` `touch_stamps_share_the_clocks_origin`: the default page's path (`refresh` first at 3,000 ms), debug
  2505 (a one-handed fight on a phone), a finger still in the flow pad; the rest must come 120-150 ms after the finger went down. HEAD
  before the fix: 3,124.7 ms (fails); after: passes. The alloc test's touches go through `Game::touch` too (its clock's origin is 0).
- page-log-check rows 7 / 8 (`?stills`) stay equal with the 17 ms gone (gates below).

### The carries (M3A_NOTES §11 "Carries to M3b"), checked off

| carry | outcome |
|---|---|
| The HUD (`hb` / `hk` drawn, the pause grade `p[8]`, the ko floor; the Lisp HUD's host tests) | done: Tasks 2-4 (§2-§4; hud-engine 74 + paint-shapes 9 + lhud-geom 58 + lhud-menu 51 + lhud-charset 5 ported) |
| The sound (`Scene.sounds` played; `:select` on pause) | done: Task 6 (§6: every sound and the mixer's PCM bit for bit, 53 scenes' sound equal; pause's `:select` in the `pause` scene's `.au`) |
| The touch deck, its sim branches, input-test's 7 device checks, touch-test's 95 | done: Task 7 (§7) |
| The phone values as live inputs (coarse, one-hand, the scene scale, the auto render scale) | done but the auto render scale: Tasks 7-8; `*auto-render-scale*` is a DIVERGENCES §2 row (M5 or a ruling) |
| Saving and the `soulduel.*` protocol | done: Task 8 (§8) |
| The menus, their camera (R23) and idle clips (R10) | done: Task 5 (§5) |
| The debug commands the looks gate's scenes need | done: Task 9a (§9a: the in-scope scripts' 45 distinct commands; 2106 a no-op, DIVERGENCES §2) |
| The dev line | done: removed with the HUD (Tasks 3-5; no `// dev:` site left) |
| The whole stills sheet | done: Task 10 (§10), keys kept on both pages; re-rendered below |
| The screens' keys after `flow_update` (R30) | done: Task 5 (§5 "FLOW-UPDATE's order and the two hooks") |
| The console's other LOG-MSG lines | done: Task 9b (page-log-check rows 6-9 compare them; the in-frame order is DIVERGENCES §4's port choice) |
| The overlay on a real failure; the 30 s watchdog | the watchdog done (Task 9b: page-smoke rows 10 / 11 fire it and keep an earlier overlay); a real GPU failure stays undriven (no headless run makes one): carried to M5 (the phone check) |
| index.html's non-gzip branch (the wasm magic) | done: Task 9b (page-smoke row 6); its "server already decoded" branch is undriven (9b's Minor 5, carried) |
| run.mjs's `cancelAnimationFrame`, then the page-side rollout check | done: Task 9a (the wrap) and 9b (`row_9_runs_rollouts` 390 / 390, page-log-check row 9 past a rollout) |
| Startup to the first battle frame on both pages | done: Task 9b (§9b, frozen 4.26 s, Rust 3.51 s); re-measured below |
| Profile the ~5 % sim loss | done: profiled (above) |
| The portrait band beyond 390x844 DPR 1 | partly: the draw key's touch-fight-dpr (1024x2216, DPR 2.625) is equal natively; the page rows run at DPR 1 (9b's Minor 9): carried to M5 (the phone) |
| ken-nozarashi-026's held pose | closed: the page clock's start (§10, the RNG chase; 0.8277 → 0.9992) |
| render/mod.rs split | done: Task 4 (§4) |
| The final review's deferred minors: `SlowDraw.now` never cleared; scene.rs's CSS-pixel comment; the `perf:` line's constant pixel-lights / draws / tris; `Scene.sounds` drained per frame | the last done (Task 6's Player drains each frame); the first three still true: carried to M4 |
| The final re-review's minors: unfocused pacing; the watchdog's overwrite and wall-seconds count; early commands under `?stills` | done: Task 9b (§9b's carries table) |
| The ledger's M3a deferred minors (gen.py's `.run2` / INDEX `-dirty` / partial runs / the default settings line / `f[10]`; 86110's hold frame; `anim_crossfade_blends`; the Nomi body, Oni's glows and Task 7's unreached looks; `LookQueue::push` `pub`; draw's INDEX unwraps; `Kind::of_hit`'s panic; AURA-CAP-UPDATE and `*no-draw*`; `kit.face`; SLOW-DRAW's prose proofs; `hint_on`'s scan) | still true, none in a file this task touched: carried to M4 as one list (M3A_NOTES §11) |
| The page clock's first-frame dt | closed: §10 (`?stills`) and §9b (the default page) |

### The deferred minors of M3b's tasks (the ledger's `minor (deferred)`), carried to M4

None sits in a file this task touched with a trivial fix, except Task 5's Minor 7 (input.rs's header said the keys are copied "once per
update (`Game::keys`)"; it is `Game::key` events now): fixed here. The rest, by task (each review's file in the lead's ledger):
- **Task 1:** idle scenes share `.au` / `.vpad` hashes (not coverage); gen.py's mismatch list named `same`, `.run2.*` never cleaned;
  page code 1's one-shot and exit-7 paths unexercised; no match-end vpad read after RESULTS in touch-hold.
- **Task 3:** stale comments (tests/draw.rs:103, draw.rs:18's exit-2 line); the charset check scans Rust literals (fine while the menus
  live in the same directory).
- **Task 4:** `HudGpu::draw`'s `back: bool`; hud.rs and gpu.rs import each other; c084f0de's subject names the split; the blend test
  checks blend 4's colour factors only.
- **Task 5:** a refused PRACTICE plays `confirm` then `back` in one frame (SELECT's refusal only `back`); the `flow::set_flow` row's
  rollout wording; `floats_but_one_run` accepts any contiguous span (not whole records); the alloc test's warm-up comment and its
  missing post-warm rollout count; draw.rs re-implements ONEHAND-INIT's settings; the `ScreenInput` composite-device constraint
  (stated, met); ten `self.md.clone()` `Rc` bumps a frame in the menu views.
- **Task 6:** index.html makes a `Float32Array` view per pull; the bank-into-mixer loop written three times and the keyed-frame compare
  twice; `audio::key` and the recorder ship in the page library; a double blank line in play.rs; no `startup:` line if the game stops
  before its first frame.
- **Task 7:** the recogniser's default knobs hand-copied; PORTRAIT-P from two sources, ONE-HAND-EFFECTIVE-P twice; CORE-TOUCH-P three
  ways in core_sim.rs; `rv_holding_p` dead; RF5's mid-match DPR / insets change unkeyed; canvas.rs and core_sim.rs over ~600 lines;
  `Match.thumb` carries look-only data; `ring`'s underflow with no seals (no kit).
- **Task 8:** no automated wake-lock / MANUAL check; the pads-buffer layout as literals; `pads_buffer`'s pointer outlives its guard
  (commented); menu.rs's hard-coded pad buttons; the HAND row searched three times; the page store in `cpu::fq`; the W3C pad shape in
  duel-sim; a circular part of `pad_axes_hat_and_slots`; the non-number `soulduel.*` case unexercised; `sdl_of_w3c`'s slice past
  `W3C_NB`; `TouchDeck::read`'s `expect` for P2; the `pads: off` line not asserted.
- **Task 9a:** FORCE-CMD presses a default button for kit commands outside its list (the Lisp presses nothing; matters once ICHIGO-TEST's
  P2-action rows port); `force_special`'s dummy distance; a missing battle handled two ways; a third `View` construction; coverage notes;
  the 182-step script's provenance; `try_kit_command` `pub`.
- **Task 9b:** the early-command test recomputes its formula; page-smoke row 6 drives only the fallback branch; the cut model against
  `PageClock` past `TITLE_CATCH_UP`; rows 7 / 8 at DPR 1; the draw gate's mask covers SELECT only (the look hides the two on all five
  menu screens); row 9's `t=1` reasoned, not measured on the frozen page; the startup measure's Enter cadence (noted in §9b).
- **Task 10:** stills.py does not clear stale output directories; no 0.98 threshold in the tool; no test of the tool's own logic.
- **The RNG chase:** the wasm branch of `mod_f32` has no wasm-run test (both forms are tested natively by name); the catch-up assumes
  `now_ms == raf x frame`; draw-scenes.json lost its trailing newline. (Its Minor 5, the touch stamps' origin, is fixed above.)

### DIVERGENCES §2's temporary M3b-R1 rows, audited

Every refusal M3b added is in a row that says which milestone removes it:
- the Hisagi / Yamamoto picks on SELECT, PRACTICE on MODE, debug 2404 (SELECT with P1 Hisagi; named in the row now) and the touch scenes
  re-keyed on Kenpachi's card: the `screens.rs` row, **temporary: M4 / M5 remove them**;
- Hisagi / Yamamoto undrawn on TITLE / MODE / SELECT / SETTINGS / CONTROLS: the `draw/fighter.rs` row, **M4 removes it, with the draw
  tool's mask** (wording made explicit);
- `*auto-render-scale*`: its own row, temporary, M5 or a ruling.

### Carried, in short

- **M4:** Hisagi and Yamamoto (the M3b-R1 rows above; the 6 M4 stills; cvc-kh / cvc-hk / cvc-yk skipped); the `musl_powf` inline
  (optional, profile above); M3a's final review's three minors still true and the ledger's M3a minors (the carries table); every M3b
  task's deferred minor (the list above).
- **M5:** PRACTICE; `*auto-render-scale*` (or a ruling); the overlay on a real GPU failure; the portrait band past DPR 1 on the page and a
  real pad: the phone and the user's playtest.

### The gates (the final tree, release dist `dist/rs-m3b-release`)

| gate | result |
|---|---|
| `cargo clippy --workspace --all-targets` (also `--release`; duel-app / -look / -sim / -data on wasm32) | 0 warnings |
| `tools/port/replay-gate.sh` | 22 OK |
| `tools/port/replay-gate.sh --live` | 20 OK |
| `tools/port/replay-gate.sh --wasm` / `--wasm --live` | 22 OK / 20 OK |
| `duel-tools cvc --check $ORACLE/cvc-tag.txt` | 88 lines equal |
| `ORACLE=build/oracle cargo test --release --workspace` | 363 passed, 0 failed, 3 ignored (362 at the base, + `touch_stamps_share_the_clocks_origin`); also 362 / 0 / 3 after the clippy commit alone |
| `duel-tools draw --check --exact` on all 61 scenes | 60 OK; cine-ic-kessa-getsuga at the tolerance (fxa 2.05e-7, DIVERGENCES §3's long-float `pi`, as since M3a; `--exact` stops at frame 110 with 3.7e-9); 0 allocations in every scene (122 allocation lines, all 0) |
| `tools/port/page-smoke.sh dist/rs-m3b-release` | 13/13 (12/12 at load 2-5 before the final review added row 13; row 1: 1,007 frames done at virtual 16.9 s; startup heap 106.8 MB) |
| `tools/port/page-log-check.sh dist/rs-m3b-release` | rows 1-9 PASS at load 5-21: row 1 410 combat + 5 hash; row 2 Hisagi stopped once; row 3 268 + 3; row 4 (120 Hz) 2 + 1; row 5 the 35 `soulduel.*` items equal; row 6 (duel-flow) 15 combat, 14 LOG-MSG; row 7 (duel-mobile) 22 + 1, 15 LOG-MSG; row 8 (duel-touch) 128 + 4 (14 P1), 6 LOG-MSG; row 9 (past the rollouts) 382 + 5 |
| `stills.py --rust dist/rs-m3b-release --twice` (61 stills, 8 scenarios) | 61 of 61 byte-identical over two renders; 55 at SSIM 0.9983-1.0000; under 0.98 only the 6 M4 stills: menus select-1 (Hisagi) 0.9748, select-2 (Yamamoto) 0.9645, mobile intro / neutral / close / paused (Hisagi on the frozen page) 0.9243 / 0.6777 / 0.5136 / 0.5392. No other still under 0.98 (sheets in build/port/stills-m3b-close/) |

Rows 7 / 8 (`?stills`) gave the same counts as Task 9b's with the finger stamp's 17 ms gone: they do not discriminate it (the proof
is the native test, §11 "The finger stamp"). The sim gates ran on the tree with the stamp fix; nothing in them reads a stamp.

### The release dist (Step 5; not published)

`tools/port/build-web.sh duel-app dist/rs-m3b-release release` on the final tree (rebuilt after the final review's fixes; the table is that build's). `index.gzip.wasm` is 10,421,865 B (under the Artifact's
15 MB), and it decompresses to `index.wasm` byte for byte (39,322,053 B; not published: over 15 MB). sw.js's precache list (`FILES`)
names index.gzip.wasm and not index.wasm (the lead's ruling, DIVERGENCES §2). The files the Artifact publishes:

| file | bytes | sha256 |
|---|---|---|
| index.html | 12,958 | `eee68979cb698ee2855b23c03e927527e8c64f5054cc485a6ba8c5e14f56c08e` |
| index.js | 114,291 | `74cd6e9af556b00d1b14f4c13fd0fe9b75b138d320243c08d49840f97820e520` |
| index.gzip.wasm | 10,421,865 | `7f1a48ec31e3b63d24e094541b67c45df35e8fe981028a56a2148a0441708335` |
| pwa.js | 9,715 | `45bd19341866be4d8a5b0bf9ab29e7130b72d0d5fe5b67c99117e5cf66baa7ce` |
| sw.js | 1,888 | `57d67c709d7c565f08ee970f48dca72d1a00d6f9e2fbb5c4bdcc17881c0b1ed6` |
| manifest.webmanifest | 584 | `fd1ac6e20cd7ce95f71fde3643e7c030a4a986e2e9396da97b3298d50b395b97` |
| apple-touch-icon.png | 15,112 | `01977fb64663b2a5b3fef847aa997d4669af9370d8113f7f10f6c1adfec53951` |
| icon-192.png | 17,704 | `350d602b8bcb3424b2ff512531323e87ddf64f6322cc8164631a5f087aec3c03` |
| icon-512.png | 50,036 | `a8e1c62508da2f00a381b26543de679f2f93b6dd699b481a57b5958972630e20` |
| icon-maskable-512.png | 38,385 | `f27a8839077d0126a924b67c77dc3b19c366f7910bc32e074a239872707e6c50` |
| manual.html | 110,540 | `504139a7f6f06adda3c9d98b66ae8194ab65bf3e06852739a7deb876ea3c4ade` |

### The final review's fixes (2026-11-29; its three Important findings)

- **I1, a finger stamped at the Bevy update.** Every `TouchInput` of an update took that update's time, so two events in one update had
  one stamp (a tap's length off by up to a frame either way; the press-tap a frame late). Now index.html's capture-phase listener
  (`pointerdown` / `pointermove` / `pointerup` / `pointercancel`, touch pointers on the canvas) calls `bridge::touch_stamp(pointerId,
  phase, performance.now())` when the browser dispatches the event, before winit's own listener on the canvas; winit's web `Touch.id`
  is that `pointerId` (winit 0.30.13 `web_sys/pointer.rs`, `event_loop/window_target.rs`), and a `pointermove` counts as many entries as
  winit makes moves of it (its coalesced events where the browser has `getCoalescedEvents`). `drive` hands each `TouchInput` to
  `Game::page_touch`, which takes the stamp back by id and phase (`take_touch_stamp`: the first matching entry; the same finger's
  earlier ones go with it; 64 entries) and falls back to the update's time when none was recorded (natively, `duel-tools draw`, a
  touch before the wasm is up). The stamp then goes through `PageClock::stamp_ns` as before. A function call per event, not a raw
  buffer: no pointer and no `unsafe`. Test `touch_events_keep_their_own_stamps` (two events in one update: a lift 130 ms after its down
  is no tap, one 60 ms after is a tap at its own stamp): before the fix the down's stamp read the update's 5000.0 against its own
  4850.0; after, passes. What is left (coalesced moves at one stamp, a touch during the load): DIVERGENCES §2's new row.
- **I2, a page hidden without a blur.** `drive` read `WindowFocused` only. `input::window_lost(focused, occluded)` now also counts
  `WindowOccluded { occluded: true }` (winit's `visibilitychange`), as platform.c counts WINDOW_HIDDEN / WINDOW_MINIMIZED with
  FOCUS_LOST; `Game::focus_lost` releases the keys, clears the touch slots and sets FOCUS-LOST-P, so the pause opens. Test
  `occlusion_is_a_focus_loss` (a thumb held in a one-handed fight, the page occluded): before, the fight ran on (no pause); after,
  paused with no finger held.
- **I3, any window error over the running game.** The `error` / `unhandledrejection` listeners now show the overlay only for the wasm's
  own faults (`RuntimeError|unreachable|abort`, engine/web/shell.html's filter); the console hook's checks (a panic, a lost device, a
  rendering error, Bevy's quit, a failed pipeline) are unchanged. Both `ctx.resume()` calls have `.catch(() => {})`. An overlay after the
  renderer is ready reads "The game stopped: ... Reload to continue."; before it, "Cannot start: ...". page-smoke row 13: after 2005
  starts a fight, a timer's `throw`, a rejected promise and a `Script error.` ErrorEvent leave no overlay and the frames go on, and a
  rendering error after the start shows "The game stopped: ...". On the pre-fix dist the row fails (overlay `block` at 5 s, "Cannot
  start: ..."); on the new dist it passes. Rows 4 (nogpu), 5 (the console hook), 10 and 11 (the watchdog) keep their overlays.
- **Gates after the three fixes** (release dist rebuilt; its new hashes are in "The release dist" above): `cargo clippy --workspace
  --all-targets` and duel-app on wasm32 0 warnings (`drive` gets a `too_many_arguments` allow: a Bevy system's parameters); `cargo test
  --release --workspace` 365 passed, 0 failed, 3 ignored (+ the two tests above); `draw --check --exact` 60 of 61, cine-ic-kessa-getsuga
  at the tolerance as before; page-smoke 13/13 (row 1 at load ~5); page-log-check rows 1-9 PASS with the same counts as before (rows 7 / 8,
  the touch scripts, equal to the frozen page with the dispatch stamps). duel-sim untouched in this pass, so replay / cvc were not rerun.
