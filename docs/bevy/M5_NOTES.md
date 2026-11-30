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
  beside `DONE`, `render::draw_counts`). The ladder is one `Resource`: `drive` walks it, `perf` reads its level (fix round 1: no
  second copy of the level).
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
| 250 ms frames (20) / 249 ms frames (5) from t 100000 (fix round 1) | none (each a stall: no counted frame) / (101245, 1) |
| steady 30 ms from t 0 (fix round 1) | (1050, 1) (2070, 2) (3090, 3) (4110, 4) (5130, 5): the call at 0 is no start, the clock starts at 30 |

`page::tests::ladder_quality`: levels 0..5 as the singles 1.0 0.9 0.8 0.7 0.7 0.7 (bit for bit) and 8 8 8 8 3 1 lights.

On the page: a wall-clock run (`run.mjs dist/rs-m5-t7 --mobile --size 390x844 --secs 30`, debug 2028 at 1 s:
Yamamoto's fight, SwiftShader at DPR 3 on a machine at load ~100+, so 250-400 ms frames, most of them left out as stalls) steps down as
r_timing would: its `perf:` lines read `render-scale 0.80 pixel-lights 8`, then `0.70 pixel-lights 8`, then `0.70 pixel-lights 1`
(draws 101-103, tris 16212-16532). Stepping back up needs frames under 18 ms, which SwiftShader never gives; the host test covers it.
Under `--fixed-dt` (every page check) the `perf:` lines stay `render-scale 1.00 pixel-lights 8` with the coarse pointer on (the
mobile-probe runs, the stills' `mobile`).

### 7.2 Key order

`drive` reads Bevy's `KeyboardInput` messages in order (`input::key_events`: a down that is not a repeat, an up; platform.c
`SDL_EVENT_KEY_DOWN` with `!e.key.repeat`, `SDL_EVENT_KEY_UP`), not `just_pressed` then `just_released`. A held key released and pressed
again in one update now ends down with its press (it ended up). Test `input::tests::release_then_press_in_one_update_ends_down`
(also pressed-then-released: a press, not down; and a repeat is no press). Bevy's own release of every key on a focus loss
(`KeyboardFocusLost`) is not a `KeyboardInput` message; `Game::window_events` releases them (platform.c's FOCUS_LOST), as before.

### 7.3 Small carries

- **The stamps past 64.** bridge.rs `TouchStamps::push` follows pf_touch_push's room rule: full, a move is dropped and anything else
  overwrites the last entry (it dropped the oldest). Test `bridge::tests::touch_stamps_past_64_follow_platform_c`: 65 events (a start,
  63 moves, then a 65th move dropped and a 65th end over the 64th entry); the oldest stamp is kept. Fix round 1 (the review's I1): the
  buffer is a per-update queue as pf_pump's is (`pf_ntev = 0` each frame): `drive` empties it after the update's `TouchInput` loop
  (`bridge::clear_touch_stamps`), so a stamp winit never delivers leaves with its update instead of filling the 64 entries for good
  (the old drop-oldest flushed such stamps; the room rule alone would not). Test `a_stale_stamp_leaves_with_its_update`.
- **The pads.** Measured on rs-m4b-release and the frozen page with a stubbed `navigator.getGamepads` returning five standard pads
  (W3C 0-4):
  - The frozen page (with `gamepadconnected` dispatched for each, which SDL's emscripten joystick needs) logs `gamepad 0` .. `gamepad 3`
    and no `gamepad 4`: pf_pad_added finds no free slot. The Rust page copies indices 0-3 (index.html's tick). Pad 4's A on the title
    does nothing on either page; pad 0's opens MODE on both.
  - The frame of lag: none. The rAF callbacks run `tick` (index.html) before `real` (winit's) in every refresh
    (`tick,real,tick,real,...`, a wrapped requestAnimationFrame), so the frame reads the copy made in its own refresh. The stub's first
    read of pad 0's press and the `duel -> MODE` line carry the same virtual time (4000.000). Each callback re-registers in its own run, so the
    order, once `tick` is first, holds; that winit's first request comes after index.html's (which follows `init()` in the same task)
    is what the run shows, not something this task proved from winit's source. The frozen page samples inside its frame (SDL_PumpEvents).
  - page-smoke row 16 pins both: one `duel ->` line after the stub, MODE, at pad 0's read time.
  - Gap, written up, not fixed: SDL slots pads by connection order, so with W3C index 3 empty and a pad at index 4 the frozen page opens
    it (slot 3); the Rust page never copies index 4. Closing it needs index.html to copy more indices and `Pads::pump` to slot any
    index (duel-sim pads.rs, outside this lane). Reached only by a fifth pad left after a lower one is unplugged.
- **`HwRef::Perfect`.** fighter.lisp's `*PERFECT-HW*` is a DEFPARAMETER built at load. `Match::new` now builds it once from the
  loaded knobs (`combat::perfect_hw`, `Match.perfect_hw`, beside `mirror_rim` in state.rs: one field, listed in `match_clone!`) and
  `hw_of(Perfect)` returns it: no lookup or panic path in the step (fix round 1; the first cut read the data's tuning at each hit), and
  never the match's live `knobs`. Test `combat::tests::perfect_hw_is_a_load_time_snapshot`: the knobs written to 999 / 99 /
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
- **mobile-probe.py at DPR 1 and 3.** `tests/mobile-probe.py` reads no `--dpr` (it takes DIST only and runs run.mjs's `--mobile`, whose
  default is DPR 3). The script lacks the flag; DPR 1 ran from a scratch copy with only `"--dpr", "1"` added to its run.mjs call (and
  its log directory moved to build/p2-dpr1).
  - **DPR 1: ALL PASS** (every size and the insets: CvC framing 83/83 = 100 %, every set shot inside the band, text floor met).
  - **DPR 3: 23 FAIL (a finding).** Every size's CvC framing fails (0-7 %), and most set shots. The game sees a 390x844 *physical* window
    at density 3 (`duel frame 390x844 (css 130x281)`), where the frozen page sees 1170x2532 (`platform: 1170x2532 px (density 3.00)`):
    the boxes are laid out for a 130 x 281 CSS screen. The cause is the page's surface, not the game: winit sizes the canvas from
    `ResizeObserver`'s `devicePixelContentBoxSize`, and headless Chrome 158 under run.mjs's `Emulation.setDeviceMetricsOverride` reports
    it as 390 at `devicePixelRatio` 3 (probed: `devicePixelContentBoxSize` 390, `contentRect` 390, `canvas.width` 390, dpr 3), so the
    backing store and Bevy's `physical_width` stay in CSS px while `scale_factor` is 3. SDL (the frozen page) multiplies the CSS size by
    `devicePixelRatio` itself. The draw key's DPR scenes (touch-fight-dpr at 1024x2216, DPR 2.625) are exact natively, so the game's
    portrait camera and deck are right when the surface is. Whether a real phone's Chrome reports `devicePixelContentBoxSize` in device
    pixels (the spec says it does) is not provable headless. Not fixed here: a fix would size the surface by `clientWidth x
    devicePixelRatio` against winit's own observer (Bevy's window plumbing), and the headless case may be the emulator's alone.
    Checked after: rs-m4b-release shows the same 390 backing store at dpr 3 (the failure predates this task), and the frozen page's own
    `#canvas` gets `devicePixelContentBoxSize` 390 too under the same emulation (its backing store is 1170x2532 only because SDL sizes
    it from CSS px x dpr): the emulator reports CSS px for every element, so this is an emulator artifact unless a real phone does the
    same; the phone check decides.
    **The user's phone check:** on the phone, 6 s after load the console line `page: canvas WxH css CxD dpr R` must show W = C x R
    (e.g. 1080x2340 for 360x780 at 3); visibly, the thumb deck and the HUD at their usual size and the picture sharp, not a third of
    the size or blurred.

### 7.5 Rows to close elsewhere (for the lead)

DIVERGENCES.md is not in this lane. Suggested edits:
- §2 `*auto-render-scale*` row: closed by M5 Task 7 (the ladder on r_timing's signal, M5-R7; this section).
- §2 `HwRef::Perfect` row: closed (a load-time read, §7.3).
- §2 the fingers' stamps row: add that the stamp buffer's overflow follows pf_touch_push (§7.3).
- §2 the pads row: add the index-4 gap of §7.3 (SDL slots by connection order).
- §2 (or §4) a new row, the ladder's catch-up: `?stills`' first update runs several title frames, and the ladder sees one frame with
  the summed dt where END-FRAME calls r_timing per frame (the extra frames' dt about 0). Harmless today: one frame under 250 ms cannot
  lift a 1 s window past 22.5 ms (about 21.7 at most), and under `--fixed-dt` the ladder never moves.

### 7.6 Gates

Run on bevy-m5-t7 (a9735474 + this section's docs), the release dist `dist/rs-m5-t7` from `tools/port/build-web.sh duel-app
dist/rs-m5-t7 release` (index.wasm 40,371,334 B, index.gzip.wasm 10,756,856 B), on a machine shared with three other lanes (load
86-220 throughout).

| gate | expected | result |
|---|---|---|
| `tools/port/replay-gate.sh` (also `--snap`, `--wasm`) | 79 OK | 79 / 79 / 79 OK |
| `replay-gate.sh --live` (also `--snap`, `--wasm --live`) | 87 OK | 87 / 87 / 87 OK |
| `duel-tools cvc --check` cvc-tag / -h / -y | 88 / 193 / 224 lines | 88 / 193 / 224 lines equal |
| `ORACLE=… cargo test --release --workspace --no-fail-fast` | 475 + the new, 0 failed, 3 ignored | 479 passed, 1 failed, 3 ignored: the five new tests pass; the failure is duel-look `meshes_match_key`'s count (134 scenes against its 131), the shared key having gained Task 1's `practice-hud` / `-phone` / `-pause` while this ran: not this lane's |
| `duel-tools draw --check --exact`, the 131 pinned scenes (Task 1's three new ones left out) | 128 exact + the known three | 128 exact; battle-2001 (fxa 1.86e-9), battle-2025 (2.98e-8), cine-ic-kessa-getsuga (3.73e-9) at the first frame over 0, as before; sound equal and `allocs 0` / `draw_frame allocs 0` in all 131 |
| `cargo clippy --workspace --all-targets` (also `--release`; the four crates on wasm32 with build-web.sh's RUSTFLAGS) | 0 | 0 / 0 / 0 |
| `tools/port/page-smoke.sh dist/rs-m5-t7` | 16/16 | 15/16: rows 2-16 PASS (row 16 new); row 1 (the 8 s wall clock) FAIL, three times (the last at load 139), as on rs-m4b-release beside it: no `perf:` line in 8 s at load 160+ (the frozen page did not reach its GPU device in 10 s either); its header says row 1 fails above a load of about 27. Row 2's last `perf:` line shows the real fields: `render-scale 1.00 pixel-lights 8 \| draws 145 tris 18600` |
| `tools/port/page-log-check.sh dist/rs-m5-t7 $ORACLE/frozen-dist` | rows 1-16 PASS | rows 1-16 PASS (row 3 / 9 the keyboard through the new key order; 7 / 8 the touches through the new stamp rule) |
| `stills.py --rust dist/rs-m5-t7 --twice --jobs 4` | byte-identical twice, none under 0.98 | 132 stills in 14 scenarios, every Rust still byte-identical over the two renders; none under 0.98, minimum SSIM 0.9976 (cvc-hk w0-0, as at M4b) |
| `tests/mobile-probe.py` | PASS at DPR 1 and 3 | DPR 1 ALL PASS (scratch copy, see §7.4); DPR 3 23 FAIL, the surface's size under headless emulation (§7.4) |

