#!/usr/bin/env python3
"""Add glyphs to the HUD's baked atlas (rs/duel-data/data/hud-font/) without moving the ones there: new cells go into the free rows
below, so every old glyph keeps its uv (a full re-bake would move them all). The baker itself (faces, SDF, OFL) is lisp-archive's
tools/sdf-bake.py, read from git; its fonts are downloaded once into build/font-cache/ (git-ignored).

  uv run --no-project --with fonttools --with skia-pathops --with numpy python3 tools/port/font-add.py kj="狙槍" zh="久痛" bigkj="貫"
kj: the Mincho, body tier; bigkj: its display tier; zh: the sans. Characters already baked are skipped. Then rebuild (the atlas is embedded).
"""
import importlib.util, os, struct, subprocess, sys, tempfile
import numpy as np

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OUT = os.path.join(ROOT, "rs/duel-data/data/hud-font")
with tempfile.NamedTemporaryFile("wb", suffix=".py", delete=False) as t:
    t.write(subprocess.check_output(["git", "-C", ROOT, "show", "lisp-archive:tools/sdf-bake.py"]))
spec = importlib.util.spec_from_file_location("sdf_bake", t.name)
sb = importlib.util.module_from_spec(spec); spec.loader.exec_module(sb); os.unlink(t.name)
sb.CACHE = os.path.join(ROOT, "build/font-cache")
sb.fetch()

w = np.fromfile(os.path.join(OUT, "metrics.bin"), "<u2").tolist()
n, aw, ah, nf = w[2], w[3], w[4], w[8]
g0 = 16 + 4 * nf
rows = [w[g0 + 9 * i: g0 + 9 * i + 9] for i in range(n)]
atlas = np.fromfile(os.path.join(OUT, "atlas.r8"), np.uint8).reshape(ah, aw)
have = {(r[0], r[1]) for r in rows}
new = []
for a in sys.argv[1:]:
    tag, chars = a.split("=", 1)
    face, tier = {"kj": (2, 0), "bigkj": (2, 1), "zh": (3, 0)}[tag]
    chars = sorted({c for c in chars if c != " " and (ord(c), tier * 4 + face) not in have})
    if not chars:
        continue
    font = sb.load_face(face, set(chars))
    cmap, gs, hm, s = font.getBestCmap(), font.getGlyphSet(), font["hmtx"], (sb.DISPLAY_EM if tier else sb.BODY_EM) / font["head"].unitsPerEm
    for c in chars:
        assert ord(c) in cmap, f"{c} is not in {sb.FACES[face][2]}"
        p = sb.pathops.Path(); gs[cmap[ord(c)]].draw(p.getPen(glyphSet=gs)); p.simplify()
        fl = sb.Flatten(gs, sb.FLAT / s); p.draw(fl)
        cell, left, top = sb.sdf(fl.contours, s, sb.SPREAD)
        new.append((c, tier * 4 + face, cell, left, top, round(hm[cmap[ord(c)]][0] * s * 64)))
x, y, rowh = 0, max(r[3] + r[5] for r in rows) + 1, 0
for c, ft, cell, left, top, adv in sorted(new, key=lambda g: -g[2].shape[0]):
    h, cw = cell.shape
    if x + cw > aw:
        x, y, rowh = 0, y + rowh + 1, 0
    assert y + h <= ah, "the atlas is full: re-bake it"
    atlas[y:y + h, x:x + cw] = cell
    rows.append([ord(c), ft, x, y, cw, h, left & 0xFFFF, top & 0xFFFF, adv & 0xFFFF])
    x, rowh = x + cw + 1, max(rowh, h)
rows.sort(key=lambda r: r[1] * 65536 + r[0])
w[2] = len(rows)
np.array(w[:g0] + [v for r in rows for v in r], "<u2").tofile(os.path.join(OUT, "metrics.bin"))
atlas.tofile(os.path.join(OUT, "atlas.r8"))
print(f"{len(new)} glyphs added ({''.join(g[0] for g in new)}); rows used to {y + rowh} of {ah}")
