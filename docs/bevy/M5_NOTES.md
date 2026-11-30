# M5 notes: the parity sweep

Plan: `docs/bevy/plans/2026-11-30-m5-parity-sweep.md`. Each task writes its own section (M5-R11).

## 7. Page carries and the render scale (Task 7)

### 7.1 The render-scale ladder (M5-R7)

- **What.** `duel_app::page::RenderLadder` is render.c r_timing's quality half (engine/c/render.c 393-433), with its statics as fields
  in their C types (`t_prev`, `t_first`, `t_win`, `t_up`, `t_lock` f64; `backoff`, `win_sum` f32; `win_n`, `ok_wins`, `level` int) and
  its float ops in its order. `page::quality(level)` is render.lisp END-FRAME's ladder: level 0..5 = render scale 1.0 / 0.9 / 0.8 / 0.7
  with 8 per-pixel lights, then 0.7 with 3 and with 1.
- **Its signal.** `drive` (main.rs) calls `frame(coarse, now_ms())` once per update that ran a frame (the update draws its last frame),
  after the draw, so the level applies to the next frame, as END-FRAME sets `*render-scale*` / `*pixel-lights*` after `r_frame`. The
  time is `performance.now()`, emscripten_get_now's. `auto` is `TouchDeck.page.coarse`, which ONEHAND-INIT's `*coarse*` reads (page get
  0) and which turns `*auto-render-scale*` on (onehand.lisp 160). Off, the level is 0, as r_timing returns 0. The next update's
  `SceneInputs` carry the level's scale and lights (draw/frame.rs `fill_post` and `u[71]` already read them; gpu.rs `prepare` rebuilds
  the targets when `p[4]` / `p[5]` change).
- **Signature.** The brief names `frame(dt_ms, t_ms)`. The port takes `t_ms` alone and derives dt as r_timing does
  (`(float)(t - r_t_prev)`), so the two cannot disagree.
- **The two constants.** `*frame-budget-ms*` 18 and `*render-scale-min*` 0.7 are engine defvars, not in the extracted tuning, and
  nothing in the game sets them: `page::FRAME_BUDGET_MS` and `RENDER_SCALE_MIN`, with `// port:` lines.
- **The `perf:` line.** Its format and 2 s window stay. Its constant fields now report real values: `render-scale` and `pixel-lights`
  from the ladder's level (8 at level 0, the input value, as r_timing prints it, not the toon shader's 2), `draws` and `tris` from the
  last drawn frame (render/frame.rs `draw_queue` sums records and `count / 3` per record, as r_draw_queue and `r_tris` do; atomics
  beside `DONE`, `render::draw_counts`).
- **Catch-up.** Under `?stills` the first ready update runs several title frames and the ladder sees one frame. Under `--fixed-dt` each
  refresh is 16.67 ms, under the 18 ms budget, so the ladder never moves there, on either page.

Test `page::tests::ladder_matches_r_timing`, each change worked out by hand in the test's comments:

| sequence | changes (t ms, level) |
|---|---|
| steady 30 ms from t 100 | (1120, 1) (2140, 2) (3160, 3) (4180, 4) (5200, 5), then level 5 holds (MAXLEVEL) |
| steady 15 ms from t 100000 | none |
| oscillation from t 100: 30 x 34, 15 x 670, 30 x 34, 15 x 1340 | (1120, 1) (11170, 0) (12190, 1) (32290, 0): the first step down locks to 11120 (r_t_up starts at 0), the up comes at the first good window past it (ok_wins counts on while locked); the second, 1020 ms after an up, locks 20 s |
| oscillation from t 100000: 30 x 34, 15 x 201, 30 x 34, 15 x 670 | (101020, 1) (104035, 0) (105055, 1) (115105, 0): no lock on the first step, a 10 s lock on the second |
| steady 21 ms with a 300 ms stall, from t 100000 | none: the stall is left out of the average (21), counted it would be 28.97 and step down at 101014 |
| auto off, steady 30 ms | 0 throughout |

`page::tests::ladder_quality`: levels 0..5 as the singles 1.0 0.9 0.8 0.7 0.7 0.7 (bit for bit) and 8 8 8 8 3 1 lights.

On the page: @LADDER_PAGE@

### 7.2 Key order

`drive` reads Bevy's `KeyboardInput` messages in order (`input::key_events`: a down that is not a repeat, an up; platform.c
`SDL_EVENT_KEY_DOWN` with `!e.key.repeat`, `SDL_EVENT_KEY_UP`), not `just_pressed` then `just_released`. A held key released and pressed
again in one update now ends down with its press (it ended up). Test `input::tests::release_then_press_in_one_update_ends_down`
(also pressed-then-released: a press, not down; and a repeat is no press). Bevy's own release of every key on a focus loss
(`KeyboardFocusLost`) is not a `KeyboardInput` message; `Game::window_events` releases them (platform.c's FOCUS_LOST), as before.

### 7.3 Small carries

- **The stamps past 64.** bridge.rs `TouchStamps::push` follows pf_touch_push's room rule: full, a move is dropped and anything else
  overwrites the last entry (it dropped the oldest). Test `bridge::tests::touch_stamps_past_64_follow_platform_c`: 65 events (a start,
  63 moves, then a 65th move dropped and a 65th end over the 64th entry); the oldest stamp is kept.
- **The pads.** Measured on rs-m4b-release and the frozen page with a stubbed `navigator.getGamepads` returning five standard pads
  (W3C 0-4):
  - The frozen page (with `gamepadconnected` dispatched for each, which SDL's emscripten joystick needs) logs `gamepad 0` .. `gamepad 3`
    and no `gamepad 4`: pf_pad_added finds no free slot. The Rust page copies indices 0-3 (index.html's tick). Pad 4's A on the title
    does nothing on either page; pad 0's opens MODE on both.
  - The frame of lag: none. The rAF callbacks run `tick` (index.html) before `real` (winit's) in every refresh
    (`tick,real,tick,real,...`, a wrapped requestAnimationFrame), so the frame reads the copy made in its own refresh. The stub's first
    read of pad 0's press and the `duel -> MODE` line carry the same virtual time (4000.000). The order follows from the code: winit's
    first request is made after `init()` returns, and index.html's `requestAnimationFrame(tick)` runs in that same task, before any
    update; each callback re-registers in its own run, so the order holds. The frozen page samples inside its frame (SDL_PumpEvents).
  - page-smoke row 16 pins both: one `duel ->` line after the stub, MODE, at pad 0's read time.
  - Gap, written up, not fixed: SDL slots pads by connection order, so with W3C index 3 empty and a pad at index 4 the frozen page opens
    it (slot 3); the Rust page never copies index 4. Closing it needs index.html to copy more indices and `Pads::pump` to slot any
    index (duel-sim pads.rs, outside this lane). Reached only by a fifth pad left after a lower one is unplugged.
- **`HwRef::Perfect`.** fighter.lisp's `*PERFECT-HW*` is a DEFPARAMETER built at load. `hw_of(Perfect)` now reads its three knobs
  (`*PERFECT-COUNTER-DAMAGE*`, `*PERFECT-COUNTER-STUN*`, `*HITSTOP-HEAVY*`) from the data's tuning (their load values, literal keys: no
  allocation), not the match's live `knobs`. Test `combat::tests::perfect_hw_is_a_load_time_snapshot`: the knobs written to 999 / 99 /
  9 through `Arc::make_mut` leave the window at 60 / 36 / 8. No trace writes these knobs, so the gates do not move.

### 7.4 Write-ups

- **A real GPU failure's overlay.** index.html shows the overlay on the log lines Bevy / wgpu print when rendering stops (`Caught
  DeviceLost error`, `Caught rendering error`, `Quitting the application`, `render: pipeline N failed`) and on a wasm trap. page-smoke
  row 5 logs those lines through the page's console; headless Chrome cannot lose a real device (Bevy makes its own, out of the page's
  reach). What stays unchecked is that a real loss prints one of those lines. **The user's phone check:** with the game running, switch
  to other heavy apps until Android kills the GPU process, or turn the screen off for a minute, then come back: the page shows "The game
  stopped: ... Reload to continue." (or keeps playing), never a black or frozen canvas.
- **A scrolled-out canvas whose tab is then hidden.** winit sends `Occluded` only on a change, so a canvas scrolled out of view
  (`Occluded(true)`, ignored while the page is visible: M4a-R11) sends nothing when the tab is then hidden. index.html's
  `visibilitychange` latch (`bridge::page_went_hidden`, read by `take_went_hidden` at the next update) does not depend on winit, so the
  hide still reaches the game as platform.c's WINDOW_HIDDEN (page-smoke row 15 drives the hide, row 14 the scroll). What stays is a
  manual check in a real browser. **The user's phone check:** in a fight against the CPU, scroll the page (if it scrolls) or switch to
  another app and back: the fight is paused on return.
- **mobile-probe.py at DPR 1 and 3.** @PROBE@

### 7.5 Rows to close elsewhere (for the lead)

DIVERGENCES.md is not in this lane. Suggested edits:
- §2 `*auto-render-scale*` row: closed by M5 Task 7 (the ladder on r_timing's signal, M5-R7; this section).
- §2 `HwRef::Perfect` row: closed (a load-time read, §7.3).
- §2 the fingers' stamps row: add that the stamp buffer's overflow follows pf_touch_push (§7.3).
- §2 the pads row: add the index-4 gap of §7.3 (SDL slots by connection order).

### 7.6 Gates

@GATES@
