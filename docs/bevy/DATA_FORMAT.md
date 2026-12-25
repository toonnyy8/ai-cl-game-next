# Data formats: `rs/duel-data/data/*.json`

The user (2026-12-20): 「你之後把 json 的格式寫成文件紀錄起來」. This is the reference for every data file but two:
`fx.json` and `cines.json` are in `docs/style/FX_JSON.md`. Source of truth is the serde types in `rs/duel-data/src/`
(`moves.rs`, `kits.rs`, `clips.rs`, `body.rs`, `tables.rs`, `tuning.rs`, `checksum.rs`, `lib.rs`); this file explains
them and who reads each field. "?" in a table = not confirmed in code (read the named reader before relying on it).

## 0. Conventions that apply to every file

- **Strict load.** Every typed struct has `deny_unknown_fields`: a new key needs a field in the Rust type first, or the load
  fails (`moves.json: unknown field ...`). The embedded copy is parsed at start (`Data::embedded`), the dev copy by
  `Data::load(dir)` / the page's `?data=dev` (`Data::load_with`).
- **The Lisp heritage.** The files were first written by the Lisp extractor (gone with the Lisp; hand-edited since). So:
  `true` = T, `null` = NIL (there is no `false`: a bool field is `true` or `null`, read through `lbool`); a "function"
  field (hook, cine, tick, ...) is a **symbol name string**, upper-case (`"KEN-ARMOR"`), resolved at load against the
  kit registry (`duel-sim` `kit.rs`: `REGISTRY`, `resolve_call`); a symbol no registered kit has panics at load.
- **Numbers are typed by their token.** A token with `.` / `e` is an f32 (`0.5`, `1.0`; an integer written where a float is
  expected is an error for a knob, and read as a float for `track` / `chain`); `{"f64":"0.1"}` is an f64; an integer token is
  an integer. Keep `1.0`, not `1`, in float slots.
- **Units.** Time in frames at 60 Hz for the sim (move `s a r`, `from to`, `hs`, `stun`, cooldowns); clip times (`times`, `dur`,
  `marks`) in **seconds**; distances in metres; angles in **radians** (hit volumes, poses, `track` is the exception:
  degrees per second). Engine axes: x right, y up, z = -forward.
- **Names.** Kit / move / clip / body / weapon names are lower-case kebab (`ke-kr-j1`, `hs-b-as3c`); hook symbols upper-case.
- **Checksum.** Every float token in every file feeds the manifest's float checksum (section 12), so any hand edit of a number
  needs `repin-data` (section 13).

## 1. `moves.json`: a flat array of moves (625)

`Vec<Move>` (`moves.rs`). Id: `<character>/<form>/<name>` (`hisagi/bankai-bind/hs-b-as3c`); a form's moves are listed in its kit
(`kits.json` `moves`, the ids). `var/moves/<name>#0` is the global registry copy `FIND-MOVE` found (`kit.rs` top comment);
`var/<table>/<name>#<n>` (224 entries, e.g. `var/hs-k1-scaled/hs-k1#1`) are copies of other Lisp tables (Yamamoto's scaled
and reach tables, `hs-k1-scaled`); the lookup skips them unless it is `var/moves/`.

| Field | Type | Unit | Meaning | Read by |
|---|---|---|---|---|
| `id`, `name` | string | | id as above; `name` = the id's last segment | `kit::kit_move` (by name) |
| `kind` | string | | `quick` 174, `flash` 264, `sp` 162, `sig` 16, `kikon` 5, `breaker` 4: the input family (quick = J side, flash = step side, sp = SP, sig / kikon / breaker special) | `fighter/moves.rs`, `combat.rs`, CPU |
| `clip`, `clip2` | string / null | | the clip played (`clips.json` key, mapped through the kit's `clip_map` and the body's `clips`: `kit_move_clip`); `clip2` the second clip some two-part moves switch to | `fighter/moves.rs` (start, line ~137), look |
| `callout` | string / null | | the move's shout caption | combat, look |
| `s a r` | int | frames | startup, active, recovery. A strike clip's `s` / `a` marks (section 4) must match | `fighter/moves.rs` `move_end_frame`, chains (`chain_open_p`), CPU |
| `whiff` | int | frames | extra recovery when it hits nothing (the move ends at `s+a+whiff` on a whiff, `s+a+r` otherwise) | `move_end_frame`, rules, perceive |
| `dmg` | int | | the move's headline damage (the windows carry their own) | CPU, UI |
| `adv_block` | int / `"guard-break"` / null | frames | frame advantage on block; `"guard-break"` = breaks the guard | `combat.rs`, CPU |
| `track` | float | deg / s | how fast the attacker turns toward the opponent while it plays | `fighter/moves.rs` (`track_step`) |
| `reach` | float | m | the move's reach for the CPU and the spacing rules; drawn reach must match hit reach within 0.15 m (`duel-look/tests/art.rs`) | CPU, `practice.rs` |
| `slide` | float | m | forward travel over the startup (`60 * slide / s` per second while farther than `lunge_stop`) | `fighter/moves.rs` ~305 |
| `hits` | [window] | | the active windows, section 1.1 | `combat.rs` |
| `hold` | [lo, hi] / null | frames | a held move: `release` fires when the button is let go at `>= lo`, or forced at `hi` | `fighter/moves.rs` ~175 |
| `release` | symbol / null | | hook called on the hold's release | `kit.rs` |
| `flags` | [string] | | move flags: `ranged` `no-close` `ender` `through` `breaker` `step-branch` `parry` `ranged-ward` `stance` `guard-crush` `keep-bind`; `ender` / `ranged-ward` / `no-close` are read by name from the move (`has_flag`), the rest pass to the windows | `combat.rs`, `kit.rs` |
| `armor_hits` | int | hits | hits the move absorbs while it plays (`f.armor_left`) | `fighter/moves.rs` ~69 |
| `cooldown` | int | frames | re-use lock | `fighter/mod.rs` |
| `on_frame` | `[[frame, SYMBOL], ...]` | frames | hook symbols called at that move frame (`[[0,"HS-KAZA-START"],[6,"HS-KAZA-UP"]]`) | `kit.rs`, `fighter` |
| `tick` | symbol / null | | hook called every frame of the move | `kit.rs` |
| `on_land` | symbol / null | | hook called when a window connects | `combat.rs` |
| `cine` | symbol / null | | a cinematic the move starts (a `kit` cine name) | `fighter/mod.rs`, `flow.rs` |
| `enter` | int | frames | the clip starts this many frames in (a chained link skips its wind-up) | `fighter/moves.rs` ~45 |
| `clip_speed` | float | x | the clip's playback speed; the clip's own length is `s+a+r` frames only at 1.0 (`anim.py` multiplies a sheet's `f` by it) | `fighter/moves.rs` ~78, look |
| `blend` | float | s | crossfade into the clip | `fighter/moves.rs` ~86 |
| `planted` | true / null | | feet planted (no root drift) | `kit.rs`, look |
| `params` | object | | per-move typed plist, section 1.2 | by key |

### 1.1 A hit window (`hits[]`, `HitWin`)

`{"from":18,"to":22,"dmg":100,"guard":22,"hs":8,"kb":0.0,"react":"knockdown","stun":null,"steal":null,"chip":null,"min":null,
"seg":null,"flags":[],"vols":[[0.0,3.0,1.2217305,0.2,2.0,0.0]]}`

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `from`, `to` | int | move frames | active while `from <= f < to` |
| `dmg` | int | Reishi | damage before scaling (`FLAT` / `UNSCALED` flags change that) |
| `react` | string | | defender reaction: `stagger` `flinch` `knockdown` `crumple` `launch` `knockback` `bind` |
| `kb` | float | m | knockback distance |
| `hs` | int | frames | hit stop |
| `stun` | int / null | frames | hit stun override (null = the move kind's default) |
| `guard` | int / null | guard points | guard-gauge damage on block (null = `gg_hazard` for hazards, see knobs) |
| `chip` | float / null | | chip-damage rate on block (a float damage needs `spare` or `chip`: `FLOAT_DMG`) |
| `steal` | int / null | | flash-step gauge stolen on hit (core system) |
| `min` | float / null | m | minimum reach for the window (`min_reach` hook) |
| `seg` | symbol / null | | a moving capsule hook (`SegFn`) instead of a fixed volume |
| `flags` | [string] | | window flags `APPLY-HIT` reads: `breaker guard-crush unguardable rend flat unscaled keep-bind spare ranged`; look-only / elsewhere: `ender no-close parry ranged-ward stance step-branch through ice blade thread`. An unknown flag **panics** (`combat.rs flag_bits`) |
| `vols` | [[6 floats]] | | the volumes; any one touching the hurt cylinder hits |

**The vol tuple** `[type, p1, p2, p3, p4, p5]` (`duel-sim/src/hitvol.rs`, attacker at `(ax,ay,az)` facing `(fx,fz)`; targets
are vertical cylinders radius `hurt_r`, height `hurt_h`):

| type | name | p1 | p2 | p3 | p4 | p5 |
|---|---|---|---|---|---|---|
| 0 | ARC (a sector) | radius r (m) | half-angle (rad; >= 3.1 = all around) | y0 (m above feet) | y1 | unused |
| 1 | CAP (a capsule on the facing line) | a: start along facing (m) | b: end along facing | h: height (m) | r: capsule radius | yaw offset (rad) of the axis |
| 2 | SPH | forward offset (m) | up offset (m) | radius | unused | unused |
| 3 | TSPH (a sphere on the *target*) | radius, centred 1.1 m up on the target point | unused | | | |

Example: `[0.0, 3.0, 1.2217305, 0.2, 2.0, 0.0]` = a 3 m arc, 70 deg half-angle, 0.2 to 2.0 m high.
Read by `combat.rs` (`vol_hit_p`, the perfect-Hoho test) and `duel-look/tests/art.rs` (drawn reach vs reach).

### 1.2 `params` (the move's free plist; `Params`, kebab-case keys, absent = NIL, bool = `true`)

Every key is per move and read by the kit / system that uses it by `GETF`; none is generic. Typed keys:
`aim aura garb guard hit-at hit-reach hits kb level life lv mark melee-range near far pull radius range speed stun throw track
width window[2] zan look look-as sa sfx react kikon-strike ns-next sp-cost steal-fs ring-dmg dmg dmg-2 dmg-at delay dash-max
dash-speed dash-track ender-dash follow-cap follow-speed charge-mult as-ptr burst[4 ints] chain[5 floats] r-cancel[commands]`
and bools `armor-act as4 bankai-as bind-end bind-start gather hoden keep-bind lv-up no-kikon no-tip one-hand special-as
turn-armor`. Units follow the key (frames for `delay life hit-at`, m for `range near far radius reach`, deg/s for `track`).
Meaning of one key = grep it in the owning kit (`rs/duel-sim/src/{ken,ichigo,hisagi,yama,rukia}/`) or `core_sim.rs`
(`no-kikon`, `as-ptr`, `sa`, `sp-cost`). Not confirmed one by one here.

## 2. `kits.json`: `{kits, roster, retired}`

- `roster`: `[yamamoto, kenpachi, rukia, ichigo, senjumaru, lille, barro, hisagi]`; **indices never move** (saved data and the
  gates index it). `retired` = slots that do not play (`lille senjumaru barro`; a kit stays in the data). Read: `kit.rs`,
  `knobs.rs` `retired`, menus.
- `kits[character][form]` = one `Kit` (15 forms: hisagi base / bankai / bankai-bind, ichigo base / kessa, kenpachi base / nozarashi /
  bankai / bankai-2, rukia base / zero / bankai, yamamoto base / blaze / bankai). A form with `inherit` takes the named form's
  missing fields in the Lisp; in Rust every field is present in the data (check before relying on inheritance).

| Field | Type | Meaning | Read by |
|---|---|---|---|
| `character`, `form`, `name`, `form_name` | string | identity; `name` shown, `form_name` the form's label (`KYORAN`) | HUD, `kit.rs` |
| `inherit` | string / null | the form it was derived from | data tooling (?) |
| `awakening` | true / null | this form is an awakened one | `fighter`, `gauges.rs` |
| `awaken_form` | string / null | the form the Awaken (Mod+P) enters | `fighter` |
| `duration`, `burn` | float | awakening length (s) and its drain | `gauges.rs` |
| `mult`, `taken` | float | damage dealt / taken multipliers | `combat.rs` |
| `cornered`, `cornered_max` | float | the cornered bonus and its cap | `combat.rs` |
| `passives` | [string] | e.g. `projectile-cut` | `combat.rs`, kit hooks |
| `walk`, `run`, `run_clips`, `lift` | float / [clip] / float | speeds (m/s), the run clips, hover height | `fighter` |
| `reishi` | int | max Reishi (HP) | `gauges.rs` |
| `body`, `weapon` | string | `bodies.json` / `weapons.json` keys | look (`mesh`, `draw`), sim reads `body`'s `hurt_*` |
| `stance`, `intro`, `win` | string | clip names (idle, intro, win) | look |
| `intro_callout`, `callout`, `respect_callout` | string / null | captions | look |
| `intro_weapon` | `[weapon, frame]` / null | weapon swapped in on an intro frame | look |
| `swing_sfx`, `absorb_sfx` | string | sound names (`audio/`) | look |
| `enter_clips`, `enter_hook`, `exit_hook` | [clip] / symbol / symbol | played / hooks run on entering or leaving the form | `fighter`, `kit.rs` |
| `hide` | [string] | body parts hidden in this form | look |
| `aura`, `blade`, `grade`, `smear`, `face` | symbol / `[look, scale]` / string / int / string | look tags | `duel-look` `kits.rs`, `draw/` |
| `cine` | symbol / null | the form's awaken cinematic | `flow.rs`, `cine/` |
| `meter` | `{name,label,max,start,lv}` | the kit's own gauge (Yamamoto `HEAT` max 100; `{}` = none) | `gauges.rs`, HUD |
| `kikon_konpaku` | int | Konpaku cost / gain of the Kikon | `core_sim.rs` |
| `reset_form` | string / null | form to fall back to | `fighter` |
| `calm`, `run_awaken` | true / null | behaviour flags | `fighter`, CPU |
| `stun_tolerance`, `gg_regen`, `push_reach`, `open_s`, `hs_dmg` | float / float / float / int / `[base,per,min,max,..]` | stun threshold, guard regen, push reach, chain-open startup, hit-stop-by-damage curve | `combat.rs`, `gauges.rs`, `fighter/moves.rs` |
| `l_after_k`, `l_after_j` | move name / null | the move a follow-up resolves to | `fighter` |
| `hooks` | `{point: SYMBOL}` | sim hook points (`armor dmg-mult tick ...`) and look keys (`draw pose hit-fx armored-fx planted victim-look hud-tag deck gush`; `gush`, 2026-12-21: a charge's blades gushing PAINT FLAKES, Ichigo's `ICHIGO-GUSH`, STYLE_OIL §6.2; or a rate-0 gush that only paints the weapon's trail, Yamamoto's `YAMA-GUSH`, §7.1) plus `soul-break-cine`; **checked against the kit's Rust table** (`kit::check_hooks`: a key the data names but the table does not set, or the reverse, fails the load) | `kit.rs` |
| `clip_map`, `look_clips` | `{shared clip: this kit's clip}` | clip substitution | `kit_move_clip`, look |
| `moves` | [move id] | this form's moves (sorted); `move_ix` is built at load | `kit_move` |
| `cls` | `{move id: na/ns/as/sa}` | the triangle class of each move | `core.rs`, `core_sim.rs`, CPU |
| `sp` | `{move name: float}` | SP cost of an NS / AS segment (taken from the flash-step gauge, `sp.rs`) | `sp.rs`, `kit_sp_cost` |
| `commands` | `{command: move name or null}` | the form's button map (`q` J, `f` flash, `sp1 sp2 sig breaker kikon`) | `fighter/mod.rs` `try_command` |
| `strings` | `[[from move, command, to move]]` | the combo routes: after `from`, `command` goes to `to` | `fighter/moves.rs`, CPU |
| `core` | `Core` | below | `core.rs` |

### 2.1 `core` (the DUEL_CORE plist)

Six keys every form has; the rest are per kit.

| Key | Type | Meaning |
|---|---|---|
| `ns` | [move] | NS segments, one list per pointer order (pointer 1..3) |
| `as` | [move] | AS segments |
| `sa` | move | the SA in an NS gap |
| `stances` | [move] | the stance move per pointer |
| `kikon-cines` | [CINE symbol] | the Kikon cinematic per pointer |
| `mult` | float | the core system's damage multiplier for the form |
| `as-by-press` | [int] | AS index per press count (`[1,1,2,2,3]`) |
| `as-writes` | [int / null] | the pointer value an AS writes |
| `ns-range` | `[[near, far] / null]` | per NS pointer, the CPU's range band (m) |
| `range` | `[near, far]` | the form's overall band |
| `sp-cost-mult` | float | SP price multiplier (default 1; Kenpachi's Nozarashi 0.76) |
| `sp-free` | true / null | SP costs nothing |
| `also` | [move] | extra moves the system knows |

## 3. `clips.json`: `{clip name: Clip}` (456)

`{"dur":1.0, "loop":null|true, "marks":{"s":0.333,"a":0.4}, "times":[...], "poses":[[68 floats],...], "snaps":[0|1,...]}`;
`times`, `poses`, `snaps` have the same length n.

| Field | Meaning |
|---|---|
| `dur` | seconds |
| `loop` | `true` loops (time wraps); null = one-shot, clamps at the last key |
| `marks` | name -> **seconds**. A strike clip has `s` (hit starts) and `a` (hit ends); `view::strike_sar` turns them into frames (`round(60 x)`) for the art viewer and `anim.py` |
| `times` | key times, seconds, ascending |
| `poses` | one pose (section 4) per key |
| `snaps` | `1.0` = the segment *into* that key is linear (a snap), else eased |

**Sampling** (`duel-look/src/anim.rs` `sample`): find the segment `[times[i], times[i+1]]`, `u = (t-t0)/(t1-t0)`; weight
`w = u` if `snaps[i+1] > 0.5`, else ease-out cubic `1-(1-u)^3` (`rig.key_ease` = 1, the game's setting; 0 = smoothstep); every one of
the 68 channels lerps. Before the first key / after the last it holds. A crossfade (`Anim::blend`, the move's `blend`) smoothsteps
from the last pose. `clip_speed` scales the playback time.

The anim pipeline's `sheet.json` (joint angles in degrees, frames) compiles into this file with `anim.py cell` / `install`:
format and rules in `skills/duel-anim-pipeline/reference.md` "The pose sheet"; `duel-tools clip-fk` runs a clip through the same
`sample` + FK and prints joints as JSON.

## 4. `poses.json` and `rig.json`

**`poses.json`**: `{pose name: [68 floats]}` (479): named poses clips are built from and kits reference; same layout as a clip's key.
Not read at run time by name (?): clips hold the poses they use; the file is the library for authoring (`anim.py`, `pose-solve.py`).

**The 68-float pose** (`anim.rs`: `POSE_N = 68`): joint `j` (0..20) at `[3j]` flex, `[3j+1]` twist, `[3j+2]` side, **radians**; `[63..66]`
root r (right), u (up), f (forward) in metres; `[66]` root yaw, `[67]` root pitch, radians (root yaw reaches 4 pi in spin clips).
Joint order = `rig.json` `joints`: pelvis spine chest neck head, shoulder-r upper-arm-r lower-arm-r hand-r weapon-r, shoulder-l
upper-arm-l lower-arm-l hand-l weapon-l, thigh-r shin-r foot-r, thigh-l shin-l foot-l (`weapon-r` = index 9, the held weapon).

**`rig.json`** (`Rig`): `joints[]` `{name, parent, offset [x,y,z] m, flex_sign, mirror}` (the standard rig; a body's `props` replaces
the offsets), `aliases` (`arms`, `knees`, ... -> joint lists, for the anim tools), `key_ease` (1: ease-out cubic), `mirror_pairs`
(`[right, left]` joint indices, for mirrored clips). Read by `duel-look/src/rig.rs` (`Proportions::of`, FK).

## 5. `bodies.json`: `{body name: Body}` (15) and `weapons.json`: `{weapon name: Weapon}` (16)

**Body** (`body.rs`):

| Field | Type | Meaning | Read by |
|---|---|---|---|
| `scale`, `width`, `hunch` | float | model scale, width factor, forward lean | look |
| `hurt_r`, `hurt_h` | float, m | the hurt cylinder (radius, height): **the only body fields the sim reads** (hit tests, push) | `hitvol`, `combat.rs`, `fighter` |
| `palette` | `[[key, rgb int]]` | colours by name (`0xRRGGBB` as a decimal int); the first match wins, a variant prepends | `mesh/` |
| `spec` | `[[part, shape...]]` | the model: per joint part, shapes like `["box", sx, sy, sz, "at", [x,y,z], "c", "black"]`; mesh-build only (dropped after the build: `Data::drop_mesh_sources`) | `duel-look/src/mesh/` |
| `girth` | `[[part, sx, sy, sz]]` / null | per-part scale | mesh |
| `ink` | `[[key, value]]` / null | outline settings | mesh, `draw` |
| `rim`, `props` | `[3 floats]` / `[64 floats]` / null | rim colour (linear rgb); 63 joint offsets + pelvis height (replaces the standard rig) | `draw`, `rig.rs` |
| `clips` | `{shared clip: this body's clip}` | per-body clip swap | `kit_move_clip`, look |

**Sculpted shapes** in a `spec` (2026-12-25, DEVLOG §964–§965; the plain ones, `box` `sphere` `cone` `cyl` `bevel` `wedge`, take their sizes first):

| Shape | Fields | Meaning |
|---|---|---|
| `loft` | `rings` `[[x, y, z, rx, rz, (from°, to°)]]`, `seg`, `pow`, `pleat`, `wall`, `lining`, `torn` | a skin over cross-sections from top to bottom: hakama, sleeves, coats; an open one has a `wall` thickness and a `lining` colour |
| `lock` | `rings` `[[x, y, z, wide, thick]]`, `seg` | the same along a path, its sections turned across it: hair, beards, fur, ribbons |
| `mesh` | `v` base64 of little-endian i16 x 3 (0.05 mm; x his right, y up, z forward), `f` base64 of u16 x 3, `n` base64 of i16 x 3 / 32767 (a normal a point; without it, flat past `crease` degrees), `round` `[x, y, z, k]` (normals turned `k` of the way to a ball's) | a finished triangle mesh: the heads from `tools/blender/{gen_head,cast_heads}.py`, Ichigo's horn. With `n` its outline's hull grows along those normals |

All take `at`, `c` (palette key), `tag` (a part the look hides or shows: `face-*`, `kessa` …) and `ink` (the hull's width in ink widths, 0 none). A
body's (joint, tag) groups, which of them have a hull, and the tags' order fix the mesh ids: a new group with a hull needs its id in
`tables.json` `mesh_ids`, or the page stops at startup.

**`loft` and `lock` in full** (`mesh/meshgen.rs` `Mb::loft`): a skin over rings, all by options.
`["loft", "rings", [[x, y, z, rx, rz, a0, a1], ...], ...]`: ring centres (right, up, forward) in metres, half widths across and through
(`rz` missing: round), and the sector it covers in degrees from the front, turning to the right (missing: the shape's `"arc" [a0, a1]`,
or the whole turn; whether the skin is closed is read from the first ring). `loft` sections stay level (torsos, hakama, sleeves, coats);
`lock` sections turn with the path (hair, fur, ribbons, limbs). Options: `seg` (quads round, 12), `pow` (the section's superellipse: 2
an ellipse, 3 or more a soft box), `pleat [folds, depth at the first ring, at the last]` (flat shaded, each fold's second face in
`lining`'s colour; sets `seg` to 2 x folds), `wall` (m; an open shell with an inside, needed for an open sector to have a back), `lining`
(a palette key: the inside), `torn [m, ...]` (the last ring's points longer or shorter in turn), and `c` `tag` `ink` `at` `rot` as any
shape. A ring of radius 0 is a point. The body's `width` scales x and z of the whole skin; `girth` scales the rings like the other shapes.

**Weapon** (`Weapon`): `len` (m, tip distance), `base` (grip offset, m), `sections[]`, each `{kind:"solid", ink: hull width in ink
widths (f32, 0 = none), ink_color, verts}` or `{kind:"glow", emissive, color, verts}`, `verts` = `[x,y,z, nx,ny,nz, r,g,b]` rows
of 9. Built meshes (hand-edited rarely; generated from the Lisp `defweapon` before). Read: `mesh/` (sections, dropped after the
build), `rig.rs` (`len` / `base` for the tip, `body_weapon_tip`), sim (`len` for reach checks?). Two-hand grips: `tables.json` `grip_clips`.

## 5b. Art packs: `art-<kit>.json` (`art-barro.json`, 2026-12-25, R6 of DUEL_LILLE_CORE)

The user (2026-12-25): 「出場時在載入」. A kit's heavy art is a **pack**, parsed and built only when a fighter of that kit is in play
(a match, PRACTICE, `?view&art=barro`), never at startup: Lille's weapons alone were 2.9 MB of baked vertices (heap 116.4 -> 122.9 MB
with the rows in `weapons.json`).

`{"weapons":{name: Weapon}, "poses":{name: [68 floats]}, "clips":{name: Clip}, "specs":{body: spec}}` (`ArtPack`, `lib.rs`): the same
rows as the three files, one row a line, sorted by name; the pack holds the kit's `weapons` / `poses` / `clips` rows (Lille's: `diagramm`,
`lb-*`, `br-*`: 31 + 183 + 126 = 340, the manifest's count for the file) and the `spec` of its bodies (`lille*`: 4). **Not in the pack**:
the kit's body rows in `bodies.json` (`hurt_r` is read by the sim's `KitTable` for every kit at startup): every field but `spec`, which
is `[]` there (`Data::is_art_body`; `Meshes::build_art` puts the pack's spec back to build the body).
- Embedded **compressed**, like every data file and the HUD atlas since 2026-12-25 (`build.rs`: miniz_oxide level 10 into `OUT_DIR`,
  `duel_data` `EMBEDDED`): wasm data segments are copied into linear memory, so plain text would count against the heap whether it is
  parsed or not. 13.8 MB of files take 3.1 MB; each is inflated when it is parsed and let go. A dev load (`?data=dev`, the
  Artifact's `data/` folder, `Data::load`) reads the plain text like every other file (it is in `manifest.json` `counts`).
- `Data::weapons` / `poses` / `clips` are `Overlay`s: the file's rows plus the pack's once it is installed, both read through `get` /
  `[]` / `iter`. Before: a pack row is absent (`get` None, `[]` panics). `Data::ensure_art("barro")` parses and installs (host tools,
  tests); the page does it through `Scene::load_art` (`parse_art`, `Meshes::build_art`, `ArtPack::drop_mesh_sources`, `install_art`).
  **The sim never reads the pack** (a test that wants Lille's clips calls `ensure_art` first); `counts()` / `check-data` load it.
- Mesh ids: the frozen registry (`tables.json` `mesh_ids`, 876 ids to 875) is unchanged; the pack's meshes take the next ids in build
  order (weapons by name, then bodies by name), `Ids::next_id` / `Ids::arts`. The other kits' ids do not move.
- Adding a row for the kit: put it in `art-barro.json` directly, or in the three files and run `python3 tools/port/art-split.py barro`
  (moves the rows whose names match the kit's patterns, as text), then `repin-data`. A second kit with a pack makes `ART_KIT` /
  `ART_FILE` / `ART_BODY` a table (a `ponytail` note in `lib.rs`).

## 6. `tables.json`: 29 load-time tables (`Tables = BTreeMap<String, Value>`, typed when a system ports them)

| Key | Content | Read by |
|---|---|---|
| `vpad_actions` | the vpad action names (`mod quick flash sig guard breaker kikon ...`) in bit order | `vpad.rs`, `fighter/mod.rs` |
| `commands` | `[[name, vpad action, flag]]` the command table | `fighter/mod.rs` |
| `fz_sets fz_*` (`fz_burst fz_cancel fz_hoho fz_kikon fz_ns_cont fz_ns_turn fz_as_now fz_skill`) | the CPU's fuzzy sets and rule tables | `cpu/` (`knobs.fz_sets` -> `strategy.rs`) |
| `strat_library strat_styles strat_units strat_units_expanded strat_data strat_rule_bases strat_lookup strat_payoff strat_bias_keys` | the CPU strategy library (DUEL_AI_STRATEGY): rules, styles per matchup, payoffs | `cpu/strategy.rs` |
| `stamp_kinds` | name -> id of the HUD stamps | look `hud/` |
| `lhud_fighters`, `lhud_moves` | the HUD's fighter cards and move names | `hud/` |
| `grip_clips` | clips drawn two-handed | `draw/fighter.rs` |
| `mirror_rim`, `mirror_tint` | the mirror match's P2 rim (3 linear-rgb floats) and tint | `Data::mirror_rim`, `draw/fighter.rs` |
| `plaza_cracks`, `stage_ruins` | the stage's cracks and ruins | `mesh/` `stage_init` (dropped after the build) |
| `mesh_ids` | `[[id, path, verts]]` the frozen image's mesh registry (the draw key's ids) | `Data::mesh_ids`, `mesh/` (dropped after the build) ; ids above the key's are this build's own: 875 `*PAINT-FLAKE*` (54 verts, the paint flake of STYLE_OIL §5) |

(Counts: manifest says 29 keys; the list above groups the `fz_*` and `strat_*` families. `jq 'keys' tables.json` is the exact list.)

## 7. `tuning.json`: `{"*SYMBOL*": value}` (1200 keys, `skipped_tuning` 3)

Every Lisp DEFPARAMETER, keyed by its symbol name with the stars (`*HOHO-RESUME-FRAMES*`). Values are positional JSON of the Lisp
value: scalar, list, plist (`["easy",24,"normal",14,"hard",8]`), object (`*SCANCODES*`), or `{"kind":"skipped","why":...}` (3: a
value no JSON holds, such as `*HS-K1-SCALED*`, a table of moves).

**How a key becomes a typed knob.** `duel-sim/src/knobs.rs` is one macro list `field: type, // source file`; the field
`hoho_resume_frames: i64` reads `*HOHO-RESUME-FRAMES*` (`snake_case` -> `*KEBAB-UPPER*`, `key()`). `Knobs::from(&Data)` fails with an
error naming the key if it is missing or the token's type is wrong (`tuning::knob`: float token = f32, `{"f64"}` = f64, integer
token = i64, `true` / `null` = bool, **no int-to-float coercion**). List / plist knobs use the `Names`, `Plist<...>`, `KwNums`
wrapper types in the same file. A key without a field is simply unused data (many of the 1200 are look knobs read through
`duel-look`'s own list or never ported, `retired: Names` in knobs.rs is a different thing: the retired roster names). A "RETIRED
list" of knobs does not exist in the code (not confirmed); retired *parity rows* are in `docs/bevy/PARITY_RETIRED.md`.

**`*SETTINGS*`** (the SETTINGS menu; the page saves each row's index by place, so a row is only ever appended, and
`duel-sim` `state::SETTINGS_N` must equal the row count): `[[key, LABEL, [option labels], default index, [values] | null, help]]`,
12 rows. The 12th, `flakes` (PAINT FLAKES, ON / OFF, default ON), is read by `duel-look` `draw::flakes_on` (STYLE_OIL §5);
`*SETTINGS-HIDDEN*` lists the rows not shown.

**To add a knob:** add the key to `tuning.json` (right token type), a field to `knobs!`, `repin-data`, and record old -> new,
date, who decided in the feature's design doc and DEVLOG (the JSON has no docstrings).

## 8. `debug_ranges.json`: `[[lo, hi, handler | null]]` (91)

Integer ranges of `Module._debug_cmd(n)`; handler = the Lisp name (`KEN-DEBUG`) or `null` (an inline handler). The Rust table is
`duel-sim/src/debug/ranges.rs` (`RANGES`, `LOOK_RANGES`); the test `registry_matches_the_frozen_ranges` compares the two. A new range:
claim it in `docs/duel/DUEL_GAMEPLAY.md` "Debug commands", add the row here and the handler there.

## 9. `glyphs.json` and `hud-font/`

`glyphs.json`: `[[code point, advance, [contour [x0,y0,x1,y1,...] ...]]]` (248): the brush / caption stroke font, read by
`duel-look` `canvas::Glyphs::new` (via `scene.rs`). `hud-font/`: `atlas.r8` (an R8 SDF atlas, one byte a texel) and `metrics.bin`
(glyph table, width x height), baked offline by the Lisp-era `sdf-bake.py`; `duel_data::hud_atlas()` (compressed) / `HUD_METRICS` embed them,
`hud/paint.rs` and `render/hud.rs` read them; the five `FONT-LICENSE-*.txt` are the OFL licences of the fonts (kept beside).
Both are **outside the float checksum** (binary, and `glyphs.json` is hashed like any file).

## 10. `fx.json`, `cines.json`

See `docs/style/FX_JSON.md` (effects and cinematics as data, one player `duel-look/src/fxjson.rs`; types in `rs/duel-data/src/fx.rs`).

## 11. `manifest.json`

`{"counts": {file: n}, "float_checksum": "d326126f5dd3c376", "skipped_tuning": 3}` (`Manifest`). Counts per file: `kits.json` counts
forms (15), `rig.json` joints (21), `fx.json` its `fx` entries, `art-barro.json` its rows in all three tables (340; section 5b), the rest top-level
entries. `check-data` compares the counts and the
checksum; `repin-data` rewrites it.

## 12. The float checksum (`checksum.rs`)

One FNV-1a 64 state over the files in `FILES` order (alphabetical: art-barro, bodies, clips, cines, debug_ranges, fx, glyphs, kits, moves,
poses, rig, tables, tuning, weapons). In each file every float token in document order is hashed as ECL's `integer-decode-float`
(13 bytes: sign, exponent i32, mantissa u64). A float = a token with `.`, `e` or `E` (parsed as f32), or `{"f64":"..."}` (f64).
Integer tokens and string contents do not count; so an edit that only touches integers or strings still moves nothing, but a
`1` -> `1.0` does. It proves the loader reads the exact bits the writer wrote.

## 13. Editing data

1. Edit `rs/duel-data/data/*.json` by hand (keep float tokens as floats; add a Rust field first for a new key).
2. `duel-tools repin-data` (rewrites `manifest.json`), then `duel-tools check-data` (`check-data PASS`; with a dir argument it checks
   that dir, else the embedded copy).
3. Update `rs/duel-data/tests/data.rs`: `float_checksum_matches_manifest` pins the checksum string (and a history in the comment);
   `loads_every_file` pins `moves.len()` and `skipped_tuning`. `cargo test -p duel-data`.
4. A change that moves a parity row is retired with a line in `docs/bevy/PARITY_RETIRED.md`; a design decision goes into the feature's
   doc and the DEVLOG in the same pass (AGENTS.md).
5. **Without a compile** (BEVY_PORT §7.3): a `web-dev` dist links `data/` to `rs/duel-data/data`; edit, reload with `?data=dev`
   (`tools/port/data-sync.sh DIST` makes it a copy); natively `DUEL_DATA_DIR=<dir> duel-tools cvc|replay|draw`. Both print
   `data: dev ..., checksum X (manifest Y)`; the checksums differ until `repin-data`.
   **On the playtest Artifact** (BEVY_PORT §7.3, presence rule): `tools/port/artifact-data.sh DIST` copies the 15 JSON files into
   `DIST/data/`; publish them as the Artifact's `data/` folder beside index.html. To tune, upload the edited file(s) (a whole file; keep
   `manifest.json` and every other file there) and reload: no query needed, no wasm rebuild. Delete `data/` to play the embedded copy.
6. The shipped page, the tools by default and the gates use the **embedded** copy (`include_bytes!`, `data.rs` `EMBEDDED`): an edited
   JSON reaches them only after a rebuild (`tools/port/build-web.sh duel-app dist/rs-release release`).
7. Kit hooks are Rust: a new `hooks` / `on_frame` / `tick` symbol needs its function in the kit's module and an entry in its `REG`
   (`move_hooks`, `looks`) before the data can name it.
