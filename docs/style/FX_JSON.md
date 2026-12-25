# FX_JSON: effects and cinematics as data (2026-12-20)

The user: 「能將角色動畫與特效也做成這種 json 形式嗎」, then 「開工」. Animations were already JSON (`clips.json`, `poses.json`,
`bodies.json`, `weapons.json`). Effects and cinematic timelines now are too: `rs/duel-data/data/fx.json` and `cines.json`, typed in
`rs/duel-data/src/fx.rs` (serde, unknown fields denied), compiled once and played by `rs/duel-look/src/fxjson.rs`. Pilot: Rukia's six
hazard looks (`draw/rukia.rs`: `hz_fx`) and RU-HAKKA-CINE (`cine/rukia.rs`: `json_cine_at` / `json_cine_during`). The hook names in
`kits.json` / `kits.rs` did not change; the sim is untouched. Other kits' Rust effects and cinematics are not ported.

## Tuning without a compile (prototype stage)

`tools/port/build-web.sh duel-app dist/rs-dev web-dev` links `dist/rs-dev/data` to `rs/duel-data/data`. Edit `fx.json` or `cines.json`,
reload `index.html?data=dev` (add `&p1=rukia&p2=ichigo`). A typo stops the page with `data=dev: fx.json ray: layer 1: ...`. Natively:
`DUEL_DATA_DIR=rs/duel-data/data duel-tools draw|cvc|replay`. Before committing: `duel-tools repin-data` (counts, float checksum), then
`duel-tools check-data` (it also compiles both files: unknown names, bad expressions, missing sounds / clips / weapons / bodies).

## Expressions

Every number is a JSON number or a string expression: `+ - * / %`, comparisons (`< > <= >= ==` give 1 or 0), parentheses,
`sin cos floor abs sqrt ease(x)` (1-(1-x)^2, clamped), `min max hypot atan2 pow`, `clamp(x,lo,hi) select(c,a,b) lerp(a,b,u)`,
`curve(name, x)` (the piecewise linear curve of fx.json `curves`, `[[t, value], ...]`, flat outside its keys), the constants `tau pi`
and the palettes (`fire ember reiatsu ink steel hit smoke dust ash soul blood black_smoke blue jade gold flame ink_core ink_wash`).
Variables: `t` (0..1: a hazard's age / life, an event's range), `age life delay size x z yaw fx fz` (the anchor; `fx fz` its forward),
`frost` (the kit's flag), `i j` (repeat indices), `cf` (cinematic frame), `fr` (frames since the event's start), `px pz` (actor),
`qx qz` (the other fighter), `portrait` (1 on a portrait screen),
and, in a cinematic, the actor's posed points from his last drawn joints (zeros before the first drawing): `mox moy moz` (the mouth), `gux guy guz`
(the held blade's guard, the weapon's `base`) and `tpx tpy tpz` (its tip, the weapon's `len`). `let` (pairs `[name, expr]`, in order, each reads the earlier ones) at
the effect, the cinematic, or a layer (per iteration, after `i j`, before `when`).

## fx.json

```json
{ "curves": { "fade": [[0, 0.96], [0.04, 0.96], [0.95, 0.05], [1, 0.05]] },
  "fx": { "ru-pillar": {
    "let": [["k", "curve(fade, t)"], ["h", "4.6*(0.65+0.35*(1-k))"]],
    "layers": [
      {"p": "wall", "shape": "circle", "n": 12, "at": ["x", "z"], "r": "size", "h": "h", "scal": 6, "seed": 61, "pal": "steel", "k": "k"},
      {"p": "ring", "at": ["x", 0.07, "z"], "r": "size*1.15", "w": 0.26, "pal": "hit", "k": "k", "seed": 63, "n": 20} ] } } }
```

A layer: `p` the primitive, optional `when` (skip at 0), `rep: [n]` or `[n, m]` (draw n x m times), `let`. Positions are world metres
written with the anchor's variables (`["x+size*fx", 1.05, "z"]`). Defaults: `k` 1, `seed` 0, `wob` 0 (wall 0.12), `push` 0.
Fields not read by a primitive are ignored; unknown field names are errors.

| p | fields (the `fx/shapes.rs` function) |
|---|---|
| `ring` | `at` `r` `w` `pal` `k` `seed` `n` segments (`tring`) |
| `disc` | `at` `r` `wob` `seed` `pal` `k` `push` (`fx_disc`) |
| `shard` | `at` `dir` `len` `w` `wob` `seed` `pal` `k` `push` (`fx_shard`) |
| `flake` | `at` `dir` (its length) `nrm` (its face) `len` `w` `rgb` `glow`: a paint flake, the material PAINT FLAKES draws with (`lay_flake`) |
| `star` | `at` `r0` `r1` `n` points `rot` `d` [dx, dy] `wob` `seed` `pal` `k` `push` (`fx_star`) |
| `line` | `a` `b` `w0` `w1` `rgb` `a0` `a1` `mode` add / alpha / toon (`fx_line`) |
| `wall` | `shape` circle (`at` [x,z], `r`, `n` segments, <= 15) or arc (`r` half-width across the facing, `bow`, `n` 6), `h` `scal` `wob` `seed` `pal` `k` (`fx_wall`) |

## cines.json

```json
{ "ru-hakka-cine": { "len": 192, "hold": 112, "let": [["d", "hypot(qx-px, qz-pz)"]],
  "events": [
    {"f": 46, "do": "flash", "v": [1, 1, 1, 1, 0]},
    {"f": 126, "when": "portrait", "do": "shot_on", "v": [-160, 2.4, 1.5, 1.3, 0, 0]},
    {"f": [90, 126], "do": "shot_on", "v": [90, 7, 0.3, "1.2+10.8*clamp(t*36/30, 0, 1)", 0, 0]},
    {"f": [50, 192], "do": "fx", "name": "ru-hakka-bloom"} ] } }
```

`len` and `hold` repeat the sim's `DEFCINE` table (a test checks them). `f`: a frame (a step-mode form, once, `cine_at`) or `[from, to)` (a
draw-mode form every drawn frame, `t` 0..1 across it, `cine_during`). Events run in file order. `who`: `a` (default) or `v`. `v`: the
numeric arguments, in order:

| do | name / fields | v |
|---|---|---|
| `swap` | `weapon` ("" = empty hands), `body` (the form shown from this frame: the white-out's look swap is one such line, e.g. `{"f": 46, "do": "swap", "body": "rukia-bankai", "weapon": "..."}`) | |
| `clip` | `name` a clip or `$stance` | blend, speed, time |
| `lens` | | fov, roll |
| `shot_on` | (`SHOT-ON` on `who`) | ang, dist, h, look, ahead, off |
| `cam` | | eye x y z, target x y z |
| `sfx` | `name` a sound bank key | pitch, gain |
| `flash` | | r, g, b, a, fade |
| `silence` `shake` `desat` | | frames / amp, dur / amount |
| `impact` | `name` the kind | frames |
| `silhouette` `unsilhouette` `caption_exit` | | |
| `caption` | `cap`: `kanji` `kanji2` `reading` `sub` `mark` `side` `ink` `hanko` | |
| `face` | `name` neutral / shout / hurt / closed (`who`'s expression, held `v[0]` s from this drawing: use a range event to hold it; closed shows the body's `face-closed` parts, `Hide.face` in `draw/fighter.rs`) | secs |
| `aura_off` | (`who`'s aura is not drawn for the rest of the cinematic) | |
| `ribbon_lift` | (Rukia's ribbon: an updraft 0..1 for this drawing only, `RibbonTrail.lift`; ask every drawing) | lift |
| `fx` | `name` an fx.json effect; `who` anchors x z yaw (default the actor) | |

## Rules and how to add one

- Presentation only: the sim never reads these files. Compiling (`Table::compile`, at `FxState::new`) turns every expression into a
  flat op list and every name into an index; a bad file panics at load with its place. Playing evaluates on a 16-slot stack, no
  allocation (`cargo test -p duel-app --test alloc`, `duel-tools draw --check` `allocs 0`); the table is an `Arc` so a clone while drawing is free.
- A new hazard effect: a layer list in `fx.json`, a `hz_look!(hz_name, "fx-name")` line (or a kit's own `hz_fx` for its variables),
  the existing hook name in `kits.json`. A new cinematic: an entry in `cines.json`, a two-line `*_at` / `*_during` forwarding to
  `json_cine_at` / `json_cine_during`, `len` / `hold` as the sim's. Then `repin-data`, `check-data`, stills.
- A new primitive or op: one `Prim` / `Act` variant, its compile arm and its draw arm in `fxjson.rs`.
- Known limits: layers draw layer by layer (the old Rust drew arm by arm: additive lines blend the same); fields no primitive reads are
  ignored; strings are leaked once at load (caption text, sound keys).
