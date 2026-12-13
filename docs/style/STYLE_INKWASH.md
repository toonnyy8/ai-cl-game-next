# STYLE_INKWASH: the battle effects in ink wash (2026-12-14)

Status: decided, in research. References and the design follow (§2 onward).

## 1. The request and the decisions

The user (2026-12-14): 「幫我重構水墨特效的風格」. The effects today are hard-edged flat ink shapes and speed lines
(STYLE_STORM_DESIGN §3, the Kubo manga language). The ink impact frame from DUEL_HITFEEL HF4 is one flat black ellipse. They read
as manga silhouettes more than as ink wash.

The user's answers (AskUserQuestion, 2026-12-14):

| Question | Answer | Consequence |
|---|---|---|
| Which direction? | 「水墨暈染 (推薦)」 | Ink wash: density from dark to pale (焦濃重淡清), edges that bleed, dry-brush broken edges (飛白), paper grain, splats that soak outward; the reference is 墨染无双 (docs/research/hit-feel/notes.md S2). This needs the effect shaders to change (procedural noise and bleeding), not only the shapes. Rejected: calligraphy strokes on hard edges; keeping the manga hard edge and fixing details. |
| Which scope? | 「全部戰鬥特效 (推薦)」 | All battle effects: hit stamps, ink splats, floor stains, swing trails and the solid brush, impact frames, sword waves and beams, auras. Characters, stage and HUD stay. Cinematic-only effects and title cards are not in scope. Rejected: only the hit-feel effects; effects plus cinematics. |

## 2. Rules

- **Presentation only.** No file under `rs/duel-sim/` changes, and no knob the sim reads. The batch runs no match test (AGENTS.md);
  `duel-tools cvc --check docs/bevy/cvc-tag.txt` stays 88 lines equal as a tripwire.
- **No art files.** Every texture (paper grain, bleed noise, dry brush) is computed in WGSL or in `duel-look`.
- **0 heap allocations per frame**, fixed pools, and the phone's frame and startup heap budgets.
- **Colour.** Ink, paper white and the counter red (0.82, 0.06, 0.11), plus each kit's existing spot hue (≤ 3 hues per effect).
- **Cosmetic randomness** only from `duel-look` `rng.rs`; the drawn result stays byte-identical across two renders (`stills.py --twice`).
- **Parity.** The key's rows this moves are retired in `docs/bevy/PARITY_RETIRED.md` (one line each, citing DEVLOG §889); the looks
  gate is Rust vs Rust (`stills.py --base`).
