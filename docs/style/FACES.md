# Faces: the jaws rebuilt toward canon (2026-12-17)

> 「另外，我希望你能重新構築這些角色的臉部，讓他們視覺上更加貼合原作（我發現他們的下巴基本上都是凹陷進去的，好好笑）」
> (the user, 2026-12-17)

Presentation only. The sim never reads a body's shapes; hurt volumes are the body's `hurt_r` / `hurt_h` and do not change.

## 1. Canon (research)

The notes are in `docs/research/faces/canon-faces.md`. The images are in the git-ignored `.refs/faces/<char>/`: the TYBW 2022 settei
head sheets (profile / front / three-quarter) and Kubo's sketches.

The shared shape in Kubo's TYBW style:
- **The face is long.** Hairline to chin is 1.3–1.6 × the face width.
- **The jaw is two near-straight lines** from the cheek, at about mouth height, down to a **narrow chin**: 0.13–0.3 × the face width.
- **The chin is the lowest point.** In profile it sits level with the lip, or ahead of it.

Per character:

| Character | Chin | Jaw at the mouth |
|---|---|---|
| Ichigo | a blunt V, about 0.18 of the face width | about 0.58 |
| Hisagi | the sharpest V, about 0.13 | about 0.55 |
| Kenpachi | the longest face; a flat-bottomed angular U, about 0.3 | about 0.65 |
| Yamamoto | the beard is the chin | — |
| Rukia | a short rounded V, about 0.2 | about 0.6 |

## 2. The cause

Ichigo's and Hisagi's lower faces were two bevelled blocks, each rolled 20° outward, at x ±0.022. Their lower inner corners rose and
left a notch in the middle of the chin: the "M" chin the user saw.

Kenpachi's long face was one 0.1 m wide block down to a short chin block, so his lower face was square.

## 3. As built (`rs/duel-data/data/bodies.json`, head joint)

| Bodies | Old | New |
|---|---|---|
| `ichigo`, `ichigo-kessa` | jaw blocks 0.052 × 0.076 × 0.068 at x ±0.022, rolled ±20° | 0.05 × 0.08 × 0.066 at x ±0.013, y 0.076, rolled ±22°, **plus a chin** 0.03 × 0.026 × 0.058 at (0, 0.046, 0.026), `ink 0.6` (under 4 cm it would get no outline) |
| `hisagi`, `hisagi-bankai` | jaw blocks 0.05 × 0.074 × 0.066 at x ±0.022, rolled ±20° | 0.048 × 0.084 × 0.066 at x ±0.014, y 0.074, rolled ±25°, **plus a chin** 0.02 × 0.024 × 0.058 at (0, 0.041, 0.028), `ink 0.6` |
| `kenpachi`, `kenpachi-nomi`, `kenpachi-oni` | face block 0.1 × 0.15 at y 0.085; chin 0.07 × 0.03 | face block 0.1 × 0.09 at y 0.115; **two jaw blocks** 0.052 × 0.1 × 0.074 at x ±0.025, y 0.05, rolled ±9° (wide enough at the bottom for the shout mouth's 0.08 plate); chin 0.036 × 0.028 at z 0.034 (was 0.036) |

Not changed:
- **Yamamoto**: his beard covers the jaw.
- **Rukia**: her face is rebuilt with her look batch (DUEL_RUKIA_CORE), on her extracted body.

The eyes, the mouths, the marks and the expressions keep their places, in front of the new skin:
- Hisagi's jaw front is unchanged.
- Ichigo's moved back 1 mm (depth 0.068 → 0.066), so his mouths float 3.4 mm in front of it instead of 2.4.
- Kenpachi's features stay embedded as before.

Kenpachi's face outline is thinner. His old single face block was big enough for ink weight 1.0. The new blocks get 0.6, the same
weight as Ichigo's and Hisagi's faces.

## 4. Proof

**Offline renders.** The head meshes come from the game's own `build_body`, rendered front / three-quarter / side. The script is a
scratch tool, not committed.

**In-game stills.** These use the `?view` viewer: `2000` the base forms, `3000+d` the turntable, `6100+i` the head close-up. They
compare Ichigo and Kenpachi before and after.

**The mesh key.** `duel-look/tests/mesh.rs` lists the 14 rebuilt head meshes as `RETIRED`: 7 bodies, each with its head part and its
head ink hull. Every other mesh is still compared float for float.
- The 14 changed vertex counts are written into `tables.json` `mesh_ids`. The test also fails if a retired mesh's count equals the key's again.
- The data checksum moved: 33495d3f146d8d25 → 9508f88482cdede8.

Gates: §4.1.

The final review (Fable, 2026-12-17) found 0 Critical and 1 Important: Kenpachi's shout plate overhung the first, narrower jaw by about 1 mm. The jaws were widened. Of its Minor notes, three were fixed: the chins' outline, the front-plane wording, and a retired-count check in the test.

### 4.1 Gates (branch `faces`, 2026-12-17)

No match tests, because this is presentation only. The CPU-match check still runs.

| Check | Result |
|---|---|
| Host tests | 603 / 0 / 8 |
| Clippy | 0 / 0 / 0 |
| `check-data` | PASS |
| cvc | 88 lines equal |
| draw | 2 OK + 137 RETIRED, no FAIL, `allocs 0` in all 139 (draw records name mesh ids, not floats) |
| page-smoke | 18/18 |
| Stills, key mode | 137 byte-identical over `--twice`; none newly under SSIM 0.98; none below its floor (exit 0) |

Playtest: v20, then v21 after the review's fixes (the gates above re-run on v21: the same numbers).
