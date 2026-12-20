import json, os
# Director redesign pass (2026-12-20), after the user's 「絕對零度跟卍解動作請根據原版風格與戰鬥特色重新設計」.
# Replaces the 2026-12-19 plan (research pass). The canon sources stay; what changed is the combat features added since:
#   R19 / R23 快慢刀 (zero's J hold freezes the clip at S-3; the SP segments carry their own fast / slow rhythm), R20 (each zero J link
#   glides her 0.3 m in the sim, reach -0.3), the 10 s brittle Bankai with its long blade `ru-ice` (len 1.34, §18.7) and long cloth,
#   RU-HAKKA-CINE's `ru-hakka-slide`. Style card: style.md (rule ids C*, Z*, B*, K*). User's table: table.zh-TW.md.
# Each row: `tempo` (慢 / 快 for SP segments and SAs, 按住 for zero's J, "-" for the Bankai's J), `status` (keep / recut / new),
# `why` (sources, for the Director and the review). The animator reads the beats; the tempo is also written into them.
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "plan.json")
DATA = os.path.join(HERE, "..", "..", "..", "rs", "duel-data", "data")
ZB, BB = "rukia-zero", "rukia-bankai"          # bodies (same rig, scale 0.8 and hurt volume as `rukia`: the looks only)
W, BW = "sode-no-shirayuki", "ru-ice"          # zero keeps the Shikai blade (len 0.9); the Bankai's ice blade len 1.34 (§18.7)
BANKAI_J_SIM_SLIDE = False                     # question 2: True if the user gives the Bankai's J the zero J's 0.3 m sim glide

STANCE_SKIP = {"link": "a stance is reached by the anim player's crossfade, never by a cut; frame 0 is the stance pose itself"}
AS_LINK = "an AS cancels out of a J's recovery wherever the press lands; installed with blend 3; frame 0 starts from the J's last active frame"
L1 = "drawn by look L1 (zero's frost bloom off the left palm); the palm itself at full extension"
L2 = "drawn by look L2 (zero's frost trail off the tip, the spike or the shatter on him); the tip at the farthest the body allows"
L3 = "drawn by look L3 (the Bankai's mist off the ice blade, or the ice dust on him); the ru-ice tip at the farthest the body allows"
HAZ = "a hazard carries the hit (DUEL_RUKIA_CORE §18.1): no melee reach"
FAST_TELL = "R23 fast segment: no coil by design; the entry stance is the held threat (style §1)"
FLOOR = "the point is set into the plaza on purpose (the body's own floor check still applies)"

# Zero J (R19, R20): the sim glides her 0.3 x (S-1)/S m over the startup and stops while J is held.
ZJ_ROOT = ("THE SIM MOVES HER (R20): 0.3 m over the startup. In the clip the root stays within 0.1 m forward of the stance's "
           "(J5 within 0.15), never a lunge and never a return to the stance's at the end: the feet glide with the sim (摺り足), the "
           "head level.")
ZJ_MEAS = " Measured (NOTES RECUT): with the root at 0 the accepted J1-J3 hit keys draw 1.24-1.31 m, inside the 1.3 band."
def ZTELL(f):
    return (f"THE FROZEN TELL (R19): holding J freezes this clip on f{f} for up to 60 f. On f{f-1}-f{f} the coil is fully reached and "
            "still (MEASURE with duel-tools clip-fk: every joint under 0.05 m a frame), aimed at him, and reads as a loaded threat; "
            f"the release is f{f+1}-f{f+3} only. A tap plays straight through (the fast blade).")

B_SLIDE = ("THE SIM MOVES HER 0.3 m (question 2, yes): the root stays within 0.1 m of the stance's (J5: its half step); planted, the "
           "ru-ice tip draws 1.50-1.66 m (NOTES ICE): J1, J3, J4 inside the 1.5 band (1.35-1.65), J2 1.656 a hair over (trim the arm)" if BANKAI_J_SIM_SLIDE else
           "the reach comes from a slide-in on the release: the root eased forward 0.22-0.40 m over the last 3 startup frames (no more "
           "than 0.15 m a frame), arriving with the tip on S; no lean beyond it; back to the stance's over the last third of R (as "
           "the keyed Shikai cuts carry it: measured with them, NOTES ICE)")

def SLOW(s, coil, hold_to=None):
    hold_to = hold_to or s - 3
    return (f"TEMPO 慢 (style §1): the coil is reached by f{coil} (eased) and HELD still to f{hold_to} (breath-sized only), then a "
            f"2-3 f snap lands on f{s}. The threat is on screen from f{coil}.")
def FAST(s, go):
    return (f"TEMPO 快 (style §1): no coil. The entry pose is held still to f{go} (breath-sized; the look starts at f0, L4), then ONE "
            f"unbroken strike f{go}-f{s}, accelerating, lands on f{s}. Nothing in front of the strike.")

def row(clip, move, role, striker, enter, S, A, R, reach, intent, beats, directions, *, tempo, status, body=ZB, weapon=W,
        aim=None, frm=None, skip=None, why=None, measure=None, tell=None, checks=None):
    r = {"clip": clip, "body": body, "weapon": weapon, "move": move, "role": role, "striker": striker, "enter": enter,
         "frames": {"S": S, "A": A, "R": R, "length": S + A + R, "reach": reach}, "tempo": tempo, "status": status,
         "intent": intent, "beats": [{"f": f, "pose": p} for f, p in beats], "directions": directions}
    if aim: r["frames"]["aim"] = aim
    # tell: the frozen frame (S-3), audited by tell_hold; checks: machine-readable measure lines (audit.py `measure`), the prose
    # `measure` stays for the animator. Both are copied whole into the sheet with `frames`.
    if tell is not None: r["frames"]["tell"] = tell
    if checks: r["frames"]["measure"] = checks
    if measure: r["measure"] = measure
    if frm: r["from"] = frm
    if skip: r["skip"] = skip
    if why: r["why"] = why
    return r

def zrow(*a, **k): return row(*a, body=ZB, weapon=W, **k)
def brow(*a, **k): return row(*a, body=BB, weapon=BW, **k)

def stance(clip, body, weapon, intent, f0, f72, apart, tip_at, directions, why, status="new", measure=None):
    r = {"clip": clip, "body": body, "weapon": weapon, "role": "stance", "status": status, "tempo": "-",
            "enter": {"clip": "ru-s-stance", "frame": 0}, "dur": 2.4, "loop": True, "skip": STANCE_SKIP, "tip_at": tip_at,
            "intent": intent, "beats": [{"f": "0", "pose": f0}, {"f": "72", "pose": f72},
                                        {"f": "144", "pose": "Exactly the f0 pose: copy f0's from and set verbatim (loop seam)."}],
            "apart": apart, "directions": directions, "why": why}
    if measure: r["measure"] = measure  # whole-loop lines (frames 0-144): where the blade sits, in metres (DEVLOG §934)
    return r

def kept(clip, source, intent, why, extra=None):
    r = {"clip": clip, "status": "keep", "source": source, "intent": intent, "why": why}
    if extra: r.update(extra)
    return r

def E(clip, frame="last"): return {"clip": clip, "frame": frame}
def AE(clip, f): return {"clip": clip, "frame": f"{f} (its last active frame, at its installed clip_speed)"}

rows = []
# ============================== ABSOLUTE ZERO (body rukia-zero, blade sode-no-shirayuki) ==============================
rows.append(kept("ru-s-stance-1", "rs/duel-data/data/clips.json (shipped)",
    "Zero pointer 1 凍觸: the raised open left palm at the face, the blade low behind: canon's catch, one hand higher.",
    "the touch theme's sign already (canon A, the catch); kits.json zero core.stances[0]", {"tempo": "-", "role": "stance"}))
rows.append(kept("ru-z-stance-2", "accepted/ru-z-stance-2/sheet.json (installed §18.4.1)",
    "Zero pointer 2 氷震: wide, deep, square; the blade low across in front of the shins, the left palm down over it (Ep411's stance).",
    "canon Ep411 A; it is also n2a's held threat (n2a is 快 out of it). Rung 5 check still open: if the ribbon hangs dead through the loop, "
    "add C8's pommel circle (group1_rereview.json)", {"tempo": "-", "role": "stance"}))
rows.append(kept("ru-z-stance-3", "accepted/ru-z-stance-3/sheet.json (installed §18.4.1)",
    "Zero pointer 3 静止: canon −273's figure, low and utterly still, the tip trailing on the plaza behind her; only the sword hand circles.",
    "canon −273 A; it is n3a's held threat (n3a is 快 out of it)", {"tempo": "-", "role": "stance"}))

rows.append(zrow("ru-z-j1", "rukia/zero/ru-z-j1", "opener", "tip", E("ru-s-stance", 0), 14, 3, 12,
    "the tip 1.3 m from her centre on f14-16 (audit 1.15-1.45); " + ZJ_ROOT + ZJ_MEAS,
    "Link 1, the arm: from stillness one low-to-level rising draw cut, one-handed, the left palm a sight; she glides, she does not lunge.",
    [("0", "the stance"), ("2-9", "the sword hand slides back and down behind the right hip, the blade low behind; the left palm rises in front at chest height (eased)"),
     ("9-11", ZTELL(11) + " The frozen pose: the blade low behind the right hip, point trailing, the left palm forward: a draw about to happen"),
     ("12-14", "release: hips, then the arm; the blade rises from low behind to level, the arm and blade one line at him"),
     ("14-16", "the hit, held"), ("17-21", "carried across to her left, decelerating, a dead stop (C5)"),
     ("22-28", "eased: the blade low on her left; the root where it is (no return): J2's f0")],
    ["RECUT, a refine of accepted/ru-z-j1/sheet.json: set root f to 0.0 on every key after f0 (the f21 key's 0.35 and the f14 seed's 0.42 go); keep every other channel. Measured: 1.0, art 1.313, aim pass (NOTES RECUT)"],
    tempo="按住", status="recut", aim={"height": [0.72, 0.82], "side": [0.0, 0.09]},
    measure="clip-fk: joint speed under 0.05 m on f10-f11 (the frozen frame)",
    tell=11, checks=[{"what": "body_speed", "frames": [10, 11], "max": 0.05}],
    why="accepted §18.4.1 (canon-grounded rising draw); R20 re-cut: the 0.38 m slide-in and its return were the rocking (core R20). Z2"))
rows.append(zrow("ru-z-j2", "rukia/zero/ru-z-j2", "link", "tip", E("ru-z-j1"), 8, 3, 13,
    "the tip 1.3 m on f8-10 (audit 1.15-1.45), to her right front; " + ZJ_ROOT + ZJ_MEAS,
    "Link 2, arm and hip: a flat backhand at waist height, lower than J1, left to right; the left palm follows over the blade's path.",
    [("0", "J1's last pose"), ("2-5", "the forearm turns over; the blade gathers level at her left hip, edge out"),
     ("4-5", ZTELL(5) + " The frozen pose: the backhand gathered at the left hip, the hips turned away: loaded"),
     ("6-8", "release: the hips turn in, the backhand sweeps flat at waist height, the arm straightening; the free hand over the blade"),
     ("8-10", "the hit: arm out to her right front, blade level"), ("11-23", "the palm passes over the blade's line; eased back to J1's last pose (no root return)")],
    ["RECUT, a refine of accepted/ru-z-j2/sheet.json: root f 0.0 on every key after f0 (f8 / f10's 0.4 and f15's 0.2 go). Measured: 1.0, art 1.236, aim pass"],
    tempo="按住", status="recut", aim={"height": [0.45, 0.65], "side": [0.4, 1.0]},
    measure=("clip-fk: joint speed under 0.05 m on f4-f5; the release's point passes in front of her at waist height: on f7 the "
             "tip 0.2 m or more forward of her centre and 0.40-0.80 m up (round 2: 0.53 m behind her, 0.08 m up: a scoop round her "
             "back that the page's ink trail, sampled S-4..S+A+2, paints); the free (left) hand at her line (C6)"),
    tell=5, checks=[{"what": "body_speed", "frames": [4, 5], "max": 0.05}],  # (no wrist line on J2: a waist backhand to her right front; C6 keeps the hand at her line — the lead, 2026-12-20)
    why="accepted §18.4.1, the card's model link; R20 re-cut only. Z2"))
rows.append(zrow("ru-z-j3", "rukia/zero/ru-z-j3", "link", "tip", E("ru-z-j2"), 9, 3, 14,
    "the tip 1.3 m on f9-11 (audit 1.15-1.45), straight at him; " + ZJ_ROOT + ZJ_MEAS,
    "Link 3, the hips: the point drawn back level at the right hip, aimed; one short straight thrust at chest height; the left palm rides above the blade's spine.",
    [("0", "J2's last pose"), ("2-5", "the blade drawn in level beside her right hip, point at him, elbow back; the left palm over the blade's spine"),
     ("5-6", ZTELL(6) + " The frozen pose: the point at him, drawn back: the clearest threat of the string"),
     ("7-9", "the right hip turns in, then the arm drives the point straight forward at chest height, arriving on f9"),
     ("9-12", "the hit: arm straight; the left palm stays over the spine or in front of her sternum / belly on her centre line (never out to her side or behind her)"),
     ("12-15", "held (zanshin)"), ("16-25", "eased: the blade laid low across to her left hip, edge out: J4's f0 (unchanged)")],
    ["RECUT, a refine of accepted/ru-z-j3/sheet.json: root f 0.0 on every key after f0 (the seed's forward root goes; the one-frame 0.42 m slide goes with it) AND the left hand pinned over the blade's spine (or at her belly) on f9-f15 (group1_rereview.json fix 2). Measured with the root alone: 1.0, art 1.267, aim pass"],
    tempo="按住", status="recut", aim={"height": [0.61, 0.96], "side": [0.0, 0.06]},
    measure=("clip-fk: joint speed under 0.05 m on f5-f6; the left wrist within 0.25 m of the blade's line on f5-f6 (the palm over "
             "the spine of the drawn-back blade); within 0.40 m on f9-f15 (over the spine, or in front of her sternum / belly on her centre line: C6). On f5-f6 "
             "hand-r 0.0-0.15 m behind her centre (forward -0.15..0.0), the tip 0.55-0.75 m forward, 0.70-0.85 m up, |side| ≤ 0.2; "
             "the tip's |side| ≤ 0.2 on every frame f5-f9 (a straight thrust, no hook)"),
    # wrist_to_blade on the hit: 0.25 -> 0.40 (the Director's unblock, 2026-12-20), measured on the hit key (kept unchanged since
    # R20; the hand-r -> tip segment is the same in every round). Acceptable (C6): round 3's hand in front of her belly-left 0.283,
    # round 2's at her sternum on her centre line 0.355, a palm 0.15 m in front of her chest 0.368. Failed by the Director: round 1's
    # hand 0.39 m out to her left, 0.396-0.469 (max 0.469); a balance arm out to her left 0.61; the old behind-her hand 0.98. A palm
    # ON her belly measures 0.433, inside the failed band, so the metric cannot carry "at her belly": the beat now says "in front of
    # her sternum / belly on her centre line". Why 0.25 was wrong: the sword hand is 0.57 m from her left shoulder at the hit (her
    # left arm 0.46 m), so 0.25 admitted only the spine with the left arm reaching across nearly straight, against the beat and C6.
    # The tell line (f5-f6, 0.25) is beat 2-5 "the left palm over the blade's spine": her left shoulder is 0.54-0.56 m from a blade
    # drawn back beside her right hip (hand 0.0-0.15 m behind her centre), so the palm needs 0.29-0.31 m of a 0.46 m arm (the elbow
    # about square); round 3's tell measures 0.516 (the palm up at her face).
    tell=6, checks=[{"what": "body_speed", "frames": [5, 6], "max": 0.05},
                    {"what": "wrist_to_blade", "part": "hand-l", "frames": [5, 6], "max": 0.25},
                    {"what": "wrist_to_blade", "part": "hand-l", "frames": [9, 15], "max": 0.40}],
    why="accepted §18.4.1; the re-review's retake (one-frame slide, free hand thrown behind) folded into the R20 re-cut. Z2, C6"))
rows.append(zrow("ru-z-j4", "rukia/zero/ru-z-j4", "link", "tip", E("ru-z-j3"), 8, 3, 13,
    "the tip 1.3 m on f8-10 (audit 1.15-1.45); " + ZJ_ROOT + " The half step is the front foot gliding ≤ 0.15 m ahead of the back one; the root does not lunge. Measured (NOTES J4/J5): hips 0.15 down, root 0.1, the ru-s-hyoreki key-1 hit key draws 1.284 m with the tip 0.69 m up: angle the blade a little down to sit in the band",
    "Link 4, the knees: she sinks into Ep411's wide low stance and sweeps the blade backhand at knee height, left to right.",
    [("0", "J3's last pose (the blade low across to her left hip, edge out)"),
     ("1-4", "she sinks: knees bend, the hips drop up to 0.15 m, the front foot glides a little ahead; the blade cocked low on her left, the point forward and down; the left palm over the blade's spine"),
     ("4-5", ZTELL(5) + " The frozen pose: low and wide, the blade cocked low-left: a loaded low sweep"),
     ("6-8", "release: the hips turn in, the backhand sweeps at shin-to-knee height, the arm straightening"),
     ("8-10", "the hit: the blade at knee height to her right front, the tip at its farthest"),
     ("11-16", "carried on to her right, decelerating, a dead stop low on her right; held"),
     ("17-23", "eased up a little: the blade low on her right, point back: J5's f0")],
    ["from J3's last pose: sink first (knees, hips), then the cocked blade, then the sweep; the hit key from ru-s-hyoreki key 1 with the hips 0.15 down and the root 0.1 forward, the blade angled a little lower",
     "the hit key from ru-drop key 3 the same way (measured 1.393 m, the tip 0.77 m up: lower it more); not ru-s-enbu (a 400° spin: root_yaw)",
     "the Ep411 still first: build the f5 frozen pose as a held low stance, then key the release into it"],
    tempo="按住", status="new", aim={"height": [0.3, 0.7]},
    measure="clip-fk: joint speed under 0.05 m on f4-f5",
    tell=5, checks=[{"what": "body_speed", "frames": [4, 5], "max": 0.05}],
    why="canon A, Ep411's wide deep stance with the blade low and across; Z2 (knees), Z4, C5"))
rows.append(zrow("ru-z-j5", "rukia/zero/ru-z-j5", "ender", "tip", E("ru-z-j4"), 12, 3, 20,
    "the tip 1.5 m on f12-14 (audit 1.35-1.65); " + ZJ_ROOT + " J5 needs its 0.15: measured (NOTES J4/J5) the ru-s-k3 key-4 hit key draws 1.313 m at root 0 (fails) and 1.433 m at root 0.15 (passes, aim inside). If no cell reaches 1.35 with the diagonal, hand back: the Director allows root 0.25 or L2",
    "Link 5, the whole body: canon's overhead raise vs Tatarforas, then a descending diagonal from high right to low left, frozen longest.",
    [("0", "J4's last pose (the blade low on her right)"),
     ("1-7", "the raise: the right arm lifts the blade up and back over her right shoulder, the point behind her head; she rises tall onto the balls of the feet; the left palm forward at chest height (the sight)"),
     ("8-9", ZTELL(9) + " The frozen pose: the blade high over the right shoulder, the palm at him: the biggest threat of the string"),
     ("10-12", "release: the heels come down and the knees give, the blade cuts high-right to low-left through his chest line, the arm straight at him on f12"),
     ("12-14", "the hit: the tip passing his chest-to-waist in front of her, already crossing her centre line to her left on f14: the chest has turned to her left and keeps turning, the right elbow comes across in front of her belly (the cut is the trunk's, not the arm's)"),
     ("15-24", "carried down to low left (the tip beside her left knee, outside her left hip), a dead stop; nothing turns back before f24; held 8-10 f (zanshin); the left hand back to her belly; the head arrives last (見得)"),
     ("25-34", "a slow return, slower than the cut: the blade low on her left")],
    # Director unblock 2026-12-20 (DEVLOG §933): round 1's best (b1_a3, audit 1.0) raised, held and hit right but its cut never crossed
    # her body (tip_side f14 +0.10, f16-22 +0.44: her chest stayed turned right and the arm's crossing was undone on f14). Two cells failed
    # there, so the side is a measure line now (tip_side, promoted) and the cut's half comes from a clip that does cross: ru-z-j1 f12-f16
    # (its tip -0.07 -> -0.60 m, 0.72 -> 0.24 m high).
    ["from round 1's b1_a3 (copy its sheet): keep f0-f11 (the raise, the coil, the frozen tell pass); re-key f12 onward from ru-z-j1's f12-f16 (decompile: its chest turn to her left and its arm across her body), raised to start from the overhead coil",
     "from ru-z-j1 whole (decompile): its descending cut to low left kept, its wind-up replaced by the overhead raise and the f8-f9 frozen tell"],
    tempo="按住", status="new", aim={"height": [0.6, 1.25]},
    measure="clip-fk: joint speed under 0.05 m on f8-f9; the tip across to her left from f14, low left on f17-f22",
    tell=9, checks=[{"what": "body_speed", "frames": [8, 9], "max": 0.05},
                    {"what": "tip_side", "frames": [14, 14], "max": 0.0},
                    {"what": "tip_side", "frames": [17, 22], "max": -0.35}],
    why="canon A (vs Tatarforas: the blade raised overhead, then the cut; SodeNoShirayuki.gif 25.8-27.0 s); Z2, Z4 (the one overhead), C4, C7"))
rows.append(zrow("ru-z-sa", "rukia/zero/ru-z-sa", "opener", "tip", E("ru-s-stance", 0), 14, 4, 20,
    "hit volume 2.2 m; the tip at full arm about 1.4 m; the rest by L2",
    "Canon's cooling turn: a quarter turn on the spot, both arms opening like a fan, the blade sweeping out level at full arm, the left arm out to her side at the end.",
    [("0", "the stance"), ("1-8", FAST(14, 8) + " Held: the frost spirals at her feet (look)"),
     ("8-14", "one unbroken opening: a quarter turn on the spot (no step), the blade sweeping out level from her left hip to his line at full arm, the left arm opening to her side"),
     ("14-18", "the hit: the blade level at him, chest-to-waist height"),
     ("19-28", "carried past, decelerating into canon's end shape (the left arm out to the side, the blade level on her right); held"),
     ("29-37", "eased into J1's last pose (the blade low on her left): J2's f0")],
    ["from the stance: the turn and the opening arms as one motion, keyed every ~45° of the turn",
     "from ru-spin (decompile), its turn cut to a quarter, the coil keys removed"],
    tempo="快", status="new", aim={"height": [0.55, 1.1]},
    skip={"reach": L2, "tell": FAST_TELL},
    why="canon A (the cooling: SodeNoShirayuki.gif 0.0-1.5 s, the quarter turn, the arms opening, the cloak's bell); Z10; style §1 (SA 快)"))

# ---- 凍觸 (pointer 1): 慢 快 慢, AS1 快 ----
rows.append(zrow("ru-z-n1a", "rukia/zero/ru-z-n1a", "opener", "hand-l", E("ru-s-stance-1", 0), 18, 3, 18,
    "hit volume 2.0 m (+ the sim's 2.0 m glide); the palm at full extension",
    "Canon's catch: the palm drawn back and held as she glides in, then the arm extends forward-high, palm open, fingers spread: a touch.",
    [("0", "ru-s-stance-1 (palm at the face, blade low behind)"),
     ("2-6", SLOW(18, 6, 15) + " The coil: the palm draws back to her left shoulder, fingers spread, the left shoulder turned to him, the body a little lower"),
     ("6-15", "held while the sim glides her in (feet gliding, head level); the palm's line on him"),
     ("16-18", "the snap: the arm extends forward-high, palm open at his head-to-chest height: the touch lands as the glide ends"),
     ("18-21", "held ON him"), ("22-30", "still on him: the freeze climbs (L1); she does not move"),
     ("31-38", "the palm lowers to chest height, still reaching: n1b's f0")],
    ["from the stance: the raised palm drawn back, held, then extended", "from ru-palm (seed only): re-aimed forward-high, its charge replaced by the hold"],
    tempo="慢", status="new", frm=["ru-palm"], skip={"reach": L1},
    why="canon A (the catch: the left arm raised forward-high, the palm toward him, held ~3 s while the ice grows, anime §2/§5); Z3; style §1"))
rows.append(zrow("ru-z-n1b", "rukia/zero/ru-z-n1b", "link", "hand-l", E("ru-z-n1a"), 13, 3, 18,
    "hit volume 2.0 m; the palm at full extension",
    "The grip: the palm is already on him; nothing moves, then the fingers clamp and the arm drives in a short way.",
    [("0", "n1a's last pose (the palm at chest height, reaching)"),
     ("1-8", FAST(13, 8) + " Held: the frost thickens on the palm (L1)"),
     ("8-13", "one unbroken drive: the fingers close into a grip, the arm drives in, the trunk leans in behind it, the hips turn in"),
     ("13-16", "the hit: the grip on him at full extension"), ("17-24", "held gripping (he is frozen: stun)"),
     ("25-33", "the hand opens flat a hand's width from him, at chest height: n1c's f0")],
    ["from n1a's last pose: the hold, then one drive", "from ru-palm's drive (seed only), its wind-up removed"],
    tempo="快", status="new", frm=["ru-palm"], skip={"reach": L1},
    why="canon A ('freezes it solid from the point of contact'); Z3; style §1 (b of a 慢快慢 route)"))
rows.append(zrow("ru-z-n1c", "rukia/zero/ru-z-n1c", "ender", "hand-l", E("ru-z-n1b"), 16, 3, 32,
    "hit volume 2.4 m; the palm at full extension",
    "The zero palm: laid flat toward him and held, the longest visible threat of the route, then one short sharp push: he shatters.",
    [("0", "n1b's last pose"),
     ("2-5", SLOW(16, 5) + " The coil: the palm flat toward him at chest height, the elbow drawn back a little, the body sinking"),
     ("5-13", "held: the palm on his line"), ("14-16", "the snap: a short push to full extension, the hips behind it"),
     ("16-19", "held at full extension"), ("20-34", "held (zanshin): the palm on the shattered spot, the ice falling (look); the head last"),
     ("35-50", "the palm lowers slowly to her side, into ru-s-stance-1's pose")],
    ["from n1b's last pose: flatten, sink, hold, push", "from ru-s-sokatsui's palm (seed only), the cast's flourish removed"],
    tempo="慢", status="new", skip={"reach": L1},
    why="canon A (the frozen chunks fall); Z3, C4 (an ender's zanshin); style §1"))
rows.append(zrow("ru-z-as1", "rukia/zero/ru-z-as1", "link", "hand-l", AE("ru-z-j2", 10), 10, 3, 22,
    "hit volume 2.4 m; the palm at full extension",
    "The low palm out of J1 / J2: the blade stays where it is; the left palm whips forward low to his waist and stays on him (the drain).",
    [("0", "J2's f10 (the backhand out to her right front, blade level at waist height)"),
     ("1-5", FAST(10, 5) + " The blade does not move again"),
     ("5-10", "one unbroken reach: the left palm forward and LOW to his waist, fingers spread, the body leaning in a little"),
     ("10-13", "the hit: the palm on him low"), ("14-24", "held on him (the drain; frost slow)"),
     ("25-34", "the palm withdrawn slowly to her belly; one exhale (the shoulders settle: Z9); the blade lowered: ru-s-stance-1's pose")],
    ["from J2's f10: only the left arm moves to the hit", "from ru-s-hainawa (seed only), aimed low and forward"],
    tempo="快", status="new", frm=["ru-s-hainawa"], aim={"height": [0.5, 0.95], "side": [0.0, 0.3]},  # DEVLOG §936: his torso half-width ~0.2 m; a palm 0.28 m right of her line lands on his waist
    skip={"reach": L1, "link": AS_LINK},
    why="canon A (the touch); Z3 (low, unlike n1a's high), Z9 (the cooling); style §1"))

# ---- 氷震 (pointer 2): 快 慢 快, AS2 慢 ----
rows.append(zrow("ru-z-n2a", "rukia/zero/ru-z-n2a", "opener", "tip", E("ru-z-stance-2", 0), 18, 3, 20,
    "hazard RU-LINE at f18 (5.5 m ground crack): " + HAZ,
    "Out of the wide low stance, nothing; then a 落とし drives the point into the plaza a stride ahead and the crack runs to him.",
    [("0", "ru-z-stance-2 (wide, low, the blade across the shins, the palm down over it)"),
     ("1-12", FAST(18, 12) + " The stance is the loaded pose; the palm presses a hair lower; frost creeps from it (L4)"),
     ("12-18", "one unbroken 落とし: the hips drop, the sword hand turns the blade point-down and drives the point into the plaza a stride ahead, the left palm onto the pommel, the head level"),
     ("18-30", "held while the crack runs (she does nothing)"), ("31-40", "the point stays in: n2b's f0")],
    ["from the stance: hips first, then the point", "from ru-s-tsukishiro's point-down set (seed only), its circle removed"],
    tempo="快", status="new", skip={"reach": HAZ, "tip_floor": FLOOR, "tell": FAST_TELL},
    why="canon A (−50: the ground works while she holds; Ep411 freezing the ground to pin him); Z7; style §1"))
rows.append(zrow("ru-z-n2b", "rukia/zero/ru-z-n2b", "link", "hand-l", E("ru-z-n2a"), 14, 3, 20,
    "hazard RU-MARK placed f2, spikes at f14 (r 1.5 on him): " + HAZ,
    "The press: the palm bears down on the pommel and holds, the mark grows under him; then both hands wrench the blade up and the spikes erupt.",
    [("0", "n2a's last pose (the point in the plaza, the palm on the pommel)"),
     ("2-5", SLOW(14, 5) + " The coil: the palm presses down on the pommel, the hips sink further, the shoulders round over the hilt"),
     ("5-11", "held, pressing (the mark under him grows: look)"),
     ("12-14", "the snap: both hands wrench the blade up out of the plaza to knee height, the body rising"),
     ("15-24", "held, the blade up at knee height, point forward"), ("25-36", "eased: upright-ish, the blade low on her right: n2c's f0")],
    ["from n2a's last pose: press, hold, wrench", "from ru-s-tsurara (seed only), its lift turned into a two-hand wrench"],
    tempo="慢", status="new", frm=["ru-s-tsurara"], skip={"reach": HAZ, "tip_floor": FLOOR},
    why="canon A (Ep411: spikes erupting round Yhwach); Z7; style §1"))
rows.append(zrow("ru-z-n2c", "rukia/zero/ru-z-n2c", "ender", "hand-l", E("ru-z-n2b"), 18, 3, 34,
    "hazard RU-RING at f18 (r 4.0 round her): " + HAZ,
    "The −50 quake: she stands still; then drops onto one knee and slaps the plaza flat with her palm; the ground heaves while she holds.",
    [("0", "n2b's last pose"),
     ("1-12", FAST(18, 12) + " The cold spreads under her feet (look)"),
     ("12-18", "one unbroken 落とし: down onto the right knee, the left palm flat on the plaza beside her, the blade laid flat behind her, the head level"),
     ("18-36", "held, the palm on the plaza: the quake (she does nothing)"), ("37-54", "she rises slowly into ru-z-stance-2's pose")],
    ["from n2b's last pose: the knee and the palm arrive together on f18", "from ru-flower (seed only), its flourish removed"],
    tempo="快", status="new", frm=["ru-flower"], skip={"reach": HAZ},
    why="canon A (−50: the quake comes from her stillness); Z7, C4; style §1"))
rows.append(zrow("ru-z-as2", "rukia/zero/ru-z-as2", "link", "tip", AE("ru-z-j4", 10), 12, 3, 18,
    "hit volume 2.6 m; the tip in the plaza ahead; the rest by L2 (the spike)",
    "Out of J3 / J4: the point lifted and held over a spot ahead, then stabbed in and left there: the spike (L2) rips up and throws him.",
    [("0", "J4's f10 (the blade at knee height to her right front)"),
     ("1-4", SLOW(12, 4) + " The coil: the blade turned point-down, a hand above the plaza ahead, the hips settling"),
     ("4-9", "held over the spot"), ("10-12", "the snap: the point stabs the plaza"),
     ("12-15", "the hit: the point in the plaza no deeper than a hand (her feet and hands stay above the floor), she leans her weight onto it; the stab's snap is the fastest motion of the clip"),
     ("15-20", "held: the point stays in and she does nothing (the spike, L2, does the rip and throws him)"),
     ("21-32", "drawn out and eased up, slower than the stab; one exhale (Z9): ru-z-stance-2's pose")],
    # Director unblock 2026-12-20 (DEVLOG §934): both round-1 cells failed peak_on_hit (fastest at f25 / f17, the window ends f16) and
    # settle (1.20 / 1.52): the body's rip up to chest height after the hit was faster than the stab. The rip is the spike's (L2).
    ["from J4's f10: turn the point down, hold, stab, leave it in", "from ru-s-hyoreki (seed only): its stab kept, its lift removed"],
    tempo="慢", status="new", aim={"height": [0.1, 0.55]},
    skip={"reach": L2, "tip_floor": FLOOR, "link": AS_LINK},
    why="canon A (Ep411 spikes); Z7, Z9; style §1"))

# ---- 静止 (pointer 3): 快 慢 快, AS3 慢 → AS3b 快 ----
rows.append(zrow("ru-z-n3a", "rukia/zero/ru-z-n3a", "opener", "tip", E("ru-z-stance-3", 0), 18, 3, 18,
    "hit volume 2.2 m (+ the sim's 3.0 m glide, turn-armor); the tip at full arm about 1.4 m; the rest by L2",
    "Ep411's crouched run: utterly still in the −273 stance while the glide carries her, the blade trailing; then one low level draw cut on arrival.",
    [("0", "ru-z-stance-3 (low, the blade trailing on the plaza behind her)"),
     ("1-12", FAST(18, 12) + " Dead still while the sim glides her in (the armour holds); only the ribbon trails"),
     ("12-18", "one unbroken draw: the blade comes from behind, low and level, across in front at his knee-to-waist height; she stays low"),
     ("18-21", "the hit: the blade level at him, full arm"), ("22-30", "carried past to her left, a dead stop; held"),
     ("31-38", "eased: the blade low on her left: n3b's f0")],
    ["from the stance: the trailing blade as one arc to the front, keys every ~45° of the arm", "from the pilot's glide thrust (docs/research/anim-pipeline/pilot/b1_a1, seed only), the thrust turned into a level draw"],
    tempo="快", status="new", aim={"height": [0.3, 0.8]}, skip={"reach": L2, "tell": FAST_TELL},
    why="canon A (Ep411: body low and forward, the blade trailing level; the −18 pass is near instant, anime §2); Z1, Z6; style §1"))
rows.append(zrow("ru-z-n3b", "rukia/zero/ru-z-n3b", "link", "tip", E("ru-z-n3a"), 13, 3, 18,
    "hit volume 2.4 m (+ 3.0 m glide, `through`); the rest by L2",
    "The −18 pass: the blade drawn to her left hip and held as she glides into him, released as she passes; she ends beyond him, upright and still.",
    [("0", "n3a's last pose"),
     ("2-4", SLOW(13, 4) + " The coil: the blade drawn level across to her left hip, edge out, the body low (an iai coil)"),
     ("4-10", "held while the glide carries her"), ("11-13", "the snap: the cut released level across him as she passes (the sim swaps sides)"),
     ("13-16", "the hit: the blade level out to her right"),
     ("17-25", "beyond him: she rises upright and still, the blade lowered low behind her right side; she does not look back"),
     ("26-33", "held: n3c's f0")],
    ["from n3a's last pose: coil, hold, release, rise", "from ru-s-sojin (seed only), its swing shortened to the release"],
    tempo="慢", status="new", skip={"reach": L2},
    why="canon A (−18: 'moves past him with Shunpo, cuts deeply'; Ep385RukiaCutsAs.png: her figure behind him, back turned, still); Z6; style §1"))
rows.append(zrow("ru-z-n3c", "rukia/zero/ru-z-n3c", "ender", "tip", E("ru-z-n3b"), 16, 3, 34,
    "hazard RU-MARK placed f2, shatter at f16 (r 1.5 on him): " + HAZ,
    "「雪」: beyond him, back turned, the form's longest stillness; then one small flick of the point downward and he shatters.",
    [("0", "n3b's last pose (upright, the blade low behind)"),
     ("1-11", FAST(16, 11) + " Dead still: he is frozen (the mark)"),
     ("11-16", "one small unbroken gesture: the wrist turns the point down and flicks it a hand's width (扇の手, the wrist leads)"),
     ("17-33", "held, utterly still"), ("34-52", "eased into ru-z-stance-3's pose")],
    ["from n3b's last pose: only the wrist moves", "from ru-s-stance-3's pommel circle (seed only), one quarter turned into the flick"],
    tempo="快", status="new", skip={"reach": HAZ},
    why="canon A (−273: 'standing several meters behind Äs'; ch. 201: she walks away while the ice shatters); Z8; style §1"))
rows.append(zrow("ru-z-as3", "rukia/zero/ru-z-as3", "link", "tip", AE("ru-z-j5", 14), 10, 3, 14,
    "hit volume 3.0 m (`through`: the sim swaps sides); the rest by L2",
    "Out of J5: the blade laid flat along her side and held; then she drops lower and is through him: the pass is the cut, no swing.",
    [("0", "J5's f14 (the end of its hit: the blade mid-diagonal in front of her, on its way to low-left)"),
     ("1-3", SLOW(10, 3) + " The coil: the blade laid flat along her left side, the point back, the body sinking low (canon −273's figure)"),
     ("3-7", "held"), ("8-10", "the snap: she drops lower and leans in, the blade still flat: the pass"),
     ("10-13", "the hit"), ("14-26", "beyond him: upright, still, back to him; the left hand rises to her chest, open: AS3b's f0; one exhale (Z9)")],
    ["from J5's f14: lay the blade flat, sink, hold, drop", "from the pilot's glide (seed only), the thrust removed"],
    tempo="慢", status="new", skip={"reach": L2, "link": AS_LINK},
    why="canon A (−273: he freezes mid-run, she is behind him, low, blade low back); Z6, Z9; style §1"))
rows.append(zrow("ru-z-as3b", "rukia/zero/ru-z-as3b", "ender", "hand-l", E("ru-z-as3"), 14, 4, 34,
    "hit volume 3.0 m on him behind her: drawn by the shatter look (L2)",
    "Back to him, still; then the open hand at her chest closes into a fist and he shatters behind her.",
    [("0", "AS3's last pose (back to him, the left hand open at her chest)"),
     ("1-10", FAST(14, 10) + " Dead still"),
     ("10-14", "one unbroken gesture: the fingers close hard into a fist, the forearm turning a little (the wrist leads)"),
     ("14-18", "held"), ("19-36", "held (zanshin), no look back"), ("37-51", "the hand lowers slowly into ru-z-stance-3's pose")],
    ["from AS3's last pose: only the hand and forearm move", "the fist as a 4 f snap from the open hand, the rest of the body frozen"],
    tempo="快", status="new", skip={"reach": L2},
    why="D (canon has no fist: the gesture is 「雪」's one small motion, buyō C); Z8; style §1"))

# ============================== BANKAI (body rukia-bankai, blade ru-ice) ==============================
rows.append(stance("ru-b-stance-1", BB, BW,
    "Bankai pointer 1 霞の柱, canon's still figure: upright and tall, the long ice blade point-down low across her legs; only the ribbon and the hem move.",
    "Narrow footing, upright, tall, square to him, knees nearly straight. The sword hand low in front of her left hip; the blade slants shallow down across the front of her legs, the tip just above the plaza beyond her right foot (never through it). The left arm hangs a little away from her body, palm open toward him. Head level, chin slightly up.",
    "The smallest breath; the sword hand turns a circle of a few centimetres (quarters at f36 / f72 / f108), the blade pivoting about its tip so the tip stays put and the ribbon loops round her.",
    "The only Bankai stance with the blade low across her legs. Run `anim.py apart` on the three Bankai stances.",
    {"y_max": 0.3},
    ["from ru-s-stance-1 (decompile): the blade brought from behind to low across the front; upright", "from ru-hakka's end figure (seed only)"],
    "canon A (the end figure held ~2.3 s, the blade point-down low across her, the ribbons looping; anime §2); B5, C8, K1",
    measure=[{"what": "side", "frames": [0, 144], "min": 0.2}, {"what": "side", "part": "hand-r", "frames": [0, 144], "max": 0.0}]))
rows.append(stance("ru-b-stance-2", BB, BW,
    "Bankai pointer 2 白霞の波: side-on, the long blade level at shoulder height pointed at him: one horizontal line from the back hand to the tip (the wave's line).",
    "Side-on, the right shoulder toward him, feet apart in line, knees soft. The right arm straight forward at shoulder height, the blade level at him. The left arm back and a little down, palm open. Head turned to look along the blade.",
    "The breath: the tip sinks a fingerbreadth and returns; the sword hand circles a few centimetres about the tip's line so the ribbon stirs; the right sleeve hangs from the level arm.",
    "The only Bankai stance with the blade level at shoulder height pointing at him.",
    {"side": "front"},
    ["from ru-s-stance-2 (decompile), turned side-on, the blade lowered to level", "from ru-hakka's level slide (seed only), held"],
    "canon A ('raising her blade towards her opponent'; the blade held level, HakkaNoTogame.gif 10.2-11.4 s); B4; it is n2a's held threat (n2a is 快)",
    measure=[{"what": "forward", "frames": [0, 144], "min": 1.5}, {"what": "side", "frames": [0, 144], "band": [-0.35, 0.35]}, {"what": "part_y", "frames": [0, 144], "band": [0.9, 1.25]}]))
rows.append(stance("ru-b-stance-3", BB, BW,
    "Bankai pointer 3 風化: the diagonal. Square, the sword hand high by her right shoulder, the long blade slanting down and forward, the point at his chest; the open left palm before her chest.",
    "Feet a short step apart, the left foot forward, knees soft, upright, square to him. The right hand high beside the right shoulder, the elbow out; the blade slants down-forward, the point ahead at chest height. The left forearm across her chest, palm open toward him. Head level, eyes along the blade.",
    "The breath: the point drifts a fingerbreadth down and back; the sword hand circles a few centimetres so the ribbon stirs.",
    "Against stance 2 (level, side-on): square, the blade slanting from high. Against stance 1 (low across the legs): the blade high.",
    {"side": "front"},
    ["from ru-s-stance-3 (decompile), the sword hand raised to the shoulder", "from the zero stance-3 pose turned upright and the blade brought high"],
    "canon A (the blade 'laid on' what it crumbles; the official 「氷の塵となって風化」); B4, B7",
    measure=[{"what": "part_y", "part": "hand-r", "frames": [0, 144], "min": 1.2}, {"what": "forward", "part": "hand-r", "frames": [0, 144], "max": 0.3},
             {"what": "forward", "frames": [0, 144], "min": 1.15}, {"what": "part_y", "frames": [0, 144], "band": [0.8, 1.0]}]))
rows.append(brow("ru-hakka-in", "rukia/bankai/ru-hakka-in", "beat", "tip", E("ru-s-stance", 0), 23, 1, 0,
    "no hit (reach 0)",
    "The short release (every Bankai after the first; the cine's spine): the blade held up before her face, eyes closed, still; a 2 f snap up onto the toes under the white-out; still; then down into the still figure.",
    [("0", "zero's stance (she enters from any of the three)"),
     ("1-6", "both hands bring the blade up vertical before her face (Ep411's guard), the head bows; the hands high enough that the long blade's tip clears the plaza (eased)"),
     ("6-9", "held dead still, eyes closed"), ("9-11", "the hinge: ONE 2 f snap to the risen figure (onto the toes, the head lifted, the blade still vertical): the white-out covers it"),
     ("11-15", "held tall and still: the pillar rises (look); the sleeves have fallen to the elbows (K2)"),
     ("15-23", "eased, slower (8 frames: the long blade's tip travels about 3 m, so no frame over 0.75 m): the heels down, the blade turns down and across into ru-b-stance-1's f0")],
    ["from ru-hakka (raise, then level), re-ended on the still figure", "from ru-s-stance-2's two-hand vertical guard, held, then opened down and across"],
    tempo="-", status="new", frm=["ru-hakka", "ru-s-stance-2"],
    # DEVLOG §935: round 1's pick (b0_a0) ends in stance-1's figure but whips the long blade down at 1.75 m a frame on the "eased" f18-23
    checks=[{"what": "tip_speed", "frames": [12, 23], "max": 0.75}],
    skip={"reach": "a beat with no hit volume", "link": "entered with blend 4 from any of zero's stances",
          "peak_on_hit": "no strike: the fastest frames are the f9-11 hinge under the white-out (B9)",
          "rhythm": "no strike at S: the settle into the stance is eased on purpose"},
    why="canon A (Ep385: eyes closed and still, the one-frame white-out, the bloom while she is still; anime §2, §6); B9, K2. Authored on ru-ice: the re-entry plays it whole in the Bankai, the floor's worst case (the cine swaps the blade at f46)"))
rows.append({"clip": "ru-hakka-slide", "body": BB, "weapon": BW, "move": None, "role": "beat", "striker": "tip",
    "enter": E("ru-hakka-in", 11), "frames": {"length": 30, "reach": "no hit (cine only, RU-HAKKA-CINE f126-156)"},
    "tempo": "-", "status": "new",
    "intent": "Canon's level slide-out: from the risen figure the heels come down, the long blade turns down to level at shoulder height and slides out at full arm to her front-right; a dead stop, held.",
    "beats": [{"f": "0", "pose": "ru-hakka-in f11 (risen, the blade vertical before her)"},
              {"f": "1-10", "pose": "the heels come down; the right hand turns the blade down to level at shoulder height, the left hand leaves the hilt to her own line (C6)"},
              {"f": "10-20", "pose": "slid out level at full arm to her front-right, the right sleeve trailing (K3); a dead stop on f20"},
              {"f": "20-30", "pose": "held: the body still, the sleeve and ribbon settling (K1)"}],
    "directions": ["from ru-hakka (raise, then level), re-timed to stop on f20", "from ru-b-stance-2's level line, reached from the vertical"],
    "from": ["ru-hakka"], "skip": {"reach": "a beat with no hit volume", "link": "a cine cut from ru-hakka-in f11"},
    "why": "canon A (HakkaNoTogame.gif 10.15-11.6 s: the blade slid out level); hakka-cine.md; B1, B3, B9, K1, K3"})

def bj(clip, move, role, enter, S, A, R, reach, intent, beats, directions, aim=None, skip=None, why=None):
    return brow(clip, move, role, "tip", enter, S, A, R, reach + "; " + B_SLIDE, intent, beats, directions, tempo="-",
                status="new", aim=aim, skip=skip, why=why)

rows.append(bj("ru-b-j1", "rukia/bankai/ru-b-j1", "opener", E("ru-s-stance", 0), 14, 3, 11,
    "the tip 1.8 m on f14-16 (audit 1.65-1.95); measured: ru-s-j1 as keyed on ru-ice 1.755",
    "A level sweep at full arm at shoulder height, right to left; the right sleeve trailing; a dead stop, frozen.",
    [("0", "the stance"), ("2-8", "eased: the blade drawn back level behind her right shoulder, the body turning a little away, the left hand to her belly"),
     ("8-11", "held (the tell)"), ("11-14", "release: the level sweep at full arm across at shoulder height"),
     ("14-16", "the hit"), ("17-21", "carried past to her left, decelerating, a dead stop; held (the sleeve carries on: K1)"),
     ("22-27", "a slow thaw: the blade level on her left: J2's f0")],
    ["from ru-s-j1 (decompile at rukia/bankai/ru-b-j1, weapon ru-ice): its arc raised to shoulder height and held at the end", "from the stance: the coil and the sweep keyed every ~45°"],
    aim={"height": [0.85, 1.3]}, why="B1, B3, B8, K1, K3"))
rows.append(bj("ru-b-j2", "rukia/bankai/ru-b-j2", "link", E("ru-b-j1"), 8, 3, 12,
    "the tip 1.8 m on f8-10; measured: ru-s-j2 on ru-ice 1.822",
    "The return: a level backhand at chest height, left to right; a dead stop, frozen.",
    [("0", "J1's last pose"), ("2-5", "the forearm turns over, the blade level at her left"),
     ("6-8", "release: the backhand at chest height"), ("8-10", "the hit"),
     ("11-15", "a dead stop on her right; held"), ("16-22", "a slow thaw: J3's f0")],
    ["from ru-s-j2 (decompile, weapon ru-ice), raised to chest height", "from J1's last pose: the backhand turned from the hips"],
    aim={"height": [0.75, 1.15]}, why="B1, B3, B8"))
rows.append(bj("ru-b-j3", "rukia/bankai/ru-b-j3", "link", E("ru-b-j2"), 9, 3, 13,
    "the tip 1.8 m on f9-11; measured: ru-s-j3 on ru-ice 1.882",
    "The vertical cut, two hands: the blade up at her right shoulder on the push (the sleeves fall), down on the arrival straight ahead, stopping at knee height.",
    [("0", "J2's last pose"), ("2-5", "both hands take the hilt and raise the blade vertical by her right shoulder; the sleeves fall down the forearms (K2)"),
     ("6-9", "release: straight down ahead"), ("9-12", "the hit: the blade passing his chest to waist"),
     ("12-16", "a dead stop at knee height; held"), ("17-24", "a slow thaw: the blade low ahead: J4's f0")],
    ["from ru-s-j3 (decompile, weapon ru-ice), two-handed", "from J2's last pose: raise, then cut; no step"],
    aim={"height": [0.5, 1.4]}, why="canon A (two hands for the big stance); B3, B8, K2"))
rows.append(bj("ru-b-j4", "rukia/bankai/ru-b-j4", "link", E("ru-b-j3"), 8, 3, 12,
    "the tip 1.8 m on f8-10; measured: ru-s-enbu on ru-ice 1.738",
    "The low sweep at knee height, right to left, the hips turning; the knees bend moderately (the long hem); a dead stop low-left.",
    [("0", "J3's last pose"), ("2-5", "the knees bend (the hips no more than 0.2 m low: K5), the blade carried low to her right"),
     ("6-8", "release: the sweep at knee height to her left"), ("8-10", "the hit"),
     ("11-15", "a dead stop low on her left; held"), ("16-22", "a slow thaw, the hips rising: J5's f0")],
    ["from ru-s-enbu (decompile, weapon ru-ice), its crouch capped at 0.2 m", "from J3's last pose: the hips turn the sweep"],
    aim={"height": [0.1, 0.6]}, why="B2, B3, B8, K5"))
rows.append(bj("ru-b-j5", "rukia/bankai/ru-b-j5", "ender", E("ru-b-j4"), 12, 3, 18,
    "the tip 2.2 m on f12-14 (audit 2.05-2.35); measured: ru-s-k3 (a step-cut) on ru-ice 1.95, so the half step plus a lean must add about 0.15 m; if no cell reaches 2.05, hand back (the Director then gives it L3)",
    "The rising diagonal: a half step and the rise onto the toes, the blade from low-left to high-right; frozen longest (the hem lifts).",
    [("0", "J4's last pose (low on her left)"), ("2-8", "eased: the blade low on her left, the wrist cocked; held from f6 (the tell)"),
     ("9-12", "release: the half step and the rising diagonal, onto the toes (K6)"), ("12-14", "the hit: the tip passing his chest upward"),
     ("15-24", "a dead stop high on her right; held (zanshin); the head last (見得)"), ("25-32", "the thaw: the heels down slowly")],
    ["from ru-s-k3 (decompile, weapon ru-ice): its step kept, the arc turned to rise", "from J4's last pose: the step and the rise as one push"],
    aim={"height": [0.7, 1.6]}, why="B2 (the one step of the NA), B3, B8, C4, K6"))
rows.append(brow("ru-b-sa", "rukia/bankai/ru-b-sa", "opener", "tip", E("ru-s-stance", 0), 12, 4, 18,
    "hit volume 2.6 m; the ru-ice tip at full arm about 1.6-1.8 m; the rest by L3",
    "The 回り: from rest, one pivot on the spot with the blade level at full arm drawing a ring of mist; the hem bells out (canon's cooling flare).",
    [("0", "the stance"), ("1-6", FAST(12, 6)),
     ("6-12", "one unbroken pivot on the spot (no step, ≤ 270°), the blade level at full arm at chest height, the hem belling (K4)"),
     ("12-16", "the hit: the blade crossing his line"), ("17-24", "a dead stop; held while the hem settles (K1)"),
     ("25-33", "eased into J1's last pose (the blade level on her left): J2's f0")],
    ["from ru-spin (decompile, weapon ru-ice): its coil removed, a key every ~90° of the turn", "from the stance: the feet turning in place, the arm level"],
    tempo="快", status="new", aim={"height": [0.7, 1.3]}, skip={"reach": L3, "tell": FAST_TELL},
    why="canon A (the cooling turn's bell, SodeNoShirayuki.gif 0-1.5 s; buyō 回り C); B2, K4; style §1"))

# ---- 霞の柱 (pointer 1): 慢 快 慢, AS1 快 ----
rows.append(brow("ru-b-n1a", "rukia/bankai/ru-b-n1a", "opener", "tip", E("ru-b-stance-1", 0), 16, 3, 18,
    "hazard RU-RING at f16 (r 2.6 round her): " + HAZ,
    "Canon's battle stance: both hands raise the blade vertical before her face and hold; then drive it point-down at her feet: the ring.",
    [("0", "ru-b-stance-1"), ("2-6", SLOW(16, 6) + " The coil: both hands raise the blade vertical before her face; the sleeves fall to the elbows (K2)"),
     ("6-13", "held"), ("14-16", "the snap: the blade driven point-down at her feet, the heels down"),
     ("17-25", "held, the point in the plaza at her feet, both hands on the pommel"), ("26-36", "n1b's f0 (unchanged)")],
    ["from the stance: raise, hold, drive", "from ru-hakka-in's raise (row above), the drive added"],
    tempo="慢", status="new", skip={"reach": HAZ, "tip_floor": FLOOR},
    why="canon A ('hold up Sode no Shirayuki in a battle stance'; Ep411's vertical guard); B4, K2; style §1"))
rows.append(brow("ru-b-n1b", "rukia/bankai/ru-b-n1b", "link", "tip", E("ru-b-n1a"), 13, 3, 18,
    "hazard RU-PILLAR-SELF at f13 (r 2.8 round her): " + HAZ,
    "From the planted point, nothing; then the blade ripped straight up along her body to overhead, onto the toes: the pillar.",
    [("0", "n1a's last pose"), ("1-8", FAST(13, 8) + " The mist ring spreads (look)"),
     ("8-13", "one unbroken rip: the blade drawn up along her body to overhead, onto the toes, one line from the feet to the tip"),
     ("13-16", "the pillar"), ("17-24", "held tall (the sleeves at the shoulders, the hem lifted: K2, K6)"), ("25-33", "the arms stay high: n1c's f0")],
    ["from n1a's last pose: one rip, keyed at the hip, the chest, the head and overhead", "from ru-s-tsurara's lift (seed only), carried to overhead"],
    tempo="快", status="new", skip={"reach": HAZ},
    why="canon A (the pillar rising from where she stands); B4, K2, K6; style §1"))
rows.append(brow("ru-b-n1c", "rukia/bankai/ru-b-n1c", "ender", "tip", E("ru-b-n1b"), 16, 3, 30,
    "hazard RU-PILLAR-SELF at f16 (r 3.4 round her, the sky pillar): " + HAZ,
    "Both hands high, held: the battle stance's raise shown long; then the whole blade dropped point-down to her feet: the pillar to the sky. She is the still centre.",
    [("0", "n1b's last pose (high)"), ("2-5", SLOW(16, 5) + " The coil: both hands on the hilt high above her head, the head lifting, the point up"),
     ("5-13", "held"), ("14-16", "the snap: the blade dropped point-down to her feet, the heels down"),
     ("17-30", "held (the still centre); the ribbons loop round her"), ("31-48", "eased into ru-b-stance-1's pose")],
    ["from n1b's last pose: hold high, drop", "from ru-drop (seed only)"],
    tempo="慢", status="new", frm=["ru-drop"], skip={"reach": HAZ, "tip_floor": FLOOR},
    why="canon A (the release's pillar; the end figure with the ribbons looping); B4, B5, C4; style §1"))
rows.append(brow("ru-b-as1", "rukia/bankai/ru-b-as1", "link", "tip", AE("ru-b-j2", 10), 10, 3, 20,
    "hit volume 2.6 m; the ru-ice tip about 1.8 m as the cut passes in front; the rest by L3",
    "Out of J1 / J2: one-handed, the blade rises in front from low to overhead, onto the toes, frozen at the top.",
    [("0", "J2's f10 (the blade level out to her right at chest height)"), ("1-5", FAST(10, 5)),
     ("5-10", "one unbroken rising cut in front, one hand, onto the toes"), ("10-13", "the hit"),
     ("14-22", "frozen at the top (the sleeve falls: K2)"), ("23-32", "the thaw: down into ru-b-stance-1's pose")],
    ["from J2's f10: the arm alone rises, then the toes", "from ru-s-hainawa (seed only), re-aimed upward in front"],
    tempo="快", status="new", aim={"height": [1.3, 2.8], "side": [0.0, 0.25]}, skip={"reach": L3, "link": AS_LINK},
    why="B4 (the vertical line), K2, K6; style §1"))

# ---- 白霞の波 (pointer 2): 快 慢 快, AS2 慢 ----
rows.append(brow("ru-b-n2a", "rukia/bankai/ru-b-n2a", "opener", "tip", E("ru-b-stance-2", 0), 16, 3, 18,
    "hazard RU-FAN at f16 (0-8 m): " + HAZ,
    "Canon's slide-out: from the level stance, nothing; then the blade drawn back a hand's width and slid out level at full arm; a dead stop: the wave.",
    [("0", "ru-b-stance-2 (side-on, the blade level at him)"), ("1-10", FAST(16, 10) + " Frost runs along the blade (L4)"),
     ("10-16", "one unbroken slide-out: back a hand's width, then out level at full arm, the right sleeve trailing (K3), the left hand to her line"),
     ("16-19", "a dead stop: the wave"), ("20-26", "held (the sleeve settles: K1)"), ("27-36", "eased: n2b's f0")],
    ["from the stance: only the sword arm and shoulder move", "from ru-hakka's level slide (seed only)"],
    tempo="快", status="new", frm=["ru-hakka"], skip={"reach": HAZ, "tell": FAST_TELL},
    why="canon A (the blade held level, slid out horizontally, then the wave; HakkaNoTogame.gif 10.2-11.4 s); B1, K3; style §1"))
rows.append(brow("ru-b-n2b", "rukia/bankai/ru-b-n2b", "link", "tip", E("ru-b-n2a"), 14, 3, 18,
    "hazard RU-FAN at f14 (0-9 m): " + HAZ,
    "Hakuren's high guard: both hands raise the blade vertical high and hold; then cut down and forward to level at shoulder height: the wave off the tip.",
    [("0", "n2a's last pose"), ("2-5", SLOW(14, 5) + " The coil: both hands take the hilt and raise the blade vertical high before her; the sleeves fall (K2)"),
     ("5-11", "held"), ("12-14", "the snap: down and forward to level at shoulder height, pointed at him"),
     ("14-17", "a dead stop, level"), ("18-24", "held"), ("25-34", "eased: n2c's f0 (the blade level forward, both hands)")],
    ["from n2a's last pose: raise two-handed, hold, cut to level", "from ru-s-hakuren's high guard (seed only)"],
    tempo="慢", status="new", frm=["ru-s-hakuren"], skip={"reach": HAZ},
    why="canon A (the wave 'similar to Hakuren'; Hakuren's two-hand high guard, ch. 235); B1, K2; style §1"))
rows.append(brow("ru-b-n2c", "rukia/bankai/ru-b-n2c", "ender", "tip", E("ru-b-n2b"), 16, 3, 32,
    "hazard RU-FAN at f16 (0-10 m): " + HAZ,
    "From the level blade, nothing; then both hands drive it straight out at full arm, rising onto the toes; frozen longest while the cloth settles.",
    [("0", "n2b's last pose"), ("1-10", FAST(16, 10)),
     ("10-16", "one unbroken drive: the hilt to the chest and straight out at full arm, onto the toes (K6)"),
     ("16-19", "a dead stop: the full wave"), ("20-34", "frozen longest (the hem, sleeves and ribbon settle: K1)"), ("35-50", "the thaw into ru-b-stance-2's pose")],
    ["from n2b's last pose: pull and drive as one motion", "from ru-s-byakurai's push (seed only), two-handed"],
    tempo="快", status="new", skip={"reach": HAZ},
    why="canon A (the wave over the city); B1, B3, K1, K6; style §1"))
rows.append(brow("ru-b-as2", "rukia/bankai/ru-b-as2", "link", "tip", AE("ru-b-j4", 10), 12, 3, 16,
    "hit volume 3.5 m; the ru-ice tip about 1.8 m; the rest by L3",
    "Out of J3 / J4: the blade carried low to her left and held, the wrist cocked; then the rising sweep left to right: the wave lifts him.",
    [("0", "J4's f10 (the blade at knee height crossing to her left)"),
     ("1-4", SLOW(12, 4) + " The coil: the blade low on her left, the wrist cocked, the edge up"),
     ("4-9", "held"), ("10-12", "the snap: the rising sweep left to right, up to shoulder height"),
     ("12-15", "the hit"), ("16-18", "a dead stop high on her right; held"), ("19-30", "the thaw into ru-b-stance-2's pose")],
    ["from J4's f10: cock, hold, rise", "from ru-s-hyoreki (seed only), the arc widened"],
    tempo="慢", status="new", aim={"height": [0.55, 1.3]}, skip={"reach": L3, "link": AS_LINK},
    why="B1, B3; style §1"))

# ---- 風化 (pointer 3): 慢 快 慢, AS3 快 → AS3b 慢 ----
rows.append(brow("ru-b-n3a", "rukia/bankai/ru-b-n3a", "opener", "tip", E("ru-b-stance-3", 0), 16, 3, 18,
    "the tip 2.4 m on f16-18 (audit 2.25-2.55; + the sim's 3.0 m glide). Measured: the pilot's glide thrust on ru-ice draws 2.254 (passes by 0.004): full arm and a lean at the touch",
    "The touch: the hilt drawn back along the diagonal and held while she glides in, the point on his chest line; then the point laid on his chest: a touch, not a stab.",
    [("0", "ru-b-stance-3"), ("2-5", SLOW(16, 5) + " The coil: the hilt drawn back along the diagonal to her right shoulder, the point still on his chest line"),
     ("5-13", "held while the sim glides her in (the hem trails: K1)"),
     ("14-16", "the snap: the point extended along the diagonal onto his chest at full arm, a lean"),
     ("16-19", "held ON him"), ("20-27", "held"), ("28-36", "eased: the tip still at him: n3b's f0")],
    ["from the pilot's glide thrust (docs/research/anim-pipeline/pilot/b1_a1, seed only; weapon ru-ice) re-aimed along the diagonal", "from the stance: only the arms and the lean move"],
    tempo="慢", status="new",
    why="canon A (the official 「氷の塵となって風化」: the touch first); B7; style §1"))
rows.append(brow("ru-b-n3b", "rukia/bankai/ru-b-n3b", "link", "tip", E("ru-b-n3a"), 12, 3, 18,
    "hit volume 2.6 m; the ru-ice tip about 2.2 m pressed in; the rest by L3",
    "The press: the tip on him, nothing; then both hands turn the blade flat and press it in a short way: he freezes.",
    [("0", "n3a's last pose"), ("1-7", FAST(12, 7) + " The frost spreads from the tip (look)"),
     ("7-12", "one unbroken press: both hands on the hilt, the blade turned flat, pressed in a short way, the body leaning in"),
     ("12-15", "the hit"), ("16-24", "held pressing (stun)"), ("25-32", "eased: the blade withdrawn a little along the diagonal: n3c's f0")],
    ["from n3a's last pose: the second hand joins, turn, press", "the press as a 5 f push from the held touch"],
    tempo="快", status="new", skip={"reach": L3},
    why="B7 (the press, a tame on contact); style §1"))
rows.append(brow("ru-b-n3c", "rukia/bankai/ru-b-n3c", "ender", "tip", E("ru-b-n3b"), 16, 3, 32,
    "hit volume 3.2 m: drawn by L3's ice dust on him",
    "The crumble: the blade withdrawn slowly along the diagonal to her right shoulder and held; then one wrist turn and he crumbles to ice dust.",
    [("0", "n3b's last pose"), ("2-6", SLOW(16, 6) + " The coil: the blade withdrawn along the diagonal to her right shoulder, the point still toward him"),
     ("6-13", "held"), ("14-16", "the snap: the wrist turns (扇の手, the wrist leads, the flat flashes)"),
     ("17-31", "held (zanshin), the head last (見得)"), ("32-50", "eased into ru-b-stance-3's pose")],
    ["from n3b's last pose: withdraw, hold, turn the wrist", "from ru-s-k2 (seed only), its cut replaced by the wrist turn"],
    tempo="慢", status="new", skip={"reach": L3},
    why="canon A (「氷の塵となって風化」); B7, C4; style §1"))
rows.append(brow("ru-b-as3", "rukia/bankai/ru-b-as3", "link", "tip", AE("ru-b-j5", 14), 10, 3, 14,
    "hit volume 3.4 m; the ru-ice tip about 2.0 m with the half step; the rest by L3",
    "Out of J5: the blade still high, nothing; then the diagonal cut from high right to low left through him with a half step; a dead stop.",
    [("0", "J5's f14 (the blade high on her right)"), ("1-5", FAST(10, 5)),
     ("5-10", "one unbroken diagonal cut, high-right to low-left, with a half step"), ("10-13", "the hit"),
     ("14-26", "a dead stop low on her left; held (the sleeves swing on: K1): AS3b's f0")],
    ["from J5's f14: the cut as one motion", "from ru-s-sojin (seed only), its swing kept, the coil removed"],
    tempo="快", status="new", skip={"reach": L3, "link": AS_LINK},
    why="B4 (the diagonal), B2 (the half step), K1; style §1"))
rows.append(brow("ru-b-as3b", "rukia/bankai/ru-b-as3b", "ender", "tip", E("ru-b-as3"), 14, 4, 32,
    "hit volume 3.4 m: drawn by L3's ice dust on him",
    "From low-left the wrist cocks and holds; then the reverse rising diagonal crosses AS3's line into an X, frozen high right; he crumbles.",
    [("0", "AS3's last pose"), ("2-5", SLOW(14, 5) + " The coil: the wrist cocked, the blade edge-up, the body coiled low-left"),
     ("5-11", "held"), ("12-14", "the snap: the reverse rising diagonal, low-left to high-right"),
     ("14-18", "the hit"), ("19-35", "frozen high on her right (the hem lifted: K6)"), ("36-49", "the thaw into ru-b-stance-3's pose")],
    ["from AS3's last pose: cock, hold, rise", "from ru-s-shirafune (seed only), its arc mirrored to rise"],
    tempo="慢", status="new", skip={"reach": L3},
    why="B4, B7, C4, K6; style §1"))

# ------------------------------ groups (the pipeline's batches) ------------------------------
groups = [
 {"group": 1, "clips": ["ru-z-j1", "ru-z-j2", "ru-z-j3"], "why": "RE-CUT (R20): one refine cell each on the accepted sheet, in parallel (the root is 0 in every key, so J1's last = J2's f0 and J2's last = J3's f0 do not move). After install the lead un-ignores duel-look/tests/art.rs art_rukia_zero_j_reach. Rung 5: hold J on the page and look at each frozen tell"},
 {"group": 2, "clips": ["ru-z-j4", "ru-z-j5", "ru-z-sa"], "why": "the NA's tail: j4 then j5 (serial); sa in parallel. The review shows the five J strips and the five frozen tells side by side: five silhouettes?"},
 {"group": 3, "clips": ["ru-z-n1a", "ru-z-n1b", "ru-z-n1c", "ru-z-as1"], "why": "凍觸 慢快慢 + AS1 快. Serial n1a > n1b > n1c; as1 after group 1"},
 {"group": 4, "clips": ["ru-z-n2a", "ru-z-n2b", "ru-z-n2c", "ru-z-as2"], "why": "氷震 快慢快 + AS2 慢. Serial n2a > n2b > n2c; as2 after ru-z-j4"},
 {"group": 5, "clips": ["ru-z-n3a", "ru-z-n3b", "ru-z-n3c", "ru-z-as3", "ru-z-as3b"], "why": "静止 快慢快 + AS3 慢 > AS3b 快. Two serial chains; as3 after ru-z-j5"},
 {"group": 6, "clips": ["ru-b-stance-1", "ru-b-stance-2", "ru-b-stance-3", "ru-hakka-in", "ru-hakka-slide"], "why": "the Bankai's stances in parallel (`apart` on the three); ru-hakka-in after stance-1; ru-hakka-slide after ru-hakka-in. ru-ice is in the data already (no stub). Audit the Bankai idle ru-s-stance once with ru-ice for tip_floor"},
 {"group": 7, "clips": ["ru-b-j1", "ru-b-j2", "ru-b-j3", "ru-b-j4", "ru-b-j5", "ru-b-sa"], "why": "after question 2 is answered (it decides B_SLIDE). Serial j1 > j5; sa after j1"},
 {"group": 8, "clips": ["ru-b-n1a", "ru-b-n1b", "ru-b-n1c", "ru-b-as1"], "why": "霞の柱 慢快慢 + AS1 快. Serial n1a > n1c (after ru-b-stance-1); as1 after ru-b-j2"},
 {"group": 9, "clips": ["ru-b-n2a", "ru-b-n2b", "ru-b-n2c", "ru-b-as2"], "why": "白霞の波 快慢快 + AS2 慢. Serial (after ru-b-stance-2); as2 after ru-b-j4"},
 {"group": 10, "clips": ["ru-b-n3a", "ru-b-n3b", "ru-b-n3c", "ru-b-as3", "ru-b-as3b"], "why": "風化 慢快慢 + AS3 快 > AS3b 慢. Two serial chains (after ru-b-stance-3; as3 after ru-b-j5)"},
]

notes = [
 "REDESIGN (the user, 2026-12-20): 「絕對零度跟卍解動作請根據原版風格與戰鬥特色重新設計」. style.md §5 lists what changed. The 2026-12-19 answers still hold: 「可以」, 「特效補＋卍解長冰刀」, 「也改 5 段」, 「每招各自新做」; and R19-R25 (DUEL_RUKIA_CORE §18).",
 "RECUT (measured 2026-12-20, audit 639c719d, the repo data: zero J reach 1.3, slide 0.3): the accepted J1-J3 sheets with root f set to 0.0 on every key after f0 score 1.0 with no failed check; art 1.313 / 1.236 / 1.267 (were 1.649 / 1.549 / 1.666 with the slide-in, which now fail reach at 1.3); aim inside the old bands (J1 0.72-0.82, J2 0.45-0.65 to her right front, J3 0.61-0.96); the frozen frames f11 / f5 / f6 fall inside each sheet's held coil. Body rukia-zero gives the same numbers (same rig and scale).",
 "ICE (measured 2026-12-20, ru-ice len 1.34, body rukia-bankai, Shikai clips decompiled at the Bankai moves, as keyed with their 0.22-0.40 m slide-in): ru-s-j1 1.755 (J1 band 1.65-1.95), ru-s-j2 1.822, ru-s-j3 1.882, ru-s-enbu 1.738: J1-J4 pass. ru-s-k3 (step-cut) 1.951 vs J5's 2.05-2.35: 0.1 short, so J5 needs its half step and a lean. ru-thrust 2.007; the pilot's glide thrust (b1_a1) 2.254 vs n3a's 2.25-2.55: passes at the edge. tip_floor worst -0.17 (limit -0.5). With the root zeroed (question 2's planted case): 1.502 / 1.656 / 1.565 / 1.566, J5's step-cut 1.599 (it would need its half step for 1.9).",
 "TEMPO (R23, style §1): each SP row carries `tempo` and its beats say it. 慢 passes the audit as written; 快 passes rhythm and peak_on_hit (the peak is in the last frames); a 快 opener (zero sa, n2a, n3a; Bankai sa, n2a) skips `tell` (FAST_TELL). The Body never turns a 快 row into a 慢 one to pass `tell`.",
 "ZERO J (R19): the `measure` line of each J row is checked by the Body with clip-fk on the finalist (the audit's `tell` runs on openers only): the coil still on S-4..S-3. A finalist that moves there is not a finalist.",
 "FRAMES: f is game frames at 60 Hz; length = S + A + R; the hit key on S. Stances: dur 2.4 s = f 144. The rows were checked against moves.json by build_plan.py's check (below).",
 "HAZARDS: reach skipped; beats keyed to the hazard's frames (RU-MARK placed f2, fires at S; RU-LINE / RU-RING / RU-PILLAR-SELF / RU-FAN at S). A point set into the plaza skips tip_floor; floor (the body) still applies.",
 "LINKS: links start with blend 0; a row's last beat names its successor's f0. SA ends on J2's f0. AS rows enter at their J's last active frame (AS1 from J2 f10, AS2 from J4 f10, AS3 from J5 f14), link skipped, installed with blend 3. `enter` frame 'last' for a predecessor; install the predecessor into the scratch data copy first (DUEL_DATA_DIR=<copy> anim.py install <node>); delete audit.json in downstream nodes after.",
 "J4/J5 (measured 2026-12-20, probe sheets on the repo data, body rukia-zero): J5 (reach 1.5, aim 0.6-1.25) with the ru-s-k3 key-4 hit key: root 0 → 1.313 (fails reach), root 0.15 → 1.433 (1.0). J4 (reach 1.3) with the hips 0.15 down: ru-s-hyoreki key 1 at root 0.1 → 1.284, tip 0.69 m up; ru-drop key 3 → 1.393, 0.77 m; ru-s-k3 key 4 → 1.393, 0.83 m: reach passes, so J4's band is 0.3-0.7 and the blade is angled a little down. The recut J1-J3's frozen frames measure 0.000 / 0.002 / 0.001 m of joint motion (clip-fk at each clip_speed, S-4 → S-3).",
 "STANCES (the Bankai's three, group 6; the rule group 1 used): a stance audits floor checks only and shipped stances score 1.0, so the audit cannot rank them. Round: attempt 0 on the row's directions; a refine cell only for a cell under 1.0. Rank by `anim.py apart`: for every triple (a ru-b-stance-1, -2 and -3 cell, each at 1.0) run `anim.py apart <s1 cell> <s2 cell> <s3 cell>`; a triple is eligible when all three pair rows are ok; the finalists are the eligible triple with the largest smallest `joints` over its rows, plus a second triple only if within 0.02 of it and not sharing all three cells. No eligible triple: hand back blocked with the apart rows. apart's limits (joints 0.12 / tip 0.5) are first guesses, so the group review decides the look.",
 "CLOTH: the Bankai body's long hem and sleeves are in work; the pipeline cannot see cloth, so K1-K6 live in the beats and the review. Before installing any Bankai clip, look at it on the real page with the cloth (rung 5).",
 "INSTALL SCOPE: ru-ice is already the Bankai's weapon in every clip it plays (§18.7); the new clips only replace the borrowed ones.",
]

look_tasks = {
 "L1": "zero 凍觸: the frost bloom off the left palm, carrying a palm from ~1 m to the hit volume (n1a, n1b, n1c, as1).",
 "L2": "zero: the frost trail off the tip, the ground spike, the shatter on him (sa, as2, n3a, n3b, as3, as3b).",
 "L3": "Bankai: the mist off the ice blade's path and the ice dust on him (sa 2.6, as1 2.6, n3b 2.6, n3c 3.2, as2 3.5, as3 / as3b 3.4).",
 "L4": "NEW: a 快 segment's f0 cue, so the quiet start reads as a taken press: frost on the palm or the tip, the ribbon lifting (zero sa, n1b, as1, n2a, n2c, n3a, n3c, as3b; Bankai sa, n1b, as1, n2a, n2c, n3b, as3). Presentation only.",
}

plan = {"batch": "rukia zero + bankai, redesign 2026-12-20 (DUEL_RUKIA_CORE §15-§18; R19-R25)", "style": "style.md (2026-12-20)",
        "notes": notes, "look_tasks": look_tasks, "groups": groups, "rows": rows}

# ------------------------------ checks (run on every build) ------------------------------
built = [r for r in rows if r["status"] != "keep"]
grouped = sum((g["clips"] for g in groups), [])
assert sorted(grouped) == sorted(r["clip"] for r in built) and len(grouped) == len(set(grouped)), "every built row in one group"
try:
    moves = {m["id"]: m for m in json.load(open(os.path.join(DATA, "moves.json")))}
    names = lambda f: set(json.load(open(os.path.join(DATA, f))))
    bodies, weapons = names("bodies.json"), names("weapons.json")
except FileNotFoundError:
    moves = None
if moves is not None:
    for r in built:
        assert r["body"] in bodies and r["weapon"] in weapons, r["clip"]
        if r.get("move"):
            m, fr = moves[r["move"]], r["frames"]
            assert (m["s"], m["a"], m["r"]) == (fr["S"], fr["A"], fr["R"]), (r["clip"], m["s"], m["a"], m["r"])
tempo = {}
for r in built:
    tempo[r["tempo"]] = tempo.get(r["tempo"], 0) + 1
plan["totals"] = {"slots": len(rows), "keep": len(rows) - len(built),
                  "recut": sum(r["status"] == "recut" for r in rows), "new": sum(r["status"] == "new" for r in rows),
                  "tempo": tempo, "groups": len(groups)}
json.dump(plan, open(OUT, "w"), ensure_ascii=False, indent=1)
print(json.dumps(plan["totals"], ensure_ascii=False))
