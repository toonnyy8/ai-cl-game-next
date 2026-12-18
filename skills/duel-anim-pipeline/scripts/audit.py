"""The audit: what a script can measure about a clip, so no model is paid to look for it.

`measure` turns clip-fk's frames into raw values; `judge` holds them against limits.json (set from the shipped clips' own
distribution: `anim.py calibrate`). A check added here after a reviewer finds the same defect twice is the pipeline's main
saving: see ../SKILL.md "Promote". Checks and limits: ../reference.md "The audit".
"""
import hashlib
import json
import math
from pathlib import Path

import sheet as S

HERE = Path(__file__).resolve().parent
LIMITS = HERE / "limits.json"
FEET = ("foot-r", "foot-l")
ARMS = (("upper-arm-r", "upper-arm-l"), ("lower-arm-r", "lower-arm-l"), ("hand-r", "hand-l"))
# id: (weight, what a failure means, in the words a brief can carry)
CHECKS = {
    "reach": (3, "the striker's farthest point in the active frames is not within the limit of the hit volume's end"),
    "joint_range": (3, "a joint angle or a root offset is outside what any shipped clip uses (hyperextension; reach bought by sliding the root)"),
    "floor": (3, "a joint goes under the floor"),
    "peak_on_hit": (1, "the striker's fastest frame is not in [S-4, last active]: the release does not land on the hit"),
    "rhythm": (2, "the release (S-3..S) is not fast enough against the startup's mean speed: no slow charge, sudden release"),
    "tell": (2, "an opener without a held anticipation (3 frames or more nearly still inside the startup, in a pose away from frame 0's)"),
    "link": (2, "frame 0 is not the pose the clip is entered from: the limbs flash across on the first frame"),
    "loop_seam": (2, "a loop whose last key is not its first"),
    "settle": (1, "the recovery's fastest frame outruns the release: the return to guard competes with the hit"),
    "jump": (1, "a joint moves faster in one frame, away from the hit, than shipped clips do: a missing in-between or a flip"),
    "foot_slide": (1, "a planted foot slides"),
    "twinning": (1, "the arms mirror each other for most of the clip"),
    "root_yaw": (1, "the root yaws near a full turn inside the clip: it unwinds through the next clip's blend"),
    "tip_floor": (1, "the weapon's tip goes under the floor"),
}


def version():
    h = hashlib.sha1(Path(__file__).read_bytes() + LIMITS.read_bytes())
    return h.hexdigest()[:8]


def limits():
    return json.loads(LIMITS.read_text())


def _d(a, b):
    return math.dist(a, b)


def _hd(a, b):
    return math.hypot(a[0] - b[0], a[2] - b[2])


def hit_window(move, frames):
    """(S, last active + 1) of the move's first window, inside the clip; None without one."""
    if not move or not move["hits"]:
        return None
    h = move["hits"][0]
    return min(h["from"], frames - 1), min(h["to"], frames)


def measure(d, clip, sheet, move=None, enter=None):
    """Raw values by check id; None where a check does not apply. D clip-fk's dump, ENTER the dump frame the clip starts from."""
    names, n = d["joints"], d["frames"]
    ji = names.index
    strike = d["tip"] if sheet.get("striker", "tip") == "tip" else [f[ji(sheet["striker"])] for f in d["pos"]]
    v = [0.0] + [_d(strike[f], strike[f - 1]) for f in range(1, n)]
    body = [0.0] + [max(_d(a, b) for a, b in zip(d["pos"][f], d["pos"][f - 1])) for f in range(1, n)]
    win, out = hit_window(move, n), dict.fromkeys(CHECKS)
    flags = set(move["flags"]) | set(move["hits"][0]["flags"]) if win else set()
    if win and move["hits"][0]["vols"] and "ranged" not in flags:
        vol = move["hits"][0]["vols"][0]
        cap = vol[0] > 0.5
        art = max((-strike[f][2] if cap else math.hypot(strike[f][0], strike[f][2])) for f in range(win[0], max(win[1], win[0] + 1)))
        out["reach"] = {"value": round(art - ((vol[2] + vol[4]) if cap else vol[1]), 3), "art": round(art, 3)}
    if win:
        s, t = win
        peak = max(range(1, n), key=lambda f: v[f])
        out["peak_on_hit"] = {"value": peak, "from": s - 4, "to": max(s, t - 1)}
        if s >= 10:
            charge = sum(v[1 : s - 3]) / max(1, s - 4)
            out["rhythm"] = {"value": round(max(v[max(1, s - 3) : s + 1]) / max(charge, 1e-4), 2), "peak": round(max(v[s - 3 : s + 1]), 3)}
        if s >= 10 and t < n - 1:
            # Promoted 2026-12-17 from the pilot's review ("the recovery is faster than the strike", named on two clips).
            out["settle"] = {"value": round(max(v[t:]) / max(max(v[max(1, s - 3) : s + 1]), 1e-4), 2)}
        if sheet.get("role") == "opener" or (sheet.get("role") is None and s >= 14):
            # Held, and held somewhere: nearly still, in a pose away from the one the clip starts in (standing in the stance
            # until the release is not a tell).
            eps, away, run, best = limits()["hold_speed"], limits()["hold_away"], 0, 0
            for f in range(2, s - 1):
                moved = max(_d(a, b) for a, b in zip(d["pos"][f], d["pos"][0]))
                run = run + 1 if body[f] < eps and moved >= away else 0
                best = max(best, run)
            out["tell"] = {"value": best}
    if enter is not None:
        out["link"] = {"value": round(max(_d(a, b) for a, b in zip(d["pos"][0], enter)), 3)}
    if clip["loop"]:
        out["loop_seam"] = {"value": round(max(abs(a - b) for a, b in zip(clip["poses"][0], clip["poses"][-1])), 5)}
    quiet = [f for f in range(1, n) if not win or not win[0] - 4 <= f <= win[1] + 2]
    out["jump"] = {"value": round(max((body[f] for f in quiet), default=0.0), 3)}
    out["floor"] = {"value": round(min(p[1] for f in d["pos"] for p in f), 3)}
    out["tip_floor"] = {"value": round(min(p[1] for p in d["tip"]), 3)}
    slide = 0.0
    for foot in FEET:
        j = ji(foot)
        lo = min(f[j][1] for f in d["pos"])
        for f in range(1, n):
            a, b = d["pos"][f - 1][j], d["pos"][f][j]
            if a[1] <= lo + 0.02 and b[1] <= lo + 0.02:
                slide = max(slide, _hd(a, b))
    out["foot_slide"] = {"value": round(slide, 3)}
    twin = 0
    for f in d["pos"]:
        r, l = f[ji("shoulder-r")], f[ji("shoulder-l")]
        ax = [a - b for a, b in zip(r, l)]
        k = math.sqrt(sum(x * x for x in ax)) or 1.0
        ax, mid = [x / k for x in ax], [(a + b) / 2 for a, b in zip(r, l)]
        dist = 0.0
        for jr, jl in ARMS:
            p = f[ji(jl)]
            dot = sum((p[i] - mid[i]) * ax[i] for i in range(3))
            dist += _d(f[ji(jr)], [p[i] - 2 * dot * ax[i] for i in range(3)])
        twin += dist / len(ARMS) < limits()["twin_dist"]
    out["twinning"] = {"value": round(twin / n, 2)}
    out["root_yaw"] = {"value": round(max(abs(math.degrees(p[66])) for p in d["pose"]), 1)}
    rng, bad = limits()["channel_range"], []
    for p in clip["poses"]:
        for i, x in enumerate(p[:66]):
            lo, hi = rng[i]
            if not lo <= x <= hi:
                bad.append(f"{names[i // 3]}.{S.AXES[i % 3]} {math.degrees(x):.0f} deg" if i < 63 else f"root.{'ruf'[i - 63]} {x:.2f} m")
    out["joint_range"] = {"value": len(set(bad)), "channels": sorted(set(bad))[:8]}
    return out


def _ok(cid, m, lim):
    x = m["value"]
    return {
        "reach": lambda: abs(x) <= lim["reach_tol"],
        "peak_on_hit": lambda: m["from"] <= x <= m["to"],
        "rhythm": lambda: x >= lim["rhythm_min"],
        "tell": lambda: x >= lim["tell_frames"],
        "settle": lambda: x <= lim["settle_max"],
        "link": lambda: x <= lim["link_max"],
        "loop_seam": lambda: x <= 1e-4,
        "jump": lambda: x <= lim["jump_max"],
        "floor": lambda: x >= -lim["floor_tol"],
        "tip_floor": lambda: x >= -lim["tip_floor_tol"],
        "foot_slide": lambda: x <= lim["foot_slide_max"],
        "twinning": lambda: x <= lim["twin_frac_max"],
        "root_yaw": lambda: x <= lim["root_yaw_max"],
        "joint_range": lambda: x == 0,
    }[cid]()


def judge(vals, skip=None):
    """The checks, each ok / failed / skipped, and the score: the passed weight over the applicable weight (0.01 at least)."""
    lim, skip, rows, got, of = limits(), skip or {}, [], 0, 0
    for cid, (w, why) in CHECKS.items():
        m = vals.get(cid)
        if m is None:
            continue
        if cid in skip:
            rows.append({"id": cid, "skipped": skip[cid], **m})
            continue
        ok = _ok(cid, m, lim)
        rows.append({"id": cid, "ok": ok, **m, **({} if ok else {"means": why})})
        of += w
        got += w * ok
    return {"version": version(), "score": round(max(0.01, got / of), 4) if of else 0.01, "checks": rows}


def audit_sheet(sheet, clip, d=None, tmp=None):
    """SHEET and its compiled CLIP -> the audit (and the dump it measured). TMP: where the clip JSON may be written for clip-fk."""
    move = S.move_of(sheet)
    if d is None:
        p = Path(tmp or ".") / "clip.json"
        p.write_text(json.dumps(clip))
        d = S.fk(sheet["body"], sheet["weapon"], clip_json=p, speed=S.speed_of(sheet))
    enter, e = None, sheet.get("enter")
    if isinstance(e, dict) and "clip" in e:
        # A `key` here was read as frame 0 (the link check then measured the wrong pose): name a frame, or "last".
        if "key" in e:
            raise S.SheetError('enter: {clip, frame} (a number, or "last"); `key` is for a key\'s `from` only')
        ed = S.fk(sheet["body"], sheet["weapon"], clip=e["clip"], speed=e.get("speed", 1.0))
        enter = ed["pos"][S.frame_of(e, ed["frames"], "enter")]
    skip = sheet.get("skip") or {}
    if any(not isinstance(v, str) or len(v) < 8 for v in skip.values()):
        raise S.SheetError("skip: {check id: the reason, a sentence}; a skipped check is reported, never silent")
    return judge(measure(d, clip, sheet, move, enter), skip), d
