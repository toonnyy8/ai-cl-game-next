# SOUL DUEL on Rust + Bevy: the port (design, 2026-11-26)

The design a builder plans the port from. Sections 1-3 are the user's. Sections 4-8 are the lead's calls, marked as such, and a builder
may change them with a reason. The DEVLOG § and the plan come later.

## 1. Intent (the user's words)

- 2026-11-26: 「請幫我基於目前的實作進行移植，目標是從當前的 ecl 將遊戲系統與動畫移植到基於 bevy 的 rust 上」
- Why: 「我希望提高整體的運行效能，並用更安全的語言來減少未來的維護難度」
- The lead played the finish line back to the user and they confirmed it (「你理解的沒錯」). The Rust + Bevy build plays exactly like the
  current game:
  - the same moves, numbers, animation, effects, cinematics, HUD, menus, sound and phone controls;
  - it runs in the browser and on phones;
  - it is published to the same playtest page;
  - only faster.

  Once it has caught up, it replaces the Lisp build: the Lisp build is archived and only Rust is maintained.
- 「搬遷這段時間 Lisp 版會凍結」: no Lisp change during the port.
- The builder check's question (2026-11-26), answered by the user:
  - If Bevy's renderer turns out slower than today's lean pipeline, what gives? → **「全部用 Bevy 繪圖」**. The picture goes through Bevy's
    own rendering (materials, render graph), and being slower somewhere is accepted. The rejected options were a Bevy shell drawing with
    its own wgpu passes, and dropping Bevy for plain Rust + wgpu.
  - A speed test before the big work? → **「先測速再繼續」** (§7 M0a).
  - The phone that judges performance → **「Android + Chrome」**.
  - M0a's verdict (docs/bevy/M0A_SPEED.md), after trying the Bevy replay page against the Lisp page on that phone → **「可以接受」**, given on a page that
    drew about a fifth of A's pixels on the phone; asked again on the corrected page (M0A_SPEED.md "Corrections") →
    **「速度順暢，像素顯示 1079×1938，沒有錯誤訊息」** (2.09 MP, smooth, no error): M0a passed. Open: Bevy's page loses its GPU device
    after about 700-900 drawn frames in headless Chrome only so far; the automated checks run there, so M0 deals with it first.
- The lead then played back four more points and the user confirmed them (「沒有遺漏，萊醬你可以開始了」):
  - the frozen Lisp build is the answer key;
  - the browser and phone targets;
  - only what runs on `main` is ported;
  - the order of §7.

## 2. Goals, non-goals, anti-goals

**Goals**
- Parity, defined below. Every playable fighter and form on `main` at the freeze must be ported: Yamamoto, Kenpachi, Ichigo and Hisagi, with
  their Shikai / Bankai / 爆炎 forms, their NS / AS / SA / NA, Kikon cinematics, stances and looks. Also ported:
  - the core system: the triangle, SP, pointers, the temporary switch, holds, cancels, hazards;
  - rounds and gauges: awakening, SUBLIMATION / DRIVE;
  - the CPU: core-ai, cpu-perceive, MCTS, strategies, the fuzzy Q tables, the online learner;
  - PRACTICE;
  - the Lisp HUD and menus;
  - the touch deck;
  - camera, stage, VFX, sound and music;
  - the debug commands the tests use.
- Faster overall: the sim and the game's own code. Measured against the frozen build (§6.4). The renderer is Bevy's own, by the user's
  choice, even where it costs more.
- Safer to maintain: safe Rust in the game. `unsafe` only at the FFI / web boundary, and every use commented.
- Ships as a browser build (wasm32 + WebGPU) that runs on phones and publishes to the playtest Artifact.

**Non-goals**
- No redesign, rebalancing, new features or look changes during the port, even ones that look like fixes. A Lisp bug is ported as a bug and
  listed in `docs/bevy/DIVERGENCES.md` for the user to rule on after parity.
- Not ported:
  - the retired kits (branch `retired-kits`) and the frozen modes (branch `frozen-modes`);
  - the Babylon port;
  - research tools whose only job was a finished search, such as dream-rsi workspaces, `teach-*`, `mc-*` and `strategy-*` scorers. Their
    outputs (tables, knobs) are ported as data.
- No native desktop release is required. A native build exists for the headless gates and for development.

**Anti-goals** (these fail the port even if it "works")
- A Rust build that only looks or plays alike. A match that drifts from the Lisp answer key, whether by one tick, one hash or one hit, is a
  failing port.
- Hand-transcribing thousands of keyframes and move tables. Typos there are invisible until a playtest finds them.
- The sim depending on Bevy's scheduler, system order or parallelism for its results.
- Slowness that is not measured and reported. Bevy's rendering may cost more than today's pipeline in places, and the user accepts that
  (「全部用 Bevy 繪圖」). Every such cost still shows up in the numbers of §6.4 and is reduced where Bevy allows (pipeline warm-up during
  the `:load` steps, so no first-use hitch, trimmed features).
- A Lisp change sneaking in during the freeze. If the user asks for one anyway, stop the port and ask how to merge it.

## 3. Constraints

- **The freeze.**
  - Tag `lisp-freeze` on `main` at 395fd0b6, the last Lisp commit (v492).
  - The answer key is generated from that tag only.
  - `duel/`, `engine/` and `tests/` stay untouched until the switch-over in §7 M6.
- **Repo rules carry over** (AGENTS.md):
  - every user decision goes into the design doc, the DEVLOG and the manual;
  - commit and push `main` at each gated milestone;
  - deploy only when asked;
  - bounded waits, never `pkill -f`;
  - subagents never push or deploy;
  - no balance gates;
  - presentation-only steps run no match tests;
  - low coupling / high cohesion, ECS and pragmatic FP.
- **Determinism.**
  - Fixed 60 Hz steps.
  - Every input goes through a vpad.
  - The three RNG streams are ported bit-exact (`engine/c/engine.h`, `rng.c`: `rng_float` cosmetics, `rng2_float` the sim, `au_rng` the
    audio noise; xorshift32, `>> 8` × 2^-24, fmix32 seeding).
  - Wall-clock reads (`get-internal-real-time` in `cpu-mcts.lisp` / `strategy-glue.lisp`) only feed the `duel mcfull` / `duel stratlayer`
    cost lines. The parity diff leaves those lines out; nothing in the sim reads a clock.
  - Cosmetics never touch the sim stream.
  - The native and wasm builds must agree bit for bit.
- **Browser.**
  - The wasm build must:
    - load from `index.html` + `index.js` + `index.wasm` (+ `manual.html`) as today (the Bevy page loads `index.gzip.wasm`, gzip bytes
      under a served name for the Artifact's 15 MB binary limit, and falls back to `index.wasm`), so the Artifact publish flow and its sha256 check stay
      the same;
    - run under `tools/run.mjs` (headless Chrome, `--fixed-dt`, `--script`, `--shot`, `--mobile`);
    - expose `Module._debug_cmd(n)` with the same integer codes (DUEL_GAMEPLAY "Debug commands"), so every `tests/scripts/*.json` drives
      it unchanged;
    - print the same console lines: the combat log `[tick] P1 …`, the hash lines and `=== …` markers.
  - The page shell may change; the PWA (`duel/web/pwa.js`, `sw.js`, the manifest) keeps working. Saved data (`soulduel.*` in localStorage, through
    `pwa.js`'s numeric `gamePage` get / set codes) keeps its protocol, so players' settings, bindings and learned fq tables carry over.
  - **Loading veil and streamed load** (the user, 2026-12-18: 「手機跟 page 開啟時都會先黑屏幾秒才出畫面」). The port's shell had dropped three
    things of the frozen shell (`lisp-archive:engine/web/shell.html`), now restored in `index.html` / `pwa.js` (JS / HTML only, the wasm is
    byte-identical): a static `#load` veil (logo, red bar, DOWNLOADING n % / STARTING) in the first paint, hidden at the `startup: heap` console
    line (never on a frame: rAF is `run.mjs --fixed-dt`'s clock; a fatal hides it too); the `index.gzip.wasm` fetch starts in a classic script
    before the module and the GPU awaits; the body is pumped into a deep-queue stream (bar 0-60 %), gunzipped by `DecompressionStream` and handed
    to `init()` as a `Response`, so wasm-bindgen's loader runs `instantiateStreaming` while it downloads. The service worker registers at the
    `gamestarted` event (`startup:`), because its install re-fetches the 11 MB wasm. Desktop headless, no throttle: `startup:` 2.77 s -> 2.60 s;
    10 Mbps + 40 ms + CPU x4: `startup:` 14.9 s -> 13.4 s, and the veil is the first paint (the bare canvas drew nothing until 13 s).
- **No asset files.** Meshes, clips, effects, glyphs and sound are generated by code or by data extracted from the frozen source (§5.2), as
  today. The baked HUD SDF atlas (`duel/hud-font/`) is already generated data.
- **Performance rules.** No per-frame heap allocation in the sim, draw or HUD hot paths (the Lisp 0 B/frame rule). Heavy startup work is
  split over frames so the page never freezes.
- **Bevy.** Pin one version for the whole port (0.20.1 is current on crates.io, 2026-11-26) and don't chase upgrades mid-port.

## 4. Architecture (the lead's call)

A Cargo workspace at `rs/`, one crate per job:

| Crate | Job | Depends on |
|---|---|---|
| `duel-sim` | The deterministic game: math, hit volumes, RNG, vpads, kits / moves, fighter, gauges, combat, round, core triangle, hazards, the CPU (perceive, core-ai, MCTS with full-sim rollouts, strategies, fq-online), practice's sim step, the hash line, the combat log, snapshots. Plain Rust, **no Bevy**. | `duel-data`, `libm` |
| `duel-data` | Generated tables extracted from the frozen Lisp (§5.2), checked in as generated Rust. | none |
| `duel-look` | Presentation that is pure data → data: rig FK, clip sampling and poses, bodies → meshes, FX shapes and envelopes, cinematic timelines, camera, the HUD's paint stream / layout / tweens, sound synthesis. Host-testable, **no Bevy**. | `duel-sim` (read only), `duel-data` |
| `duel-app` | The Bevy app: window / canvas, input (keys, touch deck, gamepad) → vpads, `FixedUpdate` at 60 Hz stepping `duel-sim`, renderers through Bevy's own rendering (the user: 「全部用 Bevy 繪圖」; the WGSL ported as Bevy `Material`s and render-graph nodes: toon, fx-toon, flame bloom, composite, the split grade cut, sky, HUD / UI), audio mixer, the debug-command / console bridge, `:load` steps. | the three above, `bevy` |
| `duel-tools` | Native CLIs: replay an input trace, cvc, combo trials, sp-costs, digest per tick, and the parity harness (§6). They replace `tools/simgate/*.lisp` at switch-over. | `duel-sim` |

- The sim keeps its own small ECS, matching `engine/lisp/ecs.lisp`: entities are ids, components are plain structs in arrays, and systems are
  functions. Iteration order equals spawn order, as in Lisp's `do-entities`. Bevy's ECS holds only presentation state.
- Lisp specials become explicit context structs. There are no hidden globals in the sim. The match state is one value that can be snapshot,
  restored and hashed; the MCTS's full-sim rollouts and `fulltest` need this.
- Kit hooks (`:pose :draw :hit :dmg-mult :tick :kikon-n :lv :hash …`) become per-kit function tables, and each kit keeps its own module
  (`yama/`, `ken/`, `ichigo/`, `hisagi/`), split by role as today (`-art -look -cine -ai`).

## 5. How the port is done (the lead's call)

### 5.1 Logic by hand, data by extraction
- Logic (functions, rules, hooks, AI, draw code) is ported by hand, file by file, in the Lisp MANIFEST order. Each Rust function names its
  Lisp source in a comment (`// port: duel/lisp/core-sim.lisp CORE-LATCH-STEP`), so a reviewer can diff the two.
- Data is never retyped:
  - `defmove`, `defkit`, `defstrike` / `defclip` / `defclip-mirror` keyframes;
  - bodies and props;
  - `defsound` parameters;
  - glyph polygons;
  - tuning `defparameter`s;
  - strategy / fuzzy Q tables;
  - stage, cinematic beat tables where they are data;
  - the debug range registry.

### 5.2 The extractor
- An ECL script (`tools/port/extract.lisp`) loads the frozen build unit (`build/duel/game-all.lisp` at `lisp-freeze`) on the host ECL.
- It walks the registries (kits, moves, clips, sounds, …) after load and writes `rs/duel-data/src/gen/*.rs` (or RON plus a loader; the
  builder decides). Writing the values after load means macros have already expanded and the values are exactly what the game used.
- The generated files are committed. Re-running the extractor at the tag must reproduce them byte for byte.
- `duel-app` sets `GlobalClusterSettings::gpu_clustering = None` and `ClusterConfig::None` on every camera (M0_NOTES 1; Bevy 0.20.1's GPU clustering
  crashes the GPU process on the web).
- Where data is code, for example a clip key computed by a function or a hook, the extractor flags it and it is ported by hand.

### 5.3 Floats
- `single-float` → `f32`, `double-float` → `f64`, exactly where Lisp has them. A bare float literal is a single-float in ECL (its read format is single: M1 Task 2 checked it in the image); doubles come only
  from `d0`, `(float x 1d0)`, double data and `pi` (a long-float).
  `pi` is a long-float (80-bit x87 natively, IEEE quad on wasm), not a double: PI-derived look values come from the native image
  and differ from the wasm game in the lowest bits (accepted, presentation only; the sim must not read them; M0_NOTES 5). Mixed-type arithmetic follows CL's contagion rules.
- Every transcendental f32 call goes through the `libm` crate (a port of musl), on both the native and the wasm build, with no
  exceptions: the shipped wasm calls musl's `sinf` / `cosf` / ... (emcc never fuses a `sinf` + `cosf` pair; its values equal `libm`'s
  on 200,000 inputs). `math::sincosf` is just `(libm::sinf, libm::cosf)`, kept as the one call for the sites where gcc fused them.
- The answer key's native sim must give musl's bits too, so its preload (`tools/simlib.py` `MUSL_MATH`) serves musl's `sincosf`,
  `fminf` and `fmaxf` beside `sinf` / `cosf` / ...: gcc -O2 fuses a C function's `sinf(a)` + `cosf(a)` into one `sincosf(a)` call
  (emcc doesn't), and without musl's in the preload those calls bound to glibc's, 1 ulp off on ~2 % of inputs; glibc's `fminf` /
  `fmaxf` pick a different zero for (+0, -0). Fixed and the key re-pinned on 2026-11-27 (M0_NOTES §4, M1_NOTES §4).
- No FMA and no fast-math.
- Integer overflow: Lisp fixnums promote to bignums. Each counter's range is checked; the default is `i64` where a counter could pass `i32`.
- `round` follows CL's banker's rounding, which the hash line depends on.

## 6. Verification (the lead's call): the frozen build as the answer key

### 6.1 Answer key artefacts
Generated once from `lisp-freeze`, by `tools/port/oracle/`, and stored in the git-ignored `build/oracle/`. The generator is committed so the
key can be regenerated.

- **Input traces**: per-tick vpad states for both sides, plus per-tick hash lines and the combat log. Sources:
  - every `tests/scripts/*.json` scene that runs a match (recorded in the browser through a recording debug hook added only to a scratch
    copy of the frozen build, never committed to `duel/`, or in the native sim with scripted vpads);
  - seeded CPU vs CPU for every pairing of the four fighters, several seeds each;
  - the combo trials (`tools/simgate/trial.lisp`) and `sp-costs-check.py`.
- **Host-test expectations**: the 21 files of `tests/duel-rules/` (about 5k lines), ported as Rust tests with the same expected values.
- **FK tables**: per clip, per frame, every joint's world transform and the weapon tip. These are the reach checks (`tests/duel-rules/art.lisp`)
  generalised.
- **Look data**: per scene, the HUD paint stream and the FX / cinematic draw lists at chosen frames.
- **Stills**: every scenario of the looks gate (83 stills), plus the per-character still scripts and both aspect ratios.
- **Sound**: each synthesised sound's PCM.

### 6.2 Pass rules
| Layer | Pass |
|---|---|
| Sim | Per-tick hash lines and the combat log byte-identical over every input trace and seeded cvc |
| Host tests | Every ported check passes |
| FK / poses | Every joint within 1e-5 m / rad of the key (exact expected; any difference is investigated) |
| Draw lists, HUD paint stream, sound PCM | Equal to the key (float tolerance 1e-5) |
| Stills | Side-by-side sheets (Lisp \| Rust \| diff) per scenario. A scenario is flagged when SSIM < 0.98 (the builder may tune this number with the first sheets). The user's eyes are the final judge, since two renderers are never pixel-equal |
| Phone | `--mobile --size 390x844` scripts give the same log lines; touch tests ported |

- When the sim drifts, the per-tick digest (as `snaptest.lisp digest FILE` does today) finds the first divergent tick. The fix goes in Rust,
  never into the key.
- If something proves impossible to match bit for bit, such as a libm call that differs, it is written up with the evidence and brought to
  the user. It is not tolerated silently.

### 6.3 Gates per step
- Sim steps run the sim parity harness.
- Presentation steps run the FK / draw-list / still checks.
- Every step builds both the native and the wasm target and runs a `run.mjs` smoke with no JS / WebGPU error.

### 6.4 Performance
At M0, measure the frozen build's numbers, and remeasure at every milestone:
- native sim steps/s (cvc turbo);
- headless-browser frame time (SwiftShader: compare before and after only);
- startup time to the title;
- peak heap;
- `index.wasm` size (11.9 MB today).

Targets:
- sim steps/s at least 3× the Lisp native sim (a gate);
- browser frame time, startup and wasm size are measured and reported at every milestone against the frozen build, and any loss is
  explained. Losses from Bevy's rendering are accepted (the user's choice, §1); losses from the game's own code are not.

The user's Android + Chrome phone judges the feel: once at M0a, and again before switch-over.

## 7. Milestones (order confirmed by the user; contents are the lead's call)

Each milestone ends gated, committed and pushed, with a DEVLOG §. From M3 on, each milestone also publishes a **separate Rust playtest
Artifact** for the user; the current Lisp page stays as it is until switch-over.

| | Content | Gate |
|---|---|---|
| M0a | **Speed test** (the user: 「先測速再繼續」): a throwaway Bevy wasm page drawing one fighter's body (extracted or hand-built mesh) with the toon / ink shader through a Bevy `Material`, a stage floor and the HUD's text, next to the frozen build: startup to first frame, `index.wasm` size, frame time under `run.mjs`, and the user's Android + Chrome phone (the sim's speed is measured later, at M1) | The numbers and the page go to the user; the port continues on their word |
| M0 | `lisp-freeze` tag; extractor and answer key; baseline numbers; workspace with Bevy pinned; a wasm pipeline (`wasm-bindgen-cli`, `wasm-opt`) producing a blank Bevy canvas that `run.mjs` loads and `_debug_cmd` reaches | Extractor reproducible; key generated; blank page smoke |
| M1 | Sim core plus Kenpachi and Ichigo (all forms), driven by input traces, no CPU | Their CPU-free traces (scripted scenes, combo trials) hash-identical; their host tests pass. CPU matches wait for M2: the CPU draws from the sim stream, so its traces cannot replay without it. **Done 2026-11-27** (M1_NOTES §5-§10): the 22 gate traces (12 cvc, 3 cvc-tag, 3 trials, 4 scripted outcomes) replay bit-exact natively and in wasm32, and also with a 40-step rollout every 40 ticks (`--snap 40`); host checks 674 of 780 ported, the rest deferred with reasons; sim speed 3.7-4.8× the Lisp native sim (cvc-kk-s1 1.20M vs 249k steps/s; M2 re-runs it with the CPU on); 0 allocations in cvc-kk-s1's battle steps |
| M2 | The CPU (perceive, core-ai, MCTS, strategies, fq tables, online learner) | cvc II / IK / KK identical to the `--cvc` output regenerated at `lisp-freeze` (`build/oracle/cvc-tag.txt`, generated at `lisp-freeze`, equals the checked-in `tests/style-cvc-ref.txt`, so that file is not stale; M0_NOTES 5) and to the key's extra seeds. **Done 2026-11-27** (M2_NOTES §9-§12): `duel-tools cvc --check build/oracle/cvc-tag.txt` gives the 88 RESULTS / hash lines equal; the key's extra seeds are the 12 cvc-* traces (seeds 1-3 of KK / KI / IK / II), which with the 3 cvc-tag traces, KI seed 1 at HARD and at EASY (cvc-ki-s1-hard / -easy) and the 3 vs-human traces (vs-cpu, vs-learn, vs-cpu-ichigo, whose NORMAL Ichigo searches against the human; P1 injected) make the 20 live rows: all replay bit-exact with the CPUs thinking, natively, in wasm32 and with a snapshot, a 40-step rollout on the live match and a restore every 40 ticks; the M1 gate stays 22 OK; 0 allocations in the 17 cvc rows' battle steps with both CPUs on; no Kenpachi / Ichigo match reaches a HARD search (M2_NOTES §11: first with M4's fighters); sim speed with both CPUs on 3.2-3.6x the Lisp native sim (cvc-kk-s1 451k vs 142k steps/s, cvc-ki-s1 402k vs 118k, cvc-ii-s1 269k vs 75k; CPU rollouts 452 / 1,827 a second of match against the Lisp's 133 / 509); host checks 1,022 of 1,143 ported |
| M3 | Presentation: bodies, rig, clips, poses, the toon / ink renderer, FX, stage, camera, cinematics, HUD and menus, sound, the touch deck. **First playable Artifact** (Kenpachi and Ichigo) | FK / draw lists / sound equal; stills sheets reviewed by the user. **M3a done 2026-11-28** (the fight's picture and a playable page; M3A_NOTES.md, §11 the close): the 44 draw-key scenes equal on every array but the HUD's (`duel-tools draw --exact` on 43, cine-ic-kessa-getsuga within 2.05e-7), 0 allocations a frame; the page boots into a human-vs-CPU fight on the keyboard and its combat log and hash lines equal the frozen page's in a CPU fight and in a keyboard VS CPU fight (`page-log-check.sh`); release at opt-level 3 (sim 6.5-7.2x the Lisp with both CPUs on; gzip wasm 9.3 MB). M3b: the HUD, the sound, the menus, the touch deck, saving, the whole stills sheet (M3A_NOTES §11 "Carries to M3b"). **M3b done 2026-11-29** (the shell; M3B_NOTES.md, §11 the close): the HUD, the menus and screens, the sound, the touch deck and the phone's values, saving / CONTROLS / the pads and the scripts' debug commands; the 61 draw-key scenes equal (`--exact` on 60, cine-ic-kessa-getsuga within 2.05e-7) with every sound bit for bit and 0 allocations a frame; on the page, nine scripts' combat log, hash and LOG-MSG lines equal the frozen page's (page-log-check 1-9), page-smoke 12/12; the stills sheet: 61 stills in 8 scenarios, byte-identical over two renders, 55 at SSIM 0.998-1.0 against the frozen page and the other 6 Hisagi's / Yamamoto's (M4); sim 6.4-7.4x the Lisp with both CPUs on, gzip wasm 10.4 MB. Hisagi / Yamamoto (M4) and PRACTICE (M5) stay refused (ruling M3b-R1, DIVERGENCES §2); the rest carried in M3B_NOTES §11. M3 closes with the user's review of the stills sheet and the playtest |
| M4 | Hisagi, then Yamamoto: sim, CPU, looks, cinematics. **Prerequisite** (M1's final review, finding 1): M1 dispatches kit hooks by per-kit arms in about ten generic modules (`kit.rs`, `fighter/moves.rs`, `combat.rs`, `core_sim.rs`, `fighter/react.rs`, `fighter/mod.rs`, `round.rs`, `hazards.rs`, `cine.rs`), and `kit::Hooks` is built only to validate; before Hisagi, replace them with one typed `Option<fn>` table per kit, registered in one place (§4; M1_NOTES §10) | All pairings' traces and cvc identical; their stills reviewed. **M4a done 2026-11-29** (Hisagi; M4A_NOTES.md, §12 the close): the hook tables first (`kit::Hooks`, `duel_look::kits::LookHooks`), then his sim, CPU (the HARD decoupled-UCT search reached and keyed), bodies, HISAGI-DRAW, nine cinematics, still commands, HUD bits and SELECT card; the 47 brainless and 48 live rows bit-exact natively, in wasm32 and with snapshots, `cvc-tag-h.txt`'s 193 lines and `cvc-tag.txt`'s 88 equal; 95 draw scenes (94 `--exact`, cine-ic-kessa-getsuga within 2.05e-7) with 0 allocations a frame; page-log-check rows 1-13, page-smoke 15/15 under the 113.3 MB startup heap gate (M4a-R2); the stills sheet 109 stills in 12 scenarios, byte-identical twice, only `menus` select-2 (Yamamoto) under 0.98; sim 6.1-9.7x the Lisp with both CPUs on, gzip wasm 10.6 MB. Yamamoto stays refused (M4a-R1) and is M4b, with the `unported!` scaffolding; PRACTICE M5. **M4b done 2026-11-30** (Yamamoto; M4B_NOTES.md, §11 the close): his key (18 new traces and his 21 cvc traces re-recorded with A lines, 103 in all; `cvc-tag-y.txt` 224 lines; his 35 draw scenes, with Task 10's `hint-on` 131 in all), YSS, the Shikai's fire, heat and 爆炎, the Bankai, his eight cinematics (step events and looks), his debug range, bodies, YAMA-DRAW, HUD bits and SELECT card, the CPU with no code of his own; the 79 brainless and 87 live rows bit-exact natively, in wasm32 and with snapshots, `cvc-tag.txt` / `-h` / `-y` 88 / 193 / 224 lines equal; 131 draw scenes (128 `--exact`; cine-ic-kessa-getsuga, battle-2001 and battle-2025 within the tolerance, Ichigo's KESSA C) with 0 allocations a frame; page-log-check rows 1-16, page-smoke 15/15 under the 116.6 MB startup heap gate (M4b-R2); the stills sheet 132 stills in 14 scenarios (with `cvc-yk` and `cine-yama`), byte-identical twice, none under 0.98 (minimum 0.9976); sim 6.0-9.5x the Lisp with both CPUs on (Yamamoto's pairings 8.6-9.0x), gzip wasm 10.8 MB. Every roster fighter plays on the page (M4b-R1); PRACTICE and the `unported!` macro with its guards are M5 |
| M5 | Parity sweep: practice, every debug command the scripts use, the manual, the phone, performance targets | Every gate of §6; the user's playtest and phone check. **The automated gates pass 2026-12-02** (M5_NOTES.md, §11 the close; the playtest v8 and the phone check are the lead's to close): PRACTICE whole on the page (the dummy, its options outside the snapshot as the Lisp's, the pause's rows, RESET POSITION, a K.O.'s reset), the masher, every claimed debug range with its Lisp behaviour through the registry as data (75 sim + 15 look rows = the 90 extracted; the consing probes the lead's exception), the render-scale ladder on r_timing's signal, the `unported!` scaffolding out (each Lisp error a halt with the frozen page's fatal overlay); the 83 brainless and 99 live rows bit-exact natively, in wasm32 and with snapshots, cvc 88 / 193 / 224 lines equal; 139 draw scenes (135 `--exact`, 4 within the tolerance) with 0 allocations; 539 tests; page-smoke 18/18, page-log-check rows 1-18, the frozen pages' 111 stable script logs matched by the Rust page (script-sweep: 108 in the pool, the 3 Yamamoto phone scripts that end early there PASS alone); the stills sheet 137 stills in 16 scenarios byte-identical twice, none under 0.98 (minimum 0.9976); sim 5.8-9.2x the Lisp with both CPUs on (Task 10's gate-row port costs 3-6 % on the K / I / H pairings), gzip wasm 10.8 MB. The art and VFX viewers are not ported (M5-R6: M6); open: the Yamamoto phone scripts' early end inside script-sweep's pools (DIVERGENCES §2) |
| M6 | Switch-over, **only after the user says so**: the tools, gates, skills, AGENTS.md and README point at `rs/`; the Lisp build moves to a branch `lisp-archive` (`duel/` and `engine/` leave `main`). **Before `duel/` leaves `main`, a replacement for the art and VFX viewers** (ruling M5-R6: `dist/duelview`, `tests/duel-view.lisp`, the `duel-view*.json` scripts, debug 1000000+, and `dist/duelvfx` were not ported in M5; the motion-style skill reviews clips through them): a `duel-tools` strip renderer or a Rust viewer page. Also M5's carries (M5_NOTES §11.3): the user's rulings on DIVERGENCES §1 (M5_NOTES §11.6), the phone check, the Yamamoto phone scripts' early end in script-sweep's pools (the suggested `_raf_frames()` / `_frames_done()` guard), wasm32's unexplained 2-4 %, the masher's tables into `Knobs`, the fifth pad, and the tidiness lists. **The user gave the go-ahead to plan and start M6 on 2026-12-02:** 「完成後就自行開始 M6 的計畫撰寫與開工」 (M6's plan and work start after M5's close; the phone check still comes before `duel/` leaves `main`; deploying still waits for the user's word) | The user's go-ahead (to plan and start: given 2026-12-02). **Done 2026-12-03** (M6_NOTES.md, §10 the close): the Lisp, its tools and the key preserved on `lisp-archive` and in two backups, and all 115 traces and the 3 tag files regenerated from the frozen Lisp; `rs/` stands alone (`lispless-check` before the switch); a missing key fails loudly (`ORACLE=none` the explicit skip); Rust-vs-Rust baselines (`docs/bevy/ref/`, PARITY_RETIRED); the script flags a table; the stall guard (run.mjs exit 3, the sweep's STALL; the early end not seen again); the `?view` art viewer (196 clips, the frozen viewer's numbering); the performance box (gate.rs; Task 10's cost mostly explained, wasm32's 2-4 % left); the tidiness batch and BACKLOG.md; the docs and skills at `rs/`; the user's three DIVERGENCES rulings behind `Match.rulings`; then, after the user's phone check (2026-12-03: 「手機端沒問題」), the switch: `duel/`, `engine/`, `vendor/` and the Lisp tests and tools left `main`. On the switched tree: 555 tests, clippy 0, replay 83 / 99 rows in six modes, cvc 88 / 193 / 224, draw 135 of 139 exact + 4 within the tolerance, page-smoke and page-log-check 18 / 18, the script sweep 111 PASS / 0 FAIL / 0 STALL, 137 stills byte-identical twice |

The milestones are large. The builder splits each into batches of one worktree and one subagent each (AGENTS.md "Big work"), ordered by the
MANIFEST dependency order.

## 7.1 Rebuild speed (the user, 2026-11-26: 「你能透過熱重載減少更改後的編譯時間嗎」; the lead's answer)

- Data and shaders hot-reload: the extracted data (moves, clips, tuning, bodies, sounds' parameters) is runtime-loaded data
  files (RON or a binary form, typed by serde, checked on load and by the tests), and the shaders are files. In development
  they are read from disk and reloaded on change (Bevy's `file_watcher`), so a number or a shader changes with no compile; the
  release page embeds them (`embedded_asset!` / `include_bytes!`), so it still ships as one page. This settles §5.2's
  "generated Rust or RON" toward data files.
- Code does not hot-patch: Bevy 0.20's `hotpatching` is native-only and experimental, and this machine has no display (every
  check runs in headless Chrome on wasm). Instead: `duel-sim` has no Bevy (its tests and the parity tools build in seconds);
  wasm development uses `--profile web-dev` (M0a measured: 95 s the first time, then about 1 s a change plus 3 s of
  wasm-bindgen, against 2 min 51 s a release build); native tests may use Bevy's `dynamic_linking`.
- The release page loads a gzip copy of the wasm (M0a: the Artifact serves binary files up to 15 MB and no `.gz`; Bevy's
  release wasm was 17.4 MB of code and data before the game's own).

## 7.3 Data hot loading (the user, 2026-12-17: 「做免編譯的資料熱載入」)

§7.1's data half, built small: no file watcher and no reload inside a running match; a page reload (or a new tool run) is the loop.
The shipped page, the tools by default and every gate keep the embedded data (`Data::embedded`, `include_bytes!`), byte for byte.

- **One seam per side.** `duel_data::Data::load_with(read)` builds a Data from each file's bytes (`Data::load(dir)` is it over a
  directory); `Data::dev_line(src)` is the one console line a dev-loaded Data prints:
  `data: dev <dir|url>, checksum <x> (manifest <y>)`. The two differ while a file is being edited, and the data still loads and runs;
  `duel-tools check-data` still fails on the mismatch until `repin-data`.
- **Native** (`duel-tools` `tool_data`): `--data DIR` / check-data's DIR first, then the env `DUEL_DATA_DIR=<dir>`, then the embedded
  copy. It covers `check-data`, `replay`, `cvc` and `draw`; the `data: dev` line goes to stderr. Host tests never read the env (the
  tests that spawn `duel-tools` remove it). Unset it before a gate run.
- **Presence rule (the user, 2026-12-20: 「幫我改試玩頁的處理方式」).** index.html probes `data/manifest.json` in parallel with the wasm
  download (`dataProbe`, uncached): served (200 and a JSON with `counts`) -> the page loads every data file from `data/` as below, with no
  query switch, so the playtest Artifact (whose URL query cannot be relied on) takes a data-only change as an upload of the JSON into its
  `data/` folder (`tools/port/artifact-data.sh DIST`, a copy of the 14 files; hud-font/ stays in the wasm); 404 or not JSON -> the embedded
  copy (the GitHub Pages dist has no `data/`). A checksum differing from the embedded manifest's only prints the `data: dev` line; a
  malformed file panics naming it (`data=dev: fx.json: ...`). `page_data` takes the files when `globalThis.devData` exists. sw.js never
  answers `/data/` requests from its cache (network, as the page asks no-store). `?data=dev` demands `data/` (fatal veil without).
- **Page** (`duel-app` `page::page_data`): `?data=dev` (or the presence rule) makes index.html fetch `data/manifest.json` and the files its `counts` name (the
  11 FILES) from `data/` beside the page, uncached, into `globalThis.devData` before the wasm starts; `main` builds its Data from them.
  A missing file is the fatal veil (`data=dev: ...`). Without `data/` and the switch the page plays the embedded copy.
- **The dist.** `tools/port/build-web.sh duel-app <dist> web-dev` adds `<dist>/data`, a symlink to `rs/duel-data/data`
  (`python3 -m http.server` follows it), so the loop is: edit `rs/duel-data/data/*.json`, reload with `?data=dev`. A release dist
  has no `data/`, and sw.js's file list skips the directory anyway. `tools/port/data-sync.sh <dist>` replaces the link with a copy
  of the JSON (rerun it to start over from the repo), for an edit that leaves the repo alone.
- A tried value goes into the repo the usual way: edit the JSON, `duel-tools repin-data`, rebuild (§7.2, AGENTS.md "Gotchas").

## 7.2 After the port (M6-R3)

The answer key never changes and keeps proving nothing drifted: replay, draw, cvc against `docs/bevy/cvc-tag*.txt`, page-log-check and stills against the frozen page run with the user's rulings off. A change the user asks for is gated by Rust baselines, the way the Lisp's was:

- the CPU matches: `duel-tools cvc --write docs/bevy/ref/cvc-<topic>.txt` on the parent commit, `--check` after the change (the old G2 `--cvc` regeneration);
- the look: `tools/port/stills.py --base dist/rs-base --rust dist/rs-new`, byte for byte (the old looks gate);
- the data: a hand edit of `rs/duel-data/data/*.json` (the source since the extractor left `main`), then `duel-tools repin-data`;
- a key row a change moves on purpose leaves the parity gates through `docs/bevy/PARITY_RETIRED.md` (row, date, change, DEVLOG §).

The steps: `docs/bevy/ref/README.md`. The Lisp, its tools and the key's generator: the branch `lisp-archive`; getting the key: M6_NOTES §1.

## 8. Left to the builder

- Crate internals and module layout inside each crate, generated Rust vs RON, and naming.
- How each WGSL shader maps onto Bevy's rendering: a `Material`, a custom `SpecializedRenderPipeline` or a render-graph node (all inside
  Bevy's renderer, per the user's choice). Keep the shader code close to the original.
- The Bevy features compiled in (trim for wasm size).
- The audio backend under Bevy: a custom `Decodable` source or a mixer on `cpal`. The C mixer's rules stand: it never blocks and allocates
  nothing per buffer.
- How input traces are recorded from the frozen build, as long as the frozen source is untouched.
- Batch boundaries, and which batches run in parallel.
- Any CL-semantics helper needed (e.g. `cl_round`, `cl_truncate`, float contagion helpers) lives in one module, host-tested.
