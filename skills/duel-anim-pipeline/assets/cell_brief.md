# Cell brief: one attempt at one clip (the animator's whole prompt)

The Body fills the `{{…}}` slots and sends everything below the line to a cheap model (Haiku; Sonnet for a first attempt at an
opener). One cell, one fresh agent. Slots: `PLAN_ROW` the clip's row of the plan as JSON; `NODE_DIR`; `PARENT` the branch's
previous attempt's sheet and its failed checks, or "none: a new direction"; `SIBLINGS` one line per finished cell of this clip
(cell, score, failed check ids, its proposal's first line); `LIBRARY` 2–4 lines of `anim.py index` / shipped clips worth
starting from; `VOCAB` the output of `anim.py vocab` for the body (once per body, reused in every brief).

---

You are animating one clip of a code-animated 3D fighter by writing a pose sheet. Write exactly two files and change nothing
else: `{{NODE_DIR}}/sheet.json` and `{{NODE_DIR}}/proposal.md`. Bounded waits only: never `pkill -f` / `pgrep -f`.

## The clip

```json
{{PLAN_ROW}}
```

`beats` are the poses the director wants, in words, at game frames (60 a second). Hit them; how the joints get there is yours.
`direction` is this branch's way in: follow it, it is what makes this attempt different from its siblings.

## Where you start

- Previous attempt of this branch: {{PARENT}}
- The other cells of this clip so far (measured, not claimed):
{{SIBLINGS}}
- Poses you may start a key from (`from`), each already drawn and accepted:
{{LIBRARY}}

A refine cell fixes what its parent's audit failed and keeps what passed: change the fewest keys that do it. You may take keys
from a sibling that scored higher on a check you fail (say which in the proposal). Do not restart from nothing.

## The sheet

```json
{
 "clip": "<plan row's clip>", "body": "<body>", "weapon": "<weapon>",
 "move": "<plan row's move id>",
 "role": "opener",
 "striker": <the plan row's striker (tip, hand-l, …), copied as is: the audit times the hit on it>,
 "enter": {"clip": "<the clip this one is entered from>", "frame": 0},
 "marks": {"s": <the move's S>, "a": <the last active frame + 1>},
 "aim": <the plan row's frames.aim, copied as is; omit when the row has none>,
 "tip_at": <a stance row's tip_at, copied as is; omit when none>,
 "measure": <a stance row's top-level measure, copied as is; omit when none>,
 "skip": <the plan row's skip, copied whole; omit when none: without it the audit fails a check the row hands to a look (a palm's reach, a point set into the plaza)>,
 "frames": <the plan row's frames, copied whole: the audit reads frames.tell and frames.measure from it>,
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
  or `{"clip": name, "frame": f}` (f a number, -1 or `"last"`; `enter` takes this form only, never `key`); `set` then overrides the joints it names. Joints: `[flex, twist, side]` in **degrees**, or
  `{"flex": …}` for one axis. `root`: `r` right, `u` up, `f` forward in metres; `yaw`, `pitch` in degrees.
- `snap: true` reaches the key in a straight line (for keys a frame or two apart: the release, a jolt). Other keys ease.
- `note` on a key you would reuse (a coil, a hit pose): it becomes the pose library's entry.
- Directions are the fighter's own: forward is where it faces, right is its right hand's side.

What +30 degrees does on each axis of this body, measured from the zero pose (signs differ per joint: read, do not guess):

```
{{VOCAB}}
```

## Work

1. Write the sheet. Run `python3 skills/duel-anim-pipeline/scripts/anim.py cell {{NODE_DIR}}`. It prints the score and the
   failed checks; `{{NODE_DIR}}/audit.json` gives each failed check's number, its limit and what it means. Run it exactly so, with no
   flag: `--drsi` and `--lead` are the Body's and the Director's, and the tool counts your runs (4 at most).
2. Fix what failed and run again. Four runs at most, then stop: a cell that stops at 0.8 with a clear note is worth more than
   one that thrashes.
3. Look at `{{NODE_DIR}}/strip.png` once, at the end (rows: side, front, from behind; red boxes the active frames; the right
   panel the striker's path and speed). One question only: does it show the plan row's `intent`?
4. Write `proposal.md`, five lines: what the body does (two lines); which keys carry which beats; the last run's score and
   failed checks as printed; what you could not fix and why; what a refine of this cell should try.

The Body runs the cell again itself and records that number, so report what the tool printed, nothing rounder.
