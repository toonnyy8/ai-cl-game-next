# Rust-vs-Rust baselines

This folder holds the references for changes the user asks for after the port (M6-R3; docs/bevy/M6_NOTES.md §3). The answer key
(`build/oracle`, `docs/bevy/oracle-index.json`, `docs/bevy/cvc-tag*.txt`) never changes. It keeps proving that nothing drifted from
the frozen Lisp: replay, draw, cvc against `cvc-tag*.txt`, page-log-check, and stills against `frozen-dist`, all with the user's rulings
off. A new reference is a new file in this folder, never an edit of the key.

## The procedure

1. **Base.** Before the change, on its parent commit, build the tools and the page:
   `cd rs && cargo build --release -p duel-tools`, then `tools/port/build-web.sh duel-app dist/rs-base release`.
   For a change of rules, frame data, moves' params, the shared sim or the CPU, write the CPU-match reference (the old G2 `--cvc`
   regeneration):
   `rs/target/release/duel-tools cvc [--seed N] [--pairs P] --write docs/bevy/ref/cvc-<topic>.txt`.
   Without `--pairs` it plays G2's three matches, II IK KK at seed 7. `--pairs` takes any of
   `ii,ik,kk,kh,hk,hi,ih,hh,yk,ky,yi,iy,yh,hy,yy`. `--write` plays with every user ruling on (`Rulings::ALL`, as the page plays),
   so the baseline gates what the player gets (KK, KH and YK differ from the key's play); `--rulings none` writes the key's
   behaviour instead. The file starts with one `#` line naming the seed, the pairs, the rulings and the commit, and `--check`
   without `--rulings` follows that line (the key's `cvc-tag*.txt` have no such line: they check with the rulings off).
2. **Change**, then rebuild: `cargo build --release -p duel-tools` and
   `tools/port/build-web.sh duel-app dist/rs-new release`.
3. **Check.**
   - The CPU matches: `rs/target/release/duel-tools cvc <the same --seed / --pairs> --check docs/bevy/ref/cvc-<topic>.txt`
     prints `cvc OK` and exits 0. When the change is meant to move them, regenerate the file with `--write` (step 1's command on the
     new tree) and commit it with the change, in the same pass as its DEVLOG §.
   - The look (the old looks gate, for a change that must not move a pixel):
     `python3 tools/port/stills.py --base dist/rs-base --rust dist/rs-new [SCENE...] --jobs 3`. Every still must be byte-identical:
     the note says `base: bytes identical` (`base: DIFFER` exits 1). Both pages run `?stills`, the shipped page with the user's
     rulings on. The sheets in `build/port/stills/<scene>-<still>.png` read Base | New | diff x4, with stills.tsv as for the parity
     sheet. The scenarios are the looks gate's sixteen (`looks_scenarios()`, copied into stills.py, M6-R5). A change meant to move
     the look is judged on the sheets by eye, then by the user.
   - The data: after a hand edit of `rs/duel-data/data/*.json` (the JSON is the source once the extractor leaves `main`), run
     `rs/target/release/duel-tools repin-data`. It rewrites `rs/duel-data/data/manifest.json`'s counts and float checksum, and keeps
     `skipped_tuning`. Then run `rs/target/release/duel-tools check-data rs/duel-data/data`, which must print `check-data PASS`.
     The embedded copy changes only on the next build, so `check-data` with no DIR passes after a rebuild.
4. **Parity rows.** Run the key's gates (common.md's list) with the rulings off as always. A row that the requested change moves is
   retired with one line in `docs/bevy/PARITY_RETIRED.md` (row, date, change, DEVLOG §). From then on the gate commands name it
   among the rows they skip: a draw scene goes into `RETIRED` in `rs/duel-tools/src/draw.rs` with only the arrays the change moved,
   measured one at a time with `draw --check --unretire --arrays X` (it is still replayed whole and must report `allocs 0` /
   `draw_frame allocs 0`; every other array, its vpad reads and fixed inputs are still compared; it prints `draw RETIRED`), a still
   into `RETIRED` in `tools/port/stills.py` with its SSIM at retirement (key mode: rendered, kept in `--twice`'s byte check, held to
   that SSIM less 0.02 instead of 0.98), and a test's
   assertion is narrowed to what still holds, with a comment citing the DEVLOG §. First retired rows: DUEL_HITFEEL batch 1 (§886).

## Files

- `cvc-<topic>.txt`: a `duel-tools cvc --write` reference, one per change that needs one (none yet).
