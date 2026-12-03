# Parity rows retired by the user's changes

After the port the answer key (`build/oracle`, pinned in `docs/bevy/oracle-index.json`, with `docs/bevy/cvc-tag*.txt`) stays the
port's parity reference, with the user's rulings off (M6-R3). A change the user asks for after the port is gated by Rust-vs-Rust
baselines (`docs/bevy/ref/README.md`). When such a change moves a parity row, the row is retired here with one line: the row, the date,
the change and its DEVLOG §. No tool reads this file; the tools that skip a retired row name it themselves: `duel-tools draw`'s
`RETIRED` table (rs/duel-tools/src/draw.rs: such a scene is replayed whole and prints `draw RETIRED <scene> (DEVLOG §N)`, its vpad
reads and fixed inputs still compared, failing on any allocation; the draw tests accept it), `tools/port/stills.py`'s `RETIRED` map
(key mode: the still is rendered and kept in --twice's byte check, its SSIM against the frozen page not judged), and a comment at each
retired test assertion.

| Row | Date | Change | DEVLOG § |
|---|---|---|---|
| `draw --check` battle-20xx, 13 scenes: battle-2001, -2003, -2004, -2005, -2006, -2011, -2012, -2016, -2018, -2025, -2028, -2041, -2047 (and `battles_match`, `yamamoto_battles_match`) | 2026-12-03 | DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only) | §886 |
| `draw --check` cine-*, 39 scenes: cine-84006, -84007, -84008, -84094, -84094-portrait, -84095, -84096, -84097; cine-hs-awaken, -kagi-gari, -kare, -kare-portrait, -kari, -kosa, -koshu, -kubikake, -kusari-ame, -raiden; cine-ic-chain-kikon, -haste-kikon, -heavy-kikon, -kessa-getsuga, -kessa-kikon, -kessa, -kikon, -rush-kikon; cine-intro, cine-ken-bankai, cine-ken-nozarashi, cine-soul-break; cine-ya-awaken, -blaze-shiranui, -ennetsu, -higashi, -minami, -nadegiri, -nishi, -shiranui, -tenchi (and `cines_match`, `hisagi_cines_match`, `yamamoto_cines_match`, `cine_portrait_matches`) | 2026-12-03 | DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only) | §886 |
| `draw --check` Yamamoto's probes, 8 scenes: hold-ya-87650, hold-ya-87930, segs-ya-bankai, segs-ya-bk-as, segs-ya-blaze, segs-ya-shikai, footprints-ya, topdown-ya | 2026-12-03 | DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only) | §886 |
| `draw --check` shell, page and phone scenes, 22: controls, focus, hint-on, insets, pad, page-nozarashi, page-turbo-ik, portrait-2005, portrait-2028, portrait-2041, practice-hud, reduced, results-0, select-2404, settings-saved, sound, t5-hitboxes, touch-fight, touch-fight-dpr, touch-fight-h, touch-menus, touch-menus-h (and `portrait_scene_matches`' 2005, `page_dt_scenes_match`, `shell_keys_scenes_match`' sound / focus / results-0, `touch_vpad_matches_key`, `phone_values_scenes_match`, `hisagi_select_scenes_match`, `saved_and_pad_scenes_match`, `hint_scene_matches`, `portrait_probe_lines_match_key`'s scene): arrays, cosmetic RNG and sound; their human vpad reads and fixed inputs are still compared | 2026-12-03 | DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only) | §886 |
| `duel-look` tests/audio.rs `play_calls_match_key`: the `sound` scene's calls and PCM (`menus` still compared) | 2026-12-03 | DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only) | §886 |
| `duel-app` tests/page_clock.rs `impact_after_turbo_on_the_frozen_pages_frame`: the impact grade's value at frame 452, negative 1.0 -> ink 2.0 (its frame, 452 only, still the frozen page's) | 2026-12-03 | DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only) | §886 |
| `stills.py` key mode (against `frozen-dist`), 27 stills under SSIM 0.98: cvc-ii w0-0, w1-0, w1-1, w2-0, w3-0; cvc-ik w0-0, w1-0, w1-1, w2-0, w3-0; cvc-kh w0-0, w1-0, w2-0, w3-0; cvc-hk w0-0, w1-0, w2-0, w3-0; cvc-yk w0-0, w1-0, w1-1, w2-0, w3-0; cine-ken ken-nozarashi-026; fx-a smear-a, smear-b, guard-break (their SSIM; all 137 stay byte-identical over `--twice`) | 2026-12-03 | DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only) | §886 |
