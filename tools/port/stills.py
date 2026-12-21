#!/usr/bin/env python3
"""tools/port/stills.py — Lisp | Rust stills sheets (docs/bevy/M3A_NOTES.md §9; the M3a plan's Task 9), and Rust BASE | Rust NEW
(M6-R3, docs/bevy/ref/README.md).

  python3 tools/port/stills.py [SCENE...] [--rust DIST] [--lisp DIST | --base DIST] [--out DIR] [--reuse-lisp] [--twice] [--jobs N]
  python3 tools/port/stills.py --selftest [--rust DIST]   (the copy below equals tests/style-gates.py's while it exists; --base of
                                                          a 2-still scene against the same dist is byte-identical)

SCENE: a scenario of the looks gate (looks_scenarios(), a copy of tests/style-gates.py's since M6, M6-R5); default the sixteen of M5 (the twelve of M4a, then cvc-yk and cine-yama, then practice / practice-phone):
menus, cvc-ii (alias 2006), cvc-ik (alias 2005), cvc-kh, cvc-hk, cine-ken, cine-ko, cine-ichigo, fx-a, mobile, cine-hisagi and
sheet-hisagi (M4a-R10, defined here), cvc-yk (Yamamoto's fight) and cine-yama (M4b-R10, defined here: his eight cinematics), practice
and practice-phone (M5 Task 10, defined here: PRACTICE's fight, its pause panel and the phone's ∞ tab). Each is rendered from the frozen dist (--lisp, default
$ORACLE/frozen-dist, ORACLE defaulting to build/oracle) and the Rust dist (--rust, default dist/rs-release) under `run.mjs --fixed-dt
16.666667` at the looks gate's size (640x360; mobile 390x844 with its own `--mobile --dpr 1`), from the same script, key and touch
steps kept on both sides (since M3b Task 10: both pages have the keyboard and the deck; M3a's table was made without the keys). The
Rust page runs with `?stills&lisp` (RUN_QUERY; `lisp` turns the user's rulings off, as for every key check): the title boot with the frozen page's title frames (run.mjs's alignment; the default page
runs no catch-up since Task 9b's fix round 1, M3B_NOTES §9b). Output in build/port/stills/: lisp/ and rust/ (the
stills and logs), one sheet per still (<scene>-<still>.png: Lisp | Rust | diff x4, the SSIM on top) and stills.tsv (scene, still,
SSIM, max channel diff, pixels that differ, note). --reuse-lisp keeps the reference side's stills from an earlier run; --twice renders the
Rust side a second time into rust2/ and checks every still byte for byte (the page's determinism). --out: another output directory
(default build/port/stills; --reuse-lisp then reads the reference stills from it).
--base DIST (M6-R3, the old looks gate for a change the user asks for after the port): the reference side is the Rust dist BASE
(rust-base/, built before the change) instead of the frozen dist, both pages run `?stills` (the shipped page, the user's rulings on),
the sheets read Base | New, and every still must be byte-identical to BASE's (note `base: bytes identical`, else `base: DIFFER`, exit 1).
RETIRED (key mode): a still a requested change moved (docs/bevy/PARITY_RETIRED.md) is not held to SSIM 0.98 against the frozen page but
to its own SSIM at retirement less FLOOR (0.02): below that it is noted `BELOW FLOOR` (exit 1), so a retired still that breaks (a black
frame, a missing fighter) still fails.

SSIM: Wang et al. 2004 on the luma (BT.601), an 11 x 11 Gaussian window (sigma 1.5), K1 0.01, K2 0.03, L 255, the mean over the
image (numpy only: skimage is not installed and no pip dependency is added).
"""
import hashlib, importlib.util, json, os, subprocess, sys, time
import numpy as np
from PIL import Image, ImageDraw

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "../.."))
OUT = os.path.join(ROOT, "build/port/stills")
ALIAS = {"2005": "cvc-ik", "2006": "cvc-ii"}
DEFAULT = ["menus", "cvc-ii", "cvc-ik", "cvc-kh", "cvc-hk", "cine-ken", "cine-ko", "cine-ichigo", "fx-a", "mobile",
           "cine-hisagi", "sheet-hisagi", "cvc-yk", "cine-yama", "practice", "practice-phone"]
SKIPPED = []
# (scene, still) -> (the DEVLOG § of the requested change that moved it, its SSIM at retirement) (docs/bevy/PARITY_RETIRED.md): in key
# mode such a still is rendered and kept in --twice's byte check, held to its SSIM at retirement less FLOOR instead of 0.98
RETIRED = {
    # DUEL_HITFEEL batch 1 (hit feel + ink effects, presentation only): every still under SSIM 0.98 against the frozen page after it,
    # (scene, still) -> (DEVLOG §, its SSIM against the frozen page at retirement: key mode on e7cad702's page, 2026-12-03)
    **{("cvc-ii", s): ("DEVLOG §886", v) for s, v in (("w1-0", 0.1913), ("w2-0", 0.7146))},
    **{("cvc-ik", s): ("DEVLOG §886", v) for s, v in (("w0-0", 0.3910),)},
    **{("cvc-kh", s): ("DEVLOG §886", v) for s, v in (("w0-0", 0.8233), ("w1-0", 0.1456), ("w2-0", 0.4721), ("w3-0", 0.3820))},
    **{("cvc-hk", s): ("DEVLOG §886", v) for s, v in (("w1-0", 0.3833), ("w3-0", 0.1795))},
    **{("fx-a", s): ("DEVLOG §886", v) for s, v in (("smear-a", 0.8667), ("smear-b", 0.9120))},
    **{("cvc-yk", s): ("DEVLOG §886", v) for s, v in (("w1-0", 0.3191), ("w2-0", 0.1648), ("w3-0", 0.3511))},
    # STYLE_INKWASH step 2 (the ink-wash battle effects, presentation only): every still newly under SSIM 0.98 (§892), and every §886
    # still more than FLOOR under its SSIM then (§886 + §892, re-pinned), with its SSIM against the frozen page (key mode on ink-batch's
    # page, 2026-12-14)
    **{("cvc-ii", s): ("DEVLOG §886 + §892", v) for s, v in (("w0-0", 0.7417), ("w1-1", 0.9033), ("w3-0", 0.8415))},
    **{("cvc-ik", s): ("DEVLOG §886 + §892", v) for s, v in (("w1-0", 0.2751), ("w1-1", 0.7963), ("w2-0", 0.1207))},
    **{("cvc-hk", s): ("DEVLOG §886 + §892", v) for s, v in (("w0-0", 0.2978), ("w2-0", 0.3149))},
    **{("cine-ken", s): ("DEVLOG §886 + §892", v) for s, v in (("ken-nozarashi-026", 0.6256),)},
    **{("fx-a", s): ("DEVLOG §886 + §892", v) for s, v in (("guard-break", 0.9079),)},
    **{("cvc-yk", s): ("DEVLOG §886 + §892", v) for s, v in (("w0-0", 0.9259), ("w1-1", 0.8640))},
    **{("cvc-kh", s): ("DEVLOG §892", v) for s, v in (("w1-1", 0.9398),)},
    **{("cvc-hk", s): ("DEVLOG §892", v) for s, v in (("w1-1", 0.9664),)},
    **{("cine-ken", s): ("DEVLOG §892", v) for s, v in (("ken-nozarashi-096", 0.9199), ("ken-bankai-080", 0.8958), ("ken-bankai-120", 0.9236))},
    **{("fx-a", s): ("DEVLOG §892", v) for s, v in (("hud-7", 0.9775), ("sig", 0.9650), ("sp2", 0.9690))},
    **{("mobile", s): ("DEVLOG §892", v) for s, v in (("cine", 0.8874),)},
    **{("cine-hisagi", s): ("DEVLOG §892", v) for s, v in (("83968-1s", 0.9703), ("83968-2s", 0.9737), ("83969-2s", 0.9630), ("83977-1s", 0.9609), ("83977-2s", 0.9556), ("83978-1s", 0.9701), ("83978-2s", 0.9649), ("83997-1s", 0.9249), ("83997-2s", 0.9710), ("83995-1s", 0.9690))},
    **{("cine-yama", s): ("DEVLOG §892", v) for s, v in (("87450-2s", 0.9679), ("87451-1s", 0.9683), ("87452-1s", 0.9750))},
    # STYLE_INKWASH §7 (no hit mist, slash marks out of the victim's back): the §886 still that fell more than FLOOR under its SSIM
    # then, re-pinned (key mode on ink-slash's page, 2026-12-14)
    **{("cvc-ik", s): ("DEVLOG §886 + §894", v) for s, v in (("w3-0", 0.1195),)},
    # Rukia on SELECT (the fifth card, DUEL_RUKIA_CORE §14): the select screen's layout, and the portrait taps of the mobile scene
    # landing on other cards (the page stays on CHOOSE THE CPU, so intro / neutral / close / paused show the select screen) (key
    # mode on b9f77295's page, 2026-12-18)
    **{("menus", s): ("DEVLOG §912", v) for s, v in (("select-0", 0.9562), ("select-1", 0.9607), ("select-2", 0.9640), ("select-3", 0.9499))},
    **{("mobile", s): ("DEVLOG §912", v) for s, v in (("select", 0.7128), ("intro", 0.7212), ("neutral", 0.6565), ("close", 0.6250), ("paused", 0.5353))},
}
FLOOR = 0.02     # a retired still fails below its SSIM at retirement less this (M6 final review M11)
M4 = {}          # (M4a marked the stills that showed Yamamoto; M4b ported him, nothing is left to mark)
START = 4.0          # the looks gate's LOOKS_START
QUERY = "?stills&lisp"   # the Rust page's RUN_QUERY (--base: "?stills")
LABEL = "Lisp | Rust"



EXTRA = {}           # (scenarios beyond the table: --selftest's)


# ---- a copy of the looks gate's scenarios (M6-R5: tests/ keeps only tests/scripts/ after the switch): tests/style-gates.py
# lines 45 (cmd) and 112-217 (LOOKS_* and looks_scenarios), at e8c6f168, unchanged; --selftest checks it equal while that file exists
def cmd(t, c): return {"at": t, "eval": f"Module._debug_cmd({c})"}


LOOKS_START = 4.0          # virtual s of the first event: the title stands from ~2 s on (raven's G1 uses 4.0 too)
# 2000+seed is a CPU-vs-CPU match whose two fighters are drawn from the seed (xorshift32 over the playable roster
# Y K R I S B H): seed 1 = Yamamoto-Senjumaru, 3 Hisagi-Yamamoto, 7 Ichigo-Rukia, 25 Lille-Kenpachi (every fighter in a
# match; the "duel match" log line is checked against this table). Re-pinned 2026-10-17 over the seven playable fighters
# (Hisagi added, DUEL_HISAGI B2a); before: ((1 YS) (72 RI) (33 KS) (44 BK)) over six (2026-10-13; the old Lille removed),
# and ((1 YS) (56 RI) (32 KL) (39 BK)) over seven (2026-10-10, DUEL_LILLE_V2 §14)
# Re-pinned 2026-11-10 over the three that play since the core system (K I H; the draw is no longer over seven): 1 KH, 3 HK, 7 II, 10 IK.
# Re-pinned 2026-11-20 over the four playable fighters (Yamamoto back, 2026-11-19; the draw is over Y K I H in roster order): 12 KH, 41 HK, 6 II,
# 5 IK, plus 28 YK (Yamamoto in a pin); the 2026-11-10 seeds drew YI / HY / KK / IK once Yamamoto joined the draw.
LOOKS_SEEDS = ((12, "KH"), (41, "HK"), (6, "II"), (5, "IK"), (28, "YK"))
LOOKS_WINDOWS = ((2, (0.1,)), (8, (0.1, 0.4)), (16, (0.1,)), (30, (0.1,)))   # (turbo frames of 120 steps, the live shots after)
# the cinematics at their key frames: (still name, debug command base, frames); 10000 + 1000 k + f is debug.lisp's CINE-AT
# (35000 + f: Kenpachi's Bankai), 75300 + k Ichigo's awakening at frame 2k. Re-pinned 2026-11-13 (REFACTOR_2026-11 R7) to the
# cinematics that exist: Yamamoto's, Rukia's, Senjumaru's and Lille's left with their kits (their commands were no-ops that
# stilled the title or an idle fight; cine-senju and cine-barro rendered one image under two names)
LOOKS_CINES = {
    "cine-ken": [("ken-nozarashi", 11000, (26, 96)), ("ken-bankai", 35000, (30, 80, 120))],   # (ken-kikon's two went with it, 2026-11-05)
    "cine-ko": [("soul-break", 16000, (30, 90)), ("ko", 18000, (12, 60))],
    "cine-ichigo": [("ichigo-awaken", 75300, (10, 30, 55))],
}
LOOKS_FRAMES = {75300: 2}      # cinematic frames per unit of the command's last digits


def looks_scenarios():
    """name -> (steps, secs, extra run.mjs args); a step's 'shot' is the still's name (looks() maps it to its file)."""
    sc = {}
    def key(s, t, k): s += [{"at": round(t, 3), "key": k, "down": True}, {"at": round(t + 0.08, 3), "key": k, "down": False}]
    def shot(s, t, name): s.append({"at": round(t, 3), "shot": name})
    def ev(s, t, c): s.append(cmd(round(t, 3), c))
    def tap(s, t, x, y): s.extend([{"at": round(t, 3), "touch": "start", "x": x, "y": y}, {"at": round(t + 0.05, 3), "touch": "end", "x": x, "y": y}])
    def done(s): return max(e["at"] for e in s) + 0.3

    # menus: title, MODE, SETTINGS, CONTROLS, then the select screen with each of the four fighters that play (P1's cycle wraps
    # every 4 since Yamamoto's return, 2026-11-19; it wrapped every 3 before: seven presses showed select-0 / 3 / 6 as the same image)
    s, t = [], LOOKS_START
    shot(s, t, "title"); key(s, t + 0.3, "Enter"); shot(s, t + 0.9, "mode")
    t += 1.2
    for i in range(4): key(s, t + 0.13 * i, "ArrowDown")              # SETTINGS (MODE row 4 since ENDLESS / DANGAI were hidden; 6 = MANUAL, which leaves the page and hangs the run)
    key(s, t + 0.9, "Enter"); shot(s, t + 1.5, "settings"); key(s, t + 1.7, "Escape")
    key(s, t + 2.1, "ArrowDown"); key(s, t + 2.4, "Enter"); shot(s, t + 3.0, "controls"); key(s, t + 3.2, "Escape")
    key(s, t + 3.6, "ArrowUp"); key(s, t + 3.8, "ArrowUp"); key(s, t + 4.0, "Enter")          # CPU VS CPU
    t += 4.5
    for i in range(4):                                                # (four since Yamamoto's return, 2026-11-19: select-3 is new)
        shot(s, t, f"select-{i}"); key(s, t + 0.1, "ArrowRight"); t += 0.6
    sc["menus"] = (s, done(s), ())

    # CPU vs CPU: the intro, the first frame of the fight (Enter skips the intro), then jumps in turbo (2102: 120 steps a
    # frame, so exactly 120 n ticks in n frames, nothing drawn) each followed by live frames: the effects, hits and
    # cinematics that are on screen at that tick
    for seed, pair in LOOKS_SEEDS:
        s, t = [], LOOKS_START
        ev(s, t, 2000 + seed); shot(s, t + 1.5, "intro"); key(s, t + 1.6, "Enter"); shot(s, t + 2.3, "start")
        t += 2.4
        for w, (n, shots) in enumerate(LOOKS_WINDOWS):
            ev(s, t, 2102); t += n / 60.0 + 0.004; ev(s, t, 2102)
            for j, d in enumerate(shots): shot(s, t + d, f"w{w}-{j}")
            t += max(shots) + 0.05
            if w == 1 and seed == LOOKS_SEEDS[0][0]: key(s, t, "Escape"); shot(s, t + 0.5, "pause"); key(s, t + 0.7, "Escape"); t += 1.0
        sc[f"cvc-{pair.lower()}"] = (s, done(s), ())

    # the cinematics at their key frames (later frames of the same cinematic continue it); one script per fighter's set
    for name, lst in LOOKS_CINES.items():
        s, t = [], LOOKS_START
        for cname, base, frames in lst:
            last = 0
            for f in frames:
                ev(s, t, base + f)
                cf = f * LOOKS_FRAMES.get(base, 1)                       # the cinematic frame
                t += (1.0 if last == 0 else 0.35) + (cf - last) / 60.0
                shot(s, t, f"{cname}-{cf:03d}"); t += 0.1; last = cf
        if name == "cine-ko": ev(s, t, 2209); shot(s, t + 3.5, "results")                 # the K.O., then RESULTS
        sc[name] = (s, done(s), ())

    # looks that are not on screen at a chosen tick (re-pinned 2026-11-13, REFACTOR_2026-11 R7: the retired kits' effects and
    # the old HUD forms 2430+k are gone): the Lisp HUD's review states on a running Ichigo-Kenpachi battle (2505, then 2440+k:
    # DUEL_LISP_HUD §13), Kenpachi's sword smears and moves (2309 BUTTAGIRU, 2305 SPLIT THE METEOR, 2306 a guard break, 2308
    # his SIG, 2310 his SP2 flurry) and KESSA's meter with three clones (74007): (command, seconds to the still, still name)
    lst = [(2505, 1.2, "hud-battle"), (2440, 0.6, "hud-0"), (2443, 0.6, "hud-3"), (2444, 0.6, "hud-4"), (2447, 0.6, "hud-7"),
           (2309, 0.4, "smear-a"), (None, 0.55, "smear-b"), (2305, 0.9, "meteor"), (2306, 0.67, "guard-break"),
           (2308, 0.7, "sig"), (2310, 0.7, "sp2"), (74007, 0.8, "ichigo-clones")]
    s, t = [], LOOKS_START
    for c, d, still in lst:
        if c is None: shot(s, t0 + d, still); continue                 # a second still of the same command
        ev(s, t, c); shot(s, t + d, still); t0 = t; t += d + 0.3
    sc["fx-a"] = (s, done(s), ())

    # (the ENDLESS scenario, its 4 stills, left with the frozen modes on 2026-11-13: REFACTOR_2026-11 R4)

    # the portrait touch layout (390 x 844, one-handed: the taps of tests/scripts/duel-mobile.py)
    s, t = [], LOOKS_START
    tap(s, t, 195, 500); shot(s, t + 0.6, "mode"); tap(s, t + 1.0, 195, 451); shot(s, t + 1.6, "select")
    for i in range(3): tap(s, t + 2.0 + i, 195, 600)
    shot(s, t + 4.9, "intro"); tap(s, t + 5.5, 195, 400); ev(s, t + 6.0, 2105); shot(s, t + 7.0, "neutral")
    ev(s, t + 7.5, 2393); shot(s, t + 8.0, "close")
    tap(s, t + 8.5, 358, 200); shot(s, t + 9.2, "paused"); tap(s, t + 10.0, 195, 392)
    ev(s, t + 11.0, 11060); shot(s, t + 12.0, "cine")
    ev(s, t + 12.4, 2100); ev(s, t + 12.5, 2100)                                        # release the held cinematic
    for i, k in enumerate((0, 3, 4, 6)): ev(s, t + 13.0 + 1.2 * i, 2440 + k); shot(s, t + 13.7 + 1.2 * i, f"hud-{k}")     # the portrait HUD (k 7 needs P1 Ichigo: force-form :kessa on Kenpachi stops the game)
    # KESSA's three clones (74007) and the one-hand thumb ring's :deck hooks (a finger held on the pad, no end until the still: the
    # stick only draws while touched) (refactor round 3, 2026-10-21: the N2 float-path batch's stills; Senjumaru's two went with her)
    ev(s, t + 18.0, 74007); shot(s, t + 18.8, "ichigo-clones")
    s.append({"at": round(t + 19.0, 3), "touch": "start", "x": 146, "y": 697}); shot(s, t + 19.5, "deck-ichigo")
    s.append({"at": round(t + 19.6, 3), "touch": "end", "x": 146, "y": 697})
    ev(s, t + 20.5, 2209); shot(s, t + 27.0, "results")
    sc["mobile"] = (s, done(s), ("--mobile", "--dpr", "1"))
    return sc


def scenarios():
    sc = looks_scenarios()
    sc.update(hisagi_scenarios())
    sc.update(yama_scenarios())
    sc.update(practice_scenarios())
    sc.update(EXTRA)
    return sc


def style_gates_scenarios():
    """tests/style-gates.py's looks_scenarios() (the copy's source), or None once that file is gone."""
    p = os.path.join(ROOT, "tests/style-gates.py")
    if not os.path.exists(p): return None
    spec = importlib.util.spec_from_file_location("style_gates", p)
    m = importlib.util.module_from_spec(spec)
    cwd = os.getcwd(); os.chdir(ROOT)           # (it makes build/style/ relative to the cwd at import)
    try: spec.loader.exec_module(m)
    finally: os.chdir(cwd)
    return m.looks_scenarios()


def hisagi_scenarios():
    """M4a-R10: two scenarios beyond the looks gate, one script for both dists (M4A_NOTES §11)."""
    cmd = lambda t, c: {"at": round(t, 3), "eval": f"Module._debug_cmd({c})"}
    s, t = [], START
    for c in (83965, 83966, 83996, 83968, 83969, 83977, 83978, 83997, 83995):    # his nine cinematics
        s += [cmd(t, c), {"at": round(t + 1.0, 3), "shot": f"{c}-1s"}, {"at": round(t + 2.0, 3), "shot": f"{c}-2s"}]
        t += 2.5
    s.append(cmd(t, 83976)); sc = {"cine-hisagi": (s, t + 0.5, ())}              # (83976 lets go: no still)
    s, t = [], START
    for c in (*range(83980, 83995),):                                            # the model sheets (83980-83985, 83986-83991, 83992-83994)
        s += [cmd(t, c), {"at": round(t + 1.0, 3), "shot": f"{c}"}]
        t += 1.5
    sc["sheet-hisagi"] = (s, t + 0.5, ())
    return sc


def yama_scenarios():
    """M4b-R10: one scenario beyond the looks gate, one script for both dists (M4B_NOTES §9): his eight cinematics."""
    cmd = lambda t, c: {"at": round(t, 3), "eval": f"Module._debug_cmd({c})"}
    s, t = [], START
    for c in (87440, 87450, 87451, 87452, 87482, 87483, 87484, 87485):
        s += [cmd(t, c), {"at": round(t + 1.0, 3), "shot": f"{c}-1s"}, {"at": round(t + 2.0, 3), "shot": f"{c}-2s"}]
        t += 2.5
    return {"cine-yama": (s, t + 0.5, ())}


def practice_scenarios():
    """M5 Task 10: PRACTICE, one script per page size for both dists (M5_NOTES §10). practice (640x360): 2800 (Kenpachi against the
    dummy Kenpachi at GUARD ALL), the fight with the clock's ∞, Esc's pause panel (two hands: 15 rows) and its cursor on the fourth row;
    practice-phone (390x844, --mobile --dpr 1): 2506 (LHUD-SCENE's PRACTICE, one-handed in portrait), the ∞ tab once hd-write (0.9 s)
    has drawn it, then a tap on the tab (top left, CSS px 68 96) and the one-handed pause (14 rows)."""
    cmd = lambda t, c: {"at": round(t, 3), "eval": f"Module._debug_cmd({c})"}
    key = lambda t, k: [{"at": round(t, 3), "key": k, "down": True}, {"at": round(t + 0.08, 3), "key": k, "down": False}]
    shot = lambda t, n: {"at": round(t, 3), "shot": n}
    t = START
    s = [cmd(t, 2800), shot(t + 1.5, "fight"), *key(t + 1.7, "Escape"), shot(t + 2.3, "pause")]
    for i in range(3): s += key(t + 2.5 + 0.2 * i, "ArrowDown")
    s.append(shot(t + 3.4, "pause-row3"))
    sc = {"practice": (s, t + 3.7, ())}
    tap = lambda t, x, y: [{"at": round(t, 3), "touch": "start", "x": x, "y": y}, {"at": round(t + 0.05, 3), "touch": "end", "x": x, "y": y}]
    s = [cmd(t, 2506), shot(t + 1.5, "tab"), *tap(t + 2.0, 68, 96), shot(t + 2.7, "paused")]
    sc["practice-phone"] = (s, t + 3.0, ("--mobile", "--dpr", "1"))
    return sc


def render(dist, name, steps, secs, extra, tag):
    """Start run.mjs for one scenario; returns (Popen, log path). Stills go to OUT/TAG/NAME-<still>.png."""
    d = os.path.join(OUT, tag); os.makedirs(d, exist_ok=True)
    for f in os.listdir(d):                         # a scenario's stale stills and log (a renamed still must not linger)
        if f.startswith(name + "-") and f.endswith(".png"): os.remove(os.path.join(d, f))
    st = [dict(e, shot=f"{d}/{name}-{e['shot']}.png") if "shot" in e else e for e in steps]
    sp = os.path.join(d, f"{name}.json"); json.dump(st, open(sp, "w"))
    log = os.path.join(d, f"{name}.log")
    args = ["node", os.path.join(ROOT, "tools/run.mjs"), dist, "--secs", str(secs), "--script", sp,
            "--size", "390x844" if "--mobile" in extra else "640x360", "--fixed-dt", "16.666667", "--timeout", "3000", *extra]
    args += ["--max-heap", "128" if tag.startswith("rust") else "110"]   # M4b's gate, raised to run.mjs's 128 for the Rust page (the user, 2026-12-20: 「可以超過上限」, DEVLOG §929); the frozen page's 110
    # `?stills`: the title boot the looks gate's scripts expect (their debug command starts the fight), with the catch-up of title frames;
    # `lisp`: the user's rulings off (DIVERGENCES §1, `Rulings`), so the sheet compares the frozen behaviour as every key check does
    # (--base: `?stills` alone, the shipped page with the user's rulings on, on both sides)
    env = dict(os.environ, RUN_QUERY=QUERY) if tag.startswith("rust") else None
    return subprocess.Popen(args, stdout=open(log, "w"), stderr=subprocess.STDOUT, env=env), log


def luma(p):
    a = np.asarray(Image.open(p).convert("RGB")).astype(np.float64)
    return a, a @ np.array([0.299, 0.587, 0.114])


def blur(x, k):
    """Separable 'valid' convolution with the 1-D kernel K along both axes."""
    n = len(k)
    y = sum(k[i] * x[:, i:x.shape[1] - n + 1 + i] for i in range(n))
    return sum(k[i] * y[i:y.shape[0] - n + 1 + i, :] for i in range(n))


def ssim(a, b):
    g = np.exp(-((np.arange(11) - 5) ** 2) / (2 * 1.5 ** 2)); g /= g.sum()
    c1, c2 = (0.01 * 255) ** 2, (0.03 * 255) ** 2
    ma, mb = blur(a, g), blur(b, g)
    va, vb, cov = blur(a * a, g) - ma * ma, blur(b * b, g) - mb * mb, blur(a * b, g) - ma * mb
    return float((((2 * ma * mb + c1) * (2 * cov + c2)) / ((ma * ma + mb * mb + c1) * (va + vb + c2))).mean())


def sheet(name, still, lp, rp):
    (la, ll), (ra, rl) = luma(lp), luma(rp)
    if la.shape != ra.shape: return None, -1, -1
    s = ssim(ll, rl)
    d = np.abs(la - ra).max(-1)
    diff = np.clip(d * 4, 0, 255).astype(np.uint8)
    h, w = la.shape[:2]
    img = Image.new("RGB", (3 * w + 20, h + 28), (20, 20, 25))
    for i, im in enumerate((Image.open(lp).convert("RGB"), Image.open(rp).convert("RGB"), Image.fromarray(diff).convert("RGB"))):
        img.paste(im, (i * (w + 10), 28))
    ImageDraw.Draw(img).text((6, 8), f"{name} {still}   {LABEL} | diff x4   SSIM {s:.4f}   max {int(d.max())}   {int((d > 0).sum())} px differ", fill=(230, 230, 230))
    img.save(os.path.join(OUT, f"{name}-{still}.png"))
    return s, int(d.max()), int((d > 0).sum())


def selftest(a):
    """--base of a 2-still scene against the same Rust dist gives byte-identical stills (M6-R3, Review Focus 4):
    python3 tools/port/stills.py --selftest [--rust DIST] (a few minutes: two short renders)."""
    sg = style_gates_scenarios()
    assert sg is None or sg == looks_scenarios(), "the looks_scenarios() copy differs from tests/style-gates.py's"
    print("stills selftest: looks_scenarios() " + ("equal to tests/style-gates.py's" if sg else "(tests/style-gates.py gone: not compared)"))
    rust = a[a.index("--rust") + 1] if "--rust" in a else os.path.join(ROOT, "dist/rs-release")
    cmd = {"at": START + 0.2, "eval": "Module._debug_cmd(2005)"}
    EXTRA["selftest"] = ([{"at": START, "shot": "title"}, cmd, {"at": START + 1.5, "shot": "fight"}], START + 1.8, ())
    out = os.path.join(ROOT, "build/stills-selftest")
    rc = main(["selftest", "--base", rust, "--rust", rust, "--out", out])
    tsv = open(os.path.join(out, "stills.tsv")).read().splitlines()[1:]
    assert rc == 0 and len(tsv) == 2 and all(r.endswith("base: bytes identical") for r in tsv), (rc, tsv)
    print("stills selftest: OK (--base of a dist against itself: 2 stills byte-identical)")
    return 0


def main(a):
    global OUT, QUERY, LABEL
    opt = lambda k, dflt: a[a.index(k) + 1] if k in a else dflt
    OUT = os.path.abspath(opt("--out", OUT))
    rust = os.path.abspath(opt("--rust", os.path.join(ROOT, "dist/rs-release")))
    lisp = os.path.abspath(opt("--lisp", os.path.join(os.environ.get("ORACLE", os.path.join(ROOT, "build/oracle")), "frozen-dist")))
    base = opt("--base", None) and os.path.abspath(opt("--base", None))
    jobs = int(opt("--jobs", "3"))
    skip = {i + 1 for i, x in enumerate(a) if x in ("--rust", "--lisp", "--jobs", "--out", "--base")}
    names = [ALIAS.get(x, x) for i, x in enumerate(a) if not x.startswith("--") and i not in skip] or DEFAULT
    if base:   # Rust BASE against Rust NEW (M6-R3): the reference side is BASE, rendered as the Rust page is
        QUERY, LABEL, ref, ref_tag = "?stills", "Base | New", base, "rust-base"
    else:
        ref, ref_tag = lisp, "lisp"
        # the frozen browser build only (as tools/port/oracle/gen.py checks it: index.wasm sha256 e35032a7...)
        wasm = hashlib.sha256(open(os.path.join(lisp, "index.wasm"), "rb").read()).hexdigest()
        if not wasm.startswith("e35032a7"):
            sys.exit(f"stills: {lisp}/index.wasm is {wasm[:8]}, not the frozen build e35032a7")
    sc = scenarios()
    for n in names:
        if n not in sc: sys.exit(f"stills: no scenario {n} (have: {', '.join(sorted(sc))})")
    todo = []
    for n in names:
        steps, secs, extra = sc[n]
        if "--reuse-lisp" not in a: todo.append((ref, n, steps, secs, extra, ref_tag))
        todo.append((rust, n, steps, secs, extra, "rust"))
        if "--twice" in a: todo.append((rust, n, steps, secs, extra, "rust2"))
    t0, running, bad = time.time(), [], []
    while todo or running:
        while todo and len(running) < jobs:
            dist, n, steps, secs, extra, tag = todo.pop(0)
            p, log = render(dist, n, steps, secs, extra, tag)
            running.append((p, log, tag, n))
        for r in list(running):
            if r[0].poll() is not None:
                running.remove(r)
                if r[0].returncode != 0: bad.append(f"{r[2]}/{r[3]} exit {r[0].returncode} (log {r[1]})")
        time.sleep(0.5)
    print(f"stills: rendered in {time.time() - t0:.0f} s" + ("" if not bad else "; FAILED runs: " + "; ".join(bad)))
    rows = []
    for n in names:
        for e in sc[n][0]:
            if "shot" not in e: continue
            lp, rp = (os.path.join(OUT, t, f"{n}-{e['shot']}.png") for t in (ref_tag, "rust"))
            if not (os.path.exists(lp) and os.path.exists(rp)):
                rows.append((n, e["shot"], "missing", "", "")); continue
            s, mx, px = sheet(n, e["shot"], lp, rp)
            if s is None:
                rows.append((n, e["shot"], "size mismatch", "", "")); continue
            same = ""
            if base: same = "base: " + ("bytes identical" if open(lp, "rb").read() == open(rp, "rb").read() else "DIFFER")
            if "--twice" in a:
                r2 = os.path.join(OUT, "rust2", f"{n}-{e['shot']}.png")
                same = (same + "; " if same else "") + "rust twice: " + ("bytes identical" if os.path.exists(r2) and open(rp, "rb").read() == open(r2, "rb").read() else "DIFFER")
            why, s0 = (None, None) if base else RETIRED.get((n, e["shot"]), (None, None))
            if why: same = (same + "; " if same else "") + f"retired ({why}, SSIM {s0:.4f} then)"
            if why and s < s0 - FLOOR:
                same += f"; BELOW FLOOR {s0 - FLOOR:.4f}"
                print(f"BELOW FLOOR: {n} {e['shot']} SSIM {s:.4f}, retired at {s0:.4f} ({why})")
            rows.append((n, e["shot"], f"{s:.4f}", mx, px, same))
            if s < 0.98 and not base and not why: print(f"UNDER 0.98: {n} {e['shot']} SSIM {s:.4f}")
    with open(os.path.join(OUT, "stills.tsv"), "w") as f:
        f.write("scene\tstill\tssim\tmax\tpx_differ\tnote\n")
        for r in rows: f.write("\t".join(map(str, r[:5])) + "\t" + (M4.get(r[:2], "") or (r[5] if len(r) > 5 else "")) + "\n")
    for r in rows: print("  ".join(map(str, r + (M4.get(r[:2], ""),))))
    skipped = [x for x in SKIPPED if x not in names]
    if skipped: print(f"skipped (M4, M3b-R1): {', '.join(skipped)}")
    print(f"{len(rows)} stills in {len(names)} scenarios")
    print(f"sheets: {OUT}/<scene>-<still>.png, table {OUT}/stills.tsv")
    return 1 if bad or any(r[2] in ("missing", "size mismatch") for r in rows) or any("DIFFER" in str(r[-1]) or "BELOW FLOOR" in str(r[-1]) for r in rows) else 0


if __name__ == "__main__":
    sys.exit(selftest(sys.argv[1:]) if "--selftest" in sys.argv else main(sys.argv[1:]))
