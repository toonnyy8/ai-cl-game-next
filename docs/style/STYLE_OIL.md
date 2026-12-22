# STYLE_OIL: an oil-painting look for the characters and the effects (2026-12-20)

Status: **cancelled 2026-12-20** (the user: 「算了，調回去吧」, DEVLOG §942). No code was kept; this file and docs/research/oil-houtu/notes.md stay as the record of the three prototypes and the research.

## 1. The request and the decisions

The user (2026-12-20): 「https://x.com/simonxxoo/status/2134247581077426198/video/1 我希望角色渲染跟特效能做出這種油畫風格」.
The reference (Simon Lee, "Painted Island"): 3D scenes re-drawn as Gaussian-splat point clouds whose splats are elongated paint strokes
laid along the form and the flow (Van Gogh's Starry Night, Wheat Field, Seascape), thick impasto ridges, saturated colour; on a scene
change part of the splats stretch into long strokes so the paint seems to re-form. Frames: the scratchpad `oilref/` (not committed:
third-party video).

The user's answers (AskUserQuestion, 2026-12-20):

| Question | Answer | Consequence |
|---|---|---|
| Oil vs today's ink wash? | 「設定裡可切換，預設油畫（建議）」 | A STYLE setting (OIL / INK), OIL by default. Both share the frame; the ink wash stays whole (STYLE_INKWASH) behind INK, the phone's fallback. Rejected: replace the ink wash; oil only for characters and effects over an ink stage. |
| Colour? | 「角色照原作上色，油畫筆觸（建議）」 | The characters keep their canon palette (they are already coloured: bodies.json), painted in strokes; the stage's night palette leans to the reference's deep blue. Rejected: the full Van Gogh grade; low saturation. |
| Technique? | 「1 + 隨著角色表面的移動速度越快會呈現越明顯的的筆觸粒子（在設定可開關）」 | (1) a full-screen oil filter (strokes along the image's structure) and the effects drawn as elongated paint strokes; plus (2) stroke particles on the characters' surfaces whose visibility grows with the surface's speed, behind a STROKES setting (ON / OFF). Rejected as the main road: splatting every surface (the heaviest); the filter alone. |

### 1.1 The correction (2026-12-20)

The user, on the first prototype (a full-screen post filter, `RP_COMP_OIL`): 「你該做的是改變著色器的風格並增加粒子特效來模仿厚重的油畫，不是加一個後著色器直接改畫面ㄟ」.
The post filter is removed. The oil look is made where the things are drawn: the surface shader paints each part in strokes that ride
it, and paint-stroke particles give the thick paint. §3.1 below is superseded by §3.4.

## 2. Rules

- **Presentation only** but for the two settings rows (`tuning.json` `*SETTINGS*`, `duel-sim` `state::SETTINGS_N`): the CPU-match check
  (`cvc --check`, 88 / 193 / 224) proves the shared state change moves nothing.
- **No art files**: the brush, bristle and canvas textures are computed in WGSL / `duel-look`.
- **0 heap allocations per frame**; the phone's frame budget: the filter may run at half resolution there.
- **The main session writes this code itself** (AGENTS.md, DEVLOG §930).
- **Prototype first** (DEVLOG §921): a web-dev build on the playtest Artifact for the user's word before the full gates.

## 3. Design

**3.1 The oil filter** (`RP_COMP_OIL`, `oil.frag.wgsl`, a sibling of `fs_comp` taking the same scene / bloom textures): per pixel
- the structure tensor from the scene's luma (Sobel) gives the stroke direction (along the edges, across the gradient) and its
  anisotropy;
- an anisotropic Kuwahara-style smoothing along that direction (sectors on a rotated ellipse, the lowest-variance mean) turns the cel
  shading into flat paint patches;
- a stroke field: noise stretched along the direction (bristle streaks), read as a height; its gradient lit from the upper left gives
  the impasto ridges and their shadow;
- a canvas weave under it, and a small saturation lift.
Bloom, vignette, desaturation, the split and the impact frame's two-tone (`RP_COMP_FX`) stay as they are.

**3.2 Speed strokes** (STROKES ON): `duel-look` keeps each fighter's joint positions a frame back; a bone moving faster than a floor
emits paint-stroke particles on its surface (a fixed pool), oriented along its velocity, coloured from the body part, more and longer
as the speed grows, fading in ~0.2 s. Drawn as fx quads with the oil stroke flag.

**3.3 The effects as strokes**: an oil flag in `fs_fx_toon` (beside the ink flag +256): ribbons and blots become bristle strokes with
an impasto ridge and a loaded head; the families map as the ink wash's did (STYLE_INKWASH §3).

**3.4 As built (the prototype after the correction)**
- `fs_toon` (toon.frag.wgsl), when Draw.toon.w = 1 (`duel-look` `fill_oil`: every stage and character toon draw with STYLE OIL; the
  lane is spare in modes 1 and 2): triplanar strokes in the part's own space (`ToonV.lpos` / `lnrm`: a character's mesh space scaled
  to metres, so the strokes move with the part; the stage's world space). Three crossed layers of brick-bonded strokes (rows that curve
  with a smooth flow, each stroke turned a little), the uppermost covering stroke gives the tone; a ridge across, bristle grooves, a
  loaded head and a narrowing tail; the light / shadow band breaks along the strokes; each stroke lighter or darker, warmer or cooler;
  the relief lit from the upper left by the screen slope of the paint height; dark paint gets a cool sheen on its ridges; far strokes
  fade to their mean (`fwidth`) so they do not shimmer. Strokes 0.04 × 0.15 m on characters, 0.11 × 0.7 m on the stage.
- `draw::oilfx` (per fighter, in `Model.oil`): 5 strokes held on each bone a little outside its surface, in the joint's palette colour
  (linearised: the fx batch blends in linear light); with SPEED STROKES on they stretch back along the bone's motion past 1.5 m/s and
  the bone sheds strokes past 4 m/s that stay where laid and fade in 0.3 s (96 per fighter). Drawn as the fx alpha batch's paint
  strokes (`fs_fx_alpha` `paint`, alpha + 4): a hard, bristle-broken edge, a rounded head, a dry tail, a ridge and its catch light.
  The randomness is a hash of the bone, the stroke and the clock (never the cosmetic stream).
- The draw key keeps the INK look (to do at the finalize step: `duel-tools draw` sets STYLE INK).

## 4. Order

1. The STYLE setting and the oil filter (3.1): the prototype on the playtest Artifact, stills for the user.
2. Speed strokes (3.2) and the STROKES setting.
3. The effects (3.3), family by family.

## 5. PAINT FLAKES (reopened 2026-12-20, particles only)

The user (2026-12-20): 「重開原型，只加粒子」, with 「你的片狀粒子應該要跟身體揮動時的體表顏色一樣」 and 「讓下一個動作變化越劇烈，就主動向尖端與行動的
反方向飛散出越多顏料片」. The look stays the ink wash; only the flakes are added, behind a setting.

- **Setting**: PAINT FLAKES (ON / OFF, ON by default): `tuning.json` `*SETTINGS*` row `flakes`, `state::SETTINGS_N` 11 → 12, pwa.js's
  storage name `soulduel.flakes`.
- **The colour is the body's own**: `mesh::BodyIds::samples` holds 24 points per joint on its solid surface (triangle centroids of the
  part and its untagged solid extras, in the joint's frame: position, normal, sRGB colour). A flake is the mesh `*PAINT-FLAKE*` (id 875,
  `tables.json` `mesh_ids`: a flat flat-brush mark, square start, broken dry end, every normal +Y, white, both windings) drawn with
  `draw_mesh` through the body's toon pipeline: its Y axis is the sample's world normal, its tint the sample's colour (× the body's
  own tint), its toon lanes the body's (feet height): so it is shaded as the surface point it left.
- **When and where** (`draw::flakes`, per fighter in `Model.flakes`): each part's tip (its sample farthest from the joint) is tracked;
  its acceleration (the change of its motion: the snap out of a coil, a dead stop) above 30 m/s² sets the rate (0.35 flakes a second
  per m/s² above it). Flakes leave from the part's far half, flung toward the tip and against the motion (0.7 tip + 0.9 back + 0.25
  normal), 0.8 + 0.025 a m/s (≤ 4.5), drag 6 /s, gravity 3 m/s², 0.3–0.45 s, shrinking over the last 40 %; length 4.5–15 cm growing
  with the acceleration, width 2.4–4 cm. 128 per fighter; the randomness is a hash (never the cosmetic stream).
- **Long axis along the flight** (the user, 2026-12-20: 「請讓粒子的長軸與飛行的切線方向平行」): each frame a flake's long axis is its
  velocity's direction (bent by drag and gravity), its face the surface normal made perpendicular to it (the nearest to the surface's,
  so the shading stays the point's).
- **Flight across the motion, an afterimage** (the user, 2026-12-20: 「飛行方向應該要與身體的移動方向垂直，呈現如拖動遺留的殘影才對」):
  a flake now leaves at 0.3 + 0.006 a m/s (≤ 1.4) in the direction of (0.8 tip + 0.5 normal) made perpendicular to the part's motion,
  so the flakes stay where the part passed and drift out across its path; life 0.35–0.55 s, gravity 1 m/s² (the earlier "against the
  motion" fling is gone).
- **Faster lingers longer, and the weapon too** (the user, 2026-12-20: 「速度越快遺留實際越久，然後武器也要遺留殘影」): a flake's life is
  min(1.4, 0.3 + 0.035 v) s (v the part tip's speed when it leaves, ×0.8–1.2). The weapon in the hand is a part of its own (the parts
  are the 21 joints and the weapon, posed at `joints[weapon-r] × weapon_m` as `draw_body` draws it); its samples are its solid
  sections' (`Ids::weapon_samples`, 24 per weapon); its tip is the blade's point. 192 flakes per fighter.
- **Drift away against the swing, no gravity** (the user, 2026-12-20: 「不要讓他受重力影響飄落，讓其朝著的身體揮動軌跡的反方向飄走消失」):
  a flake leaves along the reverse of its part's motion (with a little spread across the path, toward the tip and off the surface),
  no gravity, drag 2.5 /s; its long axis follows that flight, so the flakes line up along the swing's path and drift back off it.
- **A continuous trail** (the user, 2026-12-20: 「增加產出的密度使其變成連續軌跡」): besides the acceleration burst, a part's tip faster
  than 2.5 m/s lays one flake every 4 cm it travels, and the flakes of one frame are spread along the path the point took from the
  last frame (no gaps between frames). 384 flakes per fighter (each a draw record: the phone's cost to watch).
- **A dense weapon trail** (the user, 2026-12-20: 「武器的軌跡怎麼這麼稀疏？」): the samples were spread evenly over triangles, and a
  blade is a few long ones beside a many-triangle hilt and guard, so most flakes left from the hilt. Weapons now get 96 samples, the
  far-half pick retries 8 times, and the weapon lays one flake every 1.5 cm (a blade sweeps an area, not a line). 512 per fighter.
- **Samples by area** (the user, 2026-12-20: 「不能以面積為單位取樣嗎？面積越大取樣數量越高」): `surface_samples` now spreads points by
  area: one per 15 cm² of a part's (or weapon's) surface, 8 to 192 per part, stratified along the cumulative triangle area, each at its
  own place inside its triangle (a low-discrepancy pair), with the triangle's mean normal. The weapon's special 96-sample count is gone
  (a blade gets the samples its area earns); its 1.5 cm spacing and the 8 far-half retries stay.
- **Not when hit, and only the outermost surface** (the user, 2026-12-20: 「受攻擊不要飄散顏料塊」「只有最外層的表面會飄散顏料塊」): a
  fighter in GUARD-HIT, STUN, AIR, DOWN or WAKEUP sheds nothing (the tips' speeds start over after). At start each body is posed at
  rest and a ray goes 15 cm out along every sample's normal; a sample whose ray meets another solid triangle of the body is covered (a
  robe over the shihakusho, a sleeve over the arm) and is dropped (`mesh::outer_only`, an 8 cm grid; weapons are not filtered).

- **A hit or a clash fades them** (the user, 2026-12-20: 「如果打中對手或是發生相消就加速顏料塊消失的速度」): every hit, guard and
  clash starts a hitstop (`combat.rs`), so a rise of `m.time.hitstop` (`Flakes::stop`, each frame before the draw) cuts every live flake
  with more than 0.12 s left to its last 0.12 s, shrinking on from the size it has (each flake keeps its own shrink window, `tail`:
  0.4 × life at birth, 0.12 / its size at a cut). Both fighters' flakes and Hisagi's chain flakes. Host test
  `draw::flakes::tests::a_hitstop_rise_cuts_live_flakes_to_the_fade`.
- **A cinematic's victim sheds nothing** (the user's 「受攻擊不要飄散顏料塊」, found on KOSA's stills): `m.cine.v` is treated as hit.
- **Hisagi's Bankai chains shed too** (the user, 2026-12-20: 「檜佐木卍解降下的鎖鏈你忘記加顏料塊了」): the chains are fx kites, not
  meshes, so they get their own pool, `draw::flakes::ChainFlakes` in his `HsLook` (per side; the chain arrays stay out of `Model`: the
  page's startup heap is capped at 128 MB, and eight models carrying them went 125.2 → 128.8 MB). Every chain primitive feeds it its
  points each frame (`ChainFlakes::chain(slot, points, colour, fx clock)`): the eight hanging chains (`bankai::cubic_chain`, slots 0–7,
  12 points each along the drawn curve), the strike chains (`bk_strike`, slots 8–15: the curtain's thrown chains, 鎖雨's and KOSA's
  chains from the sky, half the points on each piece when bent) and his cinematics' chain calls (`cine/hisagi.rs` `Hs::chain` /
  `chain2`, slots from 16 by call order, which is the same every frame of a look; one point every 0.3 m of a piece, so KOSA's helix's
  short pieces get one or two). A point faster than 2.5 m/s lays one flake per 12 cm it travels, at most one a frame, drifting
  against its motion with a little spread along the chain's own line; 6 cm × 2.2–3.4 cm; life min(0.7, 0.2 + 0.02 v) s; the chain's
  near-black [0.06, 0.06, 0.08] through the toon pipeline. The speed is the point's move over the fx clock's step (a chain not drawn
  last frame starts over; a frozen clock changes nothing). `hisagi_draw` sets the frame's setting, applies the hit fade and draws the
  pool; 256 slots.
- **The pools are on the heap, and bounded**: `Flakes::pool` and `ChainFlakes`' arrays are boxed slices made once. Built inline (1024
  flakes, ~80–130 KB each) they overflowed the wasm stack: the release page died at start with `RuntimeError: memory access out of
  bounds` (the user, 2026-12-20; the web-dev build did not show it: check a new big per-model state on the release page). `Scene`
  makes 8 spare pools at start for slots not seen yet, and a respawn takes its slot's old pool, cleared (`Flakes::reset`): no
  allocation per frame or per spawn (`duel-app/tests/alloc.rs` 13/13). Each flake is a draw record and the renderer draws at most
  4096 a frame (`R_MAX_DRAWS`, the rest cut): a fighter's pool is 512 and a chain pool 1024 (two fighters and a Hisagi mirror's two
  chain pools: at most 3072), and the frame queue's reserve `DQ_RESERVE` is 1024 → 3072 so it never grows.
- **The hanging chains: denser, faster, the tip last** (the user, 2026-12-20: 「我希望卍解從鐵球腳下的鎖鏈能有更密集的顏料塊，且消失速度更快
  （尖端最慢，離尖端越遠的鎖鏈產生的顏料塊消失越快）」): a chain sheds by a `Shed` (`draw::flakes`): the hanging chains under the orb
  (`HANG`) take 20 points along the curve (orb end first, the free tip last), lay one flake every 5 cm a point travels (up to 2 a point
  a frame, spread along its path), and a flake lives min(0.5, 0.15 + 0.015 v) s × (0.15 + 0.85 u²), u its point's place from the orb
  (0) to the tip (1), × 0.8–1.2: the tip's linger, the ones near the orb go in a few frames. The strike chains and the cinematics'
  (`SHED`) keep 12 cm, one a frame, min(0.7, 0.2 + 0.02 v) s.
- **No separate lines** (the user, 2026-12-20: 「你不要這樣讓顏料塊變成一條線一條線這樣分開來，不好看」): flakes left from a few fixed
  points, so each point's path drew its own line. Now a chain's flakes are owed as before (its points' travel over the spacing, the
  same cap) but each leaves from a random place along the chain and a random place along the way that place moved since the last
  frame (a slow stretch sheds nothing), so they fill the area it swept. A body flake leaves from a random place within 3.5 cm of its
  sample in the surface's plane (the weapon's 1.4 cm: a blade is thin), at a random point of this frame's path. And every flake keeps
  its own tilt off the flight, ±20° round its face (`Flake::tw`), so a crowd of them no longer reads as combed parallel strips.
- **The hanging chains drag a wedge** (the user, 2026-12-20: 「垂下的鎖鏈請設定更密集的顏料塊，並讓消失的速度差異變更大，使鎖鏈的揮舞能拖曳出
  一個三角區塊」): `HANG` is now one flake every 3 cm, up to 4 a point a frame, 1.3× the size, drifting at 0.15× (they stay where they
  were laid, so the swept area keeps its outline), and its life is by place alone: 0.8 s × (0.03 + 0.97 u) × 0.9–1.1 (u 0 under the
  orb .. 1 the tip; no speed term, so the wedge's edge is straight: from the orb, where the flakes last two frames, to the tip's 0.8 s).
  A new flake takes the first dead slot of the next 32 in its pool (`Flakes::slot`) before overwriting the oldest, so a burst of
  short-lived flakes does not wipe out the tip's long trail. Seen from behind him a lash's wedge is edge-on (a band dense at the tip);
  a swing across the view opens it.
- **Only a swinging chain's lower half; the oldest go first** (the user, 2026-12-20: 「我希望上半部不要飄出顏料塊，然後消失是先現出的顏料先消失，
  遠離尖端的消失速度再次加快」): a colour-coded build showed the cloud over the upper half was the eight hanging chains following him
  as he lunges. A hanging chain now sheds only while it lashes (`HsLook::lashing`, set by `curtain_draw` for a chain with a lash this
  frame), and only from its middle to its tip (`Shed::from` 0.5). Its flakes' life has no randomness and falls as a square:
  0.8 s × (0.02 + 0.98 v²), v 0 at the middle .. 1 at the tip, with a shrink of at most 0.12 s, so the trail wears away in the order
  it was laid, from the swing's start, faster the farther from the tip. Shots: J's lunges shed nothing from the chains; SP 輪 (WA)
  drags fans off the swinging chains' lower halves.
- **聚 sheds again, 散 ×3** (the user, 2026-12-20: 「怎麼聚的時候沒有顏料塊了？然後請將散的顏料塊數量乘3」): in 聚 the chains are bound into
  the bundle (`car[7]` > 0) and the lash is the bundle's (slot 8), so no chain had its own lash bit; a bound chain now counts the
  bundle's lash as its own. In 散 (`car[7]` < 0.5) the hanging chains shed by `HANG_SPREAD`: one flake every 1 cm, up to 12 a point a
  frame (`HANG`'s 3 cm and 4, three times the flakes). The chain pool 1024 → 2048; the frame queue's reserve `DQ_RESERVE` 3072 → 6144;
  the renderer's `R_MAX_DRAWS` 4096 → 8192 (its draws buffer 512 KB → 1 MB): two fighters' pools and a Hisagi mirror's two chain pools
  are 5120 flake records at worst. Shots: TABA / UCHI drag the bundle's trail; 輪's fans much denser (2557 draws at the busiest shot).
  Each flake is a draw: the phone's cost to watch.
- **Twice as fast, half the range again** (the user, 2026-12-20: 「鏈上的粒子消失速度加倍，且範圍再次砍半」): every chain flake's life is
  halved: a hanging chain's 0.4 s × (0.02 + 0.98 v²) (0.8 s before), the strike and cinematic chains' min(0.35, 0.1 + 0.01 v) s
  × 0.8–1.2; a hanging chain sheds only from 3/4 of the way down to its tip (`HANG.from` 0.5 → 0.75, v now 0 there .. 1 at the tip).
- **The bodies' flakes halved too** (the user, 2026-12-20: 「所有角色身上（含武器）的顏料塊消失時間也一同減半」): a body or weapon flake's
  life is min(0.7, 0.15 + 0.0175 v) s × 0.8–1.2 (min(1.4, 0.3 + 0.035 v) before), every fighter.
- **The motion trails halved again** (the user, 2026-12-22: 「我希望減少動作軌跡產生的顏料片的殘留時間」): a body or weapon
  flake's life is min(0.35, 0.075 + 0.00875 v) s × 0.8–1.2 (min(0.7, 0.15 + 0.0175 v) before), so a faster swing still lingers longer.
  The cap is now the strike chains' 0.35 s; the chains (halved for themselves above), the charge's gush, the auras and the flying waves
  keep theirs. As many flakes are laid as before; fewer are alive at once.
- **At most 0.2 s** (the user, 2026-12-22: 「幫我調整到上限是 0.2s」, then 「沒問題」): a body or weapon flake's life is
  min(0.2, (0.075 + 0.00875 v) × 0.8–1.2) s: the cap holds for every flake, the random spread included, so a fast swing's trail wears
  away in the order it was laid. The chains keep theirs (up to 0.42 s).
- **Half the chain flakes, each bigger** (the user, 2026-12-20: 「通過放大鎖鏈的顏料片來讓顏料片的需求減半」): every chain sheds half as
  many flakes, each √2 the size (the same area covered): `SHED` 12 → 24 cm, size 1 → 1.41; `HANG` 3 → 6 cm, 4 → 2 a point a frame,
  size 1.3 → 1.84; `HANG_SPREAD` 1 → 2 cm, 12 → 6. The chain pool 2048 → 1024 (3072 flake records at worst; `DQ_RESERVE` 6144 and
  `R_MAX_DRAWS` 8192 kept as headroom). Startup heap 118.6 → 115.5 MB.
- **Halved again, bodies and chains** (the user, 2026-12-21: 「請把角色跟鏈放出的顏料片再減半」): the same way, half the flakes and each
  √2 the size. Bodies: `SPACING` 4 → 8 cm, `SPACING_WEAPON` 1.5 → 3 cm, `RATE` 0.35 → 0.175, length and width ×1.41, the pool 512 →
  256. Chains: `SHED` 24 → 48 cm, size 1.41 → 2; `HANG` 6 → 12 cm, 2 → 1 a point a frame, size 1.84 → 2.6; `HANG_SPREAD` 2 → 4 cm,
  6 → 3; the chain pool 1024 → 512. 1536 flake records at worst. Startup heap 115.4 MB.
- **One draw call per run of flakes** (the user, 2026-12-21: 「我用手機玩檜佐木的卍解，在散發動多鏈攻擊時會有微妙的卡頓與破音感」): the
  renderer issued one draw call per record, so hundreds of flakes were hundreds of calls through wasm-bindgen on the main thread; the
  page's sound is a main-thread ScriptProcessorNode of 2048 frames (43 ms at 48 kHz), so a long frame starves it too (the crackle). Now
  `duel-app/src/render/frame.rs` `draw_queue` draws a run of consecutive records with the same mesh and pipeline as one instanced draw
  (`draws[instance_index]`, instances in order: the same pixels). Proof: `stills.py --base` (cvc-kh, cvc-hk, cine-hisagi, sheet-hisagi,
  cvc-ii) 55 of 55 stills bytes identical; the perf line's `draws` still counts records. The flake code's three clippy warnings fixed
  (`needless_range_loop`, `chunks_exact` → `as_chunks`).

### 5.1 Finalized (2026-12-21)

The user (2026-12-21), asked whether the prototype (§5–§6.2, playtest Artifact 1797795149-2501) ships as it is: 「可以」. Finalized
and committed with: the draw key's scenes run with PAINT FLAKES OFF (`duel-tools draw` sets it after `settings::init`: the frozen key
has no flakes), the settings line's 12th value retired in `saved_settings_roundtrip` and page-log-check row 5 (`docs/bevy/PARITY_RETIRED.md`),
`docs/bevy/DATA_FORMAT.md` (`*SETTINGS*`, mesh 875), the manual's SETTINGS table (PAINT FLAKES). Gates: host tests 647 passed, 0
failed (release); clippy host / wasm / features 0 / 0 / 0; draw key 2 OK + 137 RETIRED, `allocs 0` in all 139; `cvc --check`
88 / 193 / 224 lines equal; replay 83 OK; page-smoke 18/18; page-log-check 18/18; check-data PASS (DEVLOG §948).

### 5.2 The full trail only for the SP (2026-12-22, final: the user, 「非常好！」)

The user: 「我在想，如果把顏料殘影只留給 SP 是否能增加張力？」. The counter-proposal kept a little on the J string, because since §7 removed
the ink smear the flakes are a swing's only trail; the user, to "prototype the three tiers?": 「麻煩你了」. `draw::flakes::trail_of`:

| Tier | When | Sheds |
|---|---|---|
| Off | standing, walking, the Step, the Hoho, being hit | nothing |
| Light | a move of class NA (the J string) | the weapon alone, half its flakes, at most 0.1 s; Hisagi's lashing chains the same |
| Full | class NS / AS / SA, a move of no class (the Kikon, a wave's strike), every cinematic | body and weapon as §5, at most 0.2 s; the chains as before |

- The SA (a J inside an SP's gap) is Full, or the trail would break off in the middle of an SP route.
- Not touched: the Getsuga charge's gush (an SP), the auras, the flying waves, the slash marks on the victim.
- Yamamoto gets no exception: the flame on his blade carries his J string. Test `only_the_j_string_sheds_lightly`.
- Gates: host tests 654 / 0, clippy 0 / 0 / 0, check-data PASS, cvc 88 / 193 / 224, draw 2 OK + 137 RETIRED (allocs 0), replay 83 OK,
  page-smoke 18/18, page-log-check 18/18. Playtest Artifact 1797931492-18bb.

## 6. PAINT FLAMES (2026-12-21)

The user (2026-12-21): 「很好，你能把焰氣特效也都改成用這種顏料片呈現嗎？讓每種特效由 1~3 種顏料組成。」 Asked (AskUserQuestion): the scope,
「火焰＋氣場全部」 (every fighter's flames and auras: Ichigo's black flame on the slab, his Getsuga flame sheets and KESSA's neck flames,
Yamamoto's fire (blade, fist, 爆炎, the Bankai's garb, 西's flame and ring, the cinematics' fire), the reiatsu auras (Kenpachi's yellow,
the bursts' white / blue / orange, the evolution aura), GOKUI GAESHI's wisps, the soul flame); the make, 「完全換成顏料片」 (the
ribbon is not drawn; its strip becomes flakes; the rejected option kept a thin ribbon core).

- **One primitive** (`rs/duel-look/src/fx/paint.rs`): `flame_ribbon` stands in for TOON-RIBBON at every flame / aura site (`tongue`,
  Yamamoto's `rib` (so `ya_tongue` / `ya_seg`), `brush_aura_x` (every aura, the garb), the garb's wings, 西's flame and ring, the
  soul flame, GOKUI GAESHI's wisps); `paint_crescent` takes the black flame's crescents. A strip's flakes come from its seed and
  the fx clock alone: each flows from the base to the tip (1 m/s, at most 3 strip lengths a second) along the ribbon's own centre
  line (its sway, bend and width wobble), its size growing over the first tenth and shrinking to a third at the tip, spread across
  the strip and in depth (not one file down a thin tongue), its face toward the eye turned ±0.8 rad so the toon light splits the
  flakes into two tones. 4 .. 40 a strip (about twice its area), flakes 5 .. 20 cm (2 × the strip's width). No pool, no state,
  nothing allocated; one instanced draw a run (§5's batching).
- **1–3 paints an effect** (`paints_of`, by the ribbon's palette with the ink / flame / glass flags stripped; fx-toon-pal.wgsl's core,
  body and shade): the base paint first, the tip paint last, the borders jittered. FIRE 3 (yellow, orange, red), EMBER 2, FLAME 3
  (Yamamoto's Bankai orange), REIATSU 3 (paper, yellow, gold), BLOOD 3 (crimson, dark red, black), HIT 2, BLUE 3, INK / BLACK SMOKE 2,
  the rest 2–3; Ichigo's black flame `BLACK_FLAME` 3 (ink black, charcoal, crimson). Fire and energy glow (the toon shader's emissive
  0.25–0.45), ink does not.
- Layers that only coloured a ribbon go: Yamamoto's ember backing and white core (`ya_tongue`, `ya_seg`), an aura's white core
  lines; the paints carry those colours.
- **PAINT FLAKES off** (the settings) draws every ribbon as before (`FxState::paint_mesh` 0; set each frame from `flakes_on`).
- Shots: 爆炎 (87030 + 87600), KESSA (86103), the 東 Kikon (87451), Kenpachi's aura in each. Tests: duel-look + duel-app 183 passed
  (`overlays_draw` wants the same draw count frame to frame: every flake is drawn, however small); clippy host and wasm 0; the
  busiest shot 1123 draw records.

### 6.1 Tighter tongues (2026-12-21)

The user: 「我希望火舌能夠凝聚的更加緊實」. A strip's flakes now bunch toward its centre line (a triangular spread, 0.7 × the strip's half-width
across, 0.25 × in depth, nothing outside it), follow its taper (a flake's size × the strip's width there over its widest, at least 0.45,
after growing over the first tenth), line up with it (±10°), and overlap: 2.4 × the strip's width (5 .. 20 cm), 0.6 as wide, as many as
cover the area about three times over and a flake every half a flake along it (6 .. 48 a strip). Shots: 爆炎's tongues read as solid
flames (the first try, smaller flakes kept inside the strip, broke thin tongues into dotted lines and was dropped).

### 6.2 The Getsuga charge gushes from the blade (2026-12-21)

The user: 「然後一護的月牙天衝蓄力時我希望讓刀身噴湧出顏料片（此時身體停止放出顏料片以強調刀身特效）」. While Ichigo is in a charge move
(`CHARGE_1` / `CHARGE_2`: NS2's charges, the SA charges, AS2 / AS2b), the charging blades (the glow's own: the Shikai's short blade, both
on the second charge; KESSA's slab) gush 220 flakes a second, flung off them on every side at 1.6–3.8 m/s and up 0.6–1.6 m/s, 10–18 cm,
0.3–0.55 s, in the charge's paints (the Shikai's reiatsu: paper, yellow, gold; KESSA's black flame: ink black, charcoal, crimson); his
body sheds nothing meanwhile (the weapon's own trail still does). Bound as a look hook so the generic draw names no kit: `hooks.gush`
(`ICHIGO-GUSH` on both his forms, kits.json; DATA_FORMAT.md) → `kits::GushFn` → `Flakes::draw`'s `gush`. The playtest Artifact serves
its own `data/` folder: `data/kits.json` went with the page.
- **Twice the gush** (the user, 2026-12-21: 「讓噴湧的數量再增加」): `GUSH_RATE` 220 → 440 a second (~190 alive); a fighter's pool 256 → 384
  so the gush does not overwrite itself (1792 flake records at worst). Startup heap 115.4 MB.
- **KESSA's charges 450 / 600, the trail in the flame's paints** (the user, 2026-12-21: 「卍解兩段蓄力的顏料片數量改成 450 跟 600，然後月牙填充
  蓄力跟釋放時，刀身軌跡的顏料片顏色也使用跟刀上焰氣一樣的顏色」): `Gush` carries its rate (the Shikai 440; KESSA's first / second charge
  450 / 600 a second, ~255 alive at most, inside the pool of 384). In a charge and in the release (`ic-n2c` / `ic-k-n2c`, NS2's third
  segment: a `Gush` of rate 0, no gush, the body sheds as ever) the weapon's trail flakes take the gush's paints (the Shikai's reiatsu
  paper / yellow / gold, KESSA's ink black / charcoal / crimson) in place of the blade's own colours.
- **The charged follow-ups too** (the user, 2026-12-21: 「也改成焰氣色」): a `CHARGE_KEEP` move (J2, J3, NA3 / NA4, AS1, AS3 …) while the
  charge is carried (`IcState.charged` > 0: the blade still wears the flame) is a `Gush` of rate 0 as well: its trail in the flame's
  paints. `kits::GushFn` takes the `KitState` for it.

### 6.3 Yamamoto's flames deeper, 殘日獄衣 sparser (2026-12-21, prototype)

The user: 「山本的火焰焰氣跟殘日獄衣的火焰根基太亮的，我希望使用更加深沉濃烈的顏色來替代。另外，殘日獄衣的顏料片可以用少一點。」 The base
paint (the first, at a strip's root) was a pale yellow / cream. Both palettes are Yamamoto's alone (his flames, garb, trail and
cinematics; no fx.json effect uses them):
- `PAL_FIRE` (his flames and aura, the trail of §7.1): [1, .894, .514] [1, .353, .118] [.722, .102, .047], glow .45 → deep orange
  [.93, .36, .06], crimson [.72, .1, .035], maroon [.34, .03, .025], glow .3.
- `PAL_FLAME` (殘日獄衣 and 西's rings): [.98, .859, .647] [.945, .514, .286] [.557, .278, .216], glow .45 → [.85, .3, .07]
  [.58, .1, .05] [.28, .04, .035], glow .3.
- 殘日獄衣's flakes halved: `garb_aura` draws with `FxState::paint_density` = `GARB_PAINT_DENSITY` 0.5 (a strip's count × it: 3 .. 24
  in place of 6 .. 48), back to 1 after it.
- Shots (87020 the Shikai, 87446 + 87302 + 87457 西 at garb level 2): no pale yellow left in his flames; the garb deep red-orange and
  visibly sparser. Clippy 0, page-smoke 18/18. Playtest Artifact 1797863585-4749.

### 6.4 A calm aura, a smaller garb, the garb as a robe (2026-12-21, prototype)

The user: 「1. 我希望每個角色燄氣的飄動能更加緩慢，跟人一種不急不徐的氣氛。只有在要加強魄力的時候才會加快流速。2. 殘日獄衣減少平常跟 NS2a 的火焰大小，
然後 NS2b 跟毀魂技不再以束狀，而是增大面積並向後飛散變成類似袍子的造型。」 Asked (AskUserQuestion): the moments of force 「毀魂技與覺醒過場」
「蓄力中」「Burst 與 EVOLUTION」 (not the SP attacks); calm 「現在的 0.4 倍」; the robe also at NS2c and with the second charge carried
(「也維持袍子」); the smaller garb 「縮成 0.7 倍」.
All three only while PAINT FLAKES is on (the draw key runs with it off: 2 OK + 137 RETIRED, nothing new, allocs 0 in all 139).
- **The aura's own clock**: each side has a flow clock (`FxState::flow_clock`) stepped every drawing by RDT × its rate, the rate easing
  (0.25 s) toward `AURA_CALM` 0.4, or 1 in a moment of force (`draw::fighter::aura_force`: any cinematic, a charge held (`Phase::Hold`),
  a burst, EVOLUTION or the awakening regen). The form aura (`draw_aura`: Kenpachi's reiatsu / oni, Ichigo's, Yamamoto's 爆炎 hellfire
  and Bankai heat) and 殘日獄衣 are drawn on it: their flakes' flow, sway and flicker all at 0.4 × when calm. The burst, EVOLUTION,
  Breaker and Kikon auras are moments of force themselves and keep the real clock; so do the blades' own flames (Yamamoto's Shikai
  blade, Ichigo's charges). The crossfade between auras keeps the real clock. Test: `flow_tests`.
- **A smaller garb**: `GARB_SMALL` 0.7 × the sizes at levels 0 and 1 (`*YA-GARB-SIZES*` [0.6, 1.0, 1.4] → [0.42, 0.7, 1.4]); level 2
  unchanged.
- **The robe** (`vfx::garb_robe`): from garb level 1 (NSb ramps it 1 → 2) the tongues fade and the robe comes, whole at level 2 (NSc,
  the second charge carried, GARB 2) and in the 西 Kikon (its garb always the robe, trailing behind his walk). 14 panels round him from
  a hem 0.45 m (front) .. 0.8 m (back) wide, trailing up to 0.5 m behind him, up to his shoulders (0.62 .. 0.8 of his height), the paint
  rising up them; from each hem point a scrap blown back and up (0.3 .. 0.9 m), and off the back's shoulders too; the front panels thin
  (the robe open at the front). Behind him: `yaw_of` in play, the walk's direction in the Kikon.
- Shots: the calm garb smaller; NS2a the tongues at 0.7; NS2b and NS2c the robe trailing behind him; the 西 Kikon's walk in the robe.
  duel-look tests pass, clippy 0, page-smoke 18/18. Playtest Artifact 1797865771-5b6b.

### 6.5 Flames that rise and fade; the garb sized by its level (2026-12-21, prototype)

The user, on 1797865771-5b6b: 「1. 我感覺不出正常的獄衣跟 NS2a 一段強化後有什麼差異 2. 我發現現在的焰氣不過是將原本的焰氣表面改成用顏料片表示，都只是在固定
位置扭動，而不是上升後消散」.
- **Why the garb looked the same**: `garb_aura` took K under 1 as presence only (the flakes 0.65 vs 0.82 the size), its height and
  width only above 1, so §6.4's 0.42 and 0.7 changed nearly nothing. 西's garb as flakes (`ya_garb`, PAINT FLAKES on) now takes K as its
  size all the way down: tongues, wings and rings 0.42 / 0.7 / 1.4 × as tall (the radius 1 + 0.3 (K - 1)), at full presence from
  K 0.3. Shots: the stance's garb to his knees, NS2a's to his waist, NS2b the robe.
- **Flames that rise and fade** (`paint::strip`, `RISE_END` 1.8): a flame ribbon's flakes (every aura, the garb, the robe, the blades'
  flames) no longer stop at the tongue's tip and start again at its root: they run on past it for 0.8 of the tongue's length, on along
  its tip and rising (0.5 and 0.45 × the length per tongue length past), drifting apart sideways (to ± 1.2 × the width) and shrinking
  to nothing; there are 1.8 × as many so the tongue itself keeps its density, flowing at the same speed. Crescents (the slash marks,
  Ichigo's black flame on the slab) still stop at their end. Shots: Kenpachi's reiatsu streams up above his head and thins out.
- Draw records: up to 1.8 × the flame flakes. Clippy 0, page-smoke 18/18; the draw key does not reach these (PAINT FLAKES off).
  Playtest Artifact 1797868849-e6ff.

### 6.6 Lower and slower (2026-12-21, prototype)

The user, on 1797868849-e6ff: 「現在焰氣風格對了，但變得太高而且噴發太快」. `RISE_END` 1.8 → 1.4 (the flakes run on 0.4 of a tongue past
its tip, not 0.8), and they rise 0.35 along the tip and 0.3 up per tongue length past (were 0.5 and 0.45); every flame strip flows at
`FLOW` 0.6 × its speed (calm auras: 0.6 × 0.4 = 0.24 × the old speed; in a moment of force 0.6 ×). 1.4 × the flakes, not 1.8 ×. Shot:
Kenpachi's reiatsu now ends a little above his head. Clippy 0, page-smoke 18/18. Playtest Artifact 1797870003-22b6.

### 6.7 Flakes that only rise (2026-12-21, prototype)

The user, on 1797870003-22b6: 「我怎麼看像是組成劍八燄氣的顏料片實際上會上衝後又往下縮，而不是一直向上流動後消失？」 Two causes:
- **The tongues pumped**: every aura tongue's length was FLOW01 noise (6 new values a second, e.g. 0.8 .. 1.25 × in `brush_aura_x`),
  and the flakes sit at a fraction of the tongue, so a shrinking tongue pulled them all down. As flakes (`paint::tongue01`) each tongue
  keeps a fixed length of its own (HASH01 of the same keys: the tongues still differ): `brush_aura_x` (every brush aura: Kenpachi's
  reiatsu, the garb, EVOLUTION), the oni aura's tongues, the garb's wings, and Yamamoto's flames (爆炎 `blaze.rs` 5 sites, the Bankai
  `bankai.rs` 5, the Shikai `shikai.rs` 5). Their sideways leans still move.
- **The sway ran down**: FX-RIBBON's sway and width waves, sin(ph + 5u), travel toward the root as the phase grows. `paint_ribbon` now
  runs them up the tongue (sin(5u − ph)) with the flakes. The toon ribbons (flakes off) keep the old waves.
- Shots: four moments of Kenpachi's reiatsu 0.15 s apart, the tongues' heights steady and the flakes streaming up. Clippy 0,
  page-smoke 18/18. Playtest Artifact 1797872959-cdce.

### 6.8 A flake keeps its paint (2026-12-22, prototype; replaced by §6.13 the same day)

The user, on 1797872959-cdce: 「我知道哪裡還怪怪的了，每個顏料片產生後的顏色都應該要固定下來，但目前焰氣的顏料片會隨位置變化。應該要是所有顏色的顏料片都從基底一同生成，但是會分別在不同位置才消失來做到顏色區分」
- A rising strip's (`u_end` > 1, every flame and aura) flake picks one paint at the base and keeps it. Paint j of N dies at
  (j + 1) / N × RISE_END of the strip (the old paint bands' tops: with 3 paints 0.47, 0.93 and 1.4 strip lengths), shrinking away over
  the last 2/7 of its own rise (the last paint as before, from the tip). Every flake rises at one speed (a shorter-lived paint cycles
  faster).
- Paint j is drawn (j + 1) times as often (`rising_paint`, test `a_rising_flakes_paint_is_weighted_by_how_high_it_lives`), so each
  height band is as dense as the one above plus one paint's share: with 3 paints the base 1.5 ×, the top 0.5 × the old density, the
  same count of flakes. The base is now a mix of every paint and the top the last one alone.
- Slash crescents (`u_end` 1) keep the colour by position.
- Shots: Kenpachi's reiatsu white, yellow and orange together at the feet, orange alone above the head; Yamamoto's Bankai flames
  orange, crimson and maroon at the base. Clippy 0, page-smoke 18/18. Playtest Artifact 1797877456-2409.

### 6.9 No twitch (2026-12-22, prototype)

The user, on 1797877456-2409: 「我發現還是有些焰氣會有還會抽動的情形」. Causes and fixes:
- **The flow rate hung on the strip's length**: a flake's phase was CLOCK x 1 m/s / L, so any change of L (a tongue's lean noise, an aura
  growing in its crossfade or with the garb's level) jumped every flake by CLOCK x the change, more the longer the match ran (at a flow
  clock of 600 s a 0.2 % longer tongue moved them most of a cycle). The rate is now fixed in strip lengths a second (FLOW), so a
  stretching tongue carries its flakes along smoothly. Test `a_tongue_that_stretches_keeps_its_flakes_in_place` (fails on the old rate).
  The cost: speed in m/s now grows with a tongue's length (a 0.3 m tongue about 3 x slower than before, the robe's long panels about 2 x
  faster); §6.10's rise replaces the old speeds anyway.
- **The count moved with the size**: a strip's flake count rounds its size, and a lean pushing it across a whole number popped a flake in
  or out. The last flake now scales by the count's fraction.
- Not changed: the Kikon's garb runs on the real clock and the battle's on the side's flow clock, so the flames jump once at the cut into
  and out of the cinematic (a cut already).

### 6.10 Rising like a flame: puffs, not tentacles (2026-12-22, prototype)

The user: 「現在的焰氣一堆看起來都像觸手一樣，請你去調查煙霧、火焰等等粒子/流體的上升路徑應該要怎麼做？他們的軌跡會符合什麼樣的數學公式？又有什麼輕量又逼真的模擬方式？」,
then 「調查完成後，請以效能與逼真程度作為首要考量來決定如何實作新版的焰氣。」 Research: `docs/research/flame-motion/notes.md`.
- **Why tentacles**: every flake rode the ribbon's centre line, whose sway (evaluated now for every flake) swung the whole column as one
  body. As flakes the ribbon has no sway now (`paint_ribbon`: its axis, lean and trailing bend only); the toon ribbons (flakes off) keep it.
- **The rise** (`rise_u` / `rise_tau`, McCaffrey's three zones): from the base to U_C 0.4 of the strip an even acceleration from V0 0.25
  of the full speed (V ∝ z^½), to the tip the full speed RISE_V 1.25 x FLOW strip lengths a second, past the tip the plume's
  z^(−1/3) slowing (u − 1 ∝ τ^¾ over PLUME_T0 0.3 / speed). Test `a_flake_accelerates_holds_then_slows_and_the_rise_inverts`.
- **Puffs**: a strip's flakes are born in PUFFS 4 clumps a life of its last paint, each over PUFF_JIT 0.6 of a puff period (each paint's
  life a whole number of periods, so every paint keeps the beat); every puff drifts its own way above the continuous flame (PUFF_WANDER
  1.6 strip widths at the top, x 0.5 .. 1 by the puff), so the column breaks into tongues that rise apart. At full flow a 1 m aura sheds
  about 1.6 puffs a second (a real 0.5 m flame: 1.5/√0.5 ≈ 2 Hz), calm about 0.65.
- **Wobble**: each flake meanders on its own phase (WOBBLE 0.35 strip widths at the tip): turbulence below the puffs' scale, without a
  shared wave.
- Kept: the paints by height (§6.8), RISE_END 1.4, the plume's cone past the tip (§6.5), the calm flow clock (§6.4), the count (cost the
  same plus a powf past the tip and four sines a flake). Slash crescents unchanged.
- Shots: Kenpachi's reiatsu 0.1 s apart, a puff leaving the shoulder and thinning above the head while the next gathers at the hip;
  Yamamoto's Bankai flames in clumps; the NS2b robe still a trailing robe, broken into clumps. Clippy 0, page-smoke 18/18. Playtest
  Artifact 1797879772-bd19.

### 6.11 The robe in one piece; Ichigo's clones coated in flakes (2026-12-22, prototype)

The user, on 1797879772-bd19: 「1. 我希望讓孢子團連續 2. 我希望讓一護卍解的分身使用顏料片組成人形火焰的風格」 (孢子: the robe, 袍子), then, on the first
build of 2: 「分身用黑色與灰白色顏料片組成，並貼在原本分身模組的表面」, then 「看起來好凌亂，讓顏色整齊一點，只保留少許不同的顏料片」.
- **The robe**: `FxState::paint_puffs` (default on) turns §6.10's puffs off for a look that must stay one piece; `garb_robe` draws its
  panels with it off (the rise, the wobble and the paints by height stay). The tongues, wings and every other flame keep their puffs.
- **The clones** (KESSA's clones in battle, `ic_ghost`'s mist look, and the Bankai's clones in the cinematics, `ic_body_at` without
  `shikai`): the phantom drawn once at 0.75 x its alpha (the drifting second copy and the mist lines dropped), coated in flakes
  (`flakes::coat`, stateless): one on every STRIDE-th surface sample of the body (`BodyIds::samples`, the outer surface PAINT FLAKES
  sheds from; at most COAT_MAX 360 a body), lying flat on it (the face its normal, the long axis the part's own axis twisted ±0.25 rad),
  sized to the patch it stands for x 2.2 (the surface covered, so the grey phantom does not show through: 「看起來好凌亂」). Paints (the user, 「分身請以深灰色作為主基調」): dark grey [0.24, 0.24, 0.27] for the body,
  COAT_ODD 8 % odd ones, ink black [0.05, 0.05, 0.07] on a dark surface and grey-white [0.8, 0.8, 0.83] on a light one (luminance 0.4).
  (Before it: black where dark, grey-white where light, 8 % the other.) The flame: each flake peels off PEEL_FRAC 20 % of its cycle
  (PEEL_RATE 0.35 a second on the owner's flow clock: calm, or full speed in a moment of force), lifting off the surface and rising up to
  PEEL_RISE 0.22 m as it shrinks away, then lies back. The Shikai's rush afterimages and the echoes keep their phantoms; flakes off, the
  old look.
- Tried first and replaced (the user's second message): short black flames (Ichigo's BLACK_FLAME paints) rising off every bone.
- Draws: up to 360 a clone (seven clones at once in the 千影 cinematic about 2500, inside the frame queue's 6144 reserve).
- Shots: NS3's clones replaying J (74001, 74904, J) coated black, lighter at the head and shoulders; the 千影 cinematic's clones
  (75080 + k) the same. Clippy 0, host tests 138 / 0, page-smoke 18/18. Playtest Artifact 1797882982-79f0; dark grey since 1797884120-f990.

### 6.12 KESSA's charge without crimson (2026-12-22, prototype)

The user: 「然後卍解的月牙蓄力時，從刀噴發出的顏料片也請去除紅色，改成以黑色、深灰為基本的顏色」.
- `paint::BLACK_CHARGE` (ink black [0.03, 0.03, 0.045], dark grey [0.2, 0.2, 0.23], no glow) for KESSA's Getsuga charges: the blade's gush
  (`getsuga_gush`, charge 1 and 2) and the black flame along the slab while a charge is held (`black_flame`). BLACK_FLAME's crimson tip
  stays on the release's painted trail (ch 0, the user's 「也改成焰氣色」 of 2026-12-21). The Shikai's gush is unchanged.
- Shots: KESSA's NS2a (74001, 2441 pointer 2, Shift + J) gushing black and dark grey. Clippy 0, host tests 138 / 0, page-smoke 18/18.
  Playtest Artifact 1797884120-f990 (with §6.11's dark grey clones).

### 6.13 A flake changes its paint as it rises (2026-12-22, final: 「可以」, the gates in DEVLOG §952)

The user: 「我決定讓顏料片能改變顏色，請以此讓焰氣相關的視覺效果變得更整潔一些」. It replaces §6.8 (a flake's paint fixed at birth).
- **One colour a height** (`paint::ramp`): a flake's paint follows how far it has risen, the same for every flake there, no jitter: an
  even band a paint, each melting into the next over its last RAMP_BLEND 0.4. Before, every paint was mixed at the base.
- **Every flake rises the whole way** (no paint dies low any more): one life, PUFFS puffs of it. `rising_paint` and the per-paint lives
  are gone; the count is the same.
- **The blade's gush and the flame-painted trails** (Ichigo's charge and release, Yamamoto's swings) run through their paints by age
  (`Flake.paints`), where each flake took one at random.
- **No round drops** among an aura's flakes (`flecks`, 殘日獄衣's scraps): with PAINT FLAKES on they are not made (§8 row 8, the auras' part).
- **Deeper base paints**: the base is all the first paint now, so it read brighter. REIATSU and BLOOD: §8.1's table; FIRE and FLAME keep
  their paints, glow 0.3 → 0.1.
- Slash marks (§7) go through the same ramp: the dark tail melts into the blade's colour instead of a jittered border.
- PAINT FLAKES off: unchanged. Test `a_ramp_runs_from_the_first_paint_to_the_last_without_a_jump`.

## 7. Paint slash marks, no ink smear (2026-12-21, prototype)

The user (2026-12-21): 「我想將目前的水墨斬痕修改成顏料片風格，而且現在因為武器也會在軌道上留下顏料片的痕跡，很大程度已經能替代原本的斬痕了」.
Asked which ink marks and how (AskUserQuestion): 「兩者都改」 (the blade smear and the slash marks behind the victim), the smear
「直接移除」 (the hit's brush too), the slash marks as 「顏料片束」.

- **No blade smear, no HF9 brush** while PAINT FLAKES is on (`FxState::paint_mesh` ≠ 0): the ink looks of `vfx_smear_tier` (1 the ink
  stroke, 2 the charcoal wash of KESSA's blades, `SMEAR_KEN` Kenpachi's yellow REIATSU stroke) and `vfx_brush` draw nothing; the
  weapon's own trail of flakes (§5) is the swing. Their state still steps, so turning the setting off brings them back as before.
  Yamamoto's fire smears (looks 0, 3, 4, 5) were kept at first as flames, not ink; §7.1 removed them too. The hit's ink star (`st_hit_ink`) is a hit spark, not a
  slash mark, and stays.
- **Slash marks as paint flakes** (`st_slash`): the same marks as STYLE_INKWASH §7 (tiers 2-3 / 4-5 / 6-8, the cone, the speeds, the
  lives, the floor), each drawn as a bundle of flakes along it (`paint::paint_crescent`) in the attacker's blade paint
  (`paint::blade_paint`: the mean colour of the weapon's surface samples in the farthest quarter from the grip; `slash_paints`: half
  its value at the tail, the blade at the head; packed into the stamp's slot 11, `pack_rgb`), a counter's every third mark in the
  blood paints. As a mark dries its tail end slides up to 0.6 of the way to the head, so the tail sheds first. PAINT FLAKES off: the
  ink comets as before.
- The draw key runs with flakes OFF (§5.1), so its scenes draw the ink as before.
- Tests: `paint::tests::a_packed_colour_comes_back_and_the_blade_is_the_far_quarter`. duel-look 60 + its integration tests pass,
  clippy 0, page-smoke 18/18. Shots (Ichigo's J string on Kenpachi, 2394): no ink arc on any swing; black bundles out of Kenpachi's
  back (Zangetsu's blade is black).
- Playtest Artifact 1797859192-3655.

### 7.1 Yamamoto's trail in his flame (2026-12-21, prototype)

The user: 「為什麼山本揮刀時，刀的軌跡不是火焰的顏料片？」 (his weapon's flakes took the blade's steel colour, and his fire smears were
still toon crescents), then 「照你建議的做」:
- **His trail in his flame's paints**: a look hook `YAMA-GUSH` (`draw::yama::fire_trail`, kits.json `gush` on his three forms, duel-sim
  `yama::LOOKS`) returns a `Gush` of rate 0 whenever a weapon is drawn: no gush, the body sheds as ever, the weapon's trail flakes in
  the paints. The Shikai (`base`) and 爆炎 (`blaze`): the fire's three paints (`paints_of(PAL_FIRE)`); the Bankai (Zanka no Tachi, the
  flame drawn into the blade): `paint::EMBER_INK`, ink black, charcoal, ember red (glow 0.2).
- **No fire smear** either while PAINT FLAKES is on: `vfx_smear_tier` draws no look at all (option A; B, the smear as flakes over the
  trail, was declined).
- Shots (87020 then a J string, 87446 the Bankai then the same): the Shikai's trail red-orange-yellow, the Bankai's black with ember red.
  Clippy 0, page-smoke 18/18, check-data PASS (kits.json's hooks are not in the float checksum: the manifest is unchanged). Playtest
  Artifact 1797862047-bbb1 (its `data/kits.json` updated with the page).

### 7.2 Finalized (2026-12-22)

The user (2026-12-22): 「幫我 commit 後依據 docs/style/STYLE_OIL.md 的內容繼續」: §6.3–§6.12, §7 and §7.1 committed as they were on playtest
Artifact 1797884120-f990, with one fix the gates found: KESSA's Kikon with its coated clones queues 6390 draw records, past the frame
queue's reserve, so `DQ_RESERVE` 6144 → 8192 (the renderer's own cap; nothing was dropped on screen). Gates: DEVLOG §950.

## 8. Consistency audit of the effects (2026-12-22; the first batch: §8.1)

The user (2026-12-22): 「你幫我檢查下目前的特效風格還有哪些地方不一致的」. Method: every effect primitive's callers in `rs/duel-look/src`, then 12
scripted scenes on `dist/rs-release` (Artifact 1797884120-f990's build). Finding: two drawing methods share the screen. Flakes: the
swings' trails, the auras, the body's shed flakes, the hit's slash marks. Still toon shapes (`fx_crescent`, `fx_star`, `tring`, `fx_wall`,
`fx_shard`, `t_blob`): the waves, the hit stars, the rings, the fire walls. "Shot" = seen in a still, "code" = read only.

| # | Where | Mismatch | Code | Evidence |
|---|---|---|---|---|
| 1 | Ichigo's Shikai JUJISHO (NS2c) | the charge gushes flakes, the flying crescents are solid yellow-white plates with an ink outline | `fx/hazard.rs` `vfx_ic_crescent` core 3; callers `draw/ichigo.rs` ~781-808 | shot |
| 2 | KESSA's flying Getsuga | a solid grey-black plate (core 4); the release swing's trail still has `BLACK_FLAME`'s crimson while the charge is `BLACK_CHARGE` (§6.12) | the same; `getsuga_gush` in `draw/ichigo.rs` | shot |
| 3 | Kenpachi's yellow aura | a glowing pale-yellow base (glow 0.35), next to PAL_FIRE / PAL_FLAME deepened in §6.3 | `fx/paint.rs` `paints_of` PAL_REIATSU | shot |
| 4 | Yamamoto's 城郭炎上 | the pillars' tongues are flakes, the walls and the ground fire rings solid | `draw/yama/shikai.rs` ~407-412 `fx_wall`, `tring` PAL_EMBER; `fx/hazard.rs` "enjo" | code |
| 5 | Kenpachi's waves and blood slits | ink strokes | `fx/hazard.rs` `ink_cut` callers (`chigiri_cuts`, `tategoto_*`), `draw/ken.rs` | code |
| 6 | Burst | flake aura, brushed ink rings | `fx/stamps.rs` `st_burst` | shot |
| 7 | A fire hit | a flat orange star | `st_hit` (:fire), `st_ember` | shot |
| 8 | Flecks and smoke round the auras | round toon blobs | `fx/vfx.rs` `flecks`, `t_blob` | code |
| 9 | Hisagi's lightning | jade shards with a white core | `draw/hisagi/chain.rs`, `shikai.rs` (INK_JADE) | code |
| 10 | Kikon cinematics (Ichigo, Kenpachi) | some beams are additive glow lines | `fx_line` `Mode::Add` in `cine/ichigo.rs`, `cine/ken.rs` | code |
| 11 | Rhythm | many toon shapes redraw about 12 times a second, flakes flow every frame | `drawing_no`, `sage` | code |

Not shot: Rukia's ice effects and the whole cinematics.

**The rule** (the lead's proposal; the user, 2026-12-22, told to go on by this document: 「依據 docs/style/STYLE_OIL.md 的內容繼續」)
- Energy, fire and waves become flakes: rows 1, 2, 4, 5, 8, 9.
- Impact signs stay ink (the hit star, the clash, focus lines, ground cracks): they last a few frames and a solid shape reads best. The
  fire hit's star (row 7) becomes flakes.
- Kenpachi's yellow goes deeper, its base no longer glowing (row 3).
- Rows 6, 10 and 11: no proposal yet.

**Proposed first batch: rows 1, 2, 3** (row 2 also turns the release trail's crimson to black and dark grey). A starting point:
1. Row 3: PAL_REIATSU in `paints_of`: deeper amber / gold, lower glow. The palette is shared (Ichigo's Shikai gush and trail use
   it too): check both, or give Kenpachi his own paints.
2. Row 2's trail: `getsuga_gush`'s `(true, 0)` BLACK_FLAME → BLACK_CHARGE.
3. Rows 1 and 2's crescents: `vfx_ic_crescent` through `paint_crescent` when flakes are on (core 3 the REIATSU paints, core 4 BLACK_CHARGE),
   the toon plates as they are when off (the draw key runs with flakes off). The outline of the wave must stay readable at its hit
   size: judge it in stills. Cores 1 and 2 (the cinematics') need the same look decided.

The stills: `build/fxaudit/sheet-{a,b,c,d}.jpg` (git-ignored, local); `gen.py OUTDIR` writes the 12 scene scripts for `tools/run.mjs`.

### 8.1 The first batch: rows 1, 2, 3 (2026-12-22, final: 「可以」, the gates in DEVLOG §952)

- **The flying Getsuga** (`paint::paint_wave`, called by `vfx_ic_crescent` for every core): WAVE_N 170 flakes a crescent on the plate's own
  curve. WAVE_BODY 0.72 of them are the crescent: along it, bunched on its middle line, the first paint there and the later ones toward
  the edges; the others its wake, left up to 0.3 x its width behind, turning to the flight and shrinking. Half-thickness 0.11 x the
  width, KESSA's 0.16 (black needs the mass). A first version with every flake drifting back read as a scatter, not a crescent. The tips
  are where they were (the hit size unchanged). JUJISHO in gold, KESSA's in ink black and dark grey.
- **KESSA's release trail** takes BLACK_CHARGE: no crimson left in her Getsuga (`BLACK_FLAME` removed).
- **Paints**, old → new:

| Palette | Base | Middle | Tip | Glow |
|---|---|---|---|---|
| REIATSU (Kenpachi, Ichigo's Shikai Getsuga) | 1, .957, .78 → .84, .59, .08 | 1, .847, .227 → .72, .45, .05 | .784, .541, .039 → .42, .25, .03 | .35 → .02 |
| BLOOD (Kenpachi's Bankai, blood marks) | .816, .063, .11 → .66, .04, .07 | .416, 0, .031 → .36, 0, .03 | .04, 0, .008 | .2 → .05 |

- Then: rows 4, 5, 7, 8, 9 in §8.2; rows 6, 10, 11 have no proposal.

### 8.2 The second batch: rows 4, 5, 7, 8, 9 (2026-12-22, final: the user, 「沒問題」)

One switch in the shared shapes: with the flakes on, `paint::painted(pal)` answers for FIRE, EMBER, FLAME and JADE, and `tring`, `fx_star`,
`fx_shard`, `fx_wall` and the pool's fire blobs draw flakes for those palettes, whoever calls them. Every other palette (ink signs, dust,
smoke) and the flakes-off look (the draw key) are as they were.

| Row | Was | Now |
|---|---|---|
| 4 fire walls, ground fire rings | solid walls (an EMBER backing, FIRE, a white core), flat rings | `paint_wall`: two rows of the auras' rising tongues a scallop, no backing or core; `paint_ring`: 72 flakes lying on the ground, renewed every 0.7 s |
| 5 Kenpachi's waves, slits, streaks | ink strokes | the flying ones `paint_wave` as the Getsuga (blood in the Bankai, ink in the Shikai); `ink_cut` (千切, 盾ごと, the streaks, Ichigo's RENZAN) `paint_cut`: 22 flakes along the slit |
| 7 the fire hit's star, the blast's stars | flat orange stars | `paint_star`: flakes thrown outward, not reshuffled every drawing; the first drawing's white flash stays |
| 8 fire blobs | round blobs | one flake along the flight; dust and smoke stay ink washes (matter, not energy) |
| 9 Hisagi's lightning | jade shards with a white core | thin long flakes in a jagged line, a thinner white one inside (`BOLT_SHARD`) |

- **The lightning's flakes** (the user, 2026-12-22: 「代表電擊的翡翠色顏料片請改成細長型」): length x1.0 → 1.5, width x1.7 → 0.7 of the shard's
  half-width (a fire's keeps 1.0 / 1.7); a jade star's flakes 0.5 → 0.1 wide for their length. The first version was as broad as the
  fire's and the chain read as a ladder; the spark's white bar across it now lies along it.
- **`paint_wave`** (the Getsuga too): a flake's size from the wave's length when it is long and thin (length / 9.5, else Kenpachi's
  waves were dots); a fading wave loses its flakes one by one at full size (all shrinking at once left a cloud of dots).
- Gates (with §5's 0.2 s trail life): host tests 653 / 0, clippy 0 / 0 / 0, check-data PASS, cvc 88 / 193 / 224, draw 2 OK + 137 RETIRED
  (allocs 0), replay 83 OK, page-smoke 18/18, page-log-check 18/18. Playtest Artifact 1797926052-649f.
- Open: rows 10, 11 (row 6: §8.3).

### 8.3 The three bursts (2026-12-22)

The user: 「我想為爆氣狀態也增加不同的效果，你會推薦怎麼做？」, then to the proposal 「照你提的構想開始製作爆氣特效」. Before it the three modes
(DUEL_DESIGN "Burst modes") were one aura in three colours. Now the flakes' motion says what each does. Presentation only.

| Mode | Opening (0.4 s, after ST-BURST's 4 f) | While it burns |
|---|---|---|
| WHITE heals | a ring closing on him, flakes flying in | `paint_gather`: 96 flakes leave the ground round him (1.1-1.7 m), circle in and up, dull to white, and go into the body; the awakening's regen the same at 0.6 |
| BLUE breaks free | a ring thrown out, a second one along the ground to 5 m (`*BURST-PUSH*`) | a thin layer: tongues 0.42 of his height, close to him |
| ORANGE chains | a ring that spins | a low blaze (0.5 of his height), and every motion sheds the full trail (§5.2's Full, the J string and steps too) in `BURST_TRAIL`; a kit's own blade paints (Yamamoto's fire, a Getsuga charge) stay |

- References (`.refs/burst`, git-ignored): the starter guide's three stills of BLEACH Rebirth of Souls' Reverse Actions: a big ring facing the
  camera round the body, made of turning brush strokes, with lines along its radii, each in its mode's colour; the chain one a gold
  orange.
- `brush_ring`: 182 long thin flakes in 7 concentric hairs, thick and bright at the head, thin and dark at the tail, drying from the
  tail; one row of broad flakes read as tiles, 5 touching hairs as a solid tube. It replaces the ink rings of `st_burst` (§8 row 6); the
  black and white impact frame stays.
- Paints: `BURST_BLUE` without the white base (it read as WHITE), `BURST_ORANGE` a gold orange apart from Yamamoto's red fire.
- **The end is seen coming**: `fighter::burst_left` thins the state's flakes from the last cell of flash step (100, 1.85 s) down to a quarter.
  BLUE burns one cell only, so it thins from its start.
- PAINT FLAKES off: as before.
- The impact frame fires on the stepped clock (`sage`), as the ink ring did: `duel-app/tests/page_clock.rs` pins its frame.
- Approved after the playtest (「Push 後幫我思考如何製作一套統一的 AI」); gates in DEVLOG §956.
