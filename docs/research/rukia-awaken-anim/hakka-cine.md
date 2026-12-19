# RU-HAKKA-CINE: the Bankai 白霞罸's release cinematic (Director storyboard, 2026-12-19)

The user (R21, 2026-12-19): 「做成獨立的解放過場」. This replaces the 23 f entry pose as the way into the Bankai (DUEL_RUKIA_CORE §15.1, §18.1).
Sources: `../rukia-rework/canon-motion.md` §1.7 item 10 (`HakkaNoTogame.gif`), `refs/anime.md` §2 / §6 (measured spans), `style.md`
B6 / B11, `../rukia-rework/canon-looks.md` §4. Grades are as in `style.md`.

## Intent
She goes still with her eyes closed. The cold gathers, one white frame, and a snowflake blooms across the plaza into a pillar to the sky
under a lake of mist. She slides the ice blade out level and then stands as the still centre while the world freezes [canon A, Ep385].
The body hardly moves. The ground, the sky, the light and the ribbons carry the release (B6, Z1; Ghost of Tsushima's "a still individual
with a dynamic environment" [games B]).

## Length: 192 f (3.2 s)
- The other form-entry cines run 108 f (KEN-NOZARASHI), 138 (YAMA-BANKAI), 168 (IC-KESSA, HS-AWAKEN) and 186 (KEN-BANKAI). Canon's
  release takes ~11.6 s from the closed eyes to the slid-out blade; the eyes alone take 0–5.4 s.
- 192 f keeps canon's order and its hold : burst shape: 46 f still, a 4 f white-out, 40 f of bloom, 36 f of pillar, 30 f of blade, 36 f
  still. It is 6 f longer than the longest so far. The user asked for the full release, not a pose.
- Canon's city wave (14.4–17.4 s) is left out. The wave is NS2 白霞の波 and the Kikon's, and a wave that passes over him without damage
  would read as a hit.

## Beat table (@60 Hz; she = A, he = V; helpers named as in `rs/duel-look/src/cine/mod.rs`)
| f | Rukia (body, blade, ribbon) | Effect | Camera | Opponent | Audio |
|---|---|---|---|---|---|
| 0–30 静 (canon 0–3.3 s) | `ru-hakka-in` f0→9 slowed (speed 0.375, 24 f), then held at f9: both hands raise the Shikai blade vertical before her face (Ep411's guard), head bowed, **eyes closed** (new face). The ribbon hangs and settles. f0: `set_weapon(a, "sode-no-shirayuki")` (and `set_body(a, "rukia")` once the Bankai body exists): `set_form` already gave her the Bankai look, as HS-AWAKEN / IC-KESSA reset theirs at f0 | breath mist at the mouth (f6, f26); rime climbs the blade from the guard (0→1 over 30 f); `grade_desat` 0→0.4 | `shot_on(a, 20, 1.3, 1.55, 1.45)` close 3/4 front, `lens(40, 0)`; DURING push-in 1.3→1.1 | `hold_both` in his stance, off screen | `silence(30)`; `freeze` pitch 0.5 gain 0.4 at f18 (a faint crackle) |
| 30–36 開眼 (3.7 s) | eyes open; still | an ice-blue glint at each eye (`fx_star`) | ECU `shot_on(a, 0, 0.55, 1.5, 1.48)`, `lens(30, 0)` | — | — |
| 36–46 集 (5.7–6.3 s) | held; the hands tighten (one breath-sized key) | snow crystals spiral in from r 3 m to the blade; `ui_flash` builds white 0→0.6 (DURING) | low front medium `shot_on(a, 10, 3.0, 0.5, 1.4)`, `lens(50, 0)` | held, out of frame | `awaken-rise` pitch 1.3 |
| 46–50 白 (6.7 s, one frame; B11) | under the white: `ru-hakka-in` f9→11 **snap** (risen onto the toes, head up, blade still vertical); `set_body(a, "rukia-bankai")`, `set_weapon(a, "ru-hakka-blade")` | full white `ui_flash(1,1,1,1, 0)` (fade 0 holds it) at f46, released at f50 (`ui_flash(1,1,1,1, 12)`); `impact("ink", 2)` | (hidden) | — | `awaken-boom` 1.0, then `silence(24)` (a hard hush) |
| 50–90 華 (7.55–9.6 s) | held at f11: risen, blade vertical, dead still (the still centre) | **RU-HAKKA-BLOOM**: a six-armed snowflake on the plaza from her feet, r 0→7 m ease-out, branches at r 2 / 4 / 6; **RU-HAKKA-LAKE**: mist pools under the arms (0.2 m high); an arm passes under him at f80 | crane: eye 11 m up and 2.5 m behind her on the line, target the midpoint (`cine_cam`, not straight down: the up vector), `lens(50, 0)`; her→him runs up the screen | held; **rime on his feet** at f80 (RU-HAKKA-FROST-V) | `freeze` at f52 / 62 / 72 / 82, pitch 0.8→1.4 (crystal growth); `ground-crack` 0.5 at f56 |
| 90–126 柱 (7.2–9.6 s; Brave Souls [B]) | held inside the column, `silhouette_black(a)`; the ribbons lifted and looping in the updraft | **RU-HAKKA-PILLAR**: a translucent white column r 1.6 from the bloom's centre to 30 m in 16 f; f106–126 a flat disc of mist spreads at 26 m (r 0→9 m: "frost above and below" [canon A]); snow starts falling (RU-HAKKA-SNOW) | low side wide `shot_on(a, 90, 7.0, 0.3, 1.2)`, `lens(60, 0)`; DURING f90–120 the look tilts 1.2→12 m | at the frame's edge, lit white, held | `awaken-rise` 0.7 at f90; `awaken-boom` 0.8 + `shake(0.2, 0.4)` at f106 |
| 126–156 刃 (10.15–11.6 s) | `unsilhouette`; new clip **`ru-hakka-slide`**: heels down, the right hand turns the long blade down to level at shoulder height and slides it out at full arm toward him, the left hand to her own line (C6), a dead stop at f146, held (B3) | the column thins to a mist strand; the last 0.3 m of the ice blade crystallises along the slide (L3a's end); mist streams off the edge; f140 caption 卍解 / 白霞罸 · BANKAI / HAKKA NO TOGAME | close at her right `shot_on(a, -75, 2.2, 1.3, 1.25, 0.6, 0)`, `lens(45, 0)` | held, the blade's point at him off frame | `freeze` pitch 1.6 at f146 (a glass ring on the stop) |
| 156–192 静止像 (19.9–22.2 s; B6) | `ru-b-stance-1` blend 12: upright, the blade point-down low across her legs, the pommel circle; ribbons looping slowly | the lake at ankle height across the plaza, snow drifting, the strand fades by f180; her breath mist | wide 3/4 front, both in frame `shot_on(a, 30, 3.0 + 0.6d, 1.4, 1.2, 0.5d, -(1 + 0.3d))` (HS-AWAKEN's last shot), `lens(44, 0)`; caption exits f180 | his stance; rime on his shoulders, one breath puff (he is cold) | the hush ends; the battle music comes back at the end |

`:len` 192, `:hold` 112 (the pillar and its disc: the stills and the debug freeze). At the end, `After::IdleBoth` makes both idle and her
idle is the Bankai stance.

## Placement and framing (CINE-PLACE)
- Frame 0 (sim): `cine_stage(a, v)` (both centred on the arena, so the wide shots and the portrait dolly, ≤ 2.4× clamped at the camera's
  `max_r`, keep room), then `cine_place(a, v, 6.5)`. At 6.5 m he stays outside the pillar (r 1.6) and the bloom's arm still reaches his
  feet. `cine_save` gives both their places back at the end (`cine_end`), so placement is for the shots only and moves no one in play.
- The letterbox: every kit cine draws 9 % bars top and bottom in both orientations (`canvas.rs` `hud_canvas`). Heads, hands, the caption and
  the eyes stay inside the middle 82 %.

| Beat | Landscape (16:9, 9 % bars) | Portrait (close ≤ 5 m keeps the script's lens; wider: lens ≥ 66°, eye backed off) |
|---|---|---|
| 静 / 開眼 | face and hands at 40–60 % height; the blade tip leaves the top (wanted) | the vertical blade fits whole: the best shot of the set |
| 集 | her full height inside the band at 3.0 m | lens ≥ 66 widens it; keep the `off` at 0 |
| 華 | the visible height at ~11.3 m with lens 50 is ~10.5 m (82 % = 8.6 m), so her and him 6.5 m apart both fit; her at 25 %, him at 80 % | the line runs up the tall screen: fits better |
| 柱 | the pillar a centre column, him at the right edge (14 m of width at 7 m) | he falls off the side (accepted: the pillar is the subject) |
| 刃 | the level blade (~1.9 m from the shoulder) fits 3.2 m of width | branch on `portrait_p()` (as HS-KOSHU): `shot_on(a, -160, 2.4, 1.5, 1.3)` over her right shoulder, the blade pointing into the screen at him |
| 静止像 | both, side-on | branch: along the line from behind her, `shot_on(a, 160, 4.0, 1.6, 1.2, 3.0, 0)`, both stacked in depth |

## What the sim does (facts from the code, then proposals)
- Facts: while `m.cine` is set, `sim_systems` skips hits, hazards, `gauge_system` and `match_system` (`flow.rs`). So the Bankai's 10 s
    `form_left` (set by `set_form`) does not tick: **the 10 s starts after the cine** with no new code. Nothing can hit during it (invulnerability is moot), the round clock stops, and hazards in flight freeze and resume.
  - Cold stays 273 (`bankai_in` pins it). Both fighters are `State::Cine` (the CPU idles).
  - Battle cines cannot be skipped (`screens/mod.rs`: "battle cinematics can't be skipped").
- Today: `rukia::hooks::bankai_in` (cold ≥ 273 and she is free) → `set_form(Bankai)`, pin 273, start the move `ru-hakka-in`,
  `invuln = 23`. The form has no `cine`.
- Proposal: `bankai_in` keeps `set_form` and the pin, then starts RU-HAKKA-CINE with `After::IdleBoth` (or Kenpachi's
  `gauges::bankai(m, e, Form::Bankai, false, true)` with `cine` on the form; its `repel` push does not survive: `cine_begin` zeroes
  `kb_left`). The trigger matters (Q3): cold fills on an AS that staggers, launches or knocks down, so she is often free while he is
  airborne or in hitstun. Starting then grounds him for the shots (`face_each_other`), `cine_end` restores his saved y, and `IdleBoth`
  idles him, erasing his launch or knockdown. Proposal: the release waits until both are free (he is grounded, not in hitstun,
  knockdown or a move).
- The Bankai can recur. R7 / R12 return her to zero at 0 °C at no cost, and every other form-entry cine plays once a match. Proposal
  (Q1): the full cine on the first entry of the match, and the existing 23 f `ru-hakka-in` (invulnerable) on later ones. This needs a
  per-match flag in `Rus` that `reset` keeps (as it keeps `ptr` and `kikons`).
- Build:
  - sim `rukia/cine.rs` (`RuCine::Hakka`, "RU-HAKKA-CINE", 192, 112; its frame-0 script does the placement), registered in
    `kit::REGISTRY`, plus one `CineName::Rukia` variant (a shared enum, one line);
  - look `cine/rukia.rs`;
  - debug **85009** "the Bankai cine now" (claim it in DUEL_GAMEPLAY's table, `debug_ranges.json`, `ranges.rs`).
  - Tests: `tests/rukia.rs`'s "cold 273 + free → `ru-hakka-in`, invulnerable" becomes "→ the cine; 192 steps later both idle,
    `form_left` 600"; a second entry → the pose.
  - **This changes play** (a 3.2 s stop, maybe a push), so it is not presentation-only: re-pin her `gate-rows-2113` rows and run the
    `cvc --check` keys (she is in none of them).

## Clips (pipeline, group 6)
- `ru-hakka-in` (already planned, 23 f): the cine's spine, played in pieces (f0–9 slowed, the f9–11 snap under the white-out, held at
  f11). It is also the short re-entry move. Its row stays; its f9–11 snap must be the only fast frames.
- **`ru-hakka-slide`** (new, 30 f, weapon W1): from `ru-hakka-in` f11 (risen, the blade vertical) the heels come down, the blade turns
  down to level at shoulder height and slides out at full arm to her front-right, stops dead at f20 and is held to f30. The free hand stays
  at her line. Seeds: `ru-hakka` (raise, then level), `ru-b-n2a`'s row once drawn. Rules B1, B3, B7, C6, C7.
- `ru-b-stance-1` (planned): the end figure. The opponent plays his own stance.

## Looks (all cine-only, from the fx primitives `fx_disc`, `fx_wall`, `fx_star`, `fx_shard`, `toon_ribbon`; 0 allocations; never a hazard)
- New: `Face::Closed` (eyes closed: canon's opening beat; the `Face` enum has Neutral / Shout / Hurt only); RU-HAKKA-BREATH; RU-HAKKA-RIME
  (up the blade); RU-HAKKA-GATHER (the crystals spiralling in); RU-HAKKA-BLOOM; RU-HAKKA-LAKE (below, and the disc above);
  RU-HAKKA-PILLAR; RU-HAKKA-SNOW; RU-HAKKA-FROST-V (rime on him); the ribbon's updraft (RU-DRAW's trail lifted f90–126).
- Dependencies not built:
  - **the body `rukia-bankai`** (canon §4: the white ankle-length kimono, the ice collar and shoulder plates, the knee-long sleeves, the
    chest flower, the head ornament, the back ribbons in loops). `kits.rukia.bankai.body` is still `rukia` and `bodies.json` has none.
    Until it exists the white-out swaps only the weapon.
  - **W1 `ru-hakka-blade`** (planned, not in `weapons.json`).
- Sound: the existing bank only; an optional new `hakka-hush` (a white-noise swell into the white-out).

## Questions for the user
1. **Repeats.** She can enter the Bankai again in one match. *Recommended: the full cine the first time in a match, the 23 f pose after.*
   Other options: the full cine every time (unskippable, 3.2 s each), or once per round.
2. **Length.** *Recommended: 192 f (3.2 s), the longest form entry so far (Kenpachi's Bankai is 186 f).* Other options: about 300 f
   (5 s, closer to canon's pace), or about 130 f (2.2 s, the bloom and the pillar folded together).
3. **When it starts.** *Recommended: the release waits until both are free (he is grounded and out of hitstun, knockdown and his
   move), so it never erases her combo's launch or knockdown.* Other option: at once when she is free (his hit reaction or move cancelled
   into idle).

## 中文版（給使用者）
卍解・白霞罸 解放過場，共 192 幀（約 3.2 秒，60 fps）。比劍八卍解的 186 幀稍長；原作從閉眼到刀放平約 11.6 秒，這裡照原作的順序壓縮。
| 幀 | 露琪亞 | 特效 | 鏡頭 | 對手 | 聲音 |
|---|---|---|---|---|---|
| 0–30 靜 | 雙手把刀豎在臉前，低頭閉眼，一動不動；緞帶慢慢垂下 | 嘴邊吐白霧，霜從刀鐔往上爬，畫面慢慢褪色 | 臉部特寫，3/4 正面，緩慢推近 | 擺著站姿不動（不入鏡） | 全靜音，一聲細小的結冰聲 |
| 30–46 開眼・聚 | 睜眼；握刀的手微微收緊 | 眼中冰藍閃光；雪晶從四周螺旋聚向刀身，畫面漸白 | 眼部大特寫 → 低角度正面中景 | — | 上升音 |
| 46–50 白 | 白畫面下瞬間挺身踮腳（2 幀）；換成卍解服裝與長冰刀 | 全白 4 幀 | （全白） | — | 一聲重響，然後完全安靜 |
| 50–90 華 | 踮腳持刀不動 | 腳下綻開一朵六角雪花，往外長到 7 m；地面積起霧湖；雪花的一臂掃過對手腳下 | 從她身後高空俯瞰，她到對手的線在畫面上往上延伸 | 腳上結霜 | 一連串由低到高的結晶聲 |
| 90–126 柱 | 在冰柱裡成為黑色剪影；緞帶被上升氣流捲起 | 白色冰柱直衝 30 m 高空，柱頂擴散成一片平的霧湖（原作「上下皆霜」）；開始下雪 | 低角度側面遠景，鏡頭跟著冰柱往上仰 | 在畫面邊緣被照白 | 上升音，柱頂展開時一聲重響加震動 |
| 126–156 刃 | 腳跟落地，把長冰刀轉平到肩高，向對手直直推出，停住不動 | 刀身最後一段結晶成形，刀刃冒霧；字幕「卍解 白霞罸」 | 她右側近景（直式螢幕改成從右肩後方看出去） | 不動 | 刀停住時一聲玻璃般的清響 |
| 156–192 靜止像 | 轉成卍解站姿：直立，刀尖朝下斜放在腿前；緞帶緩緩繞圈 | 整個場地是及踝的霧，雪花飄落 | 兩人同框的 3/4 遠景（直式改成從她身後縱深看） | 擺著站姿，肩上結霜、吐出一口白氣 | 戰鬥音樂回來 |
- 站位：兩人先移到場地中央，相距 6.5 m；過場結束後放回原位，不改變對戰位置。上下各 9 % 黑邊，人物與字幕都放在中間。
- 觸發時機：等兩人都自由（對手落地、不在硬直／倒地／出招中）才開始，以免抹掉她連段打出的浮空或倒地。
- 過場中整個對戰暫停：沒有攻擊判定，回合時間停住，卍解的 10 秒等過場結束才開始計，寒氣維持在 −273。
- 要新做的：動作 `ru-hakka-slide`（刀放平推出）、閉眼表情、各種冰霜特效；還沒做的卍解服裝（白色長和服、冰領、背後的長緞帶）與長冰刀也要用到。
