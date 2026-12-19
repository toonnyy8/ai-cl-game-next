#!/usr/bin/env python3
"""The clip pipeline's one command (skills/duel-anim-pipeline). Run with python3; every path is absolute or relative to the cwd.

  anim.py cell NODE_DIR [--drsi | --lead]   compile NODE_DIR/sheet.json, audit it, draw strip.png; prints the score line (the
                                   evaluator); --drsi prints `drsi.py record`'s arguments instead: record --cell C $(anim.py cell NODE --drsi).
                                   Every run is logged in NODE_DIR/runs.log; a plain run (the animator's) is refused past RUN_LIMIT;
                                   --drsi (the Body's record) and --lead (the Body's or the Director's check) are logged, never refused
  anim.py decompile CLIP --body B --weapon W [--move ID | --speed S]     a shipped clip as a sheet on stdout
  anim.py apart NODE_DIR...        how far apart loop clips (stances) read: pairwise joint and tip distance
  anim.py sheet NODE_DIR... -o PNG [--blind]   one contact sheet of several cells' strips, for one review call
                                   (--blind: titles replaced by letters, for testing a reviewer on known answers)
  anim.py install NODE_DIR         write the cell's clip into clips.json (then duel-tools repin-data)
  anim.py index DIR                DIR/*/sheet.json -> a pose index (clip, frame, note) on stdout: the library a brief quotes
  anim.py calibrate [--write]      the shipped clips through the audit: each check's distribution and pass rate
  anim.py vocab --body B --weapon W        what +30 degrees on each joint axis does, measured: the brief's vocabulary
  anim.py break NODE_DIR OUT_DIR   OUT_DIR/{flat,notell,twin}/sheet.json: the cell's clip with one known defect each, for free
                                   (labelled negatives: test a reviewer or a new check on them before trusting it)
"""
import argparse
import hashlib
import json
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import audit as A  # noqa: E402
import sheet as S  # noqa: E402


RUN_LIMIT = 4  # assets/cell_brief.md: an animator runs the evaluator at most four times a cell


def log_run(node, mode):
    """One `cell` run into NODE/runs.log (a line: cell, drsi, lead or refused). None, or why a plain run is refused."""
    log = Path(node) / "runs.log"
    if not Path(node).is_dir():
        return None
    n = log.read_text().split().count("cell") if log.exists() else 0
    refuse = mode == "cell" and n >= RUN_LIMIT
    with log.open("a") as f:
        f.write(("refused" if refuse else mode) + "\n")
    if refuse:
        return (f"run limit: this cell has had its {RUN_LIMIT} runs ({log}); stop now and write proposal.md with the last "
                "run's score and failed checks as printed")
    return None


def cell(node):
    """The evaluator: one attempt's sheet -> clip.json, audit.json, strip.png. Cached on the sheet's and the audit's hash."""
    node = Path(node)
    src = node / "sheet.json"
    if not src.exists():
        return {"cell": node.name, "fail_class": "shape", "error": "no sheet.json"}
    drawn = (Path(__file__).resolve().parent / "strip.py").read_bytes()
    key = hashlib.sha1(src.read_bytes() + A.version().encode() + drawn + (S.DATA / "manifest.json").read_bytes()).hexdigest()[:12]
    done = node / "audit.json"
    if done.exists() and json.loads(done.read_text()).get("key") == key:
        r = json.loads(done.read_text())
        return {"cell": node.name, "score": r["score"], "cached": True, "failed": [c["id"] for c in r["checks"] if c.get("ok") is False]}
    try:
        sh = json.loads(src.read_text())
        clip = S.compile_sheet(sh)
        (node / "clip.json").write_text(json.dumps(clip))
        r, d = A.audit_sheet(sh, clip, tmp=node)
    except json.JSONDecodeError as e:
        return {"cell": node.name, "fail_class": "shape", "error": f"sheet.json is not JSON: {e}"}
    except S.SheetError as e:
        return {"cell": node.name, "fail_class": "shape", "error": str(e)}
    import strip

    strip.draw(d, sh, S.move_of(sh), r).save(node / "strip.png")
    r["key"] = key
    done.write_text(json.dumps(r, indent=1))
    return {"cell": node.name, "score": r["score"], "failed": [c["id"] for c in r["checks"] if c.get("ok") is False]}


def apart(nodes):
    """Stances must read apart at a glance: the mean joint distance and the tip distance of every pair, at frame 0."""
    dumps = []
    for n in nodes:
        sh = json.loads((Path(n) / "sheet.json").read_text())
        dumps.append((Path(n).name, S.fk(sh["body"], sh["weapon"], clip_json=Path(n) / "clip.json", speed=S.speed_of(sh))))
    lim, rows = A.limits(), []
    for i in range(len(dumps)):
        for j in range(i + 1, len(dumps)):
            (a, da), (b, db) = dumps[i], dumps[j]
            jd = sum(math.dist(p, q) for p, q in zip(da["pos"][0], db["pos"][0])) / len(da["pos"][0])
            td = math.dist(da["tip"][0], db["tip"][0])
            rows.append({"pair": [a, b], "joints": round(jd, 3), "tip": round(td, 3), "ok": jd >= lim["apart_joints_min"] or td >= lim["apart_tip_min"]})
    return rows


def shipped():
    """(clip, body, weapon, move) of every move that plays a clip of clips.json directly, once per clip and speed."""
    kits, seen = S.data("kits")["kits"], set()
    for m in S.data("moves"):
        ch, form, _ = m["id"].split("/")
        k = kits.get(ch, {}).get(form)
        if not k or m["clip"] not in S.data("clips") or (m["clip"], m["clip_speed"]) in seen:
            continue
        seen.add((m["clip"], m["clip_speed"]))
        yield m["clip"], k["body"], k["weapon"], m


def calibrate(write):
    clips, n = S.data("clips"), len(S.joints()) + 1  # the joints' angles, then the root's r, u, f
    lo, hi = [0.0] * (3 * n), [0.0] * (3 * n)
    for c in clips.values():
        for p in c["poses"]:
            for i in range(3 * n):
                lo[i], hi[i] = min(lo[i], p[i]), max(hi[i], p[i])
    lim = A.limits()
    # Widened by a tenth of the span and 3 degrees: the shipped clips are the range, not its edge.
    lim["channel_range"] = [[round(a - 0.1 * (b - a) - 0.0524, 4), round(b + 0.1 * (b - a) + 0.0524, 4)] for a, b in zip(lo, hi)]
    if write:
        A.LIMITS.write_text(json.dumps(lim, indent=1) + "\n")
    vals, passed, total, raw = {}, {}, 0, {}
    for name, body, weapon, m in shipped():
        sh = {"clip": name, "body": body, "weapon": weapon, "move": m["id"]}
        try:
            d = S.fk(body, weapon, clip=name, speed=m["clip_speed"])
        except S.SheetError:
            continue
        total += 1
        if m["s"] >= 6:
            sh["tell"] = m["s"] - 3  # every shipped strike through tell_hold's measure: its raw numbers feed the floors below
        for c in A.judge(A.measure(d, clips[name], sh, m))["checks"]:
            if c["id"] in ("tell_hold", "trunk_release"):
                raw.setdefault(c["id"], []).append(c)
            vals.setdefault(c["id"], []).append(c["value"])
            passed[c["id"]] = passed.get(c["id"], 0) + bool(c["ok"])
    print(f"{total} shipped move clips, audit {A.version()}")
    for cid, xs in vals.items():
        xs = sorted(xs)
        q = [xs[min(len(xs) - 1, int(p * len(xs)))] for p in (0.05, 0.25, 0.5, 0.75, 0.95)]
        print(f"{cid:12} n {len(xs):3}  pass {passed[cid] / len(xs):4.0%}  p5 {q[0]:<8} p25 {q[1]:<8} p50 {q[2]:<8} p75 {q[3]:<8} p95 {q[4]}")
    # The floors of tell_hold (release_move_min) and trunk_release (trunk_turn_min / trunk_drop_min) come from these raw numbers
    # (release_move_min = the median of the S-2..S min step, trunk_*_min = the p25 of the strikes that move that channel at all). tell_hold's still side is hold_speed (the project's).
    for cid, key, label in (("tell_hold", "move_min", "S-2..S min step (m)"), ("trunk_release", "turn_deg", "pelvis turn S-3..S (deg)"), ("trunk_release", "drop", "pelvis drop S-3..S (m)")):
        xs = sorted(c[key] for c in raw.get(cid, []))
        if xs:
            print(f"  {label:26} n {len(xs):3}  p5 {xs[int(.05 * len(xs))]}  p10 {xs[int(.10 * len(xs))]}  p25 {xs[int(.25 * len(xs))]}  p50 {xs[len(xs) // 2]}")


def vocab(body, weapon):
    """Each joint axis turned +30 degrees from the zero pose: where the limb's end goes, in the fighter's own directions."""
    import tempfile

    names, zero = S.joints(), [0.0] * S.POSE_N
    kids = {n: [j["name"] for j in S.data("rig")["joints"] if j["parent"] == n] for n in names}

    def end(n):
        while kids[n]:
            n = kids[n][0]
        return n

    with tempfile.TemporaryDirectory() as t:
        def dump(pose):
            p = Path(t) / "c.json"
            p.write_text(json.dumps({"dur": 1.0, "loop": None, "marks": {}, "poses": [pose, pose], "snaps": [0.0, 0.0], "times": [0.0, 1.0]}))
            return S.fk(body, weapon, clip_json=p)

        base = dump(zero)
        for j, n in enumerate(names):
            e = end(n)
            for a, ax in enumerate(S.AXES):
                pose = list(zero)
                pose[3 * j + a] = math.radians(30)
                d = dump(pose)
                if ax == "twist" and n in ("pelvis", "spine", "chest"):
                    e = "shoulder-r"  # a turn of the trunk moves no end joint: read it off the right shoulder
                p, q = (d["tip"][0], base["tip"][0]) if e == "weapon-r" else (d["pos"][0][names.index(e)], base["pos"][0][names.index(e)])
                dv = {"right": p[0] - q[0], "up": p[1] - q[1], "forward": -(p[2] - q[2])}
                words = [f"{k if x > 0 else {'right': 'left', 'up': 'down', 'forward': 'back'}[k]} {abs(x):.2f}" for k, x in sorted(dv.items(), key=lambda kv: -abs(kv[1])) if abs(x) >= 0.02]
                what = "the weapon's tip" if e == "weapon-r" else e
                print(f"{n}.{ax} +30: {what} goes {', '.join(words[:2])} m" if words and e != n else f"{n}.{ax} +30: turns {n} in place")


def break_cell(node, out):
    """One known defect each, from a cell that passed: no rhythm (keys evenly spaced), no anticipation (the startup's keys
    dropped), twinned arms (the right arm's angles on the left)."""
    sh = json.loads((Path(node) / "sheet.json").read_text())
    clip = S.compile_sheet(sh)
    sp, names = S.speed_of(sh), S.joints()
    dense = {"clip": sh["clip"], "body": sh["body"], "weapon": sh["weapon"], "loop": bool(sh.get("loop")), "marks": sh.get("marks", {}), "keys": []}
    for k in ("move", "speed", "enter", "striker", "role", "aim", "tip_at", "frames"):
        if k in sh:
            dense[k] = sh[k]
    for t, p, sn in zip(clip["times"], clip["poses"], clip["snaps"]):
        st = {n: [round(math.degrees(x), 3) for x in p[3 * j : 3 * j + 3]] for j, n in enumerate(names)}
        st["root"] = {k: round(p[i] / sc, 5) for k, (i, sc) in S.ROOT_KEYS.items()}
        dense["keys"].append({"f": round(t * 60 / sp, 3), "from": "zero", "set": st, **({"snap": True} if sn > 0.5 else {})})
    keys, last = dense["keys"], dense["keys"][-1]["f"]
    s_f = (S.move_of(sh) or {}).get("s") or dense["marks"].get("s") or last / 2
    made = {
        "flat": [{**k, "f": round(i * last / (len(keys) - 1), 3)} for i, k in enumerate(keys)],
        "notell": [k for k in keys if k["f"] == 0 or k["f"] >= s_f - 1],
        "twin": [{**k, "set": {**k["set"], **{n.replace("-r", "-l"): k["set"][n] for n in names if n.endswith("-r") and "arm" in n}}} for k in keys],
    }
    for how, ks in made.items():
        if len(ks) < 2:
            continue
        d = Path(out) / how
        d.mkdir(parents=True, exist_ok=True)
        (d / "sheet.json").write_text(S.dumps({**dense, "keys": ks}))
        print(json.dumps({"defect": how, **cell(d)}))


def index(root):
    for p in sorted(Path(root).glob("*/sheet.json")):
        sh = json.loads(p.read_text())
        for k in sh["keys"]:
            if k.get("note"):
                print(json.dumps({"from": {"clip": sh["clip"], "frame": k["f"], "speed": S.speed_of(sh)}, "body": sh["body"], "note": k["note"]}, ensure_ascii=False))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    sub.add_parser("install").add_argument("node")
    p = sub.add_parser("cell")
    p.add_argument("node")
    p.add_argument("--drsi", action="store_true")
    p.add_argument("--lead", action="store_true", help="the Body's or the Director's run: logged, not counted against RUN_LIMIT")
    for name in ("apart", "sheet"):
        p = sub.add_parser(name)
        p.add_argument("nodes", nargs="+")
        if name == "sheet":
            p.add_argument("-o", required=True)
            p.add_argument("--blind", action="store_true")
    p = sub.add_parser("decompile")
    p.add_argument("clip")
    p.add_argument("--body", required=True)
    p.add_argument("--weapon", required=True)
    p.add_argument("--move")
    p.add_argument("--speed", type=float, default=1.0)
    sub.add_parser("index").add_argument("dir")
    sub.add_parser("calibrate").add_argument("--write", action="store_true")
    p = sub.add_parser("vocab")
    p.add_argument("--body", required=True)
    p.add_argument("--weapon", required=True)
    p = sub.add_parser("break")
    p.add_argument("node")
    p.add_argument("out")
    a = ap.parse_args()
    if a.cmd == "cell":
        refused = log_run(a.node, "drsi" if a.drsi else "lead" if a.lead else "cell")
        if refused:
            print(refused, file=sys.stderr)
            return 3
        r = cell(a.node)
        if a.drsi:
            # The arguments of `drsi.py record --cell C`, so the recorded score is the measured one and no hand copies it.
            import shlex

            print(f"--score {r['score']}" if "score" in r else f"--fail-class {r['fail_class']} --error {shlex.quote(r['error'])}")
            return 0
        print(json.dumps(r, ensure_ascii=False))
        return 1 if "fail_class" in r else 0
    if a.cmd == "decompile":
        print(S.dumps(S.decompile(a.clip, a.body, a.weapon, a.move, a.speed)), end="")
    elif a.cmd == "apart":
        rows = apart(a.nodes)
        print(json.dumps(rows, indent=1))
        return 0 if all(r["ok"] for r in rows) else 1
    elif a.cmd == "sheet":
        import strip

        strip.contact(a.nodes, a.blind).save(a.o)
        print(a.o)
    elif a.cmd == "install":
        sh = json.loads((Path(a.node) / "sheet.json").read_text())
        print(f"{S.install(sh)}: {sh['clip']} written; now: rs/target/fast/duel-tools repin-data")
    elif a.cmd == "index":
        index(a.dir)
    elif a.cmd == "calibrate":
        calibrate(a.write)
    elif a.cmd == "vocab":
        vocab(a.body, a.weapon)
    elif a.cmd == "break":
        break_cell(a.node, a.out)
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except S.SheetError as e:
        sys.exit(f"anim.py: {e}")
