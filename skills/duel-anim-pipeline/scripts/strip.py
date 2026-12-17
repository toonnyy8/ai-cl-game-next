"""The strip: a clip as one still a reviewer can judge coarsely, drawn from clip-fk's frames (no browser, about 0.1 s).

Three rows (SIDE, FRONT, CAM: the match camera's side of the fighter) of the same frames, the active frames boxed, the hit
volume's end ticked on the side row, and a PATH panel: the striker's trail with a dot a frame (close dots slow, far dots fast)
over its speed bars, so the rhythm reads in a still. Right limbs red, left limbs blue, the weapon green: left / right and
front / back are the axes a vision model reads worst (../reference.md "What the reviewer is good at"), so they are labelled.
"""
import json
import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

CELL, PATH_W, HEAD, PAD = 170, 260, 34, 8
INK, RIGHT, LEFT, BLADE, HIT, GRID = (28, 28, 32), (176, 52, 44), (44, 92, 168), (24, 120, 70), (214, 40, 40), (205, 205, 205)
_AZ, _EL = math.radians(30), math.radians(18)
VIEWS = {
    # name: (screen right, screen up, toward the camera) as world vectors; the fighter faces -z, x is its right.
    "SIDE": ((0, 0, -1), (0, 1, 0), (1, 0, 0)),
    "FRONT": ((-1, 0, 0), (0, 1, 0), (0, 0, -1)),
    "CAM": (
        (math.cos(_AZ), 0, -math.sin(_AZ)),
        (-math.sin(_EL) * math.sin(_AZ), math.cos(_EL), -math.sin(_EL) * math.cos(_AZ)),
        (math.sin(_AZ) * math.cos(_EL), math.sin(_EL), math.cos(_AZ) * math.cos(_EL)),
    ),
}
NOTE = {"SIDE": "SIDE  front ->", "FRONT": "FRONT  (its right is on your left)", "CAM": "CAM  from behind, its right"}


def _font(n):
    try:
        return ImageFont.load_default(size=n)
    except TypeError:
        return ImageFont.load_default()


def _dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def pick_frames(n, win, k=8):
    """K frames to show: the ends, the hit and its lead-in when there is a window, the rest spread evenly."""
    want = {0, n - 1}
    if win:
        s, t = win
        want |= {max(0, s - 3), max(0, s - 1), s, min(n - 1, max(s, t - 1)), s // 2}
    i = 0
    while len(want) < min(k, n):
        want.add(round(i * (n - 1) / (k - 1)) if i < k else min(n - 1, i - k))
        i += 1
    return sorted(want)[:k]


def _bones(d, rig_parents):
    names = d["joints"]
    out = []
    for j, n in enumerate(names):
        p = rig_parents[n]
        if p is not None and not n.startswith("weapon"):
            out.append((names.index(p), j, RIGHT if n.endswith("-r") else LEFT if n.endswith("-l") else INK))
    return out


def _figure(dr, d, f, view, ox, oy, sc, bones):
    right, up, cam = VIEWS[view]
    P = lambda p: (ox + sc * _dot(p, right), oy - sc * _dot(p, up))
    pos = d["pos"][f]
    segs = [(_dot(pos[a], cam) + _dot(pos[b], cam), pos[a], pos[b], col, max(3, int(sc * 0.085))) for a, b, col in bones]
    segs.append((_dot(d["base"][f], cam) + _dot(d["tip"][f], cam), d["base"][f], d["tip"][f], BLADE, max(2, int(sc * 0.035))))
    head = pos[d["joints"].index("head")]
    hc = [head[0], head[1] + 0.11, head[2]]
    drawn = False
    for depth, a, b, col, w in sorted(segs, key=lambda s: s[0]):
        if not drawn and depth > 2 * _dot(hc, cam):
            x, y = P(hc)
            r = sc * 0.11
            dr.ellipse((x - r, y - r, x + r, y + r), fill=INK)
            drawn = True
        dr.line((*P(a), *P(b)), fill=col, width=w)
    if not drawn:
        x, y = P(hc)
        r = sc * 0.11
        dr.ellipse((x - r, y - r, x + r, y + r), fill=INK)


def draw(d, sheet, move=None, audit=None, k=8):
    """One clip's strip as a PIL image."""
    import sheet as S

    n = d["frames"]
    win = None
    if move and move["hits"]:
        win = (min(move["hits"][0]["from"], n - 1), min(move["hits"][0]["to"], n))
    frames = pick_frames(n, win, k)
    parents = {j["name"]: j["parent"] for j in S.data("rig")["joints"]}
    bones = _bones(d, parents)
    pts = [p for f in frames for p in d["pos"][f]] + [q for f in frames for q in (d["tip"][f], d["base"][f])]
    # One scale for every panel and one centre a view, from the shown frames' extent: a lunge or a crouch shows as movement
    # across the cells, and a long reach does not shrink the figure more than it must.
    ext = {v: (min(_dot(p, VIEWS[v][0]) for p in pts), max(_dot(p, VIEWS[v][0]) for p in pts)) for v in VIEWS}
    span = max(max(b - a for a, b in ext.values()) + 0.2, max(p[1] for p in pts) + 0.3, 1.8)
    mid = {v: (a + b) / 2 for v, (a, b) in ext.items()}
    sc = (CELL - 2 * PAD) / span
    w, h = len(frames) * CELL + PATH_W, HEAD + 3 * CELL
    im = Image.new("RGB", (w, h), "white")
    dr, small, big = ImageDraw.Draw(im), _font(12), _font(15)
    title = f"{sheet['clip']}  f0-f{n - 1}"
    if move:
        title += f"   {move['name']}: S {move['s']} / A {move['a']} / R {move['r']}"
    if audit:
        bad = [c["id"] for c in audit["checks"] if c.get("ok") is False]
        title += f"   audit {audit['score']:.2f}" + (f"  failed: {', '.join(bad)}" if bad else "")
    dr.text((PAD, 8), title, fill=INK, font=big)
    for r, view in enumerate(VIEWS):
        y0 = HEAD + r * CELL
        floor = y0 + CELL - 22
        dr.line((0, floor, len(frames) * CELL, floor), fill=GRID, width=1)
        dr.text((PAD, y0 + 2), NOTE[view], fill=(120, 120, 120), font=small)
        for c, f in enumerate(frames):
            x0 = c * CELL
            active = bool(win) and win[0] <= f < max(win[1], win[0] + 1)
            _figure(dr, d, f, view, x0 + CELL / 2 - sc * mid[view], floor, sc, bones)
            if active:
                dr.rectangle((x0 + 1, y0 + 1, x0 + CELL - 2, y0 + CELL - 2), outline=HIT, width=2)
            if view == "SIDE":
                dr.text((x0 + PAD, floor + 4), f"f{f}" + ("  HIT" if active else ""), fill=HIT if active else INK, font=small)
                if active and move["hits"][0]["vols"]:
                    vol = move["hits"][0]["vols"][0]
                    edge = (vol[2] + vol[4]) if vol[0] > 0.5 else vol[1]
                    ex = x0 + CELL / 2 - sc * mid[view] + sc * edge
                    if ex < x0 + CELL:
                        dr.line((ex, floor - 0.35 * CELL, ex, floor), fill=HIT, width=1)
    # PATH: the striker's trail from the side, then its speed a frame.
    x0, striker = len(frames) * CELL, sheet.get("striker", "tip")
    trail = d["tip"] if striker == "tip" else [f[d["joints"].index(striker)] for f in d["pos"]]
    dr.line((x0, HEAD, x0, h), fill=GRID, width=1)
    dr.text((x0 + PAD, HEAD + 2), f"PATH of the {striker}, side: a dot a frame", fill=(120, 120, 120), font=small)
    ps = (PATH_W - 2 * PAD) / span
    cx, cy = x0 + PATH_W / 2, HEAD + 2 * CELL - 30
    dr.line((x0 + PAD, cy, x0 + PATH_W - PAD, cy), fill=GRID, width=1)
    q = [(cx - ps * p[2], cy - ps * p[1]) for p in trail]
    dr.line(q, fill=(170, 170, 170), width=1)
    for f, (x, y) in enumerate(q):
        col = HIT if win and win[0] <= f < max(win[1], win[0] + 1) else (INK if not win or f < win[0] else LEFT)
        dr.ellipse((x - 2.5, y - 2.5, x + 2.5, y + 2.5), fill=col)
    v = [0.0] + [math.dist(trail[f], trail[f - 1]) for f in range(1, n)]
    top, by, bw = max(max(v), 1e-3), h - 20, (PATH_W - 2 * PAD) / n
    dr.text((x0 + PAD, by - CELL + 34), f"speed a frame (peak {top:.2f} m)", fill=(120, 120, 120), font=small)
    for f, x in enumerate(v):
        col = HIT if win and win[0] <= f < max(win[1], win[0] + 1) else (INK if not win or f < win[0] else LEFT)
        bx = x0 + PAD + f * bw
        dr.rectangle((bx, by - (CELL - 60) * x / top, bx + max(1, bw - 1), by), fill=col)
    dr.text((x0 + PAD, by + 3), "black startup, red active, blue recovery", fill=(120, 120, 120), font=small)
    return im


def contact(nodes, blind=False):
    """Several cells' strip.png stacked into one image (three read well; more shrink past the labels). BLIND: the titles
    (clip name, audit) cut off and a letter put in their place, for testing a reviewer on strips whose answer is known."""
    ims = [Image.open(Path(n) / "strip.png") for n in nodes]
    if blind:
        for i, im in enumerate(ims):
            ImageDraw.Draw(im).rectangle((0, 0, im.width, HEAD - 1), fill="white")
            ImageDraw.Draw(im).text((PAD, 8), f"clip {chr(65 + i)}", fill=INK, font=_font(15))
    out = Image.new("RGB", (max(i.width for i in ims), sum(i.height for i in ims) + 4 * (len(ims) - 1)), (90, 90, 90))
    y = 0
    for i in ims:
        out.paste(i, (0, y))
        y += i.height + 4
    return out


if __name__ == "__main__":
    import sys

    import sheet as S

    # python3 strip.py CLIP BODY WEAPON [MOVE-ID] OUT.png: a shipped clip's strip (the calibration set's pictures).
    a = sys.argv[1:]
    mv = next((m for m in S.data("moves") if m["id"] == a[3]), None) if len(a) > 4 else None
    dump = S.fk(a[1], a[2], clip=a[0], speed=mv["clip_speed"] if mv else 1.0)
    draw(dump, {"clip": a[0]}, mv).save(a[-1])
    print(json.dumps({"frames": dump["frames"], "out": a[-1]}))
