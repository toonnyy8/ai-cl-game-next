# M6 notes: the switch-over

## 1. The answer key after M6

Task 1 (2026-12-02). The Lisp and the key are preserved before anything leaves `main` (M6-R1, M6-R2).

**The Lisp.** Branch `lisp-archive` (local until Task 10) is cut at `e8c6f168`, main with M5 merged. `git diff lisp-freeze lisp-archive -- duel engine tests` is empty. The tag `lisp-freeze` (395fd0b6) stays; it has no `tools/port/`, so only the branch can regenerate the key.

**The backups** (`/media/8tsp/projects/ai-cl-game-next-oracle/`, outside every worktree):

| file | sha256 |
|---|---|
| `oracle-2026-12-02.tar` (22,391,592,960 B; `build/oracle` of the bevy tree, dereferenced, with `frozen-dist`) | `22956a70ccfd4d4de2fb47c1da7a296aa07a2a4f0aa573141a8b75c950ab6b10` |
| `frozen-dist/index.wasm` (second copy, beside the tar) | `e35032a74d6bcdd46adfde54caffbffcb63e68a7e6ed3c1dd86e8748ed8bf0d8` |

`frozen-dist.sha256` lists all 11 files of the frozen page; both the tar's copy and the directory's verify against it.

**The frozen page is NOT byte-reproducible.** `./build.sh duel` on `lisp-archive` gives `index.wasm` `bbaee3d885a0b001f1633fc3c6f642eb4a680870713a420dd179653cb7f56016` (11,899,492 B against 11,899,490 B), and `sw.js` differs only in its `VERSION` stamp. Every other file (index.html, index.js, pwa.js, manual.html, icons, manifest) is byte-identical. So the frozen wasm cannot be rebuilt: the two backup copies are the only copies (M6-R2).

**Regenerating the key** (proved 2026-12-02): in a worktree of `lisp-archive`,
```
export ECL_HOST=/media/8tsp/projects/ecl-24.5.10/ecl-emscripten-host/bin/ecl EMSDK_DIR=/media/8tsp/projects/emsdk
git worktree add ../ai-cl-game-next-lisp-archive lisp-archive
cd ../ai-cl-game-next-lisp-archive && ./build.sh duel
python3 tools/port/oracle/gen.py sim        # writes build/oracle/ (ORACLE_OUT overrides; a non-default one needs rec/ copied in)
ORACLE=<that worktree>/build/oracle cargo test ...
```
`gen.py` has no `sim --check`; the proof is the regenerated traces against the backed-up `INDEX.json`: of 115 traces, 99 are sha1-identical; 14 are identical once the A lines are stripped (the pinned form of the trial / scr traces); `trial-sp-costs` is identical once its header's `build/oracle2/` path is normalised (the key was recorded with `ORACLE_OUT=build/oracle2`); `trial-sp-kits-hisagi` hit the 3600 s per-trace limit (machine load about 65) and is incomplete, to be rerun alone (`gen.py sim trial-sp-kits-hisagi`) on a quiet machine. The cvc-tag files were not written (the run aborted at that timeout). `replay --check` was not run. The frozen page (`frozen-dist`) cannot be regenerated; restore it from the backup.

**Restoring the backup:**
```
cd /media/8tsp/projects/ai-cl-game-next-bevy/build && sha256sum -c <(echo "22956a70ccfd4d4de2fb47c1da7a296aa07a2a4f0aa573141a8b75c950ab6b10  /media/8tsp/projects/ai-cl-game-next-oracle/oracle-2026-12-02.tar") && tar -xf /media/8tsp/projects/ai-cl-game-next-oracle/oracle-2026-12-02.tar   # recreates build/oracle
```
Only the frozen page: `cp -a /media/8tsp/projects/ai-cl-game-next-oracle/frozen-dist build/oracle/`. A restore test (frozen-dist and INDEX.json extracted from the tar to scratch) matched the originals.
