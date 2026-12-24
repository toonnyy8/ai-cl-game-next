# Lille Barro's art extraction (the art spike for his port; record in RESULT.md)

Same method as `tools/port/ru-extract/` (Rukia, DUEL_RUKIA_CORE §3.1), for the retired fighter Lille (roster slot 6, kit `barro`).

**`extract-lille.lisp`** is `tools/port/extract/extract.lisp` of `lisp-archive` with one block added after `sg-init`: it takes the art
files named by env `LILLE_ART` (colon-separated, in load order) and evaluates their DATA forms into the image, so the stock image's
startup (its mesh ids, its load steps) is untouched. Evaluated: `defbody defweapon defpose defstrike defclip`, the helper
`defun` / `defparameter` / `defvar` / `declaim` forms they call, and the one `(pushnew ... *grip-clips*)`. Not evaluated (counted and
printed): the look code, `defun-fast`, `defmacro`, `defsound`, `defcine`, and the `setf` / `dolist` of look tables. A data form
that errors stops the run; a helper form that errors is printed and skipped. `LILLE_STUBS` (a Lisp file) is loaded first, for a
missing shared helper (none was needed).

The sources are `git show retired-kits:duel/lisp/<f>.lisp`, loaded in this order:
`lille-art lille-clips barro-art barro-draw` (`lille-draw` and `lille-cine` hold only look code and 4 `defcine`: not loaded).

To run it (the image is 32-bit: use the 32-bit host ECL, `ECL_HOST` of `tools/simlib.py`, not `/usr/local/bin/ecl`):
1. Make a detached worktree of `lisp-archive` and link its prebuilt `build/` (git-ignored) into it, or use
   `/media/8tsp/projects/ai-cl-game-next-lisp-archive`. A fresh simgate build fails on gcc 15 (C23 `bool`).
2. Copy `extract-lille.lisp` into its `tools/port/extract/` and, from its root:

```sh
R=<dir holding the four art files>
env LILLE_ART=$R/lille-art.lisp:$R/lille-clips.lisp:$R/barro-art.lisp:$R/barro-draw.lisp \
    LD_PRELOAD=$PWD/build/simgate/muslm.so \
  /media/8tsp/projects/ecl-24.5.10/ecl-emscripten-host/bin/ecl --norc --load tools/port/extract/extract-lille.lisp -- \
  build/simgate/duel.fas all OUT-DIR
```

(`LD_PRELOAD` prints one harmless "wrong ELF class" line from the 64-bit `env`.) About 45 s. With `LILLE_ART` unset it is the stock
extractor (the control). His rows are then merged by key into the committed files (one key per line, keys sorted), `grip_clips` gets
`br-f2` in front, and `duel-tools repin-data` re-pins the manifest.
