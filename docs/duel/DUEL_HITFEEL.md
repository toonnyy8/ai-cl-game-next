# DUEL_HITFEEL: hit feel and ink effects (2026-12-03)

Status: batch 1 (A + C) built 2026-12-03 in six parallel lanes (§6), merged to main 2026-12-07 (DEVLOG §887); tuning waits on the user's playtest. Batch 2 (B damage poses, §7, DEVLOG §888) merged to main 2026-12-14 with STYLE_INKWASH (DEVLOG §893); tuning waits on the playtest.

## 1. The request and the decisions

The user (2026-12-03): 「請閱讀以下幾篇貼文與影片、圖像，並重新思考要如何改進遊戲的動畫設計、打擊感、風格特效」, with three X posts
and the sakurai skill. Research and today's state: `docs/research/hit-feel/notes.md`.

The proposal offered four directions: A hit feel, B damage poses, C ink effects, D a per-character animation review. The user's
answers (AskUserQuestion, 2026-12-03):

| Question | Answer | Consequence |
|---|---|---|
| Which batch first? | 「A + C together」 | Batch 1 = HF1-HF10 below. B and D wait. |
| Switch or retire the frozen-look checks? | 「現在的對照應該要改用 rust 版本了」 | No switch. The new looks replace the old ones in the page. The looks gate is Rust vs Rust (`stills.py --base`, docs/bevy/ref/README.md). The key's look rows that the batch moves are retired in docs/bevy/PARITY_RETIRED.md. |
| May hitstop length change? | 「Keep it (Recommended)」 | `*HITSTOP-LIGHT*` 4, `-HEAVY*` 8, `-BREAKER*` 10, `-BLOCK*` 3, `*BURST-HITSTOP*` 8 stay. Nothing in `duel-sim` changes. |

## 2. Rules for the whole batch

- **Presentation only.** No file under `rs/duel-sim/` changes, and no knob the sim reads. The look reads `Match` and never writes
  it. So the batch runs no match test (AGENTS.md: 「沒改戰鬥系統所以不用跑對戰測試」). A `cvc --check` of the key stays green as a
  tripwire.
- **Hurt volumes never move.** Every offset is applied to the drawn model only (sakurai specs 047).
- **Cosmetic randomness** comes from `duel-look` `rng.rs` (the cosmetic stream) only.
- **0 heap allocations per frame.** Fixed pools, the counting-allocator tests (`cargo test -p duel-app --test alloc`, draw's
  `allocs 0`), and the phone's startup heap (`run.mjs --max-heap`).
- **Colour.** Ink, paper white and the existing counter red (0.82, 0.06, 0.11), plus each kit's existing spot hue. No new hue
  (STYLE_STORM_DESIGN: ≤ 3 hues per effect, 1 spot hue in practice).
- **Starting values.** The numbers below are first values, to be tuned on the user's playtest. Each is a new `tuning.json` key
  typed into `duel-look`'s knobs, not the sim's `Knobs`.

## 3. A: hit feel

**HF1. Hitstop vibration.** A hit starts a vibration on both fighters' drawn models for the length of the hitstop (`hs` frames from
the `Hit` event).
- The victim shakes along the hit direction (`hit_dir`): horizontally on the ground, plus a vertical third when airborne.
- The attacker shakes at 0.25 × the victim's amplitude.
- The sign flips every drawn frame, and the amplitude decays linearly to 0 by the end of the hitstop.
- Victim amplitude: cut / quick 0.035 m, heavy 0.06 m, breaker / counter 0.08 m.
- A blocked hit shakes the guard 0.025 m.
- Knobs: `*HF-VIB-CUT*`, `*HF-VIB-HEAVY*`, `*HF-VIB-BIG*`, `*HF-VIB-BLOCK*`, `*HF-VIB-ATT*`.

**HF2. A shake with a direction.** A hit's camera shake becomes a kick along the screen-horizontal component of the hit direction,
then a damped oscillation.
- Frequency 14 Hz; envelope (1 − t/dur)², strong first.
- Tiers:
  - under 60 damage: vertical only, 0.02 m, 0.08 s;
  - 60 or more: along the hit, 0.09 m, 0.18 s;
  - 150 or more, or a breaker: along the hit 0.20 m, plus 0.3 × vertical, 0.3 s.
- Amplitude × camera distance / 6 m, clamped to 0.7-1.6.
- Other callers of `shake` (cinematics, bursts, Bankai) keep today's behaviour.
- Knobs: `*HF-SHAKE-HZ*`, `*HF-SHAKE-REF-DIST*`, and the three tiers' amplitude and length.

**HF3. A flash that alternates light and dark.** The victim's hit flash (`Model.flash`, today white for max(0.06 s, hs/60)) keeps
its length but alternates: 2 drawn frames paper white, 2 frames an ink silhouette, and so on. It reads on bright and dark stages
alike (sakurai effects 221).

**HF4. The negative frame saved for the biggest moments.** The `negative` impact preset fires only:
- (a) on each Kikon cinematic's finishing strike;
- (b) on the hit that ends the round (KO), for 2 frames.

Every other caller that uses `negative` today switches to the `ink` preset with the same length. Today's callers include the clash,
the burst, the awakening and Kenpachi's Bankai bursts (`fx/feedback.rs`, `cine/`): list them all in the implementation report.

**HF5. Layered hit sounds.** Each hit plays a body layer under today's blade sound (`cut`, `cut-heavy`, `punch`, …).
- `thud-l` (light): a sine dropping 120 → 60 Hz over 70 ms. `thud-h` (heavy, breaker, counter): 100 → 45 Hz over 110 ms, plus a
  short noise burst.
- Peak at the start; the main energy ends inside the hitstop (heavy 8 f = 133 ms).
- Synthesized in `audio/bank.rs`, appended after the existing slots.

**HF6. A pitch ladder on combos.** The blade layer's pitch is × 2^(n/12) for the n-th consecutive hit of one combo, n capped at 7. It
resets when the combo ends (the combo count the HUD shows).

**HF7. The music gives way.**
- When a hit of 60 damage or more lands on a human-controlled fighter, the music ducks to 0.5 gain through a one-pole low-pass
  (about 600 Hz) for 0.2 s, then recovers over 0.15 s.
- Before each Kikon cinematic's finishing strike, the music ducks to 0.3 for the 0.25 s before it (a beat of silence before the
  impact), unless the cinematic already silences the music there.
- Knobs: `*HF-DUCK-GAIN*`, `*HF-DUCK-LP-HZ*`, `*HF-DUCK-HOLD*`, `*HF-DUCK-REL*`, `*HF-PREDUCK-GAIN*`, `*HF-PREDUCK-SECS*`, and
  `*HF-DUCK-DMG*` 60 (added in the fix pass).

## 4. C: ink effects

**HF8. Ink spatter along the cut.** Every hit that is not blocked flings brush splats along the hit direction, besides today's stamp.
- 3 splats for a light hit, 6 for a heavy one, 9 for a breaker or counter.
- 50° cone, 3-7 m/s, life 0.25-0.4 s.
- Ink black with a thin paper-white rim. On a counter, a third of the splats are counter red.
- A splat that lands leaves a small floor stain (HF10's pool).
- Knobs: `*HF-SPLAT-N*` (three counts), `*HF-SPLAT-CONE*`, `*HF-SPLAT-SPEED*`, `*HF-SPLAT-LIFE*`.

**HF9. A solid brush on heavy swings.** On a heavy, breaker or counter hit, the attacker's weapon trail draws its last 6 samples as
an opaque ink ribbon:
- 1.6 × the trail's width, a dry-brush broken edge, a white inner line;
- held still through the hitstop, then fading over 0.12 s.

It is drawn as filled shapes, not additive glow (sakurai effects 016, 177).

**HF10. Ink stains that stay.**
- Every hit of 60 damage or more leaves a floor ink stain, radius 0.35-0.9 m scaled by damage (today only 150 or more, through
  `stage_mark`).
- HF8's landed splats leave 0.1-0.2 m stains.
- One pool of 32 stains a round; the oldest fades when it is full. Cleared at the round's start.

## 5. Gates for batch 1

- Fast checks: `cargo test --workspace --release` (ORACLE set), the three clippy runs, `build-web.sh`, `page-smoke.sh`.
- 0 allocations: `cargo test -p duel-app --test alloc`; `duel-tools draw --check` still reports `allocs 0` on every scene, even
  those whose arrays are retired.
- The look: `stills.py --base dist/rs-base --rust dist/rs-new` on the parent commit's page. The diffs must sit only where hits,
  stains, shakes and flashes are. Sheets go to the user.
- A scripted scene per item (`tools/run.mjs --script`), driving both sides: a light, a heavy, a counter, a blocked hit, a combo of 4
  or more, a KO, and a Kikon finisher. Its log shows the sim hash lines byte-identical to the parent commit's.
- The tripwire: `duel-tools cvc --check docs/bevy/cvc-tag.txt` 88 lines equal (nothing in duel-sim changed).
- The parity rows the batch moves (draw scenes' arrays and sound, stills against `frozen-dist`) are retired with one line each in
  `docs/bevy/PARITY_RETIRED.md`, citing DEVLOG §886.

## 6. Batch 1 as built (2026-12-03)

The user (2026-12-03): 「請盡量將任務拆成可平行處理的工作以加快進度」. So the batch ran in six lanes, one worktree and agent each,
merged on `hf-batch1`:

| Lane | Items | Where |
|---|---|---|
| hf-visual | HF1, HF3 | `draw/fighter.rs` (`Vib`, `vibrate`, `hit_flash`), `fx/feedback.rs` `vib_hit` |
| hf-cam | HF2, HF4 | `fx/screen.rs` `hit_kick`, `draw/camera.rs`, the `negative` → `ink` callers in `fx/feedback.rs` and `cine/` |
| hf-splat | HF8, HF10 | `fx/splat.rs`, the stain pool in `StageFx` (cleared with the marks), `draw/stage.rs` |
| hf-brush | HF9 | `fx/vfx.rs` `Brush`, `Model.brush`, `fx/feedback.rs` `hf_brush` |
| hf-audio | HF5, HF6 | `audio/hit.rs`, bank slots 51 `thud-l` and 52 `thud-h` |
| hf-duck | HF7 | `audio/duck.rs`, the mixer's music path, `fx/feedback.rs` `duck_hit`, `cine/mod.rs` |

Rulings the lanes and the lead made, to be confirmed or vetoed on the playtest:

- **HF1.**
  - The auras stay at the sim's place, so the cosmetic random stream never sees the vibration.
  - A placing (CINE-PLACE) clears the vibration and the flash.
- **HF2.**
  - The camera moves against the hit, so the world jolts along it.
  - On the phone and behind cameras, the hit runs along the view. The horizontal amplitude it loses there goes into vertical instead.
  - A breaker gets the top tier; the old code ignored breakers.
  - The tier knobs are scalars, because the knob reader has no array type.
- **HF4.**
  - A Kikon's finishing beat is the beat where the victim's Konpaku shatters.
  - Kenpachi's KR and ZH Kikons end on their own red frame. They keep it and get no negative.
  - Two finishers had no negative, so one was added: Ken S2 at cf 228 (its old 3-frame negative at 168 became ink) and Yama Tenchi
    at cf 86.
  - Soul Break counts as a Kikon cinematic.
  - The KO negative fires on the Kikon or Soul Break whose cinematic leads to MATCH-OVER, because a Kikon connect sends no Hit
    event.
  - Totals: 52 callers became ink, 23 kept their negative, 3 negatives were added.
- **HF5 / HF6.**
  - The first hit of a combo plays at its normal pitch. Hit k plays at 2^((k − 1)/12), capped at +7 semitones.
  - Fire gets `thud-l`; ice and counters get `thud-h`.
  - From the 2nd hit of a combo on, the blade layer plays without the ±5 % pitch jitter, so the rise is heard (the lead's ruling).
  - Both thuds carry a short knock (thud-l 280 → 200 Hz over 20 ms; thud-h 240 → 180 Hz over 25 ms) so they read on a phone speaker.
    The share of energy in 150-400 Hz went from 0.06 / 0.02 to 0.18 / 0.1499.
  - The thuds' energy inside the hitstop is 99.9 %.
- **HF7.**
  - The pre-duck keys off each cinematic's Konpaku-shatter frame (`cine/finish.rs`, moved there from `audio/duck.rs` in the fix
    pass; HF4's negatives keep their own frames, 2 / 2 / 8 frames earlier in three Hisagi cinematics). That is within 8 frames of
    HF4's finisher frame (Hisagi's Kosa, Kari and Kagi-gari differ by 2, 2 and 8).
  - None of the 30 cinematics already silences the music over the window, so all of them pre-duck.
  - The pre-duck has no low-pass.
- **HF8 / HF10.**
  - Gravity is 18 m/s², and the cone tilts 20° down, so most splats land inside their 0.25-0.4 s life.
  - Splats are 0.2-0.32 m.
  - Fire keeps its scorch and gets no ink stain.
  - The old crack mark and debris for hits of 150 or more stay beside the new stain.
  - Red splats and stains have no white rim, because the red palette has no edge.
  - When the pool is full, the oldest 6 stains erode as new ones arrive.
- **HF9.**
  - The ribbon is the existing crescent smear through the oldest, middle and newest of the samples, at 1.6 × the smear's half-width.
  - The samples are copied on the first draw after the hit, after that draw's pose is pushed, so the brush includes the contact
    pose; that newest sample carries the attacker's HF1 offset (≤ 0.25 × the amplitude, about 2 cm). Capturing before the push
    (the review's M8) cost the contact pose and could lose the brush, so the lead kept the capture after the push.
  - The dry-brush edge comes from the toon shader's charcoal style.
  - The brush shows only when a held blade passes within 1.2 m of the hit, which keeps it off waves and thrown weapons.
  - Hisagi's chain lash and Ichigo's charged-blade trails get no brush.

- **Small departures the final review found** (2026-12-03), kept as they are:
  - a Breaker always leaves a stain, whatever its damage;
  - the stain's radius reaches 0.9 m at 300 damage;
  - `fire` and `ice` vibrate as heavy hits;
  - the 6-splat tier includes fire.
- **The final review's fix pass** (the lead's rulings), on the branches hff-tools, hff-model, hff-audio and hff-stain:
  - A hit in the same step that starts a cinematic gets no HF1 / HF8 / HF9: the placing's clear holds, and nothing appears at the
    old hit point.
  - The vibration lasts as long as the hitstop that actually runs.
  - Under the page's reduced-motion setting there is no vibration, and the flash stays plain white.
  - The duck gets a 5 ms attack, and a retrigger keeps the filter.
  - Stains fade in and fade out instead of popping.
  - The retire table names arrays per scene, so the HUD arrays stay compared.

Known limits, to check on the playtest:
- Counters (the 9-splat tier and the red splats) are rare in play. They come only from a hit on a Breaker's startup or a stance
  entry, and no debug scene makes one, so they are proven by host tests only.
- From the default camera, flying splats are small and mostly fly behind the victim.
- Kenpachi's sealed SP brush can be a short blob near the floor (`*HF-BRUSH-SAMPLES*` 4 is the knob to try).
- The opaque brush covers the yellow reiatsu smear where they overlap.
- The thuds on a real phone speaker.

## 7. Batch 2: B damage poses (2026-12-14)

The user (2026-12-14, AskUserQuestion「下一步」): 「開打擊感第二批 B」. The other offers were playing v12 first, deploying, and the
port's backlog.

**Where it lives (the lead's call).** A damage pose is a look.
- The sim picks the reaction clip by phase (`fighter/react.rs` `set_reaction`), and the clip reaches the drawing only as
  `LookEvent::Clip`. The sim never reads a pose.
- So B is a procedural overlay on the victim's drawn pose, beside the head-back beat (`draw/fighter.rs` `beat_pose`).
- No new clip, and no file under `rs/duel-sim/` changes. §2's rules hold: the hurt volumes and the cosmetic stream stay as they
  are, 0 allocations, no match test.

**Inputs.** None of the sim's data says where a hit lands. The `Hit` event's y is the victim's place + 1.1 m in every hit, and
477 of the 518 hit volumes span 0.2-2.0 m. So the look reads what it drew, since drawn reach equals hit reach (`tests/art.rs`):
- **Height** (high / mid / low): the attacker's drawn weapon tip at contact (or the striking hand when no weapon is drawn), as a
  share of the victim's drawn height.
  - The two cut-offs are knobs, set from a measured spread of every move's tip height at its first active frame, so all three bands
    are used.
  - Hazards (waves, fire, thrown weapons) and airborne victims take mid.
- **Side** (left / right of the victim's facing), in two steps:
  - from the tip's sideways motion over the last drawn frames: a swing that crosses from the victim's right to his left hits his
    right;
  - when the tip has no sideways motion (a thrust), from the tip's sideways offset;
  - with neither, the right.
- **Strength** (light / heavy / big), the same tiers as HF1:
  - `cut` / `quick` / `bind` light;
  - every other kind heavy;
  - `breaker`, a counter, or 150 damage and more big.

**The pose.** One table of 9 rows (height × strength, sakurai motion 140). Each row is additive flex / twist / side per joint, plus
a root drop and lean, written for a hit on the right. A hit on the left mirrors it: twist and side negate, the right and left
limbs swap.
- **High.** Head and chest thrown back and away from the hit. The arm on the hit side flung up and back, the other drawn in.
- **Mid.** Spine and chest folded forward, twisted away from the hit. Both arms drawn in, uneven.
- **Low.** Knees buckled, the leg on the hit side more. The pelvis dropped, the spine pitched forward, the arms flung out for
  balance.
- **Never symmetric.** Every row carries a twist and limbs that differ left from right.
- **Strength** scales the row: light 0.6, heavy 1.0, big 1.3. Big adds a root lean away from the hit.

**Timing.**
- **In**: the reaction clip starts with blend 0, so the overlay's weight starts at 1 on the first drawn frame of the hitstop. That
  frame is the extreme one, held through the freeze.
- **Hold**: through the hitstop that actually runs (as HF1).
- **Out**: an ease-out decay to 0 over a time by strength (light 0.12 s, heavy 0.2 s, big 0.3 s), handing the pose back to the
  reaction clip.
- A new hit restarts the overlay.
- A hit that starts a cinematic gets no overlay (as HF1). A placing (CINE-PLACE) clears it.

**Knobs** (`tuning.json`, typed into `duel-look`):
- `*HF-DMG-HIGH*` and `*HF-DMG-LOW*`, the height cut-offs as shares of the victim's drawn height;
- `*HF-DMG-AMP-LIGHT*` 0.6, `-HEAVY*` 1.0, `-BIG*` 1.3;
- `*HF-DMG-OUT-LIGHT*` 0.12, `-HEAVY*` 0.2, `-BIG*` 0.3.

The angles are first values, tuned in play.

**Gates.**
- The fast checks, `cargo test -p duel-app --test alloc`, and the draw key's `allocs 0`.
- Host tests of the pure pieces:
  - the overlay is 0 at weight 0;
  - a hit on the left is the mirror of one on the right;
  - every row's two arms differ;
  - the classifier's bands;
  - the envelope.
- The draw and stills rows the overlay moves are retired, or their floors re-measured, with one line each citing DEVLOG §888.
- `cvc --check docs/bevy/cvc-tag.txt` 88 lines equal (the tripwire).
- Stills for the user: a 3 × 3 sheet of the rows, plus a hit on each side.

**As built (2026-12-14, branch `hf-dmg`).** `duel-look` `draw/hurt.rs` (the classifier, the 9 rows, the envelope, pure and
host-tested), `Model.dmg`, `fx/feedback.rs` `dmg_hit` (from `show_hit`, after HF8), the overlay in `draw/fighter.rs` beside
`beat_pose`, the tests `draw::hurt::tests`, `tests/hurt.rs` and four assertions in `tests/hitfeel.rs`. Rulings, to be confirmed or
vetoed on the playtest:
- **The striker** is read at the hit, not on the drawing before it. It is the attacker's clip at the hit (the step has already
  advanced it), through `pose_fk` at the sim's place. This holds even when HOLD-POSE, set by the same hit, shows the attacker on the
  drawing before. Reading the held pose left 156 of 162 held hits with no swing, so their side fell to the offset rule. The
  striker's motion since his last drawing gives the side. The candidates are the drawn weapon's tip and both hands, and the one
  nearest the victim's axis counts. Ichigo's left blade counts by its hand. Feet do not count: Kenpachi's kick reads by his hands or
  blade.
- **A hazard** is a striker 1.5 m or more from the victim's axis (HF9's 1.2 m plus a lunge's margin). It takes mid.
- **The victim's drawn height** is his head joint over his place, and his right is his drawn pelvis' +X.
- **A thrust** is a striker that moved less than 2 cm sideways over the drawing.
- **The cut-offs** are `*HF-DMG-HIGH*` 0.85 and `*HF-DMG-LOW*` 0.5. They come from `tests/hurt.rs` `print_tip_spread`: 365 hitting
  moves of the 12 in-roster forms at their first active frame, against the 4 roster victims' stance heights, give 1460 shares (p10
  0.21, p25 0.54, p50 0.73, p75 0.92, p90 1.20). That puts 467 high, 664 mid and 329 low. In CPU play (`print_bands_in_play`, 4
  pairings × 90 s, seed 3) 281 hits gave 40 high, 224 mid and 17 low, and 162 left against 119 right; the hazards are mid.
- **The rows** are written for a hit on the right, in radians per joint (flex, twist, side), at the heavy tier's 1.0:
  - High: head (−0.20, 0.30, 0.25), neck (−0.05, 0, 0.10), chest (−0.20, −0.20, 0.15), spine (−0.10, −0.10, 0.08); the right
    upper arm (−0.55, 0, 0.85) and forearm 0.15; the left upper arm (0.35, 0, −0.15) and forearm 0.70.
  - Mid: head (0.20, 0.10, 0.05), neck 0.15, chest (0.30, −0.15, 0.05), spine (0.25, −0.20, 0.06); the right upper arm (0.35, 0,
    −0.10) and forearm 0.90; the left upper arm (0.20, 0, −0.05) and forearm 0.50; the thighs 0.10 / 0.05 and shins 0.15 / 0.10
    (right / left).
  - Low: head (−0.15, 0.10, 0), chest (0.10, −0.05, 0), spine (0.30, −0.10, 0.05); the right upper arm (0.10, 0, 0.70) and forearm
    0.20; the left upper arm (−0.15, 0, 0.50) and forearm 0.35; the thighs 0.60 / 0.40 and shins 1.05 / 0.75.
  - The first high row threw the head back about 1 rad in all (head −0.45, neck −0.15, chest −0.25, spine −0.12). On the viewer's
    sheet that looked like a broken neck, so it was cut to about 0.55 rad. `beat_pose`'s head-back beat (−0.61 on the head) can
    still add to it.
  - The signs were read by FK (`draw::hurt::tests::print_channel_signs`): flex + folds the centre chain forward, twist + turns it
    toward his left, side + leans it to his left and lifts either upper arm outward.
- **Big's lean** is the pelvis' side 0.12 with the thighs' side countered (−0.12 / +0.12), so the legs stay upright: the root has no
  roll. The spine's side is 0.10. It is added at the weight alone, not scaled by the amplitude.
- **The feet.** While the overlay runs, the fighter is posed twice: the clip's pose, then the pose with the row. Then every joint
  moves up or down so that the lower foot stays where the clip put it (`hurt::plant`). A bent knee drops the pelvis (about 7 cm on a
  heavy low hit) and never sinks a foot.
- **The out** is (time left / OUT)², an ease-out back to the clip.
- **Reduced motion** keeps the damage pose. It is a pose, not a shake.
- **A blocked hit** gets no damage pose; only `Hit` events start one.
- **The stills** come from the art viewer (`?view`), which has its own look-only commands (no debug range claimed):
  - `Module._debug_cmd(8000)`, `8001` and `8002` show Ichigo frozen on SH-FLINCH's first key, the pose a hit snaps to. Each shows
    one height (high, mid, low) at the three strengths on a hit on his right.
  - `8003` shows a heavy high hit on his left, no hit, and one on his right.

## 8. Later batches

- D: a per-character animation review (the anticipation's first frame, the hit pose a little past contact, follow-through), with
  strips for the user.
- Per-character accent colours (墨染无双's few heavy colours), from stills the user rules on.
