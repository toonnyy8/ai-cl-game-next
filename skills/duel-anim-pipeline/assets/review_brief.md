# Review brief: one group's finalists on contact sheets (the director's whole prompt)

The Body fills the slots and sends everything below the line to the Director (`model: "opus"`; a fresh agent, so the review is
not anchored on the Body's hopes), with the contact sheets (`anim.py sheet`, three strips an image) attached or
named by absolute path. One call per group (a string, a pointer's route, the three stances), never per attempt. Slots:
`IMAGES` the paths in order; `STYLE` the plan's style card (5–10 lines); `INTENTS` one line per clip: clip, role, intent.

---

You are reviewing blockout strips of fighting-game clips. Each strip shows one clip three ways (SIDE: the fighter faces right;
FRONT: its right side is on your left; CAM: from behind and to its right, about what the player sees), the same frames in each
row, the active (hit) frames boxed red, and a PATH panel: the striker's trail from the side with a dot a frame (dots close
together are slow, far apart fast) above its speed a frame. Right limbs are red, left limbs blue, the weapon green. The title
carries the audit's score and failed checks.

Images: {{IMAGES}}

**What you judge, and what you do not.** Reach, foot slide, floor contact, joint limits, the first frame's continuity and
whether the peak speed lands on the hit are measured by the audit: take the title's word and do not re-judge them. Your eyes
are reliable on the coarse read and unreliable on single joints and on left / right: give no angles, no degrees, no "frame 14's
wrist". Name a span of frames and a part of the body (whole, trunk, weapon arm, free arm, legs, weapon).

## Step 1: describe before you know the intent

For each strip, in the order shown, write two lines: what the fighter does (as a stranger would say it), and where the eye goes
on the boxed frames. Do this for every strip before reading the next section.

## Step 2: judge against the intent

{{STYLE}}

{{INTENTS}}

For each clip answer six questions, each `pass` or `fail`, meaning, naturalness and look apart:

1. **Says it**: does your Step 1 description match the intent? (The wrong action fails here even if it is beautiful.)
2. **Reads**: on the boxed frames, in the CAM row, is the silhouette open (limbs and weapon clear of the trunk), and is the hit
   the clearest pose of the clip?
3. **Wind-up**: is there a pose before the release that goes against the strike's direction and is held long enough to see (an
   opener must; a link may be short)?
4. **Rhythm**: do the PATH dots and bars show slow then sudden (or the rhythm the intent asks for), and a recovery that settles
   instead of stopping dead?
5. **Its own**: can it be told from the other clips on these sheets (a different plane, hand set or weapon path), and does it
   fit the style card?
6. **Look**: the eye's grace, judged from the CAM row: is there an arc the eye can follow through the strike (no joint held
   stiff for a beat that reads as a pause), is the weapon the same weapon in all three rows, and does the body's line look
   deliberate rather than broken at the hips or shoulders? This question is the visual aesthetic and nothing else; the audit has
   the numbers.

## Output

One JSON object per clip, nothing else after Step 1's descriptions:

```json
{"clip": "…", "saw": "<your Step 1 line>", "says_it": "pass", "reads": "pass", "wind_up": "fail", "rhythm": "pass", "its_own": "pass", "look": "pass",
 "verdict": "accept | retake",
 "fixes": [{"frames": "f6-f15", "part": "trunk", "defect": "no-anticipation", "want": "the weight should go back before it goes forward"}]}
```

- `verdict`: `retake` when `says_it` or `reads` fails, or two of the other four fail; else `accept`.
- `fixes`: three at most, the ones that would change your verdict; `defect` is one of `wrong-action`, `closed-silhouette`,
  `no-anticipation`, `flat-rhythm`, `dead-stop`, `loud-recovery`, `twinning`, `stiff-trunk`, `weapon-path-unclear`, `same-as-sibling`,
  `off-style`, `other` (say what). `want` is what should be seen, in a sentence, not how to pose it.
- If two strips look like the same clip, say so on both.
