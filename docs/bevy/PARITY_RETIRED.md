# Parity rows retired by the user's changes

After the port the answer key (`build/oracle`, pinned in `docs/bevy/oracle-index.json`, with `docs/bevy/cvc-tag*.txt`) stays the
port's parity reference, with the user's rulings off (M6-R3). A change the user asks for after the port is gated by Rust-vs-Rust
baselines (`docs/bevy/ref/README.md`). When such a change moves a parity row, the row is retired here with one line: the row, the date,
the change and its DEVLOG §. No tool reads this file; the tools that skip a retired row name it themselves: `duel-tools draw`'s
`RETIRED` table (rs/duel-tools/src/draw.rs, per scene and array: such a scene is replayed whole and prints `draw RETIRED <scene>
(DEVLOG §N: <arrays> not compared) <frames> [<compared>]`; only the arrays named are given up, every other array, its vpad reads and
fixed inputs are still compared, and it fails on any mismatch there or any allocation; the draw tests accept it; which arrays a change
moved is measured one array at a time with `draw --check --unretire --arrays X`), `tools/port/stills.py`'s `RETIRED` map (key mode: the
still is rendered and kept in --twice's byte check, held to its SSIM at retirement less 0.02 instead of 0.98), and a comment at each
retired test assertion. Array names: `fu` `p` `dq` `fxa` `fxb` `ui` `ft` `hb` `hk` (M3A_NOTES §1), `rng` the cosmetic RNG's state,
`sound` the scene's `.au`.

| Row | Date | Change | DEVLOG § |
|---|---|---|---|
| `draw --check`, 82 scenes, per array (measured one array at a time, whole scene; `hb` and `hk` still compared bit for bit in all 82; tests: `battles_match`, `yamamoto_battles_match`, `cines_match`, `hisagi_cines_match`, `yamamoto_cines_match`, `cine_portrait_matches`, `portrait_scene_matches`' 2005, `page_dt_scenes_match`, `shell_keys_scenes_match`' sound / focus / results-0, `touch_vpad_matches_key`, `phone_values_scenes_match`, `hisagi_select_scenes_match`, `saved_and_pad_scenes_match`, `hint_scene_matches`, `portrait_probe_lines_match_key`'s scene): the rows below | 2026-12-03 | DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only) | §886 |
| ↳ fu p dq fxa fxb ui ft rng sound (kept: hb hk), 12: battle-2001, -2003, -2005, -2006, -2011, -2012, -2016, -2018, -2025, -2028, -2041, -2047 | 2026-12-03 | DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only) | §886 |
| ↳ fu p dq fxa ui ft rng sound (kept: fxb hb hk), 2: battle-2004, page-turbo-ik | 2026-12-03 | DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only) | §886 |
| ↳ fu p dq fxa fxb ft rng sound (kept: ui hb hk), 1: portrait-2028 | 2026-12-03 | DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only) | §886 |
| ↳ fu p fxa fxb ui ft rng sound (kept: dq hb hk; dq given up too since §888, below), 1: t5-hitboxes | 2026-12-03 | DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only) | §886 |
| ↳ fu p dq fxa ft rng sound (kept: fxb ui hb hk), 6: focus, insets, pad, portrait-2005, portrait-2041, sound | 2026-12-03 | DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only) | §886 |
| ↳ fu dq fxa ui ft rng sound (kept: p fxb hb hk), 1: cine-ya-tenchi | 2026-12-03 | DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only) | §886 |
| ↳ fu dq fxa fxb ft rng sound (kept: p ui hb hk), 3: footprints-ya, segs-ya-blaze, segs-ya-shikai | 2026-12-03 | DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only) | §886 |
| ↳ fu dq fxa ft rng sound (kept: p fxb ui hb hk), 11: controls, hint-on, practice-hud, segs-ya-bankai, segs-ya-bk-as, select-2404, settings-saved, topdown-ya, touch-fight, touch-fight-dpr, touch-fight-h | 2026-12-03 | DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only) | §886 |
| ↳ p sound (kept: fu dq fxa fxb ui ft hb hk rng; cine-ic-kessa-getsuga's fxa within the tolerance as before), 34: cine-84006, -84007, -84008, -84094, -84094-portrait, -84095, -84096, -84097; cine-hs-kagi-gari, -kare, -kare-portrait, -kari, -kosa, -koshu, -kubikake, -kusari-ame, -raiden; cine-ic-chain-kikon, -heavy-kikon, -kessa-getsuga, -kessa-kikon, -kikon, -rush-kikon; cine-soul-break; cine-ya-blaze-shiranui, -ennetsu, -higashi, -minami, -nadegiri, -nishi, -shiranui; hold-ya-87650, hold-ya-87930, reduced | 2026-12-03 | DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only) | §886 |
| ↳ p (kept: every other array and the sound), 11: cine-hs-awaken, cine-ic-haste-kikon, cine-ic-kessa, cine-intro, cine-ken-bankai, cine-ken-nozarashi, cine-ya-awaken, page-nozarashi, results-0, touch-menus, touch-menus-h | 2026-12-03 | DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only) | §886 |
| `duel-look` tests/audio.rs `play_calls_match_key`: the `sound` scene's calls and PCM (`menus` still compared) | 2026-12-03 | DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only) | §886 |
| `duel-app` tests/page_clock.rs `impact_after_turbo_on_the_frozen_pages_frame`: the impact grade's value at frame 452, negative 1.0 -> ink 2.0 (its frame, 452 only, still the frozen page's) | 2026-12-03 | DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only) | §886 |
| `draw --check` t5-hitboxes: `dq` given up too (the victim's drawn body; measured alone with `--unretire`; `hb` `hk` still compared bit for bit; the other 138 scenes moved no array §886 kept) | 2026-12-14 | DUEL_HITFEEL batch 2 (B damage poses, presentation only) | §888 |
| `stills.py` key mode (against `frozen-dist`), 27 stills under SSIM 0.98: cvc-ii w0-0, w1-0, w1-1, w2-0, w3-0; cvc-ik w0-0, w1-0, w1-1, w2-0, w3-0; cvc-kh w0-0, w1-0, w2-0, w3-0; cvc-hk w0-0, w1-0, w2-0, w3-0; cvc-yk w0-0, w1-0, w1-1, w2-0, w3-0; cine-ken ken-nozarashi-026; fx-a smear-a, smear-b, guard-break (their SSIM against the frozen page, 0.14-0.96: each held to its SSIM at retirement, recorded in stills.py `RETIRED`, less 0.02; all 137 stay byte-identical over `--twice`) | 2026-12-03 | DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only) | §886 |
