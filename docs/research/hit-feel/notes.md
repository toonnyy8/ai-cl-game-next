# Hit feel, animation and style effects: references and gaps (2026-12-03)

The user (2026-12-03): 「請閱讀以下幾篇貼文與影片、圖像，並重新思考要如何改進遊戲的動畫設計、打擊感、風格特效」. Images and videos are
kept in the git-ignored `.refs/hit-feel/` (img1-4 the lexicon cards, musou-noah.mp4, musou-bubu.mp4, contact sheets).

## Sources (graded: A primary text / footage, C secondary, D my inference)

| # | Source | What it is | Grade |
|---|---|---|---|
| S1 | x.com/noahduck283/status/2127948342420492335 (+ 4 cards, 2400x3200) | "AI game dev lexicon": six blocks of named techniques (hit feel, control, addiction loop, hidden favouritism, tension, frame stability), with numbers | C (a practitioner's summary of Sekiro / MH / Celeste / Doom etc.) |
| S2 | x.com/noahduck283/status/2127781752588681673 (39.5 s video) | 墨染无双: a voxel ink-wash musou (three.js): paper + ink over voxels with a few heavy colours (cinnabar, azurite, jade, gold), a full-screen negative-ink flip on a Musou and on Lü Bu's rage, 21:9 letterboxed Musou cut-ins, ink splats on the ground, voxel debris | A for what the footage shows |
| S3 | x.com/BubuStd/status/2102991290568954264 (19.4 s video), repo github.com/mike007jd/voxel-musou | Voxel Dynasty Warriors (three.js): big opaque white crescent swing arcs, dust and voxel debris, chain / KO counters, a darkened Musou cut-in with portrait and vertical kanji | A for what the footage shows |
| S4 | skills/sakurai-skill (github.com/kociden/sakurai-skill, already a submodule; upstream 913dc46 = ours) | Sakurai's video notes: references/motion.md, effects.md, specs.md (hitstop), sound.md | C |

## The techniques that apply to a 1v1 arena fighter

From S4 specs 047 (hitstop, eight rules):
- Hitstop plus a small vibration beats a plain freeze. The victim shakes a lot, the attacker a little. Only the drawing moves, never the hurtbox. On the ground the shake is horizontal only; in the air it is vertical too. It decays large to small.
- Hitstop length = attack power × a per-move coefficient (tip strong, root weak, per-character weight).
- The victim blends into its damage pose over about 4 f. The attacker keeps moving very slightly, which reads as cutting through.
- Shake amplitude grows with camera distance.

From S4 motion 036 / 049 / 062 / 140 / 148:
- The first frame after the press jumps to the anticipation pose.
- The hit pose is held a little past contact, and its silhouette is the most remembered frame.
- The damage pose on the first hitstop frame is extreme and unlike idle. It varies by height (high / mid / low) × strength, and it is never symmetric.
- Wind-ups are long and the strike lands in about one frame. In-betweens are mostly cut, and the follow-through does not retrace the strike's path.

From S4 effects 016 / 103 / 130 / 177 / 221:
- Effects are drawn shapes first and additive glow second, and they mix dark into light so they read on any background.
- Shake patterns differ by tier: small is vertical, medium adds horizontal. It is strong first, then settles, with some randomness, scaled by camera distance.
- A hit mark matches the move's weight, keeps moving during hitstop, and leaves the screen quickly.
- Swing trails come in two kinds: a fan of polygons, or a one-frame board for a 1-frame swing that is seen during hitstop. Their shape differs per weapon.
- A flash alternates light and dark, and is weaker when the camera is close.

From S4 sound 165:
- A hit's peak comes at the very start and its tail is short. A heavy hit's main sound ends inside the hitstop.

From S1:
- Tiered hitstop: light 2, heavy 6, finisher 8-10 f with a small camera push-in.
- Hit sound in layers: a low "flesh" thud plus a high blade crack. The music ducks for half a beat before a heavy blow.
- A hit flash of 1-2 f and a knockback along the swing.
- The music is low-passed for 0.2 s when the player is hit.
- A rising pitch ladder on chained hits, which resets after 0.6 s.
- Cinematics never steal control except for the big moments. A super's cut-in plays in full once per weapon and short after that.
- Prewarm shaders on the title screen (first-use hitch).

From S2 (style):
- A limited palette: paper and ink with a few heavy colours. The full-screen negative-ink flip is saved for the biggest moment, so it stays strong.
- Ink stains stay on the ground.
- A big calligraphy title card on a super; a letterboxed cut-in.

Not taken (D):
- S1's hitbox favouritism conflicts with the drawn-reach = hit-reach rule (`duel-look/tests/art.rs`) and with 1v1 fairness.
- Last-hit protection and dynamic difficulty skew a duel; the LEARNING CPU already adapts.
- Pickup ladders and wave pacing need pickups and waves, which the game does not have.
- The video-model cut-ins break the code-only rule (no art or audio files).

## SOUL DUEL today (read 2026-12-03, main 8c982b73)

Hitstop:
- `duel-sim` `time.rs`: one global freeze; the world stops.
- The tiers are knobs: `*HITSTOP-LIGHT*` 4, `-HEAVY*` 8, `-BREAKER*` 10, `-BLOCK*` 3, `*BURST-HITSTOP*` 8.
- It is sim time, so changing it moves match results and needs the cvc gate.
- Nothing moves during the freeze: no vibration of either fighter.

Hit look (`duel-look` `fx/feedback.rs` `show_hit`):
- A stamp by class (cut / heavy / counter / breaker / fire).
- On a heavy hit the attacker holds its pose 3 f and the victim smears.
- The victim flashes for max(0.06 s, hs/60).
- Floor marks and debris on hits of 150 damage or more.
- A manga impact frame and the COUNTER caption on a counter.

Shake (`fx/screen.rs` `shake`, `draw/camera.rs` `shake_update`):
- Three tiers by damage only (0.03 / 0.09 / 0.22 m).
- The noise is redrawn 12 times a second on all three axes, so it has no direction.
- It decays linearly.
- It moves the eye and the target by the same metres (`Camera::update`), so it looks smaller on screen when the camera is far.

Impact frames (`*IMPACT-PRESETS*`):
- Negative, two-tone, ink, red, fire, manga, spot.
- Used on counters, bursts, clashes and Kenpachi's Bankai: often, so the negative flip is not saved for one moment.

Damage poses:
- Every kit shares five clips: `sh-flinch`, `sh-stagger`, `sh-knockback`, `sh-down`, `sh-guard-hit`.
- `duel-sim` `fighter/react.rs` picks the clip by the reaction phase alone, so none varies by height, side or strength.

Hit sounds:
- One sound per kind: `cut`, `cut-heavy`, `punch`, `explode`, `bones`, `freeze`.
- No layers, no pitch ladder on combos, no music duck or low-pass.

Swing trails:
- `fx/vfx.rs` trails per weapon, plus kit looks such as Hisagi's Bankai trails.

## The parity cost (decides the build)

`fx/feedback.rs`, `fx/screen.rs`, `draw/camera.rs` and the shared hurt clips are drawn in almost every key scene. Changing them
would move most `duel-tools draw --check` scenes and most stills against the frozen page.

The alternative is to gate the new feel the way the user's rulings are gated:
- The page plays with it on.
- The key's checks run with it off: `?lisp`, which stills.py already passes, and draw's default.
- The key keeps proving that nothing else drifted.

The new paths also owe the 0-allocation tests (`cargo test -p duel-app --test alloc`, draw's `allocs 0`) and the phone's heap and
frame budget.
