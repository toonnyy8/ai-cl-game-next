#!/usr/bin/env python3
"""Lille Barro's base form (kit barro/base) on the core system: DUEL_LILLE_CORE §12 as data rows.

Regenerates the `barro` rows of rs/duel-data/data/{kits,moves}.json (idempotent: it drops every `barro` row first) and takes
`barro` out of kits.json `retired` and tuning.json `*RETIRED*`. Run from the repo root, then `duel-tools repin-data`.
Every number below is a starting knob [G] (the table's). Clip stand-ins are marked (STAND-IN).
"""
import copy, json, math, sys

D = "rs/duel-data/data/"
clips = json.load(open(D + "clips.json"))
kits = json.load(open(D + "kits.json"))
moves = json.load(open(D + "moves.json"))
tuning = json.load(open(D + "tuning.json"))
rate = tuning["*SP-COST-RATE*"]; cmin = tuning["*SP-COST-MIN*"]; cmax = tuning["*SP-COST-MAX*"]

LINE = lambda n: [1.0, 0.6, float(n), 1.2, 0.25, 0.0]       # an instant line: a capsule along the muzzle's aim (R3)
ARC = lambda reach, half: [0.0, float(reach), half, 0.2, 2.0, 0.0]
NEAR = lambda reach: [0.0, float(reach), 0.87, 0.2, 2.0, 0.0]


def speed(clip, s, mark="a"):
    f = clips[clip]["marks"][mark] * 60
    return round(f / s, 3)


def win(frm, to, dmg, vols, react, flags=(), hs=8, guard=14):
    return {"chip": None, "dmg": dmg, "flags": list(flags), "from": frm, "guard": guard, "hs": hs, "kb": 0.0, "min": None,
            "react": react, "seg": None, "steal": None, "stun": None, "to": to, "vols": vols}


def mv(name, kind, clip, s, a, r, whiff, hits, reach, track, *, clip2=None, callout=None, clip_speed=None, slide=0.0, flags=(),
       on_frame=(), params=None, hold=None, tick=None, release=None, adv=None):
    return {"a": a, "adv_block": adv, "armor_hits": 0, "blend": 0.0, "callout": callout, "cine": None, "clip": clip, "clip2": clip2,
            "clip_speed": clip_speed if clip_speed is not None else speed(clip, s), "cooldown": 0, "dmg": sum(h["dmg"] for h in hits),
            "enter": 0, "flags": list(flags), "hits": hits, "hold": hold, "id": f"barro/base/{name}", "kind": kind, "name": name,
            "on_frame": [list(x) for x in on_frame], "on_land": None, "params": params or {}, "planted": None, "r": r,
            "reach": float(reach), "release": release, "s": s, "slide": float(slide), "tick": tick, "track": float(track), "whiff": whiff}


RL = ["ranged", "no-close"]          # an instant line's flags (Hisagi's NS1 style)
SPEND = [(1, "BR-SPEND")]            # a segment that spends a pip: the move's frame 1
M = []

# ---- NA, SA (§12.1). The tells: J1 S 14.
M += [
    mv("lb-j1", "quick", "lb-q1", 14, 3, 12, 20, [win(14, 17, 26, [NEAR(1.5)], "flinch", hs=4, guard=8)], 1.5, 360, adv=-2),
    mv("lb-j2", "quick", "lb-q2", 7, 3, 13, 20, [win(7, 10, 22, [NEAR(1.5)], "flinch", hs=4, guard=8)], 1.5, 360, adv=-2),
    mv("lb-j3", "quick", "br-jab", 12, 3, 20, 28, [win(12, 15, 28, [NEAR(1.6)], "stagger", hs=4, guard=8)], 1.6, 360, adv=-2),
    # STAND-IN clip: the snap shot (lb-snap) has no clip row (deleted 2026-10-21); br-sk-l1 is the old stance shot
    mv("lb-sa", "quick", "br-sk-l1", 10, 2, 20, 32, [win(10, 12, 30, [LINE(8)], "stagger", RL)], 8, 20, flags=RL, adv=-2),
]

# ---- pointer 1 狙擊: the snap > the snipe (hold SP) > the second shot; AS1
M.append(mv("lb-n1a", "flash", "br-sk-l1", 18, 2, 22, 34, [win(18, 20, 30, [LINE(8)], "flinch", RL)], 8, 20, flags=RL, adv=-3,
            params={"ns-next": "lb-n1b", "sa": "lb-sa"}))      # STAND-IN clip (lb-snap)
for n, name, dmg, react in ((1, "lb-n1b", 60, "stagger"), (2, "lb-n1b2", 90, "stagger"), (3, "lb-n1b3", 120, "knockdown")):
    # whiff 34 + *WHIFF-ADD* flash 8 = the 42 f a whiff recovers (§12.2)
    M.append(mv(name, "flash", "br-sk-lc" if n == 1 else "br-sk-l1", 16, 2, 22, 34, [win(16, 18, dmg, [LINE(40)], react, RL)], 24, 20,
                clip2="br-sk-l1" if n > 1 else "br-sk-l1", flags=RL, adv=-3, callout="SNIPE" if n == 1 else None,
                clip_speed=speed("br-sk-l1", 16),
                params={"ns-next": "lb-n1c", "sa": "lb-sa"}, hold=[91, 91] if n == 1 else None,
                tick="BR-SNIPE-TICK" if n == 1 else None, release="BR-SNIPE-RELEASE" if n == 1 else None))
M.append(mv("lb-n1c", "flash", "br-sk-l1s", 12, 2, 30, 42, [win(12, 14, 90, [LINE(12)], "knockdown", RL)], 12, 20, flags=RL, adv=-3))
M.append(mv("lb-as1", "sp", "br-sk-jl1", 10, 2, 24, 36, [win(10, 12, 30, [LINE(6)], "flinch", RL)], 6, 20, flags=RL,
            params={"steal-fs": 30}))

# ---- pointer 2 槍鬥: HOSHA > TAISHA > SANREN; AS2 HIRENKYAKU
M.append(mv("lb-n2a", "flash", "br-sk-jl3", 18, 10, 16, 28,   # STAND-IN clip (lb-k-hosha has no clip row); the 5 m leap is `slide`
            [win(18, 20, 16, [LINE(3)], "flinch", RL), win(22, 24, 16, [LINE(3)], "flinch", RL), win(26, 28, 16, [LINE(3)], "flinch", RL)],
            3, 60, slide=5.0, flags=RL, callout="HOSHA", adv=-3, params={"ns-next": "lb-n2b", "sa": "lb-sa"}))
M.append(mv("lb-n2b", "flash", "br-sk-kl3", 16, 2, 24, 36, [win(16, 18, 60, [LINE(6)], "stagger", RL)], 6, 20, flags=RL,   # STAND-IN (lb-k-taisha)
            on_frame=[(1, "BR-BACK-3")] + SPEND, callout="TAISHA", adv=-3, params={"ns-next": "lb-n2c", "sa": "lb-sa"}))
M.append(mv("lb-n2c", "flash", "lb-sanren", 12, 22, 24, 36,
            [win(12, 14, 30, [LINE(8)], "flinch", RL), win(22, 24, 30, [LINE(8)], "flinch", RL), win(32, 34, 30, [LINE(8)], "knockdown", RL)],
            8, 20, clip_speed=speed("lb-sanren", 12, "s"), flags=RL, callout="SANREN", adv=-3,
            on_frame=SPEND + [(11, "BR-AIM"), (21, "BR-AIM"), (31, "BR-AIM")]))
M.append(mv("lb-as2", "sp", "lb-hiren", 20, 2, 30, 42, [win(20, 22, 70, [LINE(12)], "launch", RL)], 12, 20, flags=RL,
            on_frame=[(1, "BR-BACK-6")], callout="HIRENKYAKU"))

# ---- pointer 3 重揮: JUSHIN-NAGI > FURIOROSHI > REI-KYORI; AS3 the cleave and the point-blank shot
M.append(mv("lb-n3a", "flash", "br-f1", 18, 4, 21, 33, [win(18, 22, 48, [ARC(2.05, 1.309)], "stagger")], 2.05, 60, callout="JUSHIN-NAGI",
            adv=-3, params={"ns-next": "lb-n3b", "sa": "lb-sa"}))
M.append(mv("lb-n3b", "flash", "br-f2", 20, 4, 24, 36, [win(20, 24, 52, [ARC(2.05, 0.87)], "stagger")], 2.05, 60, callout="FURIOROSHI",
            on_frame=SPEND, adv=-3, params={"ns-next": "lb-n3c", "sa": "lb-sa"}))
M.append(mv("lb-n3c", "flash", "br-f3", 21, 5, 34, 46, [win(21, 26, 100, [ARC(2.15, 0.6)], "knockdown")], 2.15, 60, callout="REI-KYORI",
            on_frame=SPEND, adv=-3))
M.append(mv("lb-as3", "sp", "br-sk-kl1", 10, 3, 14, 24, [win(10, 13, 60, [ARC(2.1, 0.87)], "stagger")], 2.1, 60,   # STAND-IN clip (the cleave)
            params={"ns-next": "lb-as3b"}))
M.append(mv("lb-as3b", "sp", "br-f3", 20, 5, 34, 44, [win(20, 25, 110, [ARC(2.1, 0.6)], "knockdown")], 2.1, 60, on_frame=SPEND,
            callout="REI-KYORI"))

NAMES = {m["name"] for m in M}
SNIPE_VARIANTS = {"lb-n1b2", "lb-n1b3"}
SEGS = {"lb-j1": "na", "lb-j2": "na", "lb-j3": "na", "lb-sa": "sa"}
for m in M:
    if m["name"] not in SEGS:
        SEGS[m["name"]] = "as" if m["kind"] == "sp" else "ns"


def sp_price(m):
    dmg = sum(h["dmg"] for h in m["hits"])
    r = 5.0 * math.floor(dmg * rate * 1.0 / 5.0 + 0.5)
    return float(max(cmin, min(cmax, r)))


SP = {m["name"]: sp_price(m) for m in M if SEGS[m["name"]] in ("ns", "as") and m["name"] not in SNIPE_VARIANTS}

# ---- the kit (a copy of Rukia's Shikai's shape, fields overwritten)
k = copy.deepcopy(kits["kits"]["rukia"]["base"])
k.update({
    "absorb_sfx": None, "aura": None, "awaken_form": None, "awakening": None, "blade": None, "body": "lille", "burn": 0.0, "callout": None,
    "calm": True, "character": "barro", "cine": None, "clip_map": {}, "cls": {f"barro/base/{n}": c for n, c in sorted(SEGS.items())},
    "commands": {"q": "lb-j1"}, "cornered": 0.0, "cornered_max": 0.0, "duration": None, "enter_clips": [], "enter_hook": None,
    "exit_hook": None, "face": None, "form": "base", "form_name": "BASE", "gg_regen": 1.0, "grade": None, "hide": [],
    "hooks": {"dmg-mult": "BR-DMG-MULT", "hash": "BR-HASH", "hit": "BR-HIT"}, "hs_dmg": None, "inherit": None, "intro": "lb-intro",
    "intro_callout": "THE X-AXIS", "intro_weapon": None, "kikon_konpaku": 2, "l_after_j": None, "l_after_k": None, "lift": 0.0,
    "look_clips": {}, "meter": {"name": "PIPS", "max": 3}, "moves": sorted(f"barro/base/{n}" for n in NAMES), "mult": 1.0,
    "name": "LILLE", "open_s": None, "passives": [], "push_reach": None, "reishi": 1300, "reset_form": None, "respect_callout": None,
    "run": 8.5, "run_awaken": None, "run_clips": ["sh-run", "sh-skate-b", "sh-slide-r", "sh-slide-l"], "smear": None, "sp": SP,
    "stance": "lb-stance", "strings": [["lb-sa", "q", "lb-j2"], ["lb-j1", "q", "lb-j2"], ["lb-j2", "q", "lb-j3"]],
    "stun_tolerance": None, "swing_sfx": "whoosh-light", "taken": 1.0, "walk": 3.4, "weapon": "diagramm", "win": "lb-win",
    "core": {"as": ["lb-as1", "lb-as2", "lb-as3"], "as-by-press": [1, 2, 3], "kikon-cines": ["SOUL-BREAK-CINE"] * 3, "mult": 1.0,
             "ns": ["lb-n1a", "lb-n2a", "lb-n3a"], "ns-range": [[3.0, 8.0], [2.0, 6.0], None], "sa": "lb-sa",
             # STAND-IN stances: lb-kamae is the kneeling aim; pointers 2 and 3 have no stance clip yet (lb-stance, the idle)
             "stances": ["lb-kamae", "lb-stance", "lb-stance"]},
})
kits["kits"]["barro"] = {"base": k}
# UNRETIRE: drop `barro` from kits.json `retired` and tuning `*RETIRED*` once his meshes / SELECT card exist (every roster-driven scene,
# the gate's pairings and the draw / audio keys then change; see the hand-back of batch 1). Until then he starts by `?p1=barro` only.
UNRETIRE = False
if UNRETIRE:
    kits["retired"] = [x for x in kits["retired"] if x != "barro"]

moves = [x for x in moves if not x["id"].startswith("barro/")] + M
open(D + "moves.json", "w").write("[\n" + ",\n".join(json.dumps(x, separators=(",", ":")) for x in moves) + "\n]\n")
open(D + "kits.json", "w").write(json.dumps(kits, separators=(",", ":")) + "\n")
t = open(D + "tuning.json").read()
if UNRETIRE:
    t = t.replace('"*RETIRED*":["lille","senjumaru","barro"],', '"*RETIRED*":["lille","senjumaru"],')   # (one key a line)
open(D + "tuning.json", "w").write(t)
print("barro rows:", len(M), "moves; sp", SP)
