
You are animating one clip of a code-animated 3D fighter by writing a pose sheet. Write exactly two files and change nothing
else: `<workspace>/rounds/round01/nodes/b1_a0/sheet.json` and `<workspace>/rounds/round01/nodes/b1_a0/proposal.md`. Bounded waits only: never `pkill -f` / `pgrep -f`.

## The clip

```json
{
 "clip": "ru-s-shunpo-thrust",
 "body": "rukia",
 "weapon": "sode-no-shirayuki",
 "move": "rukia/base/ru-n2a",
 "role": "opener",
 "striker": "tip",
 "enter": {
  "clip": "ru-s-stance",
  "frame": 0
 },
 "frames": {
  "S": 18,
  "A": 3,
  "R": 18,
  "length": 39,
  "reach": "the tip 2.0 m from her centre on f18-f20 (within 0.15)"
 },
 "intent": "Pointer 2's opener: a flash-step thrust. A light, upright swordswoman sinks and coils for a long beat, then her whole body goes into one straight line behind the point.",
 "beats": [
  {
   "f": "0",
   "pose": "the stance she is entered from"
  },
  {
   "f": "5-15",
   "pose": "coil, held from about f10: weight sinks onto the back leg, the trunk turns the sword side away from the opponent, the sword hand drawn back by the right hip with the blade level and pointing forward, the free hand reaching forward like a sight"
  },
  {
   "f": "16-18",
   "pose": "release in 2-3 frames: the back leg drives, hips then shoulder then arm; on f18 the sword arm is straight, blade and arm one line at chest height, the free arm thrown back, the trunk leaning into it"
  },
  {
   "f": "18-20",
   "pose": "held at full extension through the active frames"
  },
  {
   "f": "21-39",
   "pose": "the point drops, the arm folds, the weight comes back; the last key is the stance again"
  }
 ],
 "direction": "Start from the stance and build a low lunge: the reach comes from the root travelling forward and down (root f, u) and the trunk leaning, the arm only finishes the line."
}
```

`beats` are the poses the director wants, in words, at game frames (60 a second). Hit them; how the joints get there is yours.
`direction` is this branch's way in: follow it, it is what makes this attempt different from its siblings.

## Where you start

- Previous attempt of this branch: none: a new direction
- The other cells of this clip so far (measured, not claimed):
  (none yet; the borrowed clip this replaces scores 0.619: reach, peak_on_hit, rhythm, link failed)
- Poses you may start a key from (`from`), each already drawn and accepted:
  - {"clip": "ru-s-stance", "key": 0}: her Shikai stance (also the `enter` pose)
  - {"clip": "ru-thrust", "key": 3}: the old thrust's hit pose (its tip stops 0.35 m short of this move's 2.0 m: arm out, no lunge)
  - {"clip": "ru-thrust", "key": 2}: the old thrust's coil (elbow folded 126 deg, chest turned -24)

A refine cell fixes what its parent's audit failed and keeps what passed: change the fewest keys that do it. You may take keys
from a sibling that scored higher on a check you fail (say which in the proposal). Do not restart from nothing.

## The sheet

```json
{
 "clip": "<plan row's clip>", "body": "<body>", "weapon": "<weapon>",
 "move": "<plan row's move id>",
 "role": "opener",
 "enter": {"clip": "<the clip this one is entered from>", "frame": 0},
 "marks": {"s": <the move's S>, "a": <the last active frame + 1>},
 "keys": [
  {"f": 0, "from": "enter", "note": "stance"},
  {"f": 6, "set": {"chest": [0, -25, 0], "upper-arm-r": {"flex": 20, "side": 40}, "root": {"u": -0.10, "f": -0.05}}, "note": "coil: weight back, blade drawn to the left hip"},
  {"f": 15, "set": {"chest": [0, -28, 0]}, "note": "held coil"},
  {"f": 18, "snap": true, "set": {"…": "…"}, "note": "hit: arm and blade one line"},
  {"f": 36, "from": "enter", "note": "back to the stance"}
 ]
}
```

- `f`: game frames. The hit pose's key is on the move's S. The clip's length is the move's S + A + R (its `whiff` when given).
- A key starts from the key before it (`from` omitted), or from `"enter"`, `"zero"`, `{"pose": name}`, `{"clip": name, "key": k}`
  or `{"clip": name, "frame": f}`; `set` then overrides the joints it names. Joints: `[flex, twist, side]` in **degrees**, or
  `{"flex": …}` for one axis. `root`: `r` right, `u` up, `f` forward in metres; `yaw`, `pitch` in degrees.
- `snap: true` reaches the key in a straight line (for keys a frame or two apart: the release, a jolt). Other keys ease.
- `note` on a key you would reuse (a coil, a hit pose): it becomes the pose library's entry.
- Directions are the fighter's own: forward is where it faces, right is its right hand's side.

What +30 degrees does on each axis of this body, measured from the zero pose (signs differ per joint: read, do not guess):

```
pelvis.flex +30: head goes forward 0.23, down 0.06 m
pelvis.twist +30: shoulder-r goes forward 0.08, left 0.02 m
pelvis.side +30: shoulder-r goes left 0.20, up 0.03 m
spine.flex +30: head goes forward 0.20, down 0.05 m
spine.twist +30: shoulder-r goes forward 0.08, left 0.02 m
spine.side +30: shoulder-r goes left 0.17, up 0.04 m
chest.flex +30: head goes forward 0.11, down 0.03 m
chest.twist +30: shoulder-r goes forward 0.08, left 0.02 m
chest.side +30: shoulder-r goes left 0.08, up 0.06 m
neck.flex +30: head goes forward 0.03 m
neck.side +30: head goes left 0.03 m
shoulder-r.flex +30: the weapon's tip goes up 0.43, forward 0.15 m
shoulder-r.twist +30: the weapon's tip goes left 0.36, back 0.09 m
shoulder-r.side +30: the weapon's tip goes right 0.25, up 0.07 m
upper-arm-r.flex +30: the weapon's tip goes up 0.43, forward 0.15 m
upper-arm-r.twist +30: the weapon's tip goes left 0.36, back 0.10 m
upper-arm-r.side +30: the weapon's tip goes right 0.25, up 0.07 m
lower-arm-r.flex +30: the weapon's tip goes up 0.39, forward 0.03 m
lower-arm-r.twist +30: the weapon's tip goes left 0.36, back 0.10 m
lower-arm-r.side +30: the weapon's tip goes right 0.13, up 0.03 m
hand-r.flex +30: the weapon's tip goes up 0.37, back 0.08 m
hand-r.twist +30: the weapon's tip goes left 0.36, back 0.10 m
shoulder-l.flex +30: weapon-l goes forward 0.25, up 0.07 m
shoulder-l.side +30: weapon-l goes left 0.25, up 0.07 m
upper-arm-l.flex +30: weapon-l goes forward 0.25, up 0.07 m
upper-arm-l.side +30: weapon-l goes left 0.25, up 0.07 m
lower-arm-l.flex +30: weapon-l goes forward 0.13, up 0.03 m
lower-arm-l.side +30: weapon-l goes left 0.13, up 0.03 m
hand-l.flex +30: weapon-l goes forward 0.02 m
thigh-r.flex +30: foot-r goes forward 0.35, up 0.09 m
thigh-r.side +30: foot-r goes right 0.35, up 0.09 m
shin-r.flex +30: foot-r goes back 0.17, up 0.05 m
shin-r.side +30: foot-r goes right 0.17, up 0.05 m
thigh-l.flex +30: foot-l goes forward 0.35, up 0.09 m
thigh-l.side +30: foot-l goes left 0.35, up 0.09 m
shin-l.flex +30: foot-l goes back 0.17, up 0.05 m
shin-l.side +30: foot-l goes left 0.17, up 0.05 m
```

## Work

1. Write the sheet. Run `python3 skills/duel-anim-pipeline/scripts/anim.py cell <workspace>/rounds/round01/nodes/b1_a0`. It prints the score and the
   failed checks; `<workspace>/rounds/round01/nodes/b1_a0/audit.json` gives each failed check's number, its limit and what it means.
2. Fix what failed and run again. Four runs at most, then stop: a cell that stops at 0.8 with a clear note is worth more than
   one that thrashes.
3. Look at `<workspace>/rounds/round01/nodes/b1_a0/strip.png` once, at the end (rows: side, front, from behind; red boxes the active frames; the right
   panel the striker's path and speed). One question only: does it show the plan row's `intent`?
4. Write `proposal.md`, five lines: what the body does (two lines); which keys carry which beats; the last run's score and
   failed checks as printed; what you could not fix and why; what a refine of this cell should try.

The lead runs the cell again itself and records that number, so report what the tool printed, nothing rounder.
