#!/usr/bin/env python3
"""Move a kit's art rows out of weapons.json / poses.json / clips.json into its art pack `art-<kit>.json` (docs/bevy/DATA_FORMAT.md
"Art packs"), as text: every row is one line, so no float token is re-printed. Its bodies' `spec` (the shapes) moves too, as the pack's
`specs` (the body rows stay in bodies.json with `"spec":[]`: the sim reads their `hurt_r`). Run it from the repo root after adding a kit's rows to
the three files; rows already in the pack are kept. Then `duel-tools repin-data`.   art-split.py barro
"""
import re, sys

PACKS = {  # kit: (weapon-key regex, pose / clip-key regex)
    "barro": (r"^(diagramm|lb-.*)$", r"^(lb|br)-.*$", r"^lille(-.*)?$"),
}
D = "rs/duel-data/data/"
SECTIONS = ("weapons", "poses", "clips", "specs")


def rows(path):
    """(key, line without its trailing comma) of every row of a one-row-per-line file."""
    lines = open(path, encoding="utf-8").read().split("\n")
    assert lines[0] == "{" and lines[-2] == "}" and lines[-1] == "", path
    out = []
    for l in lines[1:-2]:
        l = l[:-1] if l.endswith(",") else l
        m = re.match(r'^"([^"]+)":', l)
        assert m, l[:60]
        out.append((m.group(1), l))
    return out


def write(path, rs):
    with open(path, "w", encoding="utf-8") as f:
        f.write("{\n" + ",\n".join(l for _, l in rs) + "\n}\n")


def spec_of(line):
    """(start, end) of the text `[...]` after `"spec":` in a body's line (brackets matched outside strings)."""
    a = line.index('"spec":[') + 7
    depth, i, instr = 0, a, False
    while True:
        c = line[i]
        if instr:
            i += 2 if c == "\\" else 1
            instr = c != '"' if c == '"' and line[i - 1] != "\\" else instr
            continue
        if c == '"':
            instr = True
        elif c == "[":
            depth += 1
        elif c == "]":
            depth -= 1
            if depth == 0:
                return a, i + 1
        i += 1


def main(kit):
    wre, cre, bre = (re.compile(r) for r in PACKS[kit])
    pack = D + f"art-{kit}.json"
    have = {s: [] for s in SECTIONS}
    try:
        txt = open(pack, encoding="utf-8").read().split("\n")
        cur = None
        for l in txt:
            if re.match(r'^"(weapons|poses|clips|specs)":\{$', l):
                cur = l.split('"')[1]
            elif cur and l.startswith('"'):
                m = re.match(r'^"([^"]+)":', l)
                have[cur].append((m.group(1), l[:-1] if l.endswith(",") else l))
    except FileNotFoundError:
        pass
    # the bodies' specs: `"name":[shapes]` rows of the pack, the body rows left with an empty spec
    brows = rows(D + "bodies.json")
    moved, out = 0, []
    for k, l in brows:
        if bre.match(k) and '"spec":[]' not in l:
            a, b = spec_of(l)
            if k not in {x for x, _ in have["specs"]}:
                have["specs"].append((k, f'"{k}":{l[a:b]}'))
            l = l[:a] + "[]" + l[b:]
            moved += 1
        out.append((k, l))
    write(D + "bodies.json", out)
    print(f"specs: {moved} moved")
    for s in SECTIONS[:3]:
        rx = wre if s == "weapons" else cre
        core = rows(D + s + ".json")
        mine = [r for r in core if rx.match(r[0])]
        keep = [r for r in core if not rx.match(r[0])]
        known = {k for k, _ in have[s]}
        have[s] += [r for r in mine if r[0] not in known]
        write(D + s + ".json", keep)
        print(f"{s}: {len(mine)} moved, {len(keep)} stay, {len(have[s])} in the pack")
    with open(pack, "w", encoding="utf-8") as f:
        f.write("{\n")
        parts = []
        for s in SECTIONS:
            parts.append(f'"{s}":{{\n' + ",\n".join(l for _, l in sorted(have[s])) + "\n}")
        f.write(",\n".join(parts) + "\n}\n")


if __name__ == "__main__":
    main(sys.argv[1])
