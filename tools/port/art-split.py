#!/usr/bin/env python3
"""Move a kit's art rows out of weapons.json / poses.json / clips.json into its art pack `art-<kit>.json` (docs/bevy/DATA_FORMAT.md
"Art packs"), as text: every row is one line, so no float token is re-printed. Run it from the repo root after adding a kit's rows to
the three files; rows already in the pack are kept. Then `duel-tools repin-data`.   art-split.py barro
"""
import re, sys

PACKS = {  # kit: (weapon-key regex, pose / clip-key regex)
    "barro": (r"^(diagramm|lb-.*)$", r"^(lb|br)-.*$"),
}
D = "rs/duel-data/data/"
SECTIONS = ("weapons", "poses", "clips")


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


def main(kit):
    wre, cre = (re.compile(r) for r in PACKS[kit])
    pack = D + f"art-{kit}.json"
    have = {s: [] for s in SECTIONS}
    try:
        txt = open(pack, encoding="utf-8").read().split("\n")
        cur = None
        for l in txt:
            if re.match(r'^"(weapons|poses|clips)":\{$', l):
                cur = l.split('"')[1]
            elif cur and l.startswith('"'):
                m = re.match(r'^"([^"]+)":', l)
                have[cur].append((m.group(1), l[:-1] if l.endswith(",") else l))
    except FileNotFoundError:
        pass
    for s in SECTIONS:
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
