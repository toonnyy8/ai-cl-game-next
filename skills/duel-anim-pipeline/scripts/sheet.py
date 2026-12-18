"""The pose sheet: a clip written as sparse, named joint angles in degrees on game frames, compiled into a clips.json entry.

A sheet is the intermediate form between a motion plan (words) and a clip (68 floats a key): small enough for a cheap model to
write and for a reviewer to read, strict enough to fail loudly. See ../reference.md "The pose sheet".
"""
import json
import math
import os
import struct
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
DATA = Path(os.environ.get("DUEL_DATA_DIR") or ROOT / "rs/duel-data/data")
POSE_N, ROOT_AT = 68, 63
ROOT_KEYS = {"r": (63, 1.0), "u": (64, 1.0), "f": (65, 1.0), "yaw": (66, math.pi / 180), "pitch": (67, math.pi / 180)}
AXES = ("flex", "twist", "side")


class SheetError(Exception):
    """A sheet that cannot be compiled: the message names the key and the field."""


_cache = {}


def data(name):
    if name not in _cache:
        _cache[name] = json.loads((DATA / f"{name}.json").read_text())
    return _cache[name]


def joints():
    return [j["name"] for j in data("rig")["joints"]]


def tools_bin():
    for p in (os.environ.get("DUEL_TOOLS"), ROOT / "rs/target/fast/duel-tools", ROOT / "rs/target/release/duel-tools"):
        if p and Path(p).exists():
            return str(p)
    raise SheetError("no duel-tools binary: cd rs && cargo build --profile fast -p duel-tools (or set DUEL_TOOLS)")


def fk(body, weapon, clip=None, clip_json=None, speed=1.0):
    """duel-tools clip-fk: the clip's frames through the game's sampling and FK (the only source of positions here)."""
    a = [tools_bin(), "clip-fk", "--body", body, "--weapon", weapon, "--speed", repr(float(speed))]
    a += ["--clip", clip] if clip else ["--clip-json", str(clip_json)]
    env = {k: v for k, v in os.environ.items() if k != "DUEL_DATA_DIR"}
    r = subprocess.run(a + ["--data", str(DATA)], capture_output=True, text=True, env=env)
    if r.returncode:
        raise SheetError(r.stderr.strip().splitlines()[0] if r.stderr.strip() else "clip-fk failed")
    return json.loads(r.stdout)


def f32(x):
    """X as the shortest decimal that reads back as the same f32 (the data's floats are f32)."""
    y = struct.unpack("f", struct.pack("f", x))[0]
    for p in range(1, 10):
        s = float(f"{y:.{p}g}")
        if struct.unpack("f", struct.pack("f", s))[0] == y:
            return s
    return y


def move_of(sheet):
    mid = sheet.get("move")
    if not mid:
        return None
    for m in data("moves"):
        if m["id"] == mid:
            return m
    raise SheetError(f"move: no move {mid} in moves.json")


def speed_of(sheet):
    m = move_of(sheet)
    return float(m["clip_speed"]) if m else float(sheet.get("speed", 1.0))


def frame_of(src, frames, where):
    """SRC's `frame` as an index into a dump of FRAMES frames: a number (negative counts from the end) or "last"."""
    f = src.get("frame", 0)
    if f == "last":
        return frames - 1
    if isinstance(f, bool) or not isinstance(f, (int, float)):
        raise SheetError(f'{where}: frame {f!r}: a frame number or "last"')
    return min(int(f), frames - 1)


def _base_pose(src, sheet, prev, where):
    if src in (None, "prev"):
        if prev is None:
            raise SheetError(f"{where}: the first key needs a `from` (zero, enter, {{pose}}, {{clip, key}} or {{clip, frame}})")
        return list(prev)
    if src == "zero":
        return [0.0] * POSE_N
    if src == "enter":
        src = sheet.get("enter")
        if not src:
            raise SheetError(f"{where}: from enter, but the sheet has no `enter`")
    if isinstance(src, dict) and "pose" in src:
        p = data("poses").get(src["pose"])
        if p is None:
            raise SheetError(f"{where}: no pose {src['pose']} in poses.json")
        return list(p[:POSE_N])
    if isinstance(src, dict) and "clip" in src:
        c = data("clips").get(src["clip"])
        if c is None:
            raise SheetError(f"{where}: no clip {src['clip']} in clips.json")
        if "key" in src:
            if not -len(c["poses"]) <= src["key"] < len(c["poses"]):
                raise SheetError(f"{where}: clip {src['clip']} has {len(c['poses'])} keys")
            return list(c["poses"][src["key"]][:POSE_N])
        d = fk(sheet["body"], sheet["weapon"], clip=src["clip"], speed=src.get("speed", 1.0))
        return list(d["pose"][frame_of(src, d["frames"], where)])
    raise SheetError(f"{where}: bad `from` {src!r}")


def _apply(pose, sets, where):
    names, al = joints(), data("rig")["aliases"]
    for name, v in (sets or {}).items():
        if name == "root":
            for k, x in v.items():
                if k not in ROOT_KEYS:
                    raise SheetError(f"{where}: root has r, u, f (m), yaw, pitch (deg), not {k}")
                i, s = ROOT_KEYS[k]
                pose[i] = float(x) * s
            continue
        targets = al.get(name, [name])
        for t in targets:
            if t not in names:
                raise SheetError(f"{where}: no joint {t} (joints: {', '.join(names)}; groups: {', '.join(al)})")
            j = names.index(t)
            vals = dict(zip(AXES, v)) if isinstance(v, list) else v
            if isinstance(v, list) and len(v) != 3:
                raise SheetError(f"{where}: {name} is [flex, twist, side] in degrees")
            for ax, x in vals.items():
                if ax not in AXES:
                    raise SheetError(f"{where}: {name} has flex, twist, side, not {ax}")
                if x is None:
                    continue
                if abs(float(x)) > 1440:
                    raise SheetError(f"{where}: {name}.{ax} {x} deg: past four turns")
                pose[3 * j + AXES.index(ax)] = math.radians(float(x))


def compile_sheet(sheet):
    """SHEET (dict) -> a clips.json entry. Key frames are game frames at the move's clip_speed."""
    for k in ("clip", "body", "weapon", "keys"):
        if k not in sheet:
            raise SheetError(f"the sheet needs `{k}`")
    if sheet["body"] not in data("bodies") or sheet["weapon"] not in data("weapons"):
        raise SheetError(f"no body {sheet['body']} or weapon {sheet['weapon']} in the data")
    sp, keys = speed_of(sheet), sheet["keys"]
    if len(keys) < 2 or keys[0].get("f") != 0:
        raise SheetError("a clip has two keys or more and the first is at f 0")
    times, poses, snaps, prev = [], [], [], None
    for i, k in enumerate(keys):
        where = f"key {i} (f {k.get('f')})"
        if not isinstance(k.get("f"), (int, float)) or (times and k["f"] * sp / 60 < times[-1]):
            raise SheetError(f"{where}: `f` must not go back from key to key")
        pose = _base_pose(k.get("from"), sheet, prev, where)
        _apply(pose, k.get("set"), where)
        times.append(k["f"] * sp / 60)
        poses.append(pose)
        snaps.append(1.0 if k.get("snap") else 0.0)
        prev = pose
    marks = {n: float(f) * sp / 60 for n, f in (sheet.get("marks") or {}).items()}
    for n, t in marks.items():
        if not 0 <= t <= times[-1] + 1e-6:
            raise SheetError(f"marks.{n}: frame outside the clip")
    return {
        "dur": f32(times[-1]),
        "loop": True if sheet.get("loop") else None,
        "marks": {n: f32(t) for n, t in sorted(marks.items())},
        "poses": [[f32(x) for x in p] for p in poses],
        "snaps": snaps,
        "times": [f32(t) for t in times],
    }


def decompile(name, body, weapon, move=None, speed=1.0):
    """A shipped clip as a sheet (every channel that is not 0, in degrees): a starting point, or a library entry to read."""
    c, names = data("clips")[name], joints()
    sheet = {"clip": name, "body": body, "weapon": weapon}
    if move:
        sheet["move"] = move
    else:
        sheet["speed"] = speed
    sp = speed_of(sheet)
    sheet["loop"] = bool(c["loop"])
    sheet["marks"] = {n: round(t * 60 / sp, 3) for n, t in c["marks"].items()}
    keys, last = [], None
    for t, p, s in zip(c["times"], c["poses"], c["snaps"]):
        # The first key whole, the others as what changed from the key before: a sheet shows what moves.
        st = {}
        for j, n in enumerate(names):
            v = p[3 * j : 3 * j + 3]
            if (any(v) if last is None else v != last[3 * j : 3 * j + 3]):
                st[n] = [round(math.degrees(x), 4) for x in v]
        root = {k: round(p[i] / sc, 5) for k, (i, sc) in ROOT_KEYS.items() if (p[i] if last is None else p[i] != last[i])}
        if root:
            st["root"] = root
        k = {"f": round(t * 60 / sp, 4), "from": "zero" if last is None else "prev", "set": st}
        if s > 0.5:
            k["snap"] = True
        keys.append(k)
        last = p
    sheet["keys"] = keys
    return sheet


def dumps(sheet):
    """A sheet as text: one key a line, so a key is one line to read, to quote and to diff."""
    head = {k: v for k, v in sheet.items() if k != "keys"}
    rows = ",\n  ".join(json.dumps(k, ensure_ascii=False) for k in sheet["keys"])
    return json.dumps(head, indent=1, ensure_ascii=False)[:-2] + ',\n "keys": [\n  ' + rows + "\n ]\n}\n"


def install(sheet, data_dir=None):
    """Write the compiled clip into clips.json (then run `duel-tools repin-data`)."""
    p = Path(data_dir or DATA) / "clips.json"
    clips = json.loads(p.read_text())
    clips[sheet["clip"]] = compile_sheet(sheet)
    # The file's own layout: one clip a line, sorted by name, so a diff shows only the installed clip.
    rows = (json.dumps(k) + ":" + json.dumps(v, separators=(",", ":")) for k, v in sorted(clips.items()))
    p.write_text("{\n" + ",\n".join(rows) + "\n}\n")
    return p
