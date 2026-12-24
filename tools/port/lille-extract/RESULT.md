# The art spike's result for Lille Barro (2026-12-25, branch `lille-art`)

Method: `README.md` here (the Rukia spike's, DUEL_RUKIA_CORE §3.1.1, with a file list). Sources: `retired-kits:duel/lisp/` `lille-art`,
`lille-clips`, `barro-art`, `barro-draw` (in this order). Data only, read by nothing yet: the game's play does not change.

## Method and control
- Image: the prebuilt `build/simgate/duel.fas` of `lisp-archive` (32-bit: it needs the 32-bit host ECL of `tools/simlib.py`
  `ECL_HOST`, `/media/8tsp/projects/ecl-24.5.10/ecl-emscripten-host/bin/ecl`; `/usr/local/bin/ecl` is 64-bit and cannot load it).
- **Stubs: none.** The four files evaluate with no missing helper. **Fallback: none** (no Python reader). Only data forms are evaluated:
  63 forms of `lille-art` (4 defbody, 31 defweapon, 18 helper defun, 9 defparameter), 74 of `lille-clips` (43 defstrike, 17 defpose, 13
  defclip), 242 of `barro-art` (163 defpose, 64 defstrike, the helper specials, the one `pushnew :br-f2 *grip-clips*`), 70 of `barro-draw`
  (6 defclip, 3 defpose, the specials). 0 helper forms errored.
- **Control** (the variant with `LILLE_ART` unset): bodies / weapons / poses / clips are byte-identical to the committed files of
  `8b456cab^` (the data just before the Rukia spike: the last state without hand edits to those four files). Against today's files the
  stock rows are equal key by key except `bodies.json` `spec` of seven existing bodies (hisagi, hisagi-bankai, ichigo, ichigo-kessa,
  kenpachi, kenpachi-nomi, kenpachi-oni), hand-edited since (faces, DEVLOG §925). `kits.json`, `moves.json`, `rig.json`, `glyphs.json`,
  `debug_ranges.json`, `tuning.json` are the same with and without Lille's files; `tables.json`: only `grip_clips` changed (`mesh_ids` did
  not move: no mesh is built by the eval).

## Rows added (additions only, except one line)
| File | Added | Detail |
|---|---|---|
| bodies.json | 4 | `lille`, `lille-jilliel`, `lille-jilliel-kin`, `lille-shin` |
| weapons.json | 31 | `diagramm` + 30 `lb-*` (wing glass / rim / lit / gold, shanks, struts, halos, eye, reticles, lines, trumpet); 33 solid sections, vertices baked (+2.6 MB of JSON: 2.36 -> 4.96 MB) |
| poses.json | 183 | 17 `lb-` (lille-clips) + 166 `br-` (barro-art 163, barro-draw 3) |
| clips.json | 126 | 56 `lb-` + 70 `br-` (13 + 43 + 6 clips and 64 strikes, as clips like Rukia's) |
| tables.json `grip_clips` | 1 | the one changed line: `br-f2` in front of the 11 + Rukia's names (pushnew's order) |
| manifest.json | re-pinned | counts bodies 15 -> 19, weapons 16 -> 47, poses 479 -> 662, clips 472 -> 598; float checksum `d7f574ce1b7be7fe` -> `3afd4f88ce777f00` |

## Code changes (test pins only; no source changed)
- `rs/duel-data/tests/data.rs`: the pinned float checksum.
- `rs/duel-look/tests/fk.rs`: the key has no Lille either, so `lb-` and `br-` clips join `ru-` as the clips without a key (72 + 126 = 198).
- No `body.rs` change: Lille's `ink` values already parse (the f32 of the Rukia spike).

## Gates (the play must not change)
- Host tests `cargo test --workspace --profile fast --no-fail-fast`, `ORACLE` = main's key: 673 passed / 0 failed / 8 ignored (main: 673 / 0;
  the two pins above failed on the first run and were the only failures).
- `cargo clippy --workspace --all-targets --release -- -D warnings`: 0 warnings.
- `duel-tools check-data` PASS (embedded copy and the data dir). cvc 88 / 193 / 224 lines equal. Draw (139 key scenes, `--exact`): 2 draw OK +
  137 draw RETIRED, `allocs 0` in all 139. `page-smoke.sh` on the release page: all rows pass.

## Costs (release page, `tools/port/build-web.sh duel-app dist/rs-release release`; before = the same worktree at its base commit)
| | before | after | delta |
|---|---|---|---|
| `index.gzip.wasm` | 11,102,157 | 11,275,458 | +173,301 B (+169 KB) |
| `index.wasm` | 41,979,272 | 45,118,726 | +3.0 MB |
| startup heap (`run.mjs`, 3 runs each) | 116.4 MB | 122.9 / 123.0 MB | **+6.5 MB** (cap 128 MB: 5.1 MB left) |

The heap moved although nothing reads the rows: the data is embedded (`include_bytes!` puts the 3.1 MB larger JSON in the wasm's
linear memory) and parsed at startup into typed structs (the baked weapon vertices). **Lille's meshes are not built**; if his four bodies
and 31 weapons were built as Rukia's were, the estimate (Rukia ~4 MB per kit, an estimate, not measured) is another ~4 MB or more
(his wings are 3 segments x 3 forms x glass / rim / lit / gold), i.e. about 127 MB or over the cap. Ways out for the port: not baking the
weapon vertices (rebuild them from the `lb-*` helpers at load), a lazy parse or build of the kits in play, or raising the cap.

## Not ported (counts seen in the Lisp)
- Look code, hand-ported later: `lille-draw.lisp` 1317 lines (75 defparameter, 20 defvar, 26 defmacro, 17 defun-fast, 1 defun);
  `barro-draw.lisp` (21 defun-fast, 7 defmacro, 33 defparameter + 14 defvar of look numbers, 4 defun, 1 defsound `:br-whip-crack`);
  `lille-cine.lisp` (4 defcine, 2 defun-fast, 7 defun, 5 defparameter, 3 defsound); `barro-art.lisp`'s look code (2 defun-fast
  `%br-legs-pose` / `br-deform`, 1 defmacro, `*lb-stretch*` / `*lb-no-conv*` / `*lb-sweep-clips*` set by 1 setf + 2 dolist). In all:
  42 defun-fast look functions (17 + 21 + 2 + 2), 4 defcine, 4 defsound.
- `*lb-strike-points*` (lille-art, read by the Lisp host FK test), `*lb-butt*` and the other lille-art defparameters: evaluated into the
  image but they are not rows of any data file; a Rust FK test for his strike points needs them typed by hand.
- The `mesh_ids` rows (his meshes get ids only when built) and the `PORTED` / kit entries; the rules (`barro.lisp`, `barro-ai.lisp`,
  `barro-stills.lisp`) and his `kits.json` / `moves.json` rows.
