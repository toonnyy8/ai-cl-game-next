# Rukia's art extraction (DUEL_RUKIA_CORE §3.1)

These are Lisp files for the M0 extractor on `lisp-archive`. They are kept here because `lisp-archive` is frozen.

**`extract-ru.lisp`** is `tools/port/extract/extract.lisp` with one change: after `sg-init`, it evaluates the 292 top-level forms of
`retired-kits:duel/lisp/rukia-art.lisp`, minus the dropped `*char-debug*` pushnew.

To run it:
1. Copy it into a detached `lisp-archive` worktree under `tools/port/extract/`.
2. Run it against that worktree's prebuilt `build/simgate/duel.fas`, as the header of `extract.lisp` describes. A fresh simgate build
   fails on gcc 15, because of C23's `bool`.

Because her file is evaluated after load, her meshes are not built at startup and no existing `mesh_ids` row moves.

**Batch 1** needs her `mesh_ids`. Call `body-built` / `weapon-built` on her entries right after the eval, before `*x-mesh-ids*` is
computed. Her ids are then appended above the existing ones.

**`probe.lisp`** is the spike's load probe.
