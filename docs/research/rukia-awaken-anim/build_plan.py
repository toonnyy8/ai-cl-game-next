import json
# Director plan pass 2 (2026-12-19), after the user's answers (verbatim choices):
#   plan 「可以」; reach 「特效補＋卍解長冰刀」; NA 「也改 5 段」; shared clips 「每招各自新做」.
# Director research pass (2026-12-19, after the user's 「你設計動作時有先對相關的武術與遊戲/動畫的動作進行分析嗎？」 and 「好」):
#   style.md rewritten with sources (refs/martial.md, refs/games.md, refs/anime.md, rukia-rework/style-refs.md); every row of
#   groups 2-10 re-beaten and given a `why` naming its source (card rule ids C*, Z*, B* are style.md's); group 1 re-reviewed
#   (group1_rereview.json: J3 retake, the rest kept). Synthesis: refs/SYNTHESIS.md. No S / A / R changed (the sim's).
OUT = __import__("os").path.join(__import__("os").path.dirname(__file__), "plan.json")
B, W = "rukia", "sode-no-shirayuki"
BW = "ru-hakka-blade"   # the Bankai's own longer ice blade (task W1): weapons.json len 1.4, base 0.25 (measured: notes REACH CEILING)
STANCE_SKIP = {"link": "a stance is reached by the anim player's crossfade, never by a cut; frame 0 is the stance pose itself, as in the shipped per-pointer stances"}
AS_SKIP_LINK = "an AS cancels out of a J's recovery at whichever frame the press lands, so no single enter pose exists; it is installed with blend 3 (as Kenpachi's ke-kr-as*), and its frame 0 starts from the J's last active frame (enter)"
L1 = "drawn by look L1 (zero's frost bloom off the left palm); the palm itself at full extension"
L2 = "drawn by look L2 (zero's frost trail off the tip / the spike or shatter on him); the tip at the farthest the body allows, about the pilot's 1.9 m"
L3 = "drawn by look L3 (the Bankai's mist trail off the long blade, or the ice dust on him); the W1 blade's tip at the farthest the body allows, about 2.3 m at a full glide-lunge, 1.8-2.0 m otherwise"
BLADE = "no skip: the W1 blade (len 1.4, drawn 1.12 m at her scale 0.8) carries this reach"
# Director unblock pass (2026-12-19, group 1 blocked on ru-z-j1 `reach`): every shipped Rukia pose whose tip draws 1.45 m or more
# carries 0.24-0.66 m of root forward; with the root zeroed her tip tops out at 1.39 m (all 1.17-1.28 for the Shikai J1-J3 hit
# keys). So a 1.6 m link is drawn by a slide-in on the release, never planted (notes REACH BY SLIDE-IN).
SLIDE = ("a slide-in on the release (style C2): the root eased forward about 0.35-0.50 m from the held coil to the hit key (S), over at least 3 frames "
         "at no more than about 0.15 m a frame (never in one frame: ru-z-j3's 0.42 m in one frame was retaken), starting no later than the arm and "
         "arriving with it on S; the front knee takes it, the feet glide (摺り足), the head stays level; an opener's slide starts after its held "
         "tell (or creeps under 0.05 m a frame inside it, so the audit's tell still holds); back near the stance's by the last key (as the library "
         "seeds carry it: eased over those 3 frames they measure foot_slide 0.05-0.15). Not for a move with a sim slide (n1a, n3a, n3b, b-n3a)")
B_SLIDE = "the Shikai cut's own slide-in (root forward 0.22-0.40 m, as the keyed Shikai cuts carry it: the W1 numbers were measured WITH it; at root 0 the W1 tip falls short of the band), no lean beyond it (a lean overshoots 1.95)"

def row(clip, move, role, striker, enter, S, A, R, reach, intent, beats, directions, frm=None, skip=None, apart=None, weapon=W, library=None, why=None):
    r = {"clip": clip, "body": B, "weapon": weapon, "move": move, "role": role, "striker": striker,
         "enter": enter, "frames": {"S": S, "A": A, "R": R, "length": S + A + R, "reach": reach},
         "intent": intent, "beats": [{"f": f, "pose": p} for f, p in beats], "directions": directions}
    if frm: r["from"] = frm
    if skip: r["skip"] = skip
    if apart: r["apart"] = apart
    if library: r["library"] = library   # the brief's LIBRARY slot, verbatim: `from` seeds with their measured art
    if why: r["why"] = why               # the research behind the beats (style.md rule ids, refs § + grade): for the Director, not the animator
    return r

def brow(*a, **k):
    return row(*a, weapon=BW, **k)

def stance(clip, intent, f0, f72, apart, frm=None, weapon=W, directions=None, why=None):
    r = {"clip": clip, "body": B, "weapon": weapon, "role": "stance", "enter": {"clip": "ru-s-stance", "frame": 0},
         "dur": 2.4, "loop": True, "skip": STANCE_SKIP, "intent": intent,
         "beats": [{"f": "0", "pose": f0}, {"f": "72", "pose": f72},
                   {"f": "144", "pose": "Exactly the f0 pose: copy f0's from and set verbatim (loop seam)."}],
         "apart": apart}
    if frm: r["from"] = frm
    if directions: r["directions"] = directions   # DEVLOG §907: rows without directions gave three identical branch briefs
    if why: r["why"] = why
    return r

def reuse(move, clip, speed, why, note=None):
    r = {"move": move, "reuse": {"clip": clip, "clip_speed": speed, "why": why}}
    if note: r["reuse"]["note"] = note
    return r

def E(clip, frame="last"):
    # "last" (or -1) is read by both sheet.py and the audit since audit f318e07b; never {clip, key} here (the audit refuses it)
    return {"clip": clip, "frame": frame}

def AE(clip, f):
    return {"clip": clip, "frame": f"{f} (its last active frame, at its installed clip_speed)"}

rows = []
# ---------------- ZERO (weapon sode-no-shirayuki) ----------------
rows.append(reuse("rukia/zero (stance, pointer 1 凍觸)", "ru-s-stance-1", 1.0,
    "the raised open left palm is already the touch theme's sign (canon's catch is the same hand, higher); kits.json zero core.stances[0] stays"))
rows.append(stance("ru-z-stance-2",
    "Zero pointer 2 氷震: a wide, deep, square stance, the blade held low and across in front of her shins, the left palm open and turned down over it, as if pressing the cold into the ground (canon Ep411's wide low stance).",
    "Feet wider than her shoulders, square to him, knees well bent, hips low, trunk upright. The hilt in front of her right thigh, the blade slanting down to her left in front of the left shin, the tip at her left foot (measured on the accepted cell: hilt-to-tip 0.72 m against feet 0.74 m apart, so a blade from the right thigh cannot cross both shins AND reach past the left foot; Director review 3). The left arm reaches down and forward, the open palm turned down over the blade's middle, in front of her left knee and below her navel (MEASURE with duel-tools clip-fk: the left wrist below hip height and within about 0.15 m of the blade's line; reading the arm's joint signs failed twice). Head level, eyes on him. (Director unblock 2026-12-19: the old beat, the hand in front of her LEFT hip, could not lay the blade across both shins.)",
    "The breath: the hips sink the smallest amount and the left palm drifts a little lower; the tip does not move.",
    "Against zero's other two: the only wide, low one, the blade across her shins IN FRONT (stance 1's tip is behind her, stance 3's behind and on the floor).",
    directions=["from ru-s-stance-2 (decompile): its square base widened and sunk; the upright blade brought down to lie across the shins; the left hand off the hilt, palm turned down over the blade",
                "from the zero pose: the wide low base first (feet, knees, hips), then the blade laid across in front, then the palm",
                "from ru-s-stance f0 (the neutral idle): she sinks into the base and the sword hand comes across to her left hip, the blade falling across her shins"],
    why="ACCEPTED and installed (§18.4.1); research re-review 2026-12-19: KEEP. The pose holds (C8; anime §2 A: the figure still, the ribbon moving); its loop moves the whole body 2.4 cm with the breath and no pommel circle, so the ribbon may hang dead: check it on the real page (rung 5) and add C8's pommel circle only if it does (group1_rereview.json)"))
rows.append(stance("ru-z-stance-3",
    "Zero pointer 3 静止: canon −273's figure: low and utterly still, leaning a little forward, the blade held low behind her with the tip trailing on the plaza, the left arm hanging loose. Nothing breathes; the only motion is a tiny circle of the sword hand so the ribbon stirs.",
    "Feet a short step apart, the right foot back, knees deeply bent, the trunk leaning slightly forward, square to him. The right arm hangs back and down, nearly straight; the blade trails behind her right leg, the tip touching or just above the floor well behind her (never through it). The left arm hangs loose in front of the left thigh, palm open and down. Head level, eyes on him.",
    "No breath: body, head and left arm hold f0 exactly. Only the sword hand turns a circle of a few centimetres (quarters at f36 / f72 / f108, as ru-s-stance-3 does), the blade pivoting about its tip so the tip stays on its spot: the ribbon's look is driven by the pommel's motion (DUEL_RUKIA_CORE §13.1), a dead-still pommel gives a dead-still ribbon.",
    "Against ru-s-stance-1 (zero's pointer 1): the left palm is DOWN by the thigh not at the face, the body is low not upright, the tip is on the floor farther behind. Against ru-z-stance-2: the blade behind her, not across in front. Run `anim.py apart` on all three zero stances.",
    directions=["from ru-s-stance-3 (decompile; its pommel circle is the motion wanted): the tip moved from the floor in front to trailing behind her right leg; the body sunk and leaning a little forward",
                "from ru-s-stance-1 (decompile; its blade already trails low behind): the left palm dropped from the face to hang by the thigh, the body sunk and squared, the tip lowered to the floor",
                "from the zero pose: legs and lean first, then the hanging sword arm and the trailing blade, then the pommel circle"],
    why="ACCEPTED and installed (§18.4.1); research re-review 2026-12-19: KEEP (canon −273's figure A; the sword hand alone moves 4.7 cm round the loop: C8; Azami's held back-turned pose, games §2 C)"))

rows.append(row("ru-z-j1", "rukia/zero/ru-z-j1", "opener", "tip", E("ru-s-stance", 0), 14, 3, 12,
    "aim: the tip 1.6 m from her centre on f14-16 (the audit passes 1.45-1.75), drawn by " + SLIDE + "; the arm and blade one straight line AT him at the hit. Measured: planted, her tip tops out at 1.39 m; a hit pose with the sword arm across her chest loses about 0.3 m",
    "Zero's first cut: from stillness, one low-to-level rising draw cut, one-handed; the upper body barely moves, the blade does, and the weight slides in under it.",
    [("0", "the stance she is entered from"),
     ("2-9", "the sword hand slides back and down behind the right hip, the blade low behind her; the chest turns a little away; the open left palm rises in front at chest height like a sight (slow, eased)"),
     ("9-11", "held dead still (the tell): calm, no tremble"),
     ("11-14", "release: hips first, the weight sliding in (the slide-in), then the arm; the blade rises from low behind her right to level, the arm straightening at him"),
     ("14-16", "the hit: arm and blade one straight line pointed at him at waist-to-chest height, the tip at its farthest; held through the active frames"),
     ("17-21", "the cut carries on across to her LEFT at chest height, eased and slower than the release (settle; peak_on_hit: the fastest frame stays in f10-16)"),
     ("22-28", "she stays a beat, then the weight eases back near the stance's and the blade settles low on her left: this last pose is where ru-z-j2 starts")],
    ["from the stance: the arm coils back by the hip; on the release she slides in and the hit key starts from ru-s-k3 key 4 (a stepped level cut at him); the diagonal finishes across her left only after f16",
     "from the Shikai's J1 (decompile ru-s-j1 --move rukia/base/ru-j1): its coil keys slowed and held for the tell; the hit key starts from ru-s-hyoreki key 1 (the tip at him, low); the follow-through cut short",
     "the left palm leads: the palm goes forward first as the tell, the cut passes under it; the hit key starts from ru-drop key 3 (the tip at him, low)"],
    library=['{"clip": "ru-s-k3", "key": 4}: a stepped level cut, the tip straight at him 0.77 m up; art 1.65 m (its root forward 0.42)',
             '{"clip": "ru-s-hyoreki", "key": 1}: the tip straight at him 0.66 m up; art 1.54 m (root forward 0.42)',
             'NOT a hit seed: {"clip": "ru-s-j1", "key": 3} (the Shikai J1\'s farthest key, art 1.48): eased in from its own coil it fails foot_slide (0.32-0.46 m in one frame, as keyed or with the root carried to 0.40-0.45)',
             '{"clip": "ru-drop", "key": 3}: the tip at him 0.73 m up; art 1.60 m (root forward 0.36)',
             'not a hit pose: {"clip": "ru-s-j1", "key": 1} or 2 (its coil, the blade drawn back by the hip)'],
    why="ACCEPTED and installed (§18.4.1); research re-review 2026-12-19: KEEP. Measured: the tell held f8-f11 (C3), the root slides 0.38 m over f12-f14 (0.13 m a frame) with the arm, arriving together (C2: no later than the arm; martial §2.2 C 気剣体), the hit held f14-f16, then carried past his line and decelerating to f21 (C5, games P2.3 C) and a return slower than the strike (C4). The free hand at her own line (C6)"))
rows.append(row("ru-z-j2", "rukia/zero/ru-z-j2", "link", "tip", E("ru-z-j1"), 8, 3, 13,
    "aim: the tip 1.6 m from her centre on f8-10 (the audit passes 1.45-1.75), drawn by " + SLIDE + "; at the hit the arm and blade one straight line to her right front, never across her chest",
    "The return: a flat backhand cut on a LOWER line than J1 (waist height), left to right; the open left palm follows over the blade's path as if touching where it passed.",
    [("0", "ru-z-j1's last pose (blade low on her left)"),
     ("2-5", "the forearm turns over; the blade gathers at her left hip, level, the elbow bent"),
     ("6-8", "release: the weight slides in and the hips turn a little into the backhand (J2 shows more body than J1's arm: the string rises), the backhand sweeps flat left to right at waist height, BELOW J1's line, the arm straightening; the free hand stays over the blade, never thrown out the other way"),
     ("8-10", "arm straight out to her right front, blade level at waist height, the tip at its farthest"),
     ("11-23", "the left palm passes forward over the blade's line, then both ease back slower than the strike and settle to ru-z-j1's last pose (blade low on her left: the string's home, which ru-z-j3 starts from)")],
    ["the backhand turned from the elbow, the shoulders nearly still; the hit key starts from ru-s-shirafune key 6",
     "the backhand turned from the hips, the arm passive; the palm follow-through is the secondary action; the hit key starts from ru-s-j2 key 4 LOWERED to the waist and aimed at her right front, not out to her side"],
    library=['{"clip": "ru-kikon", "frame": 59}: the tip at her right front 0.62 m up; art 1.45 (root 0.21 forward): the slide-in carries it to about 1.6 (branch 0)',
             '{"clip": "ru-s-shimochiri", "frame": 9}: the tip at her right front 0.58 m up; art 1.24 with the root still: the full slide-in (about 0.40) carries it to about 1.55 (branch 1)',
             'MEASURE (clip-fk on the active frames): the tip at most about 0.65 m up, pointing to her right front (sideways x between about 0.4 and 1.0 times the forward distance), art 1.45-1.75 from a slide-in of 0.35-0.50 m. The old seeds (ru-s-shirafune key 6 at 0.83 m, ru-s-j2 key 4 at 1.29 m) sat above J1\'s line (0.72-0.77 m) and every refine inherited it (Director review 3).'],
    why="ACCEPTED and installed (§18.4.1); research re-review 2026-12-19: KEEP, the model link of the card: the hips move a frame before the arm (f6), the slide 0.29 m over 3 frames (C2; martial §2.1 B: the push, the arm last), the hit held f8-f10, a decelerating drift and hold to f15, then a slow return (C4, C5)"))
rows.append(row("ru-z-j3", "rukia/zero/ru-z-j3", "link", "tip", E("ru-z-j2"), 9, 3, 14,
    "aim: the tip 1.6 m from her centre on f9-11 (the audit passes 1.45-1.75; moves.json ru-z-j3 is 9/3/14 vol 1.6), drawn by " + SLIDE + "; the thrust straight at him",
    "Link 3 of 5, the point: the hips join the arm. From low on her right the blade comes level at her right hip, point at him; one short straight thrust at chest height, the weight sliding in behind it; the open left palm rides above the blade's spine.",
    [("0", "ru-z-j2's last pose = ru-z-j1's last (blade low on her left)"),
     ("2-5", "the blade carried across and drawn in level beside her right hip, point at him, the elbow back; the left palm comes over the blade, open, a hand above its spine (slow)"),
     ("5-6", "held (tame): the point on him"),
     ("6-9", "the push (RETAKE fix 1), moving on f7-f9: the right hip turns in and the weight slides in across these frames, never in one; the arm stays drawn back through f7, then drives the point straight forward at chest height on f8-f9, arriving with the weight on f9"),
     ("9-12", "the arm straight, the point at him; the left palm stays above the blade's spine or at her belly (RETAKE fix 2: never swung out behind her)"),
     ("12-15", "held (zanshin), the point on him"),
     ("16-25", "eased back: the blade drawn back and laid low across to her LEFT hip, edge out, the root back to the stance's: the pose ru-z-j4 starts from (UNCHANGED from the accepted cell: J4's enter)")],
    ["RETAKE, a refine of the accepted cell docs/research/rukia-awaken-anim/accepted/ru-z-j3/sheet.json: keep its f0, coil, hit key and last key; add push keys so the root moves on f7-f9 (at most about 0.15 m a frame) with the arm held back through f7; pin the left hand over the blade's spine on f9-f15",
     "RETAKE, the same refine, the left hand at her belly (not over the spine) on f9-f15"],
    library=['{"clip": "ru-thrust", "key": 4}: a straight thrust at him 0.91 m up; art 1.665 m (root forward 0.50) (the accepted cell\'s hit key seed: keep it)'],
    why="RETAKE (research re-review 2026-12-19, group1_rereview.json). Measured on the accepted cell: the pelvis 0.42 m between f8 and f9 after a dead hold f5-f8 (a teleport: martial §2.1 B, the push is the long part, §7.2 D; C2), and the left hand 0.40 m behind her chest on f10-f12 (C6, zero Z6; martial §1.3 C/D). Both fit inside S 9 (J1 and J2 already slide over 3 frames): a craft defect, not a frame limit"))
rows.append(row("ru-z-j4", "rukia/zero/ru-z-j4", "link", "tip", E("ru-z-j3"), 8, 3, 13,
    "the tip 1.6 m from her centre on f8-10 (within 0.15); proposed reach 1.6 (as J3)",
    "Link 4 of 5, the low line: the knees join. A half step in with the front foot and one flat backhand sweep at knee-to-hip height, left to right; the blade lives low.",
    [("0", "ru-z-j3's last pose (blade low across her left hip)"),
     ("2-4", "the coil: the knees bend and the weight settles onto the back leg, the blade sinking to knee height on her left, edge out; the left hand at her belly"),
     ("4-5", "held low (tame): the edge toward his shins"),
     ("5-8", "the push, moving on f6-f8: the hips lead; the front foot slides out a half step, lifting only in its last 2 frames and landing ON f8 with the hit, not before; the blade arrives last, sweeping flat left to right at knee-to-hip height as the hips turn (a low 胴 line)"),
     ("8-10", "the arm straight out to her right front, the blade level and low; the left hand at her belly"),
     ("11-14", "the blade carries on past his line to her right, decelerating, and stops low (no bounce back)"),
     ("14-17", "held low (zanshin), the gaze on him"),
     ("18-23", "eased: the blade settles low out to her RIGHT, the root back near the stance's: the pose ru-z-j5 starts from")],
    ["the half step and the knees: the body sinks into the cut",
     "no lifted foot: the knees lower her and the slide-in (about 0.4 m, eased; not yet measured at knee height: group 2 measures) carries the reach, the sweep from the hips"],
    why="martial §5 J4 (C/D: the first lift, a half step whose foot lands on the hit, S5 / S11; the low 胴 line with the hips' turn); C2 (martial §2.1 B: the push, the arm last); C5 (games P2.3 C: the weight in the deceleration past the line); C4 (a link's zanshin, anime §7.1 D)"))
rows.append(row("ru-z-j5", "rukia/zero/ru-z-j5", "ender", "tip", E("ru-z-j4"), 12, 3, 20,
    "the tip 1.8 m from her centre on f12-14 (within 0.15): the old J3's reach moves to the ender",
    "Link 5 of 5, the NA's stagger: the whole body. A full step with the left foot and a quarter turn of the hips; the blade rises to shoulder height and sweeps right to left at full arm, the widest of the five; the end pose freezes.",
    [("0", "ru-z-j4's last pose (blade low out to her right, the body low)"),
     ("2-7", "she rises; the blade lifts to shoulder height out to her right, the chest turned away, the weight on the back leg (slow)"),
     ("7-9", "held (tame): the blade's line on him, nothing else moving"),
     ("9-12", "the push: the hips lead and the left foot steps through (a full step, landing on f12 with the hit, not before); the straight arm sweeps right to left at shoulder height last"),
     ("12-14", "the arc's middle on the hit, at full arm"),
     ("15-18", "the hips' quarter turn finishes after the arm (a 抜き胴 finish): the blade carries on past his line to her left, decelerating and sinking a little, and stops dead"),
     ("18-26", "frozen (zanshin, the longest of the five); the head arrives last, along the blade to him (見得)"),
     ("27-34", "a slow ease back to ru-s-stance's f0")],
    ["a step and a quarter turn: the reach comes from the step",
     "no lifted foot: the slide-in at its longest (root forward about 0.6-0.7 m, eased; ru-s-shirafune key 4 draws 1.74 at 0.66 as keyed; not yet probed in a clip: group 2 measures), the chest turn and a lean carry the arc"],
    why="martial §5 J5 (B/C: a real take-off travel, the quarter turn as the finish after the arm, then the longest zanshin; S2, S6); buyō style-refs §2 C (見得: the head last); games P2.5 D (the longest settle; its 8-12 f held wind-up does not fit S 12: the frame limit); anime §5 D (J5's long frozen end, compressed to R 20)"))
rows.append(row("ru-z-sa", "rukia/zero/ru-z-sa", "opener", "tip", E("ru-s-stance", 0), 14, 4, 20,
    "hit volume 2.2 m; the tip at full arm about 1.8-1.9 m on f14-17",
    "A turn led by the open left palm: the palm sweeps out at waist height first, the body turns behind it, the blade follows at full arm in the same level arc. It must land on ru-z-j2's first pose (strings: SA > J2).",
    [("0", "the stance (an NS gap's end in play)"),
     ("2-9", "coil: hips and chest turn away from him, the left palm drawn back across her body to the right hip, the blade low behind (slow, eased)"),
     ("9-12", "held (the tell)"),
     ("12-14", "release, a chain: the hips turn back through him first, the palm sweeps out at waist height a frame later, the blade follows last, level at full arm"),
     ("14-17", "active: the blade level sweeping across the front, the palm leading it"),
     ("18-21", "the blade carries on past his line, decelerating, and stops; held"),
     ("22-37", "an ease into ru-z-j2's f0 (= ru-z-j1's last pose: blade low on her left)")],
    ["a half turn on the spot, the palm leading by two or three frames",
     "no turn: the hips open a quarter away and close back through him; the palm sweeps out and the blade follows level (one step's worth of weight shift)"],
    skip={"reach": L2},
    why="zero Z1 (no spin for show): the old full-turn direction dropped (martial §5 SA D: a small re-arrival, no flourish; anime §2 A: restraint); the chain hips, palm, blade (martial §1.1 B, S3: the root and hand fast, the body steady); C5 (games P2.3 C)"))
rows.append(row("ru-z-n1a", "rukia/zero/ru-z-n1a", "opener", "hand-l", E("ru-s-stance-1", 0), 18, 3, 18,
    "hit volume 2.0 m (+ the sim's 2.0 m slide); the palm at full extension",
    "凍觸 opener, canon's catch: a Shunpo glide in, the left arm rising forward-high, the palm open to him, fingers spread. She touches; she does not punch. The blade stays low and back.",
    [("0", "ru-s-stance-1 (palm at the face, blade low behind)"),
     ("3-12", "the palm draws back to the left shoulder, the body sinks a little and turns the left shoulder toward him (slow, barely moving)"),
     ("12-16", "held still, low (the tell): the palm's line on him"),
     ("16-18", "release: the arm extends forward-high, palm open toward him at head height, the trunk leaning in behind it; the touch lands as the sim's glide ends (the touch IS the end of the slide)"),
     ("18-21", "held ON him through the active frames, fingers spread; the blade low and back in the right hand, still"),
     ("22-30", "still held on him: the freeze climbs (L1 changes, she does not)"),
     ("31-38", "the palm lowers to chest height, still reaching forward: the pose ru-z-n1b starts from")],
    ["from the stance: the raised palm simply extends forward-high, the body follows",
     "from ru-palm (decompile, seed only): re-aim its driven palm forward-high, slow its charge, add the hold",
     "Ep411's crouched run: body low and forward, the blade trailing level behind, the palm reaching ahead"],
    frm=["ru-palm"], skip={"reach": L1},
    why="canon's catch A (anime §5: SodeNoShirayuki.gif 9.45-12.55 s, the raised palm held ~3 s while the ice grows); games P2.5 D (the palm key held 8-10 f past the hit, the VFX changing while she holds); martial §5 per-pointer C/D (the touch is the end of the slide; zanshin on the palm); the sim's slide 2.0 carries the glide, so no slide-in (C2's exception)"))
rows.append(row("ru-z-n1b", "rukia/zero/ru-z-n1b", "link", "hand-l", E("ru-z-n1a"), 13, 3, 18,
    "hit volume 2.0 m; the palm at full extension",
    "The freeze grip: the palm, already forward, closes on him: fingers curl as if gripping his chest, then one short drive forward and the hand locks there while the cold climbs.",
    [("0", "ru-z-n1a's last pose (palm forward at chest height)"),
     ("2-9", "the palm draws back a hand's width, fingers spreading wider, the shoulders squaring to him (slow)"),
     ("9-11", "held"),
     ("11-13", "release, two snapped keys: the palm driven forward a hand's width, then the fingers curl to grip"),
     ("13-16", "gripping, the arm straight, still"),
     ("17-25", "held gripping: the cold climbs"),
     ("26-33", "the hand opens and comes back flat in front of her chest, the sword hand bringing the pommel close: the pose ru-z-n1c starts from")],
    ["from ru-palm (decompile, seed only): its driven palm, f0 re-keyed to n1a's end, the grip added",
     "both hands: the blade laid flat along the left forearm, the right hand behind the left wrist"],
    frm=["ru-palm"], skip={"reach": L1},
    why="games §3 C (Rimururu: seed, bloom, solidify: the grip is the seed, the hold the solidifying); games P2.1 C (distinct keys, snapped); zero Z4 (a touch, not a punch); C4 (zanshin on contact, martial §5 C)"))
rows.append(row("ru-z-n1c", "rukia/zero/ru-z-n1c", "ender", "hand-l", E("ru-z-n1b"), 16, 3, 32,
    "hit volume 2.4 m; the palm at full extension",
    "The zero-palm shatter: the palm laid flat on him and held while the freeze climbs, then one short sharp push that shatters it; the knockdown.",
    [("0", "ru-z-n1b's last pose (palm flat before her chest)"),
     ("2-10", "the left palm turns flat forward at chest height; the sword hand keeps the pommel in close"),
     ("10-13", "held, palm flat, dead still (the tell)"),
     ("13-16", "release: a short sharp push forward, the hips leading by a frame and sinking behind it (a small 落とし), the head level"),
     ("16-19", "arm extended, palm flat, through the active frames"),
     ("20-32", "frozen in the push (the shatter is L1's)"),
     ("33-50", "a slow return to ru-s-stance-1's f0")],
    ["one palm, the blade low and back",
     "both palms: the blade laid along the left forearm, the right hand joining the push"],
    skip={"reach": L1},
    why="games §3 C (Rimururu's boulder: it solidifies, then shatters: the hold before, the shatter on the push); anime §5 A/D (contact, then a 10-20 f hold); buyō style-refs §1 C (落とし behind the push); C4 (an ender's zanshin in R 32)"))
rows.append(row("ru-z-as1", "rukia/zero/ru-z-as1", "link", "hand-l", AE("ru-z-j2", 10), 10, 3, 22,
    "hit volume 2.4 m; the palm at full extension",
    "AS1 (凍觸) out of J1 / J2: the catch thrown from a cut. The blade stays where the J left it; only the left palm snaps forward LOW, at his waist, fingers spread, and holds there (it drains). Unlike n1a: no glide, no raise to head height.",
    [("0", "J2's pose at its last active frame (blade out to her right at waist height)"),
     ("1-6", "the left palm drawn back to the left hip, the left shoulder turning in a little; the sword arm stays where J2 left it"),
     ("6-7", "held"),
     ("7-10", "the weight slides in a short way (about 0.2-0.3 m, hips first), the palm laid forward at his waist last, fingers spread: a touch, not a throw"),
     ("10-13", "palm on him, the arm straight"),
     ("14-21", "held (the drain)"),
     ("22-34", "the palm lowers; a slow ease into ru-s-stance-1's f0 (AS1 writes pointer 1)")],
    ["from J2's recovery: only the left arm and the trunk move, the sword arm stays",
     "from ru-s-hainawa (decompile, seed only): its snap forward kept, the rope-throw turned into an open palm held low"],
    frm=["ru-s-hainawa"], skip={"reach": L1, "link": AS_SKIP_LINK},
    why="martial §5 AS1 (D: a close palm lay, the weight sliding in 0.2-0.3 m, the palm touching at his waist and staying, no arm wing); games §5 D (an AS: a shorter gesture, not a shorter hold); zero Z4"))
rows.append(row("ru-z-n2a", "rukia/zero/ru-z-n2a", "opener", "tip", E("ru-z-stance-2", 0), 18, 3, 20,
    "hazard RU-LINE fires at f18 (5.5 m ground crack): no melee reach",
    "氷震 opener: the stillness, then the blade's point set into the plaza in front of her; the crack runs from the tip toward him.",
    [("0", "ru-z-stance-2 (wide and low, blade across her shins)"),
     ("3-12", "both hands on the hilt, the blade turned point-down and lifted before her chest, the knees straightening a little (slow)"),
     ("12-16", "held, point-down above the floor in front of her (tame): nothing moves"),
     ("16-18", "release, a 落とし: the hips and knees drop and carry the point down into the plaza just ahead of her front foot; the arms barely change; the head stays level"),
     ("18-21", "the point in the floor, both hands on the hilt, still (RU-LINE fires at f18)"),
     ("22-32", "held: the crack runs, she does not move"),
     ("33-40", "she draws the point out a hand's width: the blade point-down in the right hand, the left palm open over the pommel: the pose ru-z-n2b starts from")],
    ["the two-hand plunge from the wide stance",
     "one hand, the blade point-down in the right hand, the open left palm pressed on the pommel's end"],
    skip={"reach": "hazard: RU-LINE's look draws the crack", "tip_floor": "the point is set into the plaza on purpose (f16-21)"},
    why="martial §5 per-pointer (C/D: a still tame, then the whole weight dropped onto the point, the drop vertical, the head not dipping); buyō style-refs §1 C (落とし, dropped); games §3 C and P2.5 D (Rimururu: set the source, hold, then it blooms; the point-set key, then a frozen 10-20 f); zero Z8"))
rows.append(row("ru-z-n2b", "rukia/zero/ru-z-n2b", "link", "hand-l", E("ru-z-n2a"), 14, 3, 20,
    "hazard RU-MARK placed at f2, fires at f14 (spikes under him, to 6.0 m): no melee reach",
    "The call: the blade stays point-down; the open left palm, turned down over the pommel, presses once and lifts sharply, as if pulling the spikes up out of the ground under him. One small thing; the ground does the rest.",
    [("0", "ru-z-n2a's last pose (point-down, the left palm over the pommel)"),
     ("0-2", "the left fingers spread (the mark is placed at f2)"),
     ("2-10", "the palm presses slowly down over the pommel, the knees sinking with it (a controlled 落とし, slow)"),
     ("10-12", "held low, dead still"),
     ("12-14", "release: the left palm lifts sharply a forearm's length, the wrist leading and the fingers trailing open (扇の手), the knees straightening a little"),
     ("14-17", "the palm up, still (RU-MARK fires at f14)"),
     ("18-26", "held: the spikes rise, she does not"),
     ("27-33", "she kneels toward the plaza, the blade laid back along her right side, the left palm drawn to her chest: the pose ru-z-n2c starts from")],
    ["from ru-s-tsurara (decompile, seed only): its rising gesture, the blade kept point-down",
     "the lift with both hands: the blade drawn up a hand's width with the palm, then stopped"],
    frm=["ru-s-tsurara"], skip={"reach": "hazard: RU-MARK's look draws the spikes", "tip_floor": "the point rests on the plaza on purpose (f0-12)"},
    why="games §3 C (Rimururu: the source and the result apart in time and place); buyō style-refs §1-§2 C (落とし controlled; 扇の手: the wrist leads); C4"))
rows.append(row("ru-z-n2c", "rukia/zero/ru-z-n2c", "ender", "hand-l", E("ru-z-n2b"), 18, 3, 34,
    "hazard RU-RING fires at f18 (r 4.0 round her): no melee reach",
    "−50's quake: she goes down on one knee and lays the open left palm on the plaza; the ground heaves round her. The body does one small thing; the ground does the rest.",
    [("0", "ru-z-n2b's last pose (sinking, the palm at the chest)"),
     ("3-14", "she sinks, one knee lowering toward the floor (a controlled 落とし), the left palm drawn up to her chest, the blade laid back along her right side (slow)"),
     ("14-17", "held low, the palm hovering above the floor"),
     ("17-18", "release: the palm drops flat onto the plaza"),
     ("18-21", "palm on the floor, still (RU-RING fires at f18)"),
     ("22-38", "held: the ground heaves, she is still (the longest hold of the route)"),
     ("39-54", "she rises slowly into ru-z-stance-2's f0, the head lifting last")],
    ["from ru-flower (decompile): its knee-down palm-on-the-plaza, f0 re-keyed to ru-z-n2b's end, re-timed to S 18",
     "standing: no kneel; the blade point-down already in the floor, the left palm pressed onto the pommel so the cold goes down the blade"],
    frm=["ru-flower"], skip={"reach": "hazard: RU-RING's look draws the quake"},
    why="anime §2 / §5 A (−50's quake: the body does one small thing, then ~5 s still: R 34 holds about 17 f); buyō style-refs §2 C (見得: the head up last); zero Z8; C4"))
rows.append(row("ru-z-as2", "rukia/zero/ru-z-as2", "link", "tip", AE("ru-z-j4", 10), 12, 3, 18,
    "hit volume 2.6 m; the tip in the plaza ahead of her",
    "AS2 (氷震) out of J3 / J4: one hand, fast. The point jabbed down into the plaza just ahead of her front foot, then wrenched up in one short pull: the spike throws him up. Unlike n2a: one hand, no slow lift, and it comes back up.",
    [("0", "J4's pose at its last active frame (blade low out to her right, the body low)"),
     ("1-6", "the blade turned point-down beside her front foot, the hand rising to hip height"),
     ("6-8", "a short 落とし: the knees drop and the point is stabbed into the plaza"),
     ("8-10", "held, the point in the floor, the knees bent (the cold goes in)"),
     ("10-12", "release: the weight rises first and the blade is wrenched up and forward to knee height after it, in one short pull (引き)"),
     ("12-16", "the blade low-forward, stopped dead, still"),
     ("17-32", "a slow ease into ru-z-stance-2's f0 (AS2 writes pointer 2)")],
    ["from J4's low end: the stab straight down where the blade already is",
     "both hands: the left palm joins on the pommel for the stab and leaves for the pull"],
    skip={"reach": L2, "tip_floor": "the point is set into the plaza on purpose (f6-10)", "link": AS_SKIP_LINK},
    why="martial §5 AS2 (C/D: a stab, a dead stop, the return rising with the weight, 引き技); buyō style-refs §1 C (落とし); games §5 D (a shorter gesture, not a shorter hold); C5 (a point-set stops dead)"))
rows.append(row("ru-z-n3a", "rukia/zero/ru-z-n3a", "opener", "tip", E("ru-z-stance-3", 0), 18, 3, 18,
    "hit volume 2.2 m (+ the sim's 3.0 m slide); the tip as far as the lunge allows",
    "−18's Shunpo cut: from the still low figure she glides through one low level draw cut; the body quiet, the slide does the travel.",
    [("0", "ru-z-stance-3 (low, the blade trailing behind on the floor)"),
     ("3-13", "the blade lifts off the floor to level, low behind her right hip; the body leans a little further forward, the left arm close (slow)"),
     ("13-16", "held (the tell): nothing moves but the ribbon"),
     ("16-18", "release in 2 snapped frames: the blade drawn forward and across at hip-to-chest height at full arm while the sim's glide carries her; the trunk quiet, the head level"),
     ("18-21", "the arm extended across to her left, blade level"),
     ("22-28", "held (zanshin)"),
     ("29-38", "she straightens a little, the blade sinking low to her left: the pose ru-z-n3b starts from")],
    ["the pilot's flash-step thrust (docs/research/anim-pipeline/pilot/b1_a1/sheet.json) as the lunge base, the strike turned into a level draw cut",
     "upright glide, only the arm moves: the stillness reads in the trunk"],
    frm=["docs/research/anim-pipeline/pilot/b1_a1"], skip={"reach": L2},
    why="games §2 / §5 C→D (Genjuro: a brief pause, then the run; the standoff); anime §2 A (−18: the cut in 1-2 drawings); martial §1.1 B (S3: a steady body, the speed in the root and the hand); the sim's slide 3.0 carries the glide (C2's exception)"))
rows.append(row("ru-z-n3b", "rukia/zero/ru-z-n3b", "link", "tip", E("ru-z-n3a"), 13, 3, 18,
    "hit volume 2.4 m (+ 3.0 m slide, `through`)",
    "The pass (canon −18 / −273): she cuts as she passes him and stops beyond, upright and still, the blade held low back, the ribbon trailing. The side swap is the sim's; the clip keeps her facing.",
    [("0", "ru-z-n3a's last pose (blade low on her left)"),
     ("2-9", "the blade drawn low across to her left hip, the body low"),
     ("9-11", "held"),
     ("11-13", "release, snapped: one flat cut at hip height sweeping out to her right and back as she passes (the sim carries her)"),
     ("13-16", "the arm straight back, blade low behind her right"),
     ("17-24", "held where the cut ended (zanshin): beyond him, she does not look back"),
     ("25-33", "she rises slowly to upright, utterly still, the blade low back: the pose ru-z-n3c starts from")],
    ["cut on the pass, then stillness",
     "the blade never rises: one line from low in front to low behind (an iai draw)"],
    skip={"reach": L2},
    why="canon −18 / −273 A (anime §2: the pass under 0.1 s, then stillness; she does not look back: kendo's re-facing, martial §2.2 C, not taken); martial §5 静止 (C: nuki-dō plus zanshin); zero Z7; C4"))
rows.append(row("ru-z-n3c", "rukia/zero/ru-z-n3c", "ender", "tip", E("ru-z-n3b"), 16, 3, 34,
    "hazard RU-MARK placed at f2, fires at f16 (r 1.5 on him): no melee reach",
    "静止's ender: she does almost nothing, then one small flick: the blade turned and dropped point-down at her side with a short sharp drop; behind her, he shatters.",
    [("0", "ru-z-n3b's last pose (upright, still, blade low back)"),
     ("0-2", "the left fingers open a little (the mark is placed at f2)"),
     ("2-11", "the blade rises slowly to level behind her at hip height (displaced from f0, for the tell)"),
     ("11-14", "held dead still"),
     ("14-16", "release: one short flick, the wrist leading (扇の手): the blade turned and dropped point-down beside her right leg"),
     ("16-19", "point-down, still"),
     ("20-38", "held long, nothing moves (canon: she walks away as it shatters; the shatter is RU-MARK's look)"),
     ("39-52", "an ease into ru-z-stance-3's f0")],
    ["the flick from the hip: the forearm alone",
     "a slow draw across the front, then the snap point-down"],
    skip={"reach": "hazard: RU-MARK's look draws the shatter"},
    why="buyō style-refs §2 C (地唄舞「雪」: one small gesture after a long stillness; 扇の手: the wrist leads, the flat flashes); games §3 C (Rimururu: solidify, then shatter); anime §5 A/D (after the pass 50+ f still: R 34 holds about 19); zero Z9"))
rows.append(row("ru-z-as3", "rukia/zero/ru-z-as3", "link", "tip", AE("ru-z-j5", 14), 10, 3, 14,
    "hit volume 3.0 m (`through`: the sim swaps sides); the tip as far as the glide allows",
    "AS3 (静止) out of J5: the pass without a swing. The blade held low and level at her right side, edge forward, the arm still; she glides through him (the sim's travel) and the passing is the cut. She stops beyond, upright. Unlike n3b: the blade never sweeps.",
    [("0", "J5's pose at its last active frame (blade sweeping at shoulder height across to her left)"),
     ("1-6", "the blade brought down and back to her right side, low and level, edge forward; the body lowers and leans forward"),
     ("6-8", "held low"),
     ("8-10", "release: the trunk drives forward and the blade, still level at her side, is carried through; the arm does not swing; the left arm stays close"),
     ("10-13", "low, level, the arm unmoved"),
     ("14-26", "she rises to upright, still, the blade low back, the open left hand at her side: the pose ru-z-as3b starts from (its zanshin lives in as3b)")],
    ["the pilot's flash-step thrust (docs/research/anim-pipeline/pilot/b1_a1) as the lunge base, the blade held level at the side instead of thrust",
     "upright glide, the blade already low back at f0+6, only the trunk tilts through the pass"],
    frm=["docs/research/anim-pipeline/pilot/b1_a1"], skip={"reach": L2, "link": AS_SKIP_LINK},
    why="martial §5 AS3 (C/D: a nuki-dō pass, the cut made by the passing line, not a swing); martial §2.1 B (the push, not the arm); the chain's zanshin is as3b's (C4)"))
rows.append(row("ru-z-as3b", "rukia/zero/ru-z-as3b", "ender", "hand-l", E("ru-z-as3"), 14, 4, 34,
    "hit volume 3.0 m on him behind her: drawn by the shatter look (L2's burst), not a limb",
    "The shatter, with her back to him: the blade does not move. The open left hand rises slowly to her chest, holds, then closes into a fist in one sharp beat; behind her he shatters. Unlike n3c: no flick of the blade.",
    [("0", "ru-z-as3's last pose (upright, the blade low back)"),
     ("2-10", "the left hand rises slowly to chest height, fingers open and spread, palm down"),
     ("10-12", "held dead still"),
     ("12-14", "release: the hand closes into a fist in one sharp beat, the fingers leading, a short drop of the forearm"),
     ("14-18", "the fist held, still"),
     ("19-36", "held long, she does not look back (the shatter is L2's)"),
     ("37-51", "an ease into ru-z-stance-3's f0 (AS3 writes pointer 3)")],
    ["the hand alone: the head and the blade still",
     "the fist with a small turn of the head toward him at the release, the eyes only"],
    skip={"reach": "drawn by L2's shatter on him: the hit is behind her, the striker's hand never goes there"},
    why="buyō style-refs §2 C (「雪」: one small gesture after a long stillness); games §3 C (Rimururu: the shatter as the end); canon A (she does not look back); zero Z9; C4 (R 34)"))

# ---------------- BANKAI (weapon ru-hakka-blade, task W1: every row waits for at least its stub) ----------------
rows.append(stance("ru-b-stance-1",
    "Bankai pointer 1 霞の柱, canon's still figure: upright and tall, the long ice blade held point-down low across her legs, the left hand open by her side; only the ribbon moves.",
    "Narrow footing, upright, tall, square to him, knees nearly straight. The sword hand low in front of her left hip; the long blade slants shallow down across the front of her legs (it is long: the slant is shallow), the tip resting just above the plaza out beyond her right foot (never through it). The left arm hangs a little away from the body, palm open toward him. Head level, chin slightly up.",
    "The smallest breath: the chest rises a little; the sword hand turns a circle of a few centimetres (quarters at f36 / f72 / f108, as ru-s-stance-3 does), the blade pivoting about its tip so the tip stays put and the ribbon loops round her (the ribbon is driven by the pommel's motion, §13.1).",
    "Against the Bankai's other two: the only one with the blade low across her legs; stance 2's is level at shoulder height side-on, stance 3's slants down from high on her right. Run `anim.py apart` on [ru-b-stance-1, ru-b-stance-2, ru-b-stance-3] with the W1 weapon.",
    weapon=BW,
    why="canon's still figure A (anime §2: the Bankai's end figure held ~2.3 s, only the ribbon moving; §6 the home pose); martial §6 C (居合腰: the waiting body); Bankai B6, C8"))
rows.append(stance("ru-b-stance-2",
    "Bankai pointer 2 白霞の波: the long blade held level toward him at shoulder height, the right arm extended, side-on: one long horizontal line, the wave's line (canon: 'raising her blade towards her opponent').",
    "Side-on, the right shoulder toward him, feet apart in line, knees soft. The right arm straight forward at shoulder height, the blade level pointing at him. The left arm extended back and a little down, palm open. Head turned to look along the blade.",
    "The breath: the tip sinks a fingerbreadth and returns; the sword hand turns a circle of a few centimetres about the tip's line (quarters at f36 / f72 / f108) so the ribbon stirs; the feet and the arm's line do not change.",
    "The only Bankai stance with the blade level at shoulder height pointing at him: one horizontal line from the back hand to the tip.",
    weapon=BW,
    why="martial §2.2 C (seme / tame: the kensen on him, still, S8 / S9); games §4 / §6 C (Nioh: the stance height names the family); C8 (the ribbon carries the motion: anime §2 A; the pommel circle added, the old row had none)"))
rows.append(stance("ru-b-stance-3",
    "Bankai pointer 3 風化: the diagonal line. Square to him, the sword hand high by her right shoulder, the long blade slanting down and forward so the point aims at his chest; the open left palm before her own chest, turned to him. The blade is laid on him before it touches.",
    "Feet a short step apart, the left foot forward, knees soft, upright, square to him. The right hand high beside the right shoulder, the elbow out; the blade slants down-forward, the point ahead of her at chest height. The left forearm across her chest, palm open toward him. Head level, eyes along the blade.",
    "The breath: the point drifts a fingerbreadth down and back; the sword hand turns a circle of a few centimetres so the ribbon stirs (§13.1).",
    "Against stance 2 (level, side-on, the left arm back): square, the blade slanting from high, the left palm at the chest. Against stance 1 (low across the legs): the blade high. A new clip, not ru-s-stance-1: the W1 blade held low behind would cross the plaza.",
    weapon=BW,
    why="martial §6 C (Sakudō S9: the kensen laid on him before the touch: 風化's seme); Bankai B4, C8"))
rows.append(brow("ru-hakka-in", "rukia/bankai/ru-hakka-in", "beat", "tip", E("ru-s-stance", 0), 23, 1, 0,
    "no hit (reach 0)",
    "The release (canon Ep385): she holds the blade up before her in both hands, eyes closed, perfectly still, while the cold pillar rises from where she stands (and the blade grows into the long ice blade: look L3a); then she opens into the Bankai's still figure. Length 23 f (blend 4 in).",
    [("0", "the stance she is entered from (zero's)"),
     ("1-6", "both hands bring the blade up vertical before her face (Ep411's guard), the head bows; the hands rise high enough that the long blade's tip clears the plaza (eased)"),
     ("6-9", "held dead still, eyes closed, head bowed"),
     ("9-11", "the hinge: one hard 2-frame cut (`snap`) to the risen figure: up onto the toes, the head lifted, the blade still vertical (the white-out, look L3a, covers the cut)"),
     ("11-18", "held tall and still: the pillar rises and the blade grows into W1 (looks); she is the still centre"),
     ("18-23", "eased, slower: the heels down, the blade turns down and across into ru-b-stance-1's pose"),
     ("23", "ru-b-stance-1's f0")],
    ["from ru-hakka (raise, then level: canon's), re-ended on the still figure",
     "from ru-s-stance-2's two-hand vertical guard, held, then opened down and across"],
    frm=["ru-hakka", "ru-s-stance-2"],
    skip={"reach": "no hit", "link": "entered with blend 4 from any of zero's stances (the weapon changes at the form switch; L3a covers it)",
          "peak_on_hit": "no strike: the fastest motion is the f9-11 hinge cut under the white-out (B11), not a hit at S",
          "rhythm": "no strike at S: the release is the f9-11 hinge cut (B11), the settle into the stance at S is eased on purpose"},
    why="anime §2 / §6 / §7.3 A (Ep385: eyes closed and still, a one-frame white-out at the hinge, then the bloom while she is still; at 23 f about 8 still, 2 cut, 8 bloom, 5 settle); games P2.4 C and §1 B (Brave Souls: the pillar ground to sky with her at its centre); Bankai B11"))

# NA: J1-J4 with only the Shikai cuts' own slide-in (B_SLIDE), J5 the half step. Proposed reach J1-J4 1.8, J5 2.2 (the old J3's moves to the ender).
SWEEP_WHY = "games P2.6 C (the arc fast through the line, carried past it decelerating, into a 2-4 f freeze); anime §6 D (arm-led, 2-3 drawings, the end held ~10 f @60, compressed to the link's R); martial §6 C (the Shikai's slide-in, the long blade last; a big stroke needs a clear stop); games §4 / §6 C (Nioh: each link its own height); Bankai B3, B10"
rows.append(brow("ru-b-j1", "rukia/bankai/ru-b-j1", "opener", "tip", E("ru-s-stance", 0), 14, 3, 11,
    "the tip 1.8 m from her centre on f14-16 (within 0.15): " + BLADE + "; " + B_SLIDE,
    "Link 1 of 5, the arm alone: a wide level sweep at full arm, the long blade rising from low behind to shoulder height and crossing the whole front right to left in one arc; the end held frozen.",
    [("0", "the stance"),
     ("2-7", "the blade drawn back low to her right and behind, the chest turned away, the left hand at her belly (slow, eased)"),
     ("7-10", "held (tame, the opener's tell: 3 frames or more nearly still): the long blade the one still line"),
     ("10-14", "the push, moving on f11-f14: the root slides in, the chest turns back through him, the straight arm sweeps last: the arc right to left across the front at shoulder height in 2-3 frames"),
     ("14-16", "active: the arc's middle on the hit"),
     ("17-19", "the blade carries on past his line to her left, decelerating, and stops dead"),
     ("19-22", "frozen"),
     ("23-27", "a slow thaw into the pose ru-b-j2 starts from (blade level on her left)")],
    ["the feet square, the Shikai cut's slide-in only: the chest turn and the straight arm carry the sweep",
     "from ru-s-j1 (decompile, seed only): its path widened to full arm, the end held"],
    why=SWEEP_WHY + "; shoulder height for J1"))
rows.append(brow("ru-b-j2", "rukia/bankai/ru-b-j2", "link", "tip", E("ru-b-j1"), 8, 3, 12,
    "the tip 1.8 m on f8-10 (within 0.15): " + BLADE + "; " + B_SLIDE,
    "Link 2 of 5: the return sweep, level, left to right, a little lower (chest height), at full arm; frozen at the end.",
    [("0", "ru-b-j1's last pose"),
     ("2-4", "the forearm turns over, the blade level on her left (eased)"),
     ("4-5", "held"),
     ("5-8", "the push, moving on f6-f8: the slide-in under it, the backhand sweeps level left to right at chest height last, arm straight"),
     ("8-10", "active"),
     ("11-13", "carried past his line to her right, decelerating, stopped dead"),
     ("13-16", "frozen to her right"),
     ("17-22", "a slow thaw: the blade rises a little out to her right, the hilt at shoulder height: the pose ru-b-j3 starts from")],
    ["one hand, the arm straight, the trunk upright", "two hands join on the hilt for the return"],
    why=SWEEP_WHY + "; chest height for J2"))
rows.append(brow("ru-b-j3", "rukia/bankai/ru-b-j3", "link", "tip", E("ru-b-j2"), 9, 3, 13,
    "the tip 1.8 m on f9-11 (within 0.15): " + BLADE + " (the old row's skip.reach L3 is dropped); proposed reach 1.8 (was 2.2: the stagger's reach moves to J5). If the lead keeps 2.2, use direction 2",
    "Link 3 of 5, the pillar line as a cut: the trunk joins. Both hands swing the long blade up to vertical beside her right shoulder and cut it straight down in front of her; it stops with the point at knee height, above the plaza, frozen a beat.",
    [("0", "ru-b-j2's last pose (blade out to her right, the hilt at shoulder height)"),
     ("2-5", "the left hand joins the hilt; the blade swung up to vertical beside her right shoulder, the body rising a little, the weight back"),
     ("5-6", "held, tall"),
     ("6-9", "the cut, moving on f7-f9, comes down as the weight arrives: the slide-in starts with it and both end on f9 (the blade up as the back foot pushes, down as the front lands), the trunk bending a little behind it"),
     ("9-11", "active: the blade passing level in front of her chest"),
     ("12-15", "stopped dead, the point at knee height in front (above the plaza), frozen; no bounce"),
     ("16-24", "a thaw: the blade drawn out low to her right, the knees softening: the pose ru-b-j4 starts from")],
    ["the Shikai cut's slide-in only: two hands, the arms straightening as the blade comes down",
     "a half step in with the front foot as the blade falls (for 2.2 m if the lead keeps the old reach)"],
    why="martial §2.2 / §6 C (S11: the men line, the blade up as the back foot pushes, down as the front lands; 気剣体: they end together); anime §3 D (brittle: a hard stop at the extreme); games §6 C (Nioh: a high-to-low link of its own height); Bankai B10"))
rows.append(brow("ru-b-j4", "rukia/bankai/ru-b-j4", "link", "tip", E("ru-b-j3"), 8, 3, 12,
    "the tip 1.8 m on f8-10 (within 0.15): " + BLADE + "; proposed reach 1.8",
    "Link 4 of 5, the wave low: the knees join. The long blade swept level right to left at knee height across the whole front, the body lowered; frozen low on her left.",
    [("0", "ru-b-j3's last pose (blade low out to her right)"),
     ("2-5", "the knees bend, the blade sinks to knee height behind her right (the long tip kept above the plaza), the chest turned away"),
     ("5-6", "held low"),
     ("6-8", "release: the hips turn and the sweep arrives at the end of the turn, right to left at knee height, the arm straight, the slide-in under it"),
     ("8-10", "active"),
     ("11-13", "carried past his line to her left, decelerating, stopped dead low"),
     ("13-16", "frozen low on her left"),
     ("17-22", "a thaw: she stays low, both hands gathering the hilt by her left knee: the pose ru-b-j5 starts from")],
    ["the knees, the chest turn and the Shikai cut's slide-in", "one hand, the left palm at her belly, the hips' turn carrying the sweep (no balance arm)"],
    why="martial §6 C (the low 胴 line: the hips turn, the knees bend, the sweep arrives at the end of the turn); the old balance-arm direction dropped (C6; martial §1.3 C/D); " + SWEEP_WHY))
rows.append(brow("ru-b-j5", "rukia/bankai/ru-b-j5", "ender", "tip", E("ru-b-j4"), 12, 3, 18,
    "the tip 2.2 m on f12-14 (within 0.15): " + BLADE + " with the half step and the lean (ru-s-k3's step-cut drew 2.00 with W1: the half step and lean add the last 0.05-0.1)",
    "Link 5 of 5, the frost arc, the NA's stagger: the whole body. A half step in and a wide two-hand rising arc from low left to high right, the body lifting onto the toes; it ends raised above her right shoulder, frozen longest of the five.",
    [("0", "ru-b-j4's last pose (low, both hands by her left knee)"),
     ("2-8", "the knees soften further, the blade drawn low behind her left (the long tip kept above the plaza), the weight back (slow)"),
     ("8-9", "held"),
     ("9-12", "the push: the hips first, the front foot lifts and lands the half step on f12 with the hit (not before); the blade rises last in a wide arc low-left to high-right, the body lifting onto the toes"),
     ("12-14", "active: the arc's middle on the hit, the trunk leaning in"),
     ("15-17", "the arc carries on up past his line and stops dead, raised above her right shoulder"),
     ("17-25", "frozen, the longest of the five; the head arrives last, looking at him under the raised blade (見得)"),
     ("26-32", "a slow thaw into ru-s-stance's f0")],
    ["the half step and the lean carry the last 0.15 m", "one hand, the left palm pushing the pommel, the half step kept"],
    why="martial §6 C (J5: the longest travel, then the longest zanshin, 25-40 f in the source: compressed to R 18); games P2.6 C (heavy: its 15-24 f held anticipation does not fit S 12: the frame limit); buyō style-refs §2 C (見得); C2 (martial §2.1 C, S5: the foot lands at or after the hit)"))
rows.append(brow("ru-b-sa", "rukia/bankai/ru-b-sa", "opener", "tip", E("ru-s-stance", 0), 12, 4, 18,
    "hit volume 2.6 m; the W1 tip at full arm about 1.9-2.0 m",
    "A mist turn: a turn with the long blade held level at arm's length, a wide circle round her. It must land on ru-b-j2's first pose (strings: SA > J2).",
    [("0", "the stance (an NS gap's end in play)"),
     ("2-7", "coil: the chest turned away, the blade level low behind (eased)"),
     ("7-10", "held (the opener's tell: 3 frames or more nearly still)"),
     ("10-12", "release: the hips turn through first, the blade level at full arm last"),
     ("12-16", "active: the arc sweeping across the front"),
     ("17-19", "carried past his line, decelerating, stopped dead"),
     ("19-24", "frozen"),
     ("25-33", "a thaw into ru-b-j2's f0 (= ru-b-j1's last pose)")],
    ["a half turn and the arc (回り: the hem bells and the ribbon rings)", "a full turn pivoting on the spot, no stepping (Bankai B2), a key every quarter (root yaw under the limit)"],
    why="buyō style-refs §2 C (回り: a turn on the spot read by the hem and the ribbon); Bankai B2 (the old direction's two steps dropped: she barely steps); B3 (games P2.6 C: carried past, then frozen)",
    skip={"reach": L3}))

# 霞の柱 (pointer 1): the vertical line
rows.append(brow("ru-b-n1a", "rukia/bankai/ru-b-n1a", "opener", "tip", E("ru-b-stance-1", 0), 16, 3, 18,
    "hazard RU-RING fires at f16 (r 2.6 round her): no melee reach",
    "霞の柱 opener: from the still figure she lifts the long blade straight up point-down, holds, and drives it into the plaza at her feet; a ring of mist spreads round her.",
    [("0", "ru-b-stance-1"),
     ("2-10", "both hands on the hilt, the blade rising vertical and point-down, the hands to head height so the long point clears the plaza; she rises onto her toes (slow, eased)"),
     ("10-14", "held at the top (tame): the point the one still thing"),
     ("14-16", "release, a 落とし: the heels and knees drop and carry the point straight down beside her front foot, the arms nearly fixed, the head level"),
     ("16-19", "the point in the floor, both hands on the hilt, still"),
     ("20-30", "held: the ring of mist spreads, she is the still centre"),
     ("31-36", "she sinks a little, hands still on the hilt: the pose ru-b-n1b starts from")],
    ["two-hand vertical plunge", "one hand, reversed grip, the left palm open above the pommel"],
    skip={"reach": "hazard: RU-RING's look", "tip_floor": "the point is set into the plaza on purpose (f14-19)"},
    why="martial §6 C (furikaburi: the blade up as the heels rise, held at the top, the cut is the arrival); games §3 / P2.6 C (Rimururu: plant, hold 10-20 f, then it erupts) and P2.2 B (a still figure, a moving world); buyō style-refs §1 C (落とし); Bankai B4"))
rows.append(brow("ru-b-n1b", "rukia/bankai/ru-b-n1b", "link", "tip", E("ru-b-n1a"), 13, 3, 18,
    "hazard RU-PILLAR-SELF fires at f13 (r 2.8 round her): no melee reach",
    "The pillar rises: from the point in the floor she draws the long blade straight up overhead in one line close to her body, rising onto her toes; arm and blade one vertical line to the sky.",
    [("0", "ru-b-n1a's last pose"),
     ("2-9", "sink a little, both hands low on the hilt, the point still near the floor (eased)"),
     ("9-11", "held"),
     ("11-13", "release: the blade drawn straight up overhead in one line close to her body, the body rising onto the toes with it"),
     ("13-16", "full height, arm and blade one vertical line, stopped dead (no overshoot)"),
     ("17-26", "frozen tall: the pillar rises round her"),
     ("27-33", "both hands high on the hilt, the blade still overhead: the pose ru-b-n1c starts from")],
    ["two hands all the way up", "the right hand alone goes up, the left palm open at the chest"],
    skip={"reach": "hazard: RU-PILLAR-SELF's look"},
    why="games §1 B and P2.4 C (Brave Souls: the pillar from the ground to the sky with her at its centre); anime §6 D (the pillar: rising on the toes, a hard stop, the ribbon trailing); C4"))
rows.append(brow("ru-b-n1c", "rukia/bankai/ru-b-n1c", "ender", "tip", E("ru-b-n1b"), 16, 3, 30,
    "hazard RU-PILLAR-SELF fires at f16 (r 3.4 round her, the sky pillar): no melee reach",
    "The sky pillar driven down: both hands raised high, held, then the blade brought straight down point-first to her feet in one fall, the body dropping with it; frozen low.",
    [("0", "ru-b-n1b's last pose (both hands high, the blade overhead)"),
     ("2-10", "the blade turned point-down above her head, the arms straight up, onto the toes (slow)"),
     ("10-14", "held, the highest she gets"),
     ("14-16", "release, a 落とし: the knees drop and carry the blade straight down point-first to her feet"),
     ("16-19", "the point at the plaza by her front foot, low, still"),
     ("20-32", "frozen low"),
     ("33-48", "a slow rise into ru-b-stance-1's f0, the head lifting last")],
    ["from ru-drop (decompile, seed only): its raise-and-bring-down, f0 re-keyed to n1b's end, re-timed to S 16",
     "one hand: the left palm stays open up at the sky as the blade falls"],
    frm=["ru-drop"], skip={"reach": "hazard: RU-PILLAR-SELF's look", "tip_floor": "the point is driven to the plaza on purpose (f16-26)"},
    why="martial §6 C (the drop is the arrival); buyō style-refs §1 C (落とし) and §2 C (見得: the head last); C4 (an ender's R 30)"))
rows.append(brow("ru-b-as1", "rukia/bankai/ru-b-as1", "link", "tip", AE("ru-b-j2", 10), 10, 3, 20,
    "hit volume 2.6 m; the W1 tip about 1.9 m as the cut passes in front",
    "AS1 (霞の柱) out of J1 / J2: the pillar as one cut. One hand, a vertical rising cut at full arm in front of her from low to straight overhead, rising onto her toes; frozen tall at the top. Unlike n1b: one hand, at arm's length in front, fast.",
    [("0", "J2's pose at its last active frame (blade level at chest height to her right front)"),
     ("1-6", "the blade dropped low in front of her right knee, the knees softening"),
     ("6-8", "held"),
     ("8-10", "release: the body rises onto the toes first, the arm swings the blade straight up in front last"),
     ("10-13", "active: the blade passing vertical in front of her face"),
     ("14-20", "stopped dead overhead, frozen tall"),
     ("21-32", "a slow thaw down into ru-b-stance-1's f0 (AS1 writes pointer 1)")],
    ["one hand, the arm straight, the left palm open at the chest",
     "two hands for the start, the left letting go at the top"],
    skip={"reach": L3, "link": AS_SKIP_LINK},
    why="games §5 D (an AS: a shorter gesture, not a shorter hold); martial §1.1 B (the body before the hand); Bankai B3"))

# 白霞の波 (pointer 2): the horizontal line
rows.append(brow("ru-b-n2a", "rukia/bankai/ru-b-n2a", "opener", "tip", E("ru-b-stance-2", 0), 16, 3, 18,
    "hazard RU-FAN fires at f16 (0-8 m): no melee reach",
    "白霞の波 opener, canon's release of the wave: she raises the long blade toward him, then levels it and slides it straight out; the wave leaves the tip.",
    [("0", "ru-b-stance-2 (blade level at him)"),
     ("2-10", "the blade rises from level to raised up-forward, the left hand coming to the pommel (slow)"),
     ("10-13", "held raised"),
     ("14-16", "release: the blade brought down to level and slid straight out at shoulder height, the arm straight; the body does not travel"),
     ("16-19", "level, extended, still"),
     ("20-29", "held: the wave leaves the tip (RU-FAN), the arm and blade one frozen line"),
     ("30-36", "the blade drawn back level to her right side: the pose ru-b-n2b starts from")],
    ["from ru-hakka (decompile: raise, then level), f0 re-keyed to ru-b-stance-2",
     "two hands raised overhead, then levelled"],
    frm=["ru-hakka"], skip={"reach": "hazard: RU-FAN's look"},
    why="anime §2 / §6 / §7.2 A (Ep385: the wave is camera- and effect-led; the body slides the blade out and freezes 10-20 f); games §6 C (Rimururu's mirror: the flat plane first, then it leaves); Bankai B1"))
rows.append(brow("ru-b-n2b", "rukia/bankai/ru-b-n2b", "link", "tip", E("ru-b-n2a"), 14, 3, 18,
    "hazard RU-FAN fires at f14 (0-9 m): no melee reach",
    "The surge widens: a level sweep across the front at shoulder height, right to left, at full arm; the widening is RU-FAN's look, the body's arc no wider than J1's.",
    [("0", "ru-b-n2a's last pose (blade level on her right)"),
     ("2-10", "the chest turned away, the blade drawn further back level (eased)"),
     ("10-12", "held"),
     ("12-14", "release: the hips turn through first, the sweep right to left last, level, full arm"),
     ("14-17", "the arc across the front"),
     ("18-20", "carried past his line, decelerating, stopped dead to her left"),
     ("20-26", "frozen"),
     ("27-34", "both hands gather the hilt at her right hip, blade level pointing at him: the pose ru-b-n2c starts from")],
    ["one arm, full extension", "both arms, the left hand on the pommel"],
    skip={"reach": "hazard: RU-FAN's look"},
    why="anime §7.2 A (the wave's width is the effect's and the camera's, not the body's: the intent narrowed); games P2.6 C (carried past, then frozen); Bankai B1, B3"))
rows.append(brow("ru-b-n2c", "rukia/bankai/ru-b-n2c", "ender", "tip", E("ru-b-n2b"), 16, 3, 32,
    "hazard RU-FAN fires at f16 (0-10 m): no melee reach",
    "The full wave (canon: 'the ice blade held level, slid out horizontally'): both hands hold the long blade level beside her right hip, point at him; she holds, then slides it straight out at full stretch; a long frozen end. Straight, no arc: unlike n2a (raised then out) and n2b (sweep).",
    [("0", "ru-b-n2b's last pose"),
     ("2-11", "the hilt drawn back to the right hip, the blade level pointing at him, the body sinking a little"),
     ("11-14", "held (tame): the point on him"),
     ("14-16", "release: the blade slid straight forward, the arms extending, level; the root eases in under it, the body otherwise still"),
     ("16-19", "extended, still"),
     ("20-34", "frozen long; the head arrives last, along the blade (見得)"),
     ("35-50", "a slow thaw into ru-b-stance-2's f0")],
    ["the level slide, thrust-like, straight", "the slide with a small rising lift at the end"],
    skip={"reach": "hazard: RU-FAN's look"},
    why="canon A ('the ice blade held level, slid out horizontally'); anime §6 A/D (the arm freezes extended; the camera and the effect do the rush); buyō style-refs §2 C (見得); C4 (R 32)"))
rows.append(brow("ru-b-as2", "rukia/bankai/ru-b-as2", "link", "tip", AE("ru-b-j4", 10), 12, 3, 16,
    "hit volume 3.5 m; the W1 tip about 1.9-2.0 m",
    "AS2 (白霞の波) out of J3 / J4: the wave that lifts. The long blade level at full arm sweeps left to right at waist height and, at the end of the sweep, flicks up to shoulder height: the wave throws him up. Unlike n2b: lower, the other way, and it rises at the end.",
    [("0", "J4's pose at its last active frame (blade low, sweeping across to her left)"),
     ("1-6", "the blade rises to waist height on her left, the chest turned toward it"),
     ("6-9", "held"),
     ("9-12", "release: the hips turn first, the sweep left to right at waist height last, the arm straight, rising at its end"),
     ("12-15", "active: the blade lifting to shoulder height out to her right front"),
     ("16-18", "stopped dead, raised"),
     ("18-22", "frozen"),
     ("23-30", "a slow thaw into ru-b-stance-2's f0 (AS2 writes pointer 2)")],
    ["one hand, the sweep from the chest turn, the rise from the wrist and shoulder",
     "both hands for the rise: the left joins on the pommel at the end of the sweep"],
    skip={"reach": L3, "link": AS_SKIP_LINK},
    why="games P2.6 C and §5 D (an AS: a shorter gesture, not a shorter hold); Bankai B3"))

# 風化 (pointer 3): the diagonal line; touch, lock, crumble with the long blade (not zero's palm)
rows.append(brow("ru-b-n3a", "rukia/bankai/ru-b-n3a", "opener", "tip", E("ru-b-stance-3", 0), 16, 3, 18,
    "the tip 2.4 m on f16-18 (within 0.15; + the sim's 3.0 m slide): " + BLADE + " at the full glide-lunge (the pilot's 1.90 m becomes about 2.30 with W1)",
    "風化's touch: from the diagonal stance she glides in and lays the long blade's tip on his chest at full arm. A touch, not a stab: the tip arrives and stops.",
    [("0", "ru-b-stance-3 (the blade slanting down from high on her right)"),
     ("2-11", "the sword hand lowers to shoulder height and draws back, the point still aimed at him; the body leans forward a little (slow)"),
     ("11-14", "held (the tell): the point on his chest from afar (seme)"),
     ("14-16", "release, snapped: the arm extends straight forward at shoulder height as the sim's glide ends, the blade slanting a little down to his chest; the trunk quiet"),
     ("16-19", "the tip on him, stopped dead: a touch, no push"),
     ("20-28", "held on him (the touch key)"),
     ("29-36", "the back foot steps up and the left hand comes to the pommel: the pose ru-b-n3b starts from")],
    ["the pilot's flash-step thrust (docs/research/anim-pipeline/pilot/b1_a1) as the lunge base, the thrust ending in a held touch",
     "upright glide, only the arm extends: the stillness in the trunk"],
    frm=["docs/research/anim-pipeline/pilot/b1_a1"],
    why="martial §6 C (Sakudō S9: the kensen touches lightly, no push); games P2.6 C (touch, press, crumble: three keys, snapped between); anime §6 D (the tip touches and stops); the sim's slide 3.0 carries the glide (C2's exception); Bankai B8"))
rows.append(brow("ru-b-n3b", "rukia/bankai/ru-b-n3b", "link", "tip", E("ru-b-n3a"), 12, 3, 18,
    "hit volume 2.6 m; the W1 tip about 2.3 m at most (0.15-0.3 short)",
    "The deep freeze (the lock, stun 28): the tip still on him, both hands on the hilt; she turns the long blade flat and presses it across him in one short push. Small, close, held.",
    [("0", "ru-b-n3a's last pose (the tip on him, the left hand at the pommel)"),
     ("2-8", "the wrists turn the blade flat, the elbows bending, the body sinking a little (slow)"),
     ("8-10", "held"),
     ("10-12", "release: a short push forward with both arms, the hips first (the press key, snapped)"),
     ("12-15", "pressed, still"),
     ("16-24", "held pressed (a tame on contact: the lock)"),
     ("25-32", "the right hand alone keeps the hilt and the blade is drawn back toward her right shoulder, still slanting at him: the pose ru-b-n3c starts from")],
    ["two hands, the blade flat", "the left palm on the blade's spine, pressing it down on him"],
    skip={"reach": L3},
    why="martial §6 C (the press is a tame on contact); anime §6 D (the press held 15-30 f @60: R 18 holds about 9); games P2.6 C; Bankai B8"))
rows.append(brow("ru-b-n3c", "rukia/bankai/ru-b-n3c", "ender", "tip", E("ru-b-n3b"), 16, 3, 32,
    "hit volume 3.2 m: drawn by L3's ice dust on him",
    "The crumble to dust: no swing through him. She draws the long blade slowly back up to her right shoulder along the diagonal, holds it there, then one short sharp turn of the wrist turns the edge up; he crumbles to ice dust. Unlike AS3b: the blade never passes through him.",
    [("0", "ru-b-n3b's last pose"),
     ("2-11", "the blade drawn slowly back and up along the diagonal to her right shoulder"),
     ("11-14", "held, dead still"),
     ("14-16", "release: one short sharp turn of the wrist, the edge up: the wrist leads, the arm stays, the flat flashing as it turns (扇の手)"),
     ("16-19", "still"),
     ("20-34", "frozen (the crumble is L3's dust)"),
     ("35-50", "a slow thaw into ru-b-stance-3's f0")],
    ["the wrist alone at the release", "the wrist and a small rise onto the toes"],
    skip={"reach": L3},
    why="buyō style-refs §2 C (扇の手: the wrist leads, the arm stays, the flat flashes); anime §6 D (the crumble a 2-3 f wrist burst, the end frozen); games §3 C (Rimururu: solidify, then shatter); Bankai B8; C4 (R 32)"))
rows.append(brow("ru-b-as3", "rukia/bankai/ru-b-as3", "link", "tip", AE("ru-b-j5", 14), 10, 3, 14,
    "hit volume 3.4 m; the W1 tip about 2.0-2.1 m with the half step",
    "AS3 (風化) out of J5: from J5's raised end the long blade comes down the diagonal, high right to low left, through him at full arm with a half step; frozen low on her left.",
    [("0", "J5's pose at its last active frame (the blade rising past her right shoulder)"),
     ("1-6", "the blade lifted the rest of the way above her right shoulder, the weight back"),
     ("6-7", "held"),
     ("7-10", "the push: the front foot lands the half step on f10 as the blade cuts down the diagonal high-right to low-left last, the arm straight"),
     ("10-13", "active"),
     ("14-17", "carried past his line, decelerating, stopped dead low on her left"),
     ("17-26", "frozen low on her left: the pose ru-b-as3b starts from")],
    ["one hand, the half step", "two hands, no step, the lean"],
    skip={"reach": L3, "link": AS_SKIP_LINK},
    why="martial §2.2 C (S11: the blade up as the back foot pushes, down as the front lands; S5: the foot at or after the hit); games P2.6 C; Bankai B3"))
rows.append(brow("ru-b-as3b", "rukia/bankai/ru-b-as3b", "ender", "tip", E("ru-b-as3"), 14, 4, 32,
    "hit volume 3.4 m: drawn by L3's ice dust on him",
    "The second stroke: from low left the long blade cut back up the same diagonal, low-left to high-right, through him again (an X with AS3); it stops dead high on her right, frozen, and he crumbles to dust.",
    [("0", "ru-b-as3's last pose (low on her left)"),
     ("2-10", "the knees soften, both hands on the hilt low by her left knee (slow)"),
     ("10-12", "held"),
     ("12-14", "release: the body lifts first, the rising diagonal cut last"),
     ("14-18", "active: through him, stopping dead high on her right"),
     ("19-32", "frozen; the head arrives last (見得)"),
     ("33-49", "a slow thaw into ru-b-stance-3's f0 (AS3 writes pointer 3)")],
    ["two hands, the lift onto the toes", "one hand, the left palm opening toward him at the stop"],
    skip={"reach": L3},
    why="anime §3 D (brittle: a dead stop at the extreme); buyō style-refs §2 C (見得); C4 (R 32)"))

notes = [
 "ANSWERS (the user, 2026-12-19): plan 「可以」; reach 「特效補＋卍解長冰刀」 (zero's gaps by looks L1/L2; the Bankai gets its own longer ice blade, W1; the rest by L3); NA 「也改 5 段」 (zero and the Bankai J1>J2>J3>J4>J5, as-by-press [1,1,2,2,3], J5 the stagger ender, J3 a flinch link); clips 「每招各自新做」 (every move its own new clip: AS1-AS3b in both forms, the Bankai's 風化 and every former verbatim reuse; library clips only seed a new clip through `from`).",
 "MOVE DATA (done, 2026-12-19, DUEL_RUKIA_CORE §18): moves.json carries every row's move with the S / A / R the rows use (zero J1-J5 14/3/12, 8/3/13, 9/3/14, 8/3/13, 12/3/20; Bankai J1-J5 14/3/11, 8/3/12, 9/3/13, 8/3/12, 12/3/18; checked row by row against moves.json by the research pass). The audit reads frames, the hit volume and clip_speed from moves.json through the row's `move` id, never from the row's prose; the sheet's f are game frames and the compiler scales them by the move's clip_speed.",
 "FRAMES: f is game frames at 60 Hz; length = S + A + R as in the pilot row (not `whiff`); the hit key on S. Stances: dur 2.4 s = f 144, beats 0-144 (docs/research/rukia-stances/plan.json notes: do NOT rescale). The NA frames (in moves.json since §18, mirroring the Shikai §17): zero J3 9/3/14, J4 8/3/13, J5 12/3/20; Bankai J3 9/3/13, J4 8/3/12, J5 12/3/18.",
 "NA REACH (proposed to the lead, a sim number): the ender keeps the long reach, J3 drops to the links' reach. Zero J1-J4 1.6, J5 1.8 (J3 was 1.8); Bankai J1-J4 1.8, J5 2.2 (J3 was 2.2). If the lead keeps J3's old reach (and gives J4 the same), only the J3 / J4 rows' reach line changes and each row's direction 2 (a lean / half step) is the one to open with.",
 "NA AS ONE RISING STRING: each link adds a part of the body. Zero: J1 the arm (rising draw), J2 the arm and a light hip (waist backhand), J3 the hips (the point), J4 the knees and a half step (the low line), J5 a full step and a quarter turn (shoulder sweep, frozen). Bankai: J1 / J2 the arm (level sweeps, planted), J3 the trunk (the vertical cut, two hands), J4 the knees (the low sweep), J5 a half step and the rise onto the toes (the rising diagonal, frozen longest).",
 "REACH CEILING (measured 2026-12-19 with anim.py cell on the decompiled Shikai clips, DUEL_DATA_DIR = a scratch copy with a stub ru-hakka-blade; CORRECTED by the unblock pass: the 'planted' cuts are not planted, they carry 0.22-0.40 m of root forward, and every number below is AS KEYED, with that slide-in): sode-no-shirayuki (len 0.9 x scale 0.8 = 0.72 m drawn): the Shikai's cuts as keyed 1.42-1.54 m (ru-s-j1 / j2 / j3, ru-s-enbu; with the root zeroed 1.17-1.28), a cut with a step 1.62 (ru-s-k3), ru-thrust 1.66, the pilot's flash-step thrust 1.90. The same clips with the stub at len 1.4: planted 1.78 / 1.87 / 1.93 / 1.80, the step-cut 2.00, ru-thrust 2.06 (so the pilot's lunge about 2.30); at len 1.5: planted 1.88 / 1.95 / 2.01 / 1.86 (the top overshoots J1-J4's 1.95), the step-cut 2.07. W1 is len 1.4. tip_floor with W1: worst -0.20 (ru-s-k3's low start; limit -0.5): low beats keep the long tip above the plaza.",
 "REACH BY SLIDE-IN (the unblock pass, 2026-12-19, after group 1's ru-z-j1 round 1 blocked on reach, 3 of 3 cells at art 0.86-1.31 m): no tool or data-copy fault (ru-s-j1 on ru-j1 1.5: art 1.418, -0.08, passes; on ru-z-j1 1.6: -0.18; the same on both duel-tools builds and on the repo data and the scratch copy; zero uses the Shikai's weapon). Every shipped Rukia key whose tip draws 1.45 m or more carries 0.24-0.66 m of root forward; with the root zeroed no shipped Rukia key draws more than 1.39 m. So zero's 1.6 m links are drawn by a slide-in on the release (SLIDE), seeded from a shipped hit key with its art measured (each row's `library`, the brief's LIBRARY slot verbatim). Measured with from-only probe sheets (f0 the stance, ru-s-j1 key 2 at S-6 held to S-3, the seed eased in at S and held to the last active frame, back to the stance at the end; audit f318e07b): on ru-z-j1 ru-s-k3 key 4 (art 1.65), ru-drop key 3 (1.60), ru-s-hyoreki key 1 (1.54), ru-s-k1 key 4 (1.64) all 1.0; ru-s-j1 key 3 0.95 (foot_slide 0.38), with its root at 0.40 / 0.45 0.95 (foot_slide 0.43 / 0.46); on ru-z-j3 ru-drop key 3 and ru-thrust key 4 1.0; on ru-z-j2 ru-s-shirafune key 6 (1.53) and ru-s-j2 key 4 (1.47) 0.94, failing only peak_on_hit (weight 1; the probe enters from the stance, not from ru-z-j1's last pose, and its recovery is a straight return, so that is the probe's, not the seed's). Not a skip: L2 is for reach past what the body draws (about 1.9 m). If the lead prefers zero's J1-J4 at the Shikai's 1.5 (a sim number, the lead's), the slide-in shrinks to the Shikai's own 0.24-0.40.",
 "STANCES (the unblock pass): a stance audits 8 floor checks and shipped stances score 1.0, so the audit cannot rank them. Round: attempt 0 on the row's three directions; a refine cell only for a cell under 1.0 (§907: refines on 1.0 sheets were waste). Rank by `anim.py apart`: for every pair (a ru-z-stance-2 cell at 1.0, a ru-z-stance-3 cell at 1.0) run `anim.py apart docs/research/rukia-stances/finalists/ru-s-stance-1 <s2 cell> <s3 cell>` (the installed pointer-1 stance zero keeps); a pair is eligible when all three rows are ok; the finalists are the eligible pair with the largest smallest `joints` over its three rows, plus a second pair only if within 0.02 of it and not sharing both cells. No eligible pair: hand back blocked with the apart rows. apart's limits (joints 0.12 / tip 0.5) are first guesses, not calibrated (§907: the Shikai's 2 and 3 passed at joints 0.063 on the tip rule alone), so the group review decides the look.",
 "HAZARDS: their reach is skipped; their beats are keyed to the hazard's frames (RU-MARK placed at f2, fires at S; RU-LINE / RU-RING / RU-PILLAR-SELF / RU-FAN fire at S). A point set into the plaza may skip tip_floor with the row's reason; floor (the body) still applies.",
 "LINKS: links start with blend 0. A row's last beat names the pose its successor starts from. SA ends on J2's f0 (strings [sa, q, j2]). AS rows (all new now): `enter` is the J they follow at its last active frame (AS1 from J2, AS2 from J4, AS3 from J5, the later of each as-by-press pair), `link` skipped with its reason, installed with blend 3; AS1 / AS2 end on their pointer's stance f0, AS3 on AS3b's f0 and AS3b on stance 3's. `enter` in a sheet is {clip, frame}: frame 'last' (or -1) for a link's predecessor, as the rows write it; an AS row's 'N (its last active frame…)' becomes {clip, frame: N, speed: that move's clip_speed in moves.json}. Never {clip, key} in `enter`: the audit refuses it since f318e07b (before, it was silently read as frame 0). The predecessor must be in the data the tools read: install its accepted node into the scratch copy first (DUEL_DATA_DIR=<copy> anim.py install <node>).",
 "REUSE: one only: zero's pointer-1 stance plays ru-s-stance-1 (the Shikai's, same weapon). Every other move is a new clip. ru-palm, ru-drop, ru-s-tsurara, ru-s-hainawa, ru-flower, ru-hakka, ru-s-j1 and the pilot's b1_a1 are `from` seeds only (decompile, re-key f0, re-time); no move keeps them verbatim.",
 "DISTINCT FROM ITS SIBLING: each AS row's intent names how it differs from its pointer's NS segments; the group review shows the AS strip beside them (they are in the same group).",
 "STILLNESS vs THE AUDIT: zero's 'still' is a held pose away from frame 0 (tell) and a short sharp beat at S (rhythm, peak_on_hit); never a body that does not move at S.",
 "FRAME LIMIT (research pass, 2026-12-19; style.md 'The frame limit'): canon's hold : burst of about 4-5 : 1 (refs/anime.md §2, A) does not fit inside a startup; a row never asks for a hold its S / A / R cannot carry, and never changes S / A / R (the sim's; the user decides). The long stillness is placed in the stances (144 f), the held tell inside S, the hit pose and the R after it (longest on the enders: the next press eats a link's R), ru-hakka-in, and the Kikon cines (not this batch). Where a source asked for more than the frames allow, the row's `why` says so (J5, ru-b-j5, the 凍觸 hold).",
 "WHY: every row of groups 2-10 carries `why`: the sources behind its beats (style.md rule ids C* / Z* / B*, refs/<file> § and grade). It is for the Director and the review, not the animator's brief (the brief carries the beats, which already say it).",
 "BANKAI WEAPON: every Bankai row (groups 6-10) is authored with weapon ru-hakka-blade (W1). The pipeline needs only W1's `len` and `base` (clip-fk draws the tip at len x scale from the hand; sheet.py honours DUEL_DATA_DIR): a stub entry (sode-no-shirayuki's mesh with len 1.4) in a scratch copy of rs/duel-data/data unblocks groups 6-10 before the mesh is done (proved: clip-fk reads the un-repinned copy). CACHE: `anim.py cell` keys its cache on the sheet, the audit and manifest.json only, so after editing weapons.json, moves.json or clips.json in a copy without repinning (an `anim.py install` of a predecessor into the scratch copy rewrites clips.json only), delete audit.json in every node that reads it (every downstream link's nodes) before re-running; `anim.py apart` on the Bankai stances also uses it. The Bankai's neutral idle (ru-s-stance) with W1 is audited once in group 6 for tip_floor; if the tip sinks into the plaza, a ru-b-stance idle row is added (the Director).",
 "INSTALL (the lead, after review): kits.json zero core.stances -> [ru-s-stance-1, ru-z-stance-2, ru-z-stance-3], bankai -> [ru-b-stance-1, ru-b-stance-2, ru-b-stance-3]; kits.json bankai `weapon` -> ru-hakka-blade (W1); zero / bankai NA 5 links, as-by-press [1,1,2,2,3] (the lead's sim batch); each move's clip / clip_speed per its row; AS moves blend 3; then duel-tools repin-data and the fast checks. A row whose reach is skipped for a look (L1-L3) is installed only with its look, or with the user's acceptance of the gap: Rukia has no art.rs reach row, so nothing else catches it."
]
look_tasks = {
 "L1": "zero 凍觸: a frost bloom off the left palm that carries a palm strike from about 1 m to the hit volume (ru-z-n1a, ru-z-n1b, ru-z-n1c, ru-z-as1). Look hook in duel-look draw/rukia.rs; presentation only.",
 "L2": "zero: a frost trail off the tip, the spike from the ground, and the shatter on him, carrying 0.3-1.1 m past the drawn tip (ru-z-sa, ru-z-as2, ru-z-n3a, ru-z-n3b, ru-z-as3, ru-z-as3b).",
 "L3": "Bankai: the mist trail off the W1 blade's path and the ice dust on him, carrying what W1 cannot reach (ru-b-sa 2.6, ru-b-as1 2.6, ru-b-n3b 2.6, ru-b-n3c 3.2, ru-b-as2 3.5, ru-b-as3 3.4, ru-b-as3b 3.4). L3a: the blade growing into W1 over ru-hakka-in's hold (f8-18), so the form switch's weapon change does not pop.",
 "W1": {
   "what": "The Bankai's own weapon `ru-hakka-blade` (weapons.json) and kits.json rukia.bankai.weapon -> it. The user's choice 2026-12-19 (「特效補＋卍解長冰刀」); canon's Bankai blade is 'composed of transparent ice' and 'still resembles its Shikai form' (canon-looks.md), so the length is the game's, not canon's.",
   "look": "Sode no Shirayuki's shape in ice: a straight, single-edged blade tapering to a fine point, translucent near-white ice (the Bankai's #F0F0F0-#F3FCFC range) with the ice keyline; the hilt white with the diamond wrap; a small bar-shaped guard (the anime close-up, canon-looks.md row 19's default); the long ribbon from the pommel kept, tied where it is today (the pommel cap, base 0.25 behind the blade's base, DUEL_RUKIA_CORE §13.1).",
   "len": 1.4, "base": 0.25, "drawn": "1.12 m blade at her scale 0.8 (the Shikai's 0.72 m); about 1.3 m with the hilt, a little under her height",
   "why_this_length": "measured (notes REACH CEILING): at len 1.4 the four planted Shikai cuts draw 1.78-1.93 m, all inside J1-J4's 1.8 band (1.65-1.95); the step-cut draws 2.00, so J5's 2.2 (2.05-2.35) needs only its half step and lean; the pilot's lunge becomes about 2.30, inside n3a's 2.4 band (2.25-2.55). At len 1.5 the planted cuts reach 2.01 and overshoot J1-J4. Nothing a blade can be reaches 2.6 m without a lunge.",
   "covers": ["ru-b-j1 1.8", "ru-b-j2 1.8", "ru-b-j3 1.8 (its old skip.reach L3 is dropped)", "ru-b-j4 1.8", "ru-b-j5 2.2", "ru-b-n3a 2.4"],
   "still_L3": ["ru-b-sa 2.6", "ru-b-as1 2.6", "ru-b-n3b 2.6 (0.3 short)", "ru-b-n3c 3.2", "ru-b-as2 3.5", "ru-b-as3 3.4", "ru-b-as3b 3.4"],
   "blocks": "groups 6-10 need a stub (len and base only) in a scratch data copy; the install of any Bankai clip needs the real mesh in rs/duel-data/data (repin-data, the art viewer's still, the ribbon's tie point checked)",
   "install_scope": "switching kits.rukia.bankai.weapon puts W1 in EVERY clip the Bankai form plays, not only the new ones: idle, walk, guard, hurt, knockdown, dash, the Kikon cines. Before install, run a tip_floor sweep with W1 over every clip the form references (decompile at its move speed, `anim.py cell`, read tip_floor); a clip that sinks the tip gets a row. Also the startup heap: Rukia's port is recorded at 115.8 of the 116.6 MB --max-heap ceiling, and a new weapon mesh adds to it (run.mjs --max-heap after install).",
   "guard": "the bar is a default (the anime close-up); canon-looks row 19 leaves the guard to the user, and no clip depends on it: the user can change it when the mesh is shown"
 }
}
groups = [
 {"group": 1, "clips": ["ru-z-j1", "ru-z-j2", "ru-z-j3", "ru-z-stance-2", "ru-z-stance-3"], "why": "INSTALLED 2026-12-19 (DUEL_RUKIA_CORE §18.4.1). Research re-review (group1_rereview.json): ru-z-j3 RETAKE (a one-frame slide, the free hand thrown behind; a new round that refines the accepted sheet, keeping f0 and the last pose so J4's enter does not move); J1, J2, the two stances KEEP (stance-2's ribbon checked on the real page). The J3 retake runs before group 2's ru-z-j4 cells read J3's last pose"},
 {"group": 2, "clips": ["ru-z-j4", "ru-z-j5", "ru-z-sa"], "why": "the NA's tail, after group 1 and the lead's ru-z-j4 / ru-z-j5 move rows. SERIAL: j4 then j5; ru-z-sa in parallel (it ends on ru-z-j2's f0). The review shows all five J strips in order: does the string rise?"},
 {"group": 3, "clips": ["ru-z-n1a", "ru-z-n1b", "ru-z-n1c", "ru-z-as1"], "why": "凍觸 (L1). SERIAL: n1a then n1b then n1c; ru-z-as1 in parallel (it enters from ru-z-j2, group 1). Can start beside group 2"},
 {"group": 4, "clips": ["ru-z-n2a", "ru-z-n2b", "ru-z-n2c", "ru-z-as2"], "why": "氷震 (hazards; AS2 by L2). SERIAL: n2a then n2b then n2c (n2a starts on ru-z-stance-2, group 1); ru-z-as2 after ru-z-j4 (group 2)"},
 {"group": 5, "clips": ["ru-z-n3a", "ru-z-n3b", "ru-z-n3c", "ru-z-as3", "ru-z-as3b"], "why": "静止 (L2). Two chains in parallel, each SERIAL: n3a then n3b then n3c (n3a starts on ru-z-stance-3, group 1); as3 then as3b (as3 after ru-z-j5, group 2)"},
 {"group": 6, "clips": ["ru-b-stance-1", "ru-b-stance-2", "ru-b-stance-3", "ru-hakka-in"], "why": "the Bankai starts here, after W1's stub. The three stances in parallel; ru-hakka-in after ru-b-stance-1 (it ends on its f0); `apart` on [ru-b-stance-1, ru-b-stance-2, ru-b-stance-3]; audit ru-s-stance with W1 once (tip_floor). Can run beside groups 2-5"},
 {"group": 7, "clips": ["ru-b-j1", "ru-b-j2", "ru-b-j3", "ru-b-j4", "ru-b-j5", "ru-b-sa"], "why": "the Bankai NA and SA, after W1's stub and the lead's ru-b-j3 / j4 / j5 move rows (independent of group 6: J1 and SA enter from ru-s-stance). SERIAL: j1 > j2 > j3 > j4 > j5 (the longest chain of the batch); ru-b-sa after ru-b-j1 (it ends on ru-b-j2's f0 = ru-b-j1's last pose). The review shows the five J strips in order"},
 {"group": 8, "clips": ["ru-b-n1a", "ru-b-n1b", "ru-b-n1c", "ru-b-as1"], "why": "霞の柱. SERIAL: n1a then n1b then n1c (after ru-b-stance-1, group 6); ru-b-as1 after ru-b-j2 (group 7)"},
 {"group": 9, "clips": ["ru-b-n2a", "ru-b-n2b", "ru-b-n2c", "ru-b-as2"], "why": "白霞の波. SERIAL: n2a then n2b then n2c (after ru-b-stance-2, group 6); ru-b-as2 after ru-b-j4 (group 7)"},
 {"group": 10, "clips": ["ru-b-n3a", "ru-b-n3b", "ru-b-n3c", "ru-b-as3", "ru-b-as3b"], "why": "風化 (blade, not palm). Two chains, each SERIAL: n3a then n3b then n3c (after ru-b-stance-3, group 6); as3 then as3b (after ru-b-j5, group 7)"}
]
# Audit bands (audit.py `aim`, `tip_at`; the sheet copies the row's `frames.aim` / `tip_at`). height: the striker's height above the
# floor (m) over the active frames; side: |sideways| / forward from her centre in frame 0's facing. A key may be left out (unbounded).
# MEASURED = from the accepted cell's clip-fk active samples with 0.05 m margin; the rest INFERRED from the row's beats (her standing
# pelvis 0.72, chest 0.96, shoulder 1.07 m), loose on purpose: a band says "waist, not overhead", not a pose.
AIM = {
    "ru-z-j1": {"height": [0.72, 0.82], "side": [0.0, 0.09]},      # MEASURED: tip 0.77 m, side 0.03
    "ru-z-j2": {"height": [0.45, 0.65], "side": [0.4, 1.0]},       # the Director's J2 band (review 3): waist, to her right front
    "ru-z-j3": {"height": [0.61, 0.96], "side": [0.0, 0.06]},      # MEASURED: tip 0.66-0.91 m rising through the thrust, side 0.01
    "ru-z-j4": {"height": [0.25, 0.80]},                           # INFERRED "knee-to-hip height" sweep (side sweeps across: unbounded)
    "ru-z-j5": {"height": [0.85, 1.30]},                           # INFERRED "shoulder height" sweep
    "ru-z-as1": {"height": [0.50, 0.95], "side": [0.0, 0.25]},     # INFERRED striker hand-l "at his waist", straight ahead
    "ru-z-as2": {"height": [0.10, 0.55]},                          # INFERRED the wrench "to knee height"
    "ru-b-j1": {"height": [0.85, 1.30]},                           # INFERRED "shoulder height" level sweep
    "ru-b-j2": {"height": [0.75, 1.15]},                           # INFERRED "chest height" sweep
    "ru-b-j4": {"height": [0.10, 0.60]},                           # INFERRED "knee height" sweep
    "ru-b-as1": {"height": [1.30, 2.80], "side": [0.0, 0.25]},     # INFERRED vertical pillar in front of her face, tip overhead
    "ru-b-as2": {"height": [0.55, 1.30]},                          # INFERRED "waist height", rising toward shoulder at the end
}
# tip_at (stances, frame 0): side of her body plane (through the pelvis) and the tip's height ceiling.
TIP_AT = {
    "ru-z-stance-2": {"side": "front", "y_max": 0.30},             # MEASURED on the accepted cell: tip 0.24 m, 0.09 m in front
    "ru-z-stance-3": {"side": "behind"},                           # the blade trails behind her leg (accepted cell: 0.32 m behind, tip 0.01 m)
    "ru-b-stance-1": {"y_max": 0.30},                              # INFERRED: "tip resting just above the plaza" (side not stated)
    "ru-b-stance-2": {"side": "front"},                            # INFERRED: the blade level pointing at him
    "ru-b-stance-3": {"side": "front"},                            # INFERRED: the point aims ahead at his chest
}
for r in rows:
    if r.get("clip") in AIM:
        r["frames"]["aim"] = AIM[r["clip"]]
    if r.get("clip") in TIP_AT:
        r["tip_at"] = TIP_AT[r["clip"]]
assert set(AIM) | set(TIP_AT) <= {r.get("clip") for r in rows}
new = [r["clip"] for r in rows if "clip" in r]
reused = [r for r in rows if "reuse" in r]
plan = {"batch": "rukia zero + bankai (DUEL_RUKIA_CORE §15.2, §16, §17; plan 「可以」 2026-12-18; revised 2026-12-19 after 「特效補＋卍解長冰刀」「也改 5 段」「每招各自新做」; research pass 2026-12-19 after 「好」)",
        "style": "see style.md (rewritten 2026-12-19 with sources: shared craft C1-C8; zero Z1-Z11, stillness that strikes; Bankai B1-B11, wide, slow, brittle, with its own long ice blade)",
        "notes": notes, "look_tasks": look_tasks, "groups": groups,
        "dropped_reach_skips": {"ru-b-j3": "was L3; W1 covers it (1.8 proposed, or 2.2 with its direction 2's half step)"},
        "now_checked_by_W1": ["ru-b-j1", "ru-b-j2", "ru-b-j3", "ru-b-j4", "ru-b-j5", "ru-b-n3a"],
        "totals": {"new": len(new), "reused": len(reused), "slots": len(rows),
                   "zero_new": sum(c.startswith("ru-z-") for c in new), "bankai_new": sum(c.startswith(("ru-b-", "ru-hakka")) for c in new)},
        "rows": rows}
grouped = sum((g["clips"] for g in groups), [])
assert sorted(grouped) == sorted(new) and len(grouped) == len(set(grouped)), (set(new) ^ set(grouped))
assert all(r.get("weapon") == BW for r in rows if r.get("clip", "").startswith(("ru-b-", "ru-hakka")))
json.dump(plan, open(OUT, "w"), ensure_ascii=False, indent=1)
print(plan["totals"])
