# M6 notes: the switch-over

## 1. The answer key after M6

Task 1 (2026-12-02). The Lisp and the key are preserved before anything leaves `main` (M6-R1, M6-R2).

**The Lisp.** Branch `lisp-archive` (local until Task 10) is cut at `e8c6f168`, main with M5 merged. `git diff lisp-freeze lisp-archive -- duel engine tests` is empty. The tag `lisp-freeze` (395fd0b6) stays; it has no `tools/port/`, so only the branch can regenerate the key.

**The backups** (`/media/8tsp/projects/ai-cl-game-next-oracle/`, outside every worktree):

| file | sha256 |
|---|---|
| `oracle-2026-12-02.tar` (22,391,592,960 B; `build/oracle` of the bevy tree, dereferenced, with `frozen-dist`) | `22956a70ccfd4d4de2fb47c1da7a296aa07a2a4f0aa573141a8b75c950ab6b10` |
| `frozen-dist/index.wasm` (second copy, beside the tar) | `e35032a74d6bcdd46adfde54caffbffcb63e68a7e6ed3c1dd86e8748ed8bf0d8` |

`frozen-dist.sha256` lists all 11 files of the frozen page; both the tar's copy and the directory's verify against it.

**The frozen page is NOT byte-reproducible.** `./build.sh duel` on `lisp-archive` gives `index.wasm` `bbaee3d885a0b001f1633fc3c6f642eb4a680870713a420dd179653cb7f56016` (11,899,492 B against 11,899,490 B), and `sw.js` differs only in its `VERSION` stamp. Every other file (index.html, index.js, pwa.js, manual.html, icons, manifest) is byte-identical. So the frozen wasm cannot be rebuilt: the two backup copies are the only copies (M6-R2).

**Regenerating the key** (proved 2026-12-02): in a worktree of `lisp-archive`,
```
export ECL_HOST=/media/8tsp/projects/ecl-24.5.10/ecl-emscripten-host/bin/ecl EMSDK_DIR=/media/8tsp/projects/emsdk
git worktree add ../ai-cl-game-next-lisp-archive lisp-archive
cd ../ai-cl-game-next-lisp-archive && ./build.sh duel
python3 tools/port/oracle/gen.py sim        # writes build/oracle/ (ORACLE_OUT overrides; a non-default one needs rec/ copied in)
ORACLE=<that worktree>/build/oracle cargo test ...
```
`gen.py` has no `sim --check`; the proof is the regenerated traces against the backed-up `INDEX.json`: of 115 traces, 99 are sha1-identical; 14 are identical once the A lines are stripped (the pinned form of the trial / scr traces); `trial-sp-costs` is identical once its header's `build/oracle2/` path is normalised (the key was recorded with `ORACLE_OUT=build/oracle2`); `trial-sp-kits-hisagi` hit the 3600 s per-trace limit (machine load about 65) and is incomplete, to be rerun alone (`gen.py sim trial-sp-kits-hisagi`) on a quiet machine. The cvc-tag files were not written (the run aborted at that timeout). `replay --check` was not run. The frozen page (`frozen-dist`) cannot be regenerated; restore it from the backup.

**Restoring the backup:**
```
cd /media/8tsp/projects/ai-cl-game-next-bevy/build && sha256sum -c <(echo "22956a70ccfd4d4de2fb47c1da7a296aa07a2a4f0aa573141a8b75c950ab6b10  /media/8tsp/projects/ai-cl-game-next-oracle/oracle-2026-12-02.tar") && tar -xf /media/8tsp/projects/ai-cl-game-next-oracle/oracle-2026-12-02.tar   # recreates build/oracle
```
Only the frozen page: `cp -a /media/8tsp/projects/ai-cl-game-next-oracle/frozen-dist build/oracle/`. A restore test (frozen-dist and INDEX.json extracted from the tar to scratch) matched the originals.

## 2. `rs/` stands alone (Task 2)

`rs/` builds, tests and ships the page with nothing of `duel/`, `engine/`, `vendor/` or the Lisp tests in the tree (M6-R4). What it read
from there is copied; the originals leave only in Task 9.

### 2.1 What moved (copies)

- **The page files**: `duel/web/{head.html,pwa.js,sw.js,manual.html,manifest.webmanifest,icon-192.png,icon-512.png,icon-maskable-512.png,apple-touch-icon.png}`
  → `rs/duel-app/web/`, beside its `index.html` (byte-identical copies). `tools/port/build-web.sh` reads only that folder; its copy loop
  now skips `index.html` too (the shell, spliced into the out dir's own). After Task 9 the manual lives at `rs/duel-app/web/manual.html`.
- **The OFL licences** of the baked HUD atlas: `duel/FONT-LICENSE-*.txt` (5) → `rs/duel-data/data/hud-font/` (outside duel-data's
  `include_bytes!`: shipped with the source, not in the wasm).
- **`tools/pwa-icons.py`** writes `rs/duel-app/web/*.png`.
- **build-web's `wasm-opt` fallback stays**: it is emsdk's (`/media/8tsp/projects/emsdk/upstream/bin/wasm-opt`), not `vendor/`'s, and no
  `wasm-opt` is on `PATH` here; `WASM_OPT=` overrides it.

### 2.2 The fixtures (the Lisp-side test inputs)

Each is generated from the frozen file (tag `lisp-freeze` 395fd0b6; `git diff lisp-freeze HEAD -- duel tests/duel-rules vendor/sdl3-webgpu`
is empty) by the one-off command quoted in its header, and read by `include_str!`:

| fixture | frozen source | read by |
|---|---|---|
| `rs/duel-sim/tests/fixtures/ichigo-clog-tags.txt` | `duel/lisp/cpu-ki-ichigo.lisp` lines 415, 804, 814, 823, 829, 871, 883; `cpu-ki-ichigo-r2b2a1.lisp` line 64 (8 CLOG strings) | `ichigo_ki.rs` `ichigo_c_tags_have_a_site` |
| `rs/duel-sim/tests/fixtures/ken-clog-tags.txt` | `duel/lisp/cpu-ki-ken.lisp` (26 sites), `cpu-kh-ken.lisp` lines 38, 102 (28 CLOG strings) | `ken_ki.rs` `ken_c_tags_have_a_site` |
| `rs/duel-sim/tests/fixtures/sdl-gamepad.txt` | `vendor/sdl3-webgpu/include/SDL3/SDL_gamepad.h` lines 155-232 (the enum constants) and `lib/libSDL3.a`'s `default,*,` emscripten mapping | `tests/pads.rs` `pad_map_is_sdls` |
| `rs/duel-look/tests/fixtures/clips-5.txt` | `tests/duel-rules/core.lisp` line 670, `*CLIPS-5*` (249 clips, sorted) | `tests/art.rs` `core_lisp_clip_reads` |
| `rs/duel-look/tests/fixtures/lhud-chars.txt` | `duel/lisp/lhud-*.lisp` (17 files): each tag form's characters (LC-STRIP / LC-FORMS), one line per tag | `tests/lhud.rs` `lhud_charset_checks` |

Proof of equality: the CLOG and gamepad tests keep their own count / value assertions (8 and 28 strings, the 17 W3C buttons' map); the
clips list and the per-tag character sets were also produced by the old Rust readers (`clips_5`, `lisp_strip` + `lisp_forms`, compiled
apart with rustc over the frozen files) and compared byte for byte with the fixtures: equal. The charset test's first check is now
"the fixture holds the five tags in order" (it was "at least two lhud-*.lisp files"); its 5 checks stay 5.

### 2.3 The M0a spike

`rs/spikes/m0a` left the workspace and the tree (its record is M0A_SPEED.md): it `include_bytes!`'d the git-ignored
`build/port/capture/frames.bin`, so `cargo build --workspace` and wasm32 clippy failed without it. Its 3 unit tests (capture.rs's parser)
left with it: the workspace count is 541 - 3 = 538. `Cargo.lock` lost the `m0a` package.

### 2.4 `tools/port/lispless-check.sh DIST_NAME` (Task 9's entry gate)

A temp worktree of HEAD (committed work only) under `$TMPDIR` (`mktemp -t lispless.*`), M6-R8's list deleted from it (each entry checked present before and gone after, `tests/` left with `scripts/` only; else exit 2), then the workspace
tests (`--release`, with `ORACLE`), clippy native / wasm32 / features, `build-web.sh duel-app dist/DIST_NAME release` (into the calling
tree's `dist/`), `page-smoke.sh` and `page-log-check.sh`; the worktree is removed on exit (its two links unlinked first). The temp tree's
`build/oracle` links to the key (`$ORACLE`, else the calling tree's `build/oracle`) and its `rs/target` to the calling tree's
`rs/target` (shared read-write, `TARGET=` for another: the registry crates are built once, the workspace's own crates are keyed by
their path, so the two trees' builds do not evict each other; run it and the normal tree's gates one after the other, as both write
`target/release/duel-tools` and the wasm). Logs: `build/lispless-DIST_NAME/`. Exit 0 = the Lisp-less tree passes.

- **On e8c6f168 (before this task)** it failed as expected: duel-sim's lib tests did not compile (`ichigo_ki.rs:1396`, `ken_ki.rs:1428`:
  `couldn't read duel-sim/src/cpu/../../../../duel/lisp/cpu-ki-*.lisp`; cargo stops at that crate, so `art.rs`'s read of
  `tests/duel-rules/core.lisp` was never reached), so tests and native / features clippy failed; wasm32 clippy failed on m0a's
  `frames.bin`; build-web built the wasm and then failed copying `duel/web/*`; the page rows were not run.
- **On this task's commit (02e43436)** it passes, exit 0: tests 538 passed / 0 failed / 3 ignored (no "skipped" line), clippy native /
  wasm32 / features 0, build-web, page-smoke 18/18, page-log-check rows 1-18 (under a load average of 60-190 from four lanes).

### 2.5 Review Focus 2: the installed PWA after the move, and the gates

- `dist/rs-m6` (built by lispless-check from the Lisp-less tree) has the same 12 file names as M5's release dist
  (`ai-cl-game-next-bevy-t11/dist/rs-m5-release`). sw.js's precache list is unchanged, `['./', apple-touch-icon.png, icon-192.png,
  icon-512.png, icon-maskable-512.png, index.gzip.wasm, index.html, index.js, manifest.webmanifest, manual.html, pwa.js]`: every file
  in the dist but sw.js itself and index.wasm (left out on purpose, M3B_NOTES §8: the page loads index.gzip.wasm), nothing listed that
  is not there. `VERSION` differs: `soulduel-2a49f8d31718` (M5) → `soulduel-aec1ee08b98b`, so an installed app refetches.
- Ten of the twelve files are byte-identical to M5's, **index.wasm, index.gzip.wasm and index.js among them** (this task's Rust edits
  are all test code). index.html differs only by its comment line (where head.html comes from), and `VERSION` changes for that and
  because build-web's hash now also reads the shell index.html (it sits in the page folder): not a code change.
- The normal tree's `dist/rs-m6-tree` equals `dist/rs-m6` file for file (the two trees build the same page).
- Gates on the normal tree (logs `build/gates/t2-*.log`): tests 538 / 0 / 3; clippy 0 / 0 / 0; replay-gate 83 (plain, `--snap`,
  `--wasm`) and 99 (`--live`, `--live --snap`, `--wasm --live`); cvc 88 / 193 / 224; draw 139 (135 `--exact`, battle-2001, battle-2025,
  cine-ic-kessa-getsuga, t5-hitboxes within the tolerance), 0 allocations; check-deps 0 / 0 / 0; page-smoke 17/18 on `dist/rs-m6-tree` (row 1, the wall clock, failed at load averages 60 and, alone, 236-241: the lead's load rule; it passed in lispless-check's run on the byte-identical `dist/rs-m6`); page-log-check rows
  1-18; stills `--twice` (from `dist/rs-m6`): 137 stills in 16 scenarios byte-identical twice, minimum SSIM 0.9976 (cvc-hk w0-0, as
  M5); script-sweep **not completed**: at load averages 270-350 its first (longest) script, duel-yama-s1, had not finished after 95 minutes, and the run was stopped (it would also need the Yamamoto phone scripts' alone-reruns). Not a pass. What stands for it: the page's index.wasm, index.gzip.wasm, index.js, pwa.js, manual.html, manifest and icons are byte-identical to M5's release dist, which passed the sweep, and page-log-check rows 6-18 (the same scripts' mechanism against the frozen page) passed on both dists. The lead's merge-time gate run reruns it.

## 5. The art viewer, `?view` (Task 5)

Ruling M6-R10: the frozen art viewer (`dist/duelview`, tests/duel-view.lisp) is a mode of the Rust page, so the motion reviews keep
their strips after the Lisp leaves `main`. `index.html?view` boots the viewer instead of the game (no match, no HUD, no sound):
`rs/duel-look/src/view.rs` (the clip index, the strip frames, the clip owners, the camera poses, the posed bodies over the stage into
`FrameOut`, 0 allocations per frame) and `rs/duel-app/src/view.rs` (the page: the window, a frame per browser frame, the commands;
`main.rs` branches to it on `?view`). It prints the frozen viewer's clip list (`clip I NAME DUR[ S/A/R s/a/r]`, the strip index) at
its first frame and each strip's `view: strip ...` line.

### 5.1 The commands

| Command | What |
|---|---|
| `1000000+1000*i+k` | the strip of clip i: k 0 four frames (0, S, S+A, end for a DEFSTRIKE clip; 0, 1/3, 2/3, end otherwise), k 1 eight frames from the side, k 2 the eight from 33° off the front; a shared `sh-` clip shows an Ichigo row and a Kenpachi row |
| `900000+i` | clip i looping live on the actors that own it |
| `3000+d` (d < 1000) | the turntable at d degrees |
| `4000` | the stage off / on |
| `6000+i` / `6100+i` | the camera on actor i: full body / head and chest |
| `2000+k` | scene k: 0 base forms, 1 awakened, 3 mirror match, 4 on the stage |

Each range is bounded (the Lisp's COND order would send a dropped branch's codes into the next one: 6200 to the close-up, 4100 to the
turntable); any other code changes nothing and logs `view: command N is not in the Rust viewer (the frozen one on the branch
lisp-archive has it)`. **Left on `lisp-archive`:** the sounds (5000+i), the faces (6200+, 6210+, 6300+), the grip strips (7000+k), the
weapons alone (4100+ / 4110+), the cracks (4002 / 4003), actors off (4004), the proportions log (4005), the spin (4001), scenes 5 / 6 /
7 / 9, the keyboard (1-5, arrows, Space, N / P, G), and the Yamamoto K2 build (its own clip numbering, `duel-view-yama-k2.json`).

### 5.2 The numbering (Review Focus 5)

- The index is the frozen image's clips: body.lisp's `sh-`, ken-art's `ke-`, ichigo-art's `ic-`, 196 names sorted by STRING<. The
  data holds 400 clips; Hisagi's `hs-` sort before `ic-`, so taking every clip would renumber every strip the scripts and the skill
  name. Hisagi's and Yamamoto's clips (and the skeletons' `sk-`) are not in `?view`: Hisagi has his strip stills in the game (83940+),
  the Yamamoto K2 viewer stays on `lisp-archive`.
- Two fixtures from the frozen viewer itself (their headers give the build and run lines, on `lisp-archive`):
  `rs/duel-look/tests/fixtures/view-clips.txt` (its 196 clip-log lines) and `view-strips.txt` (STRIP's line for every clip and k 0 / 1
  / 2: 588 commands, so each number's clip, frames and S/A/R). `rs/duel-look/tests/view.rs` checks the index, the clip lines and all
  588 strip lines byte for byte (the Lisp's ROUNDs are half to even: `(round 17 2)` is 8), the bounded commands, and 0 allocations over
  seven commands' frames.

### 5.3 The sheet

`build/view-sheet.png` (not committed): every still of `tests/scripts/duel-view-looks.json` and `duel-view-strips.json`, frozen
`dist/duelview` (built once on `lisp-archive`) left, `dist/rs-m6-t5?view` right (`RUN_QUERY=?view`, `--fixed-dt 16.666667`, run from a
scratch directory: shots are written relative to the working directory). For the lead's eyes: no SSIM gate (the viewer has no key).

- The looks script ran unchanged on both pages (the frozen one at 1280x720, the Rust one at 640x360). The strips script's 195
  commands and shot names ran in order but on a time-compressed copy (`build/view-strips-fast.json`, not committed: the script's 195 evals and
  shots in their order, the j-th eval at 4 + 0.1 j s and its shot 0.05 s after it, instead of 1.35 s apart), at 640x360 on both pages: at load averages 150-180 the pages rendered
  roughly a virtual second per one to three minutes of wall time at 1280x720, so the unchanged script (263 virtual seconds) would have
  taken many hours per page. The Rust page then ran the unchanged strips script too (640x360, 274 virtual seconds, exit 0: all 195 shots, its 195 `view:
  strip` lines equal to the frozen page's), so `?view` runs it as it is; the frozen page ran only its first six strips unchanged. A strip is
  a frozen pose, so the wait before its shot changes only the stage's drifting ash; the sheet scales every still to 320x180.
- **The in-betweens ease as the game draws them.** The frozen viewer's build has no main.lisp, the one place that sets `*key-ease*` 1,
  so it sampled clips with the engine's default smoothstep; the Rust viewer uses the game's ease-out cubic (rig.json's `key_ease`), what a
  motion review wants to see. Key frames match; frames between keys (a plain clip's 1/3 and 2/3, the 8-frame strips' anticipation and
  recovery) differ by that easing. `View::frame` passes `fl.kn.key_ease` to `Anim::eval`; passing 0 there gives the frozen viewer's smoothstep.
- The strips script's own names run one short past `ic-k-xb` (duel-view.py's clip scan misses DEFCLIP-MIRROR, its own comment), on both
  pages alike: the numbers, not the file names, pick the clip.

### 5.4 Gates

On this task's tree (logs `build/gates/t5-*.log`; load averages 100-180 for most of the run, 20-60 at its end): tests 544 passed / 0
failed / 3 ignored (538 + the 5 of `duel-look/tests/view.rs` + `view::tests`); clippy native / wasm32 / features 0 / 0 / 0
(`t5-clippy2.log`, after a too-many-arguments fix the first run caught); replay-gate 83 (plain, `--snap`, `--wasm`) and 99 (`--live`,
`--live --snap`, `--wasm --live`); cvc 88 / 193 / 224; draw 139 (135 `--exact`, battle-2001, battle-2025, cine-ic-kessa-getsuga,
t5-hitboxes within the tolerance), 0 allocations; stills `--twice` from `dist/rs-m6-t5`: 137 stills in 16 scenarios byte-identical twice,
minimum SSIM 0.9976 (cvc-hk w0-0, as M5); page-smoke 17/18: **row 1 (the wall clock) not passed**, failed in the full run and alone twice
(load averages 30 and 57: the page had not reached its `startup:` line in 8 s of wall time); M5's release dist
(`ai-cl-game-next-bevy-t11/dist/rs-m5-release`) fails it the same way alone at the same load, so it is the load, not this change (the
default page's only new code is `main.rs`'s `?view` test before the App is built). Row 1's logs: `build/gates/smoke-row1-*.log`. page-log-check rows 1-18
pass. After the fix, `cargo test --release -p duel-look -p duel-app` (with `ORACLE`): 121 passed / 0 failed (`t5-test-after-fix.log`);
the 544 is the whole workspace on the tree just before that argument-packing change (both are in 51761344).

- **script-sweep not run to completion; not a pass.** It started at a load average of 175 (8 jobs, per-script timeouts up to 5.5 h; Task 2's
  first script had not finished after 95 minutes at a similar load) and was stopped after about 5 minutes: its output is buffered to the
  end, so a time-boxed run leaves no partial results. What stands for it: the default page's only new code is the 3-line `?view` test in
  `main.rs` before the App is built (no `?view`, no viewer code runs), and page-log-check rows 1-18, page-smoke rows 2-18 and stills
  `--twice` ran on the same dist. The lead's merge-time gate run reruns it.
