# M6 survey (read-only), tree ai-cl-game-next-bevy @ bevy-m5
Paths relative to that tree. "key" = build/oracle (git-ignored, local only). Rust-side tests find it via $ORACLE, else ../../build/oracle.

## 0. Facts that shape everything
- Tag lisp-freeze (395fd0b6) contains NO tools/port/ at all, and tools/simlib.py + tools/simgate/build.lisp differ from HEAD by 9 lines
  (`git diff --stat lisp-freeze HEAD -- duel engine tools/simgate tools/simlib.py tests/...`: only those two files differ; duel/ engine/ tests identical).
  So a bare `git worktree add .. lisp-freeze` CANNOT run tools/port/oracle/gen.py. Regeneration tree = the lisp-archive branch cut from the
  pre-M6 main tip (has duel/ engine/ tools/ tools/port/ and the simlib change), verified `git diff lisp-freeze lisp-archive -- duel engine` empty
  (gen.py:128-133 `sources()` does this check for paths duel engine tools/simgate/{stubs.c,prelude.lisp,run.lisp,trial.lisp} tests/trials tests/sp-costs-check.py).
- gen.py runs everything with cwd=ROOT and writes OUT=ROOT/build/oracle (gen.py:62, ORACLE_OUT override). In a lisp-archive worktree the key lands in
  that worktree's build/oracle; Rust then needs `ORACLE=<that>/build/oracle`.
- Committed (survives): docs/bevy/cvc-tag.txt, cvc-tag-h.txt, cvc-tag-y.txt, oracle-index.json (copies of key bits; `duel-tools cvc --check docs/bevy/cvc-tag.txt` works with no Lisp tree).
  Not committed: traces/, draw/, fk/, sound/, pages/, stills/, frozen-dist/, rec/, draw-img/ (build/oracle: 113 page logs, 115 traces).

## 1. tools/ and tools/port/
Legend: (a) Lisp-only, leaves main; (b) Rust tool still reading a Lisp-side path; (c) key generation, needs lisp-archive tree; (d) neutral.

| script | reads outside rs/ | class |
|---|---|---|
| tools/build.lisp, build.sh | duel/ engine/ MANIFESTs, engine/web/shell.html (build.sh:41), vendor/ecl,sdl3-webgpu,emdawn, ECL_HOST, EMSDK | a |
| tools/pkgcheck.sh/.lisp, unit-forms.lisp, sp-cost-table.lisp | ECL host, duel/ engine/ | a |
| tools/simgate.py, simlib.py, tools/simgate/* (run/trial/teacher/contact/snaptest/fulltest/...) | build/simgate/duel.fas, ECL, musl, duel/ engine/, tests/style-cvc-ref.txt (simgate.py:73) | a (simlib/simgate/build.lisp also c: gen.py imports simlib) |
| aieval.py, matchup-eval.py, combo-trial.py, strategy-*.py, teach-*.py, mc-*.py | simgate image | a |
| tools/setup-cloud-env.sh | builds ECL host + emsdk | a |
| tools/vendor-ecl.sh, vendor-sdl3-webgpu.sh | ECL tree, emsdk, vendor/ | a |
| tools/glyph-bake.py | writes duel/lisp/glyphs.lisp (:34) | a |
| tools/sdf-bake.py | reads duel/lisp/lhud-*.lisp (:66), writes duel/hud-font (:38) + duel/FONT-LICENSE-*.txt; rs/duel-data/data/hud-font is a committed copy | a (or retarget OUT to rs/duel-data/data/hud-font; charset source is Lisp) |
| tools/pwa-icons.py | writes duel/web/*.png (:70) | d after path change to wherever web/ moves |
| tools/pose-solve.py | nothing (stdin) | d |
| tools/toon_check.py | PNG in/out; mentions dist/duelview in docs only | d |
| tools/run.mjs | only dist dir arg (default dist/game); comments cite engine/web/shell.html, docs/engine/ARCHITECTURE.md; default --max-heap 110 is the Lisp page's | d (used by every Rust page gate) |
| tools/deploy-pages.sh | dist/duel/index.html (:6), dist/duel copied (:19), build/gh-pages worktree | b: must point at the Rust release dist (e.g. dist/rs-m5) |
| tools/port/build-web.sh | rs/ cargo; duel/web/* (:23 `web=$root/duel/web`; head.html spliced :27; all page files copied :32-35; sw.js @FILES@/@VERSION@ filled from duel/web/*) ; emsdk wasm-opt fallback path (:12) | b: duel/web must move (rs/duel-app/web/ is natural, beside index.html) |
| tools/port/check-deps.sh | rs/ only | d |
| tools/port/replay-gate.sh, replay-wasm.mjs | key traces ($ORACLE or build/oracle), rs/target | b: reads only the key (no Lisp tree) |
| tools/port/page-smoke.sh | tools/run.mjs, Rust dist only | d |
| tools/port/page-log-check.sh | Rust dist + FROZEN dist `build/oracle/frozen-dist` (:48, sha256 e35032a7 check :49-50) run LIVE under run.mjs; tests/scripts/*.json (:209-216, :274) | b: frozen wasm (untracked) + tests/scripts |
| tools/port/stills.py | frozen dist (:154, sha check :159-161) run live; imports tests/style-gates.py looks_scenarios() (:39) ; run.mjs | b |
| tools/port/script-sweep.py | key pages/ (:32); tests/scripts/duel-*.json (:48); scans docs/**/*.md, tests/*.py, tools/*.py, tests/scripts/*.py for `run.mjs DIST ... --script` lines to derive flags (:41, :58-95); frozen dist only in gen.py pages | b |
| tools/port/m0a-perf.py | dist/duel vs dist/bevy-m0a, pattern of tests/style-gates.py perf | a/obsolete (M0a spike compare) |
| tools/port/oracle/gen.py (+ record/replay/trace/look/draw .lisp, build-rec.lisp, aw-done-probe.lisp, stubs-draw.c, sdl-audio-shim.h, draw-scenes.json, scenarios/) | ECL, build/simgate, duel/ engine/ (gen.py:131,475-476), engine/c/audio.c, duel/hud-font/{atlas.r8,metrics.bin} (:476), tests/trials, tests/sp-costs-check.py (:118,153), tests/style-cvc-ref.txt (:328), tests/style-gates.py (:398,511), vendor/sdl3-webgpu SDL_scancode.h (:486), FROZEN_DIST (:347) | c |
| tools/port/extract/*.lisp | frozen native image; regenerates rs/duel-data/data | c |
| tools/port/capture/*, cl-vectors.lisp, sim-bench.lisp, musl-hash.c | native Lisp image / spike's frames.bin (build/port/capture) | c/a (cl-vectors, musl-hash: key helpers; tests in rs reference musl-hash.c in comment only) |

gen.py hazard detail: `FROZEN_DIST` falls back to the ABSOLUTE `/media/8tsp/projects/ai-cl-game-next/dist/duel` (:347) when build/oracle/frozen-dist is absent (sha-guarded :391-393, :886-888; exits, does not run wrong build).

## 2. rs/ references to paths outside rs/ (and what to move)
No build.rs anywhere. Compile-time/test-time reads:

| file:line | path | effect when duel/ engine/ tests/ vendor/ gone | move into rs/ |
|---|---|---|---|
| duel-sim/src/cpu/ichigo_ki.rs:1396 | include_str!("../../../../duel/lisp/cpu-ki-ichigo.lisp", ...-r2b2a1.lisp) in #[cfg(test)] test `ichigo_c_tags_have_a_site` | COMPILE ERROR of duel-sim tests (loud) | snapshot the CLOG tag list (or the 2 .lisp files) under duel-sim/tests/fixtures/, or drop test |
| duel-sim/src/cpu/ken_ki.rs:1428 | include_str! duel/lisp/cpu-ki-ken.lisp, cpu-kh-ken.lisp, test `ken_c_tags_have_a_site` | same, loud | same |
| duel-look/tests/art.rs:422 | include_str!("../../../tests/duel-rules/core.lisp") (*CLIPS-5*) | compile error, loud | fixture copy of the *clips-5* list |
| duel-look/tests/lhud.rs:129-130,238,247 | repo("duel/lisp") read_dir lhud-*.lisp (charset test vs baked atlas); repo("rs/duel-look/src/hud") | panic at unwrap (loud) | fixture of lhud tag-form chars |
| duel-sim/tests/pads.rs:8-9 | vendor/sdl3-webgpu/include/SDL3/SDL_gamepad.h + lib/libSDL3.a (gamepad map pin) | panic (loud) if vendor/ goes; vendor/ may stay | fixture copy of enum + mapping string |
| duel-data/src/lib.rs:40-46 | include_bytes! of CARGO_MANIFEST_DIR/data/** incl. data/hud-font/{atlas.r8,metrics.bin} | self-contained, OK (14 tracked files under rs/duel-data/data) | OFL licences NOT there (see hazards) |
| duel-app/src/render/pipes.rs:106-133 | include_str!("../../assets/shaders/*.wgsl") | inside rs/, OK | - |
| spikes/m0a/src/main.rs:21 | include_bytes! build/port/capture/frames.bin (git-ignored) | spike is a workspace member (Cargo.toml:4): `cargo build --workspace` needs the file | drop spike from members or delete |
| duel-tools tests (draw.rs, draw_hisagi_stills.rs), duel-look tests (fk.rs:57, mesh.rs:11, heat.rs:79, scene.rs:14, audio.rs:14), duel-sim/tests/look.rs:16 | key dirs build/oracle/{draw,fk,sound,traces} via $ORACLE | FAIL without key (expect/panic/assert "never skips") | n/a (need key; see hazards) |
| duel-tools/src/replay.rs:953-964 (14 uses), duel-sim/src/hashline.rs:505-512, duel-tools/src/cvc.rs:151-158, duel-sim/tests/yamamoto.rs:1071,1115 | key traces / cvc-tag.txt | SKIP silently (eprintln + early return = PASS) | cvc test could read docs/bevy/cvc-tag.txt |
| duel-app/web/index.html:8 | comment: splices duel/web/head.html | build-web.sh does the real read | move duel/web/* here |
| tools/port/build-web.sh | duel/web/{head.html,sw.js,pwa.js,manual.html,manifest.webmanifest,*.png} | build produces page without PWA files if copy loop finds none; head.html missing -> /dev/null... see hazards | move whole duel/web to rs/duel-app/web (or rs/duel-app/page/) |
| comments only: duel-sim/src/settings.rs:1, touch/mod.rs:20, cpu/mod.rs:350 (duel/web/pwa.js, duel/lisp/onehand.lisp), many "port: x.lisp" | none functional | - |
Embedded assets total: duel-data/data/*.json + hud-font (committed, rs-internal), WGSL (rs-internal). Everything else the Rust build needs is already inside rs/ except duel/web/* (shipped page files) and duel/FONT-LICENSE-*.txt.

## 3. tests/
| path | Rust-side use (tool) | leaves with Lisp? |
|---|---|---|
| tests/scripts/duel-*.json (131 files) | run.mjs --script on Rust page: script-sweep.py (:48), page-log-check.sh rows 6-18 (duel-flow, duel-mobile, duel-touch, hisagi-*, yama-*, practice*), gen.py pages/draw `from_script` (draw-scenes.json; draw_dev.rs:290 string) | STAYS (or move to rs/duel-app/tests/scripts; script-sweep/page-log-check/gen.py hard-code tests/scripts) |
| tests/scripts/duel.py | generator; script-sweep `_block_secs` (:72-85) reads its comments for --secs | stays with scripts (flag source!) |
| tests/style-gates.py | stills.py imports looks_scenarios() (stills.py:39); gen.py :398,:511; also cvc/perf/smoke/looks (Lisp dist) | stays or extract looks_scenarios() into tools/port/; rest Lisp (ECL var :34) |
| tests/style-cvc-ref.txt | gen.py:328 equality check to cvc-tag.txt; simgate.py:73; Rust uses docs/bevy/cvc-tag*.txt instead | Lisp (leaves; docs/bevy copy remains) |
| tests/trials/*.lisp (4), tests/sp-costs-check.py | gen.py:118,153 (key recording only) | lisp-archive |
| tests/duel-rules/*.lisp (21), duel-rules-test, duel-control-test, input-test, touch-test, cine-test, ecs-test, test-math, hud-engine-test, paint-shapes-test, debug-ranges-test, learn-test | none, EXCEPT art.rs:422 reads duel-rules/core.lisp | Lisp host tests: leave |
| tests/debug-ranges-check.py, engine-check.lisp/.sh, duel-view.lisp, mobile-probe.py (dist/duel default, :8), mobile-sheet.py | Lisp dist / engine | leave (mobile-probe could be retargeted: drives debug 2700 on a dist) |
| tests/shots/ (280 tracked) | nothing in rs reads it; stills go to build/port/stills | historic; untracked f1b stills in main tree are churn |

## 4. docs/
| docs | verdict |
|---|---|
| docs/engine/* (ARCHITECTURE 134 Lisp/ECL refs, ENGINE_API, AUDIO, REFACTOR_2026-10, -10-21, -10-21-R3, -2026-11, REFACTOR_NEXT) | Lisp-implementation only -> lisp-archive (AUDIO partly the sound-synth record; keep a pointer) |
| docs/guides/TUTORIAL (156 refs), PLAYBOOK (18), DREAM_RSI (13), CHARACTER_DESIGN (1) | TUTORIAL Lisp-learning path -> archive/rewrite; CHARACTER_DESIGN design-true; DREAM_RSI/PLAYBOOK mostly method, patch Lisp commands |
| docs/duel/DUEL_GAMEPLAY.md | Sections Build/Files/Time model/Entities/Kits/Test scripts/Pacing gate/Host tests are Lisp (88 refs); "Debug commands" ranges and "Log lines" and "Determinism" still true (extracted to duel-data debug_ranges.json) |
| DUEL_DESIGN, DUEL_CORE, DUEL_SP, DUEL_SUBLIMATION, DUEL_STRINGS, DUEL_HISAGI, DUEL_YAMA_CORE, DUEL_ICHIGO_TYBW, DUEL_KEN_V3/CORE/BANKAI/..., DUEL_AI_MCTS/STRATEGY/TEACHER, DUEL_MATCHUP_AI, DUEL_MOBILE_DESIGN | design records, true for the Rust game (many cite .lisp files; leave, add one-line note that code is in rs/ / lisp-archive) |
| DUEL_LISP_HUD (203 refs), DUEL_AI_V2/LEARNING/ASSIST/ENDLESS/ROGUE*, DUEL_WEBUI, retired-kit docs (RUKIA*, SENJUMARU, LILLE*, YAMA_REWORK/TYBW, NOZARASHI) | HUD doc = Lisp implementation record (design of look stays true); rest already historical |
| docs/style/* | look design/gates record; gates (tests/style-gates.py) Lisp; keep |
| docs/bevy/* | KEEP; BEVY_PORT.md:78 and :240 are the M6 statements; §6 verification text mentions lisp-freeze tag; M*_NOTES cite tools/port + build/oracle |
| docs/research/*, docs/DEVLOG.zh-TW.md | history; keep. research/ai-v2-drsi etc. contain Lisp coordinator scripts (archive) |
| docs/README.md | index sections 引擎(`engine/`) :17, SOUL DUEL(`duel/`) :30, Bevy :86-103 |

## 5. skills/ (rs equivalents where they exist in the tree)
- lisp-wasm-game (SKILL 50 lines, reference 384, 69 hits): wholly Lisp/ECL/emscripten: ./build.sh, pkgcheck.sh, engine/c/rng.c, ECL gotchas, "copy engine/ vendor/ tools/". No rs equivalent; becomes an archive skill (move to lisp-archive) or a Rust/Bevy-wasm skill (build-web.sh, wasm-bindgen, page-smoke).
- sim-balance-gates (SKILL 90, reference 281): `$E --norc --load tests/*.lisp` -> `cd rs && cargo test`; seed/pacing `tools/simgate.py` -> none (balance gates are off by user rule; native Rust sim exists via `duel-tools cvc`/`replay --bench`); G2 `--cvc` -> `duel-tools cvc --check docs/bevy/cvc-tag.txt` (and -h/-y files); SP costs `tests/sp-costs-check.py` -> cargo tests in duel-sim (sp tests; replay trial-sp-costs trace); awaken A/B/aieval -> no equivalent; shipping build `./build.sh duel` -> `tools/port/build-web.sh duel-app dist/<name>` + page-smoke.sh; tuning.lisp knob rule -> rs/duel-data/data/tuning.json is GENERATED (extractor) so a knob change needs a hand-edit path decided in M6.
- procedural-ink-style (74/388): looks gate `tests/style-gates.py looks` -> tools/port/stills.py (needs frozen dist, vs Rust) or a Rust-vs-Rust baseline (--twice / SSIM table); G2 -> duel-tools cvc; `tests/duel-rules/art.lisp` hit-volume test -> duel-look tests (art.rs); defstrike/ink files named in Lisp (`*-art.lisp`) -> rs/duel-look/src/{draw,cine,fx}; 0 B probe -> duel-app tests/alloc.rs.
- duel-character, duel-character-rework, duel-move-modules, duel-motion-style, duel-character-cpu (53-104 lines each, 1-6 hits in reference): design method is language-neutral; Lisp bits: defkit/defmove/defstrike forms, host tests tests/duel-rules/{triangle,sp,core}.lisp, `tools/simgate.py` roster edit (duel-character:65), tools/sp-cost-table.lisp, core-ai.lisp (cpu skill :9,:15), tests/duel-view.lisp strips (motion-style:91), `./build.sh duel`, pkgcheck. rs equivalents: kits.json/moves.json (generated data) + rs/duel-sim/src/{kit,ken,ichigo,hisagi,yamamoto,core_sim}.rs, cpu/*.rs (core_ai), duel-look draw/cine; debug-range claim -> duel-data debug_ranges.json (+ rs/duel-sim/src/debug). Needs a decision how a NEW kit is authored without the Lisp extractor (data hand-written in Rust or JSON).
- game-dev-workflow (73/319, 4 hits): generic loop; step 6 `./build.sh <game>` -> build-web.sh; worktree rules neutral.
- sakurai (submodule skills/sakurai-skill, .gitmodules): neutral; link .claude/skills/sakurai -> ../../skills/sakurai-skill/skills/sakurai.
- .claude/skills/* are 10 symlinks into skills/ (committed); a moved/renamed skill dir breaks its link silently (skill just vanishes).

## 6. Root docs / config sections needing rewrite
AGENTS.md (262 lines): "What this is" :6-17 (Lisp engine, ECL->wasm; deploy); working rules naming `./build.sh duel` "Rebuild what the user runs" (:~34), "Playtest first, gates after" and "No balance gates"/"--cvc" (:~58-70), "Test a move with a written control script" (tools/run.mjs --script ok); Repo map :78-94 (engine/ duel/ tools/ vendor/ build/dist rows; add rs/); Build and run :95-112 (build.sh, ECL_HOST, EMSDK); Tests and gates :113-153 (whole table + accepted-exceptions block: Lisp gates, host ECL `$E`); architecture :154-185 (Lisp files, compile order duel/MANIFEST, 'Performance rules' ECL); Docs map :186-200 (docs/engine row, DUEL_GAMEPLAY); Skills and tools :201-245 (tool table: ~25 Lisp tools, tools/port row at :239); Gotchas :246-262 (Boehm, defun-fast, ECL inline, fixnums, SwiftShader, libm drift: all Lisp-specific except WebGPU/SwiftShader).
README.md (215 lines): 建置與執行 :67, 測試與平衡 :88, 資料夾 :107-132 (engine/ duel/ listing), 需求 :142-158, vendor/ecl :159, vendor/sdl3-webgpu :169, 從頭建置 ECL :177-205 (ECL host build). Only 致謝 / 角色 / 模式 / 規則 / 操作 / 會學習的電腦 sections are implementation-neutral.
docs/README.md: :17 引擎(engine/), :30 SOUL DUEL(duel/) index rows to docs/engine/* and per-character docs; :82 Babylon; :86-103 Bevy rows already there.
.gitignore: /build/ /dist/ rs/target/ *.profraw; no rs/-specific need except rs/*.profraw already covered; keep /tests/shots patterns; /.claude/* with !/.claude/skills/. (profraw files sit in rs/ now: pattern `*.profraw` covers.)
compile_flags.txt: clangd flags for emscripten ECL (-Ivendor/ecl/include, sdl3-webgpu include, sysroot /media/8tsp/projects/emsdk): Lisp C layer only -> delete or archive.
.gitmodules: only skills/sakurai-skill; unaffected.
CLAUDE.md: one line `@AGENTS.md`; unaffected (but AGENTS content drives).
.gitattributes (main checkout only, untracked in bevy tree ls-files): `graphify-out/graph.json merge=graphify`.

## 7. Hazards (silent first)
1. SILENT SKIPS stay green: replay.rs:953-964 (oracle_trace, 14 tests), hashline.rs:505-512, cvc.rs:151-158, yamamoto.rs:1071,1115 print "skipped" and PASS when build/oracle is absent (every fresh clone / the lisp-archive-less checkout). Tests that FAIL without the key: draw*, fk, mesh, heat, scene, audio, look.rs. After M6 `cargo test` result depends entirely on whether ORACLE exists; cargo reports green with the key missing.
2. Frozen page used LIVE, not via recorded logs: page-log-check.sh runs `$frozen` under run.mjs for every row (:66 etc.), stills.py renders lisp/ stills from it live (--reuse-lisp only caches), gen.py FROZEN_DIST -> pages/ (key logs recorded once). Source: untracked build/oracle/frozen-dist (index.wasm sha256 e35032a7, 11.9 MB, dated 11/26) — not rebuildable once duel/ engine/ leave main (needs lisp-archive + ECL + emsdk: ./build.sh duel there). Back it up (release asset / gh-pages) before deleting; wasm is NOT reproducible from main afterwards. dist/duel (main) is a different, possibly drifting copy; gen.py:347 falls back to the other checkout's absolute dist/duel path.
3. script-sweep.py / gen.py pages derive each script's run.mjs flags (--secs, --fixed-dt, --size, --mobile) by regex-scanning `docs/**/*.md`, `tests/*.py`, `tools/*.py`, `tests/scripts/*.py` (script-sweep.py:41,58-95; script_flags). Deleting/rewriting docs/duel/DUEL_GAMEPLAY.md, TUTORIAL, tools/*.py or tests/*.py run-lines silently changes flags/sets (scripts documented with another dist are dropped :50) so sweep compares different runs/skips scripts with no error. Also tests/scripts/duel.py comments are the `--secs` source.
4. OFL font licences: the baked HUD atlas ships in rs/duel-data/data/hud-font (embedded in the wasm) but duel/FONT-LICENSE-{BigShouldersDisplay,MartianMono,NotoSansTC,ShipporiMinchoB1,YujiSyuku}.txt exist only under duel/ -> deleting duel/ loses the licence texts. Move them (and sdf-bake.py's OUT) into rs/duel-data/data/hud-font or repo root.
5. duel/web (head.html, sw.js, pwa.js, manual.html, manifest, 4 icons) is shipped by build-web.sh:23-35 and is the only non-rs input to the Rust page; sw.js precache list and @VERSION@ hash are built from it. If missing: `headf` stays unset-path -> sed with nonexistent file errors (set -e kills build, loud), but a half-copied web dir yields a page with no manifest/pwa.js/manual (silent PWA breakage). Also `web=` guard: `[ "$crate" = duel-app ]` only.
6. Compile-time breakage (loud, but blocks `cargo test` of whole crates): duel-sim ichigo_ki.rs:1396 / ken_ki.rs:1428, duel-look art.rs:422 include_str! of duel/ and tests/duel-rules; lhud.rs:238 and pads.rs:8 panic at run time. spikes/m0a include_bytes! build/port/capture/frames.bin breaks `cargo build --workspace` / clippy when that ignored file is gone.
7. lisp-freeze tag cannot regenerate the key alone (no tools/port at the tag; simlib.py and simgate/build.lisp differ): worktree must be lisp-archive (pre-M6 main) or tag + overlay. gen.py `sources()` check (:128-133) compares HEAD to the tag for paths that will no longer exist on main => reports "sources differ" or errors.
8. Generated data is the Rust source of truth: rs/duel-data/data/*.json (tuning.json 1146 knobs, moves.json etc.) were extracted from the Lisp image (tools/port/extract); with the Lisp gone the extractor + manifest checksum (`duel-tools check-data`) can only be re-run in lisp-archive; BEVY_PORT.md:152 "re-running the extractor at the tag must reproduce them byte for byte" still holds there only.
9. graphify: main tree has graphify-out/ (git-ignored) built from duel/ engine/ + docs (code AST + docs/duel, docs/engine, docs/guides), a post-commit hook (.git/hooks/post-commit, "graphify hook install") that rebuilds on commit, and .gitattributes merge driver for graphify-out/graph.json. After M6 the next commit's rebuild sees no duel/ engine/ code and rewrites graph.json mostly empty (rs/ not in scope); AGENTS "Find where to change with the graph first" rule (:~70) stays but is stale. No .graphifyignore. graphify-out absent in the bevy worktree.
10. Misc: tools/deploy-pages.sh needs dist path change or it publishes nothing (guard :6 exits). tools/run.mjs default --max-heap 110 is the Lisp page's (Rust gates pass 116.6). page-smoke.sh default dist dist/rs-m3a (stale name; dist has rs-m5, rs-m4b-release). m0a-perf.py default args dist/duel. AGENTS.md rule "Rebuild what the user runs: ./build.sh duel" would build a nonexistent target. .claude/skills symlinks into skills/ must be kept in sync with any skill moved.
