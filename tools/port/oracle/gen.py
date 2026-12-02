#!/usr/bin/env python3
"""gen.py — the Bevy port's answer key into build/oracle/ (git-ignored; docs/bevy/BEVY_PORT.md §6.1, M0 plan Task 7: the sim traces).

  python3 tools/port/oracle/gen.py sim [NAME ...] [--a-only]
                                                     (NAMEs: record and replay only those, in traces/.new/; each whose replay passed
                                                     moves into traces/ and its entry is merged into INDEX.json by name (a failed one
                                                     stays in .new, the pinned file and entry kept); a cvctag-* among them rewrites its
                                                     own lines of cvc-tag.txt / -h / -y, the rest of the file kept. --a-only
                                                     (M4a-R5): a trace is accepted only if, its A lines and "# A fields:" line removed,
                                                     its sha1 is the pinned one)
                                                     record every trace (record.lisp on the recorder's image, build-rec.lisp), check
                                                     each against a plain run of the stock image (non-perturbation), write
                                                     build/oracle/INDEX.json and the three cvc-tag files, then replay three (one per
                                                     kind)
  python3 tools/port/oracle/gen.py replay [--live] [NAME ...]
                                                     replay.lisp on the stock image (default: every trace in INDEX.json); --live: the
                                                     brains think and the whole A line is compared (a vs-* trace on the recorder's image,
                                                     its in-memory page on)
  python3 tools/port/oracle/gen.py look [--check] [--no-stills]
                                                     the look data (Task 8, look.lisp's header): build/oracle/fk/<clip>.json, sound/<key>.f32
                                                     (rendered twice in two fresh processes and compared), stills/ (the frozen dist's 83
                                                     looks-gate stills, tests/style-gates.py looks, ~minutes; --no-stills copies an
                                                     earlier render left in build/style/looks/), then the check. --check: only the check
  python3 tools/port/oracle/gen.py pages [NAME ...] [--jobs N] [--rejudge]
                                                     (M5 Task 1, ruling M5-R5) the frozen page's script logs: every tests/scripts/duel-*.json
                                                     but the viewers' (tools/port/script-sweep.py SCRIPTS, M5-R6; NAMEs: only those) on
                                                     the frozen dist (e35032a7), twice, with its own run.mjs flags (SCRIPT_FLAGS), shots
                                                     stripped; the combat / hash / LOG-MSG streams (script-sweep.py STREAMS) of a script
                                                     whose two runs agree go to build/oracle/pages/<script>.log (whole, or cut below the
                                                     last tick both reached when only their ends differ); the others' two logs to
                                                     pages/unstable/; pages/INDEX.json (merged by name) lists every script, its flags,
                                                     stable or why not, lines per stream; --rejudge: judge the logs left
                                                     in unstable/ again (no page runs)
  python3 tools/port/oracle/gen.py draw [NAME ...] [--check]
                                                     the draw key (M3a Task 1, docs/bevy/M3A_NOTES.md §1): builds build/oracle/draw-img/duel.fas
                                                     (SG_STUBS=tools/port/oracle/stubs-draw.c, whose header is the format), runs each scene of
                                                     tools/port/oracle/draw-scenes.json (draw.lisp) twice in fresh processes, requires the two
                                                     .bin files byte-identical, then writes build/oracle/draw/<scene>.bin + .log, meshes.json
                                                     and INDEX.json (NAMEs: only those, merged by name) and runs the check. --check: only the
                                                     check (counts, NaN, mesh ids, hb in battle frames; since M3b's shell key, M3B_NOTES §1:
                                                     each .au's mix lengths by the audio rule and its plays' slots loaded, a .vpad for every
                                                     scene with a human side). Every scene also writes <scene>.au (the real mixer's call stream
                                                     and PCM) and, with a human side, <scene>.vpad; a scene may script devices and page values

The set: seeded CPU vs CPU for every ordered pairing of Yamamoto (0), Kenpachi (1), Ichigo (3), Hisagi (7), seeds 1-3 (the pairing gate's
match: debug 30000+s-1, 31101, 200000+100 c1+10 c2), plus seed 1 at another difficulty (DIF_ROWS: KI at HARD and EASY, since M4a the
five Hisagi pairings at HARD and HK at EASY, since M4b Yamamoto's seven at HARD and YK at EASY; cvc-<pair>-s1-<dif>: debug 81022 / 81020 first, the gates' difficulty); G2's --cvc II / IK /
KK (seed 7, debug 2102 + 3007 / 4007 / 5007), whose hash and RESULTS lines are cvc-tag.txt (tests/style-cvc-ref.txt's format, checked
equal to it), and since M4a Hisagi's (TAG_H: debug 2102 then 2000+s), whose lines are cvc-tag-h.txt, and since M4b Yamamoto's (TAG_Y), cvc-tag-y.txt; every combo trial file of tools/simgate/trial.lisp
(tests/trials, the research trial files of the live fighters, tests/sp-costs-check.py's scenes), one trace per file (one match carries
its trials); the scripted outcome traces, trial files in tools/port/oracle/scenarios/ (scr-<file name>); the vs-human traces (M2 Task 1),
scenarios/vs-*.lisp (record.lisp's vs driver; the name is the file's), whose non-perturbation run is the same driver on the recorder's
image with no hook (its in-memory page is what the stock image lacks). The browser scripts (tests/scripts/*.json) wait for M1. Trace format: trace.lisp's header.
"""
import concurrent.futures as cf, datetime, glob, hashlib, importlib.util, json, os, re, shutil, subprocess, sys

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', '..'))
from simlib import ROOT, ECL, FAS, MUSLM, build   # noqa: E402

OUT = os.path.join(ROOT, os.environ.get('ORACLE_OUT', 'build/oracle'))   # ORACLE_OUT=build/oracle2: record a new key beside the pinned one
TRACES = os.path.join(OUT, 'traces')
REC_FAS = os.path.join(OUT, 'rec/duel.fas')
FIGHTERS = {'y': (0, 'YAMAMOTO'), 'k': (1, 'KENPACHI'), 'i': (3, 'ICHIGO'), 'h': (7, 'HISAGI')}
TAG = {'ii': 3007, 'ik': 4007, 'kk': 5007}
# Hisagi's G2-style lines (M4a-R6): debug 2102 then 2000+s, the pair START-CVC draws from seed s; KH / HK the looks gate's LOOKS_SEEDS,
# HI / IH / HH the lowest s < 100 that draws each (scanned in the frozen image, M4A_NOTES §1). Their lines go to cvc-tag-h.txt
# (cvc-tag.txt stays equal to tests/style-cvc-ref.txt).
TAG_H = {'kh': 2012, 'hk': 2041, 'hi': 2018, 'ih': 2002, 'hh': 2004}
# Yamamoto's (M4b-R4): the same start; YK the looks gate's LOOKS_SEEDS 28, the others the lowest s < 100 that draws each (the same scan,
# M4B_NOTES §1). Their lines go to cvc-tag-y.txt.
TAG_Y = {'yk': 2028, 'ky': 2047, 'yi': 2001, 'iy': 2025, 'yh': 2016, 'hy': 2003, 'yy': 2011}
DIF_ROWS = (('k', 'i', 'hard'), ('k', 'i', 'easy'),   # cvc-<pair>-s1-<dif>: the pairing gate's seed 1 at another difficulty (debug 81020+i)
            ('h', 'k', 'hard'), ('k', 'h', 'hard'), ('h', 'i', 'hard'), ('i', 'h', 'hard'), ('h', 'h', 'hard'), ('h', 'k', 'easy'),
            ('y', 'k', 'hard'), ('k', 'y', 'hard'), ('y', 'i', 'hard'), ('i', 'y', 'hard'), ('y', 'h', 'hard'), ('h', 'y', 'hard'),
            ('y', 'y', 'hard'), ('y', 'k', 'easy'))   # (M4b: Yamamoto's seven HARD rows and YK at EASY)
RESEARCH_TRIALS = {'ki-ai-kenpachi': 'docs/research/ki-ai/kenpachi/trials.lisp', 'ki-ai-ichigo': 'docs/research/ki-ai/ichigo/trials.lisp',
                   'sp-kits-kenpachi': 'docs/research/strategy-drsi/sp/kits/kenpachi/trials.lisp',
                   'sp-kits-ichigo': 'docs/research/strategy-drsi/sp/kits/ichigo/trials.lisp',
                   'sp-kits-hisagi': 'docs/research/strategy-drsi/sp/kits/hisagi/trials.lisp',
                   'sp-xch-r3': 'docs/research/strategy-drsi/sp/arms6/xch/r3-trial.lisp',
                   'sp-xch-r4': 'docs/research/strategy-drsi/sp/arms6/xch/r4-trial.lisp'}
EXCLUDED = {p: 'Rukia is retired (2026-11-12): her kit is not in the image'
            for p in sorted(glob.glob('docs/research/rukia-cpu/*.lisp', root_dir=ROOT))}
SCENARIOS = 'tools/port/oracle/scenarios'   # the scripted outcome traces (M0_NOTES §4), trial files: scr-<file name>
# M5 Task 1 (docs/bevy/M5_NOTES.md §1): the masher (masher.lisp, debug 81030 P1 / 81031 P2 / 81032 both) before the pairing gate's seed-1
# match, as the cvc traces start it; the three on KK, and one Yamamoto pairing: P1 Yamamoto mashing against a thinking Kenpachi
MASHER = {'masher-p1': (81030, 'k', 'k'), 'masher-p2': (81031, 'k', 'k'), 'masher-both': (81032, 'k', 'k'), 'masher-p1-yk': (81030, 'y', 'k')}
VS_FILES = ('vs-', 'practice-')   # scenario files the vs driver records under their own name (M5: PRACTICE's, record.lisp REC-RUN-VS)
LIVE_ONLY = ('practice-',)   # traces whose acceptance replay is live (M5 Task 1: in PRACTICE the dummy's brain is the sim's own state,
# PRACTICE-STEP's DUMMY-PRESS! writes it and PRACTICE-DUMMY! reads it, so the brainless replay, which removes the brains, stops in
# STRUCTURE-SET on a NIL brain)
PICKS = ('cvc-hk-s2', 'cvc-yy-s3', 'trial-sp-costs')   # gen.py sim's replays: a cross pairing, a mirror, a trial file
JOBS, TIMEOUT = 6, 3600


def lisp(script, fas, args):
    return subprocess.run([ECL, '--norc', '--load', script, '--', fas] + [str(a) for a in args], cwd=ROOT, capture_output=True,
                          text=True, env=dict(os.environ, LD_PRELOAD=MUSLM), timeout=TIMEOUT)


def build_rec():
    unit = os.path.join(ROOT, 'build/simgate/simgate-all.lisp')
    src = [unit, os.path.join(HERE, 'build-rec.lisp')]
    if os.path.exists(REC_FAS) and os.path.getmtime(REC_FAS) >= max(map(os.path.getmtime, src)):
        return
    if REC_FAS != os.path.join(ROOT, 'build/oracle/rec/duel.fas'):   # (build-rec.lisp writes there only)
        sys.exit(f'[oracle] {REC_FAS} missing or stale: build it with ORACLE_OUT unset, then cp -a build/oracle/rec {OUT}/')
    print('[oracle] building the recorder image build/oracle/rec/duel.fas (~3 min)', file=sys.stderr, flush=True)
    r = subprocess.run([ECL, '--norc', '--load', 'tools/port/oracle/build-rec.lisp'], cwd=ROOT, capture_output=True, text=True)
    if r.returncode or not os.path.exists(REC_FAS):
        sys.exit(r.stdout[-3000:] + r.stderr[-3000:] + '\n[oracle] recorder image BUILD FAILED')


def sp_costs_file():
    """tests/sp-costs-check.py's trial scenes as a trial file (its TRIALS(), as it writes them)."""
    spec = importlib.util.spec_from_file_location('sp_costs_check', os.path.join(ROOT, 'tests/sp-costs-check.py'))
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    path = os.path.relpath(os.path.join(OUT, 'sp-costs-trials.lisp'), ROOT)
    with open(os.path.join(ROOT, path), 'w') as f:
        f.write('\n'.join(m.trials()) + '\n')
    return path


def provenance():
    """(lisp-freeze's short sha, whether every source of the image and the trial files equals the tag's). tools/simgate/build.lisp is
    left out: since the tag it only takes SG_STUBS, whose default writes the same unit (build-rec.lisp copies that unit)."""
    git = lambda *a: subprocess.run(['git', *a], cwd=ROOT, capture_output=True, text=True).stdout.strip()
    paths = ['duel', 'engine', 'tools/simgate/stubs.c', 'tools/simgate/prelude.lisp', 'tools/simgate/run.lisp', 'tools/simgate/trial.lisp',
             'tests/trials', 'tests/sp-costs-check.py'] + list(RESEARCH_TRIALS.values())
    return git('rev-parse', '--short', 'lisp-freeze'), git('diff', '--stat', 'lisp-freeze', 'HEAD', '--', *paths) == ''


def jobs():
    out = []
    for a in FIGHTERS:
        for b in FIGHTERS:
            for s in (1, 2, 3):
                out.append({'name': f'cvc-{a}{b}-s{s}', 'kind': 'cvc', 'pair': [FIGHTERS[a][1], FIGHTERS[b][1]], 'seed': s,
                            'start': ['cmds', 30000 + s - 1, 31101, 200000 + 100 * FIGHTERS[a][0] + 10 * FIGHTERS[b][0]]})
    for a, b, dif in DIF_ROWS:   # (M2 final review I2: the cvc gate is NORMAL; one EASY and one HARD row, debug 81020+i first)
        out.append({'name': f'cvc-{a}{b}-s1-{dif}', 'kind': 'cvc', 'pair': [FIGHTERS[a][1], FIGHTERS[b][1]], 'seed': 1, 'difficulty': dif,
                    'start': ['cmds', 81020 + ('easy', 'normal', 'hard').index(dif), 30000, 31101,
                              200000 + 100 * FIGHTERS[a][0] + 10 * FIGHTERS[b][0]]})
    for p, c in TAG.items():
        out.append({'name': f'cvctag-{p}', 'kind': 'cvc-tag', 'pair': [FIGHTERS[p[0]][1], FIGHTERS[p[1]][1]], 'seed': 7,
                    'start': ['cmds', 2102, c]})
    for p, c in (TAG_H | TAG_Y).items():
        out.append({'name': f'cvctag-{p}', 'kind': 'cvc-tag', 'pair': [FIGHTERS[p[0]][1], FIGHTERS[p[1]][1]], 'seed': c - 2000,
                    'start': ['cmds', 2102, c]})
    files = {f'trial-{os.path.splitext(os.path.basename(p))[0]}': p for p in sorted(glob.glob('tests/trials/*.lisp', root_dir=ROOT))}
    files |= {f'trial-{k}': p for k, p in RESEARCH_TRIALS.items()}
    files['trial-sp-costs'] = sp_costs_file()
    scen = sorted(glob.glob(f'{SCENARIOS}/*.lisp', root_dir=ROOT))
    files |= {f'scr-{os.path.splitext(os.path.basename(p))[0]}': p for p in scen if not os.path.basename(p).startswith(VS_FILES)}
    out += [{'name': n, 'kind': 'trials', 'file': p, 'start': ['trials', p]} for n, p in files.items()]
    out += [{'name': os.path.splitext(os.path.basename(p))[0], 'kind': 'vs', 'file': p, 'start': ['vs', p]}
            for p in scen if os.path.basename(p).startswith(VS_FILES)]
    for n, (c, a, b) in MASHER.items():
        out.append({'name': n, 'kind': 'cvc', 'pair': [FIGHTERS[a][1], FIGHTERS[b][1]], 'seed': 1, 'masher': c,
                    'start': ['cmds', c, 30000, 31101, 200000 + 100 * FIGHTERS[a][0] + 10 * FIGHTERS[b][0]]})
    return out


def compared(out, kind):
    """The console lines a recording must share with the plain run: the 600-tick hash lines and RESULTS (a match), the combat log and
    the trial end lines (a trial file, whose runner keeps the log on)."""
    pat = {'trials': r'\[|trial end ', 'vs': r'\[|duel (hash|-> RESULTS winner|fq )'}.get(kind, r'duel (hash|-> RESULTS winner)')
    return [l for l in out.splitlines() if re.match(pat, l)]


def record(j, into=TRACES):
    trace = os.path.join(into, j['name'] + '.trace')
    rec = lisp('tools/port/oracle/record.lisp', REC_FAS, [trace] + j['start'])
    plain = (lisp('tools/simgate/trial.lisp', FAS, [j['file']]) if j['kind'] == 'trials'
             else lisp('tools/port/oracle/record.lisp', REC_FAS, ['-', 'vs', j['file']]) if j['kind'] == 'vs'
             else lisp('tools/simgate/run.lisp', FAS, j['start'][1:]))
    m = re.search(r'^rec steps (\d+) start-miss (\d+).* post-draw (\d+)', rec.stdout, re.M)
    j = dict(j, path=os.path.relpath(os.path.join(TRACES, j['name'] + '.trace'), OUT))   # (where it lives once accepted)
    if rec.returncode or plain.returncode or not m:
        return dict(j, error=f'record exit {rec.returncode}, plain exit {plain.returncode}: ' + (rec.stdout + rec.stderr)[-1500:])
    got, want = compared(rec.stdout, j['kind']), compared(plain.stdout, j['kind'])
    with open(trace, 'rb') as f:
        data = f.read()
    text = data.decode()
    ticks = [int(l.split()[1]) for l in text.splitlines() if l.startswith('T ')]
    j |= {'steps': int(m[1]), 'last_tick': ticks[-1] if ticks else None, 'bytes': len(data), 'sha1': hashlib.sha1(data).hexdigest(),
          'start_miss': int(m[2]), 'post_draw': int(m[3]), 'compared_lines': len(want), 'nonperturbed': got == want}
    if j['kind'] == 'trials':
        j['trials'] = re.findall(r'^# trial begin (.*)$', text, re.M)
    if j['kind'] == 'vs':
        j['p1_presses'] = p1_presses(text)
        j['fq_lines'] = re.findall(r'^R (duel fq .*)$', text, re.M)
        j['page_writes'] = len(re.findall(r'^R page-set ', text, re.M))
    if j['kind'] == 'cvc-tag':
        j['tag_lines'] = [l for l in rec.stdout.splitlines() if re.match(r'duel (-> RESULTS winner|hash)', l)]
    if not j['nonperturbed']:
        j['error'] = f'the recording moved the run: {len(got)} compared lines vs the plain run\'s {len(want)}'
    return j


def p1_presses(text):
    """P1's presses in a trace: the rising edges of his buttons (Mod excluded) between consecutive T lines."""
    n, prev = 0, 0
    for l in text.splitlines():
        if l.startswith('T '):
            d = int(l.split()[3], 16) & ~1
            n += bin(d & ~prev).count('1')
            prev = d
    return n


def replay(names, live=False, into=TRACES):
    def one(n):
        lv = live or n.startswith(LIVE_ONLY)
        fas = REC_FAS if lv and n.startswith(VS_FILES) else FAS
        r = lisp('tools/port/oracle/replay.lisp', fas, [os.path.join(into, n + '.trace')] + (['live'] if lv else []))
        line = next((l for l in r.stdout.splitlines() if l.startswith('replay ')), f'replay: no verdict (exit {r.returncode})')
        return n, r.returncode, line
    bad = []
    with cf.ThreadPoolExecutor(JOBS) as ex:
        for n, rc, line in ex.map(one, names):
            print(f'{n}: {line}', flush=True)
            if rc != 0 or not line.startswith('replay OK'):   # (an ECL error drops into the debugger, which exits 0 at stdin's end)
                bad.append(n)
    return bad


TAG_FILES = (('cvc-tag.txt', TAG), ('cvc-tag-h.txt', TAG_H), ('cvc-tag-y.txt', TAG_Y))


def tag_head(fname, head, freeze, same):
    """A cvc-tag file's header line."""
    what = ("G2's three CPU matches, seed 7 II / IK / KK (debug 2102 + 3007 / 4007 / 5007), their RESULTS and 600-tick hash lines in "
            "tests/style-cvc-ref.txt's format (M2's reference; equal to that file at the tag)." if fname == 'cvc-tag.txt' else
            f"{'Hisagi' if fname == 'cvc-tag-h.txt' else 'Yamamoto'}'s G2-style CPU matches "
            f"({'M4a-R6' if fname == 'cvc-tag-h.txt' else 'M4b-R4'}): debug 2102 then 2000+s ("
            + ', '.join(f'{p.upper()} {c}' for p, c in dict(TAG_FILES)[fname].items())
            + "), their RESULTS and 600-tick hash lines in cvc-tag.txt's format.")
    return (f'# {fname} (tools/port/oracle/gen.py, {datetime.date.today()}, at {head}; lisp-freeze {freeze}, sources equal to the tag: '
            f'{same}; the native image): {what}')


def strip_a(data):
    """A trace's bytes without its A lines and its "# A fields:" header line (M4a-R5's check against a trace pinned before M2's A line)."""
    return b'\n'.join(l for l in data.split(b'\n') if not (l.startswith(b'A ') or l.startswith(b'# A fields:')))


def sim(names=()):
    build()
    build_rec()
    os.makedirs(TRACES, exist_ok=True)
    js = jobs()
    if names:   # a subset: those recorded and replayed, their INDEX.json entries replaced or added by name (the rest kept as it is)
        a_only = '--a-only' in names   # (M4a-R5: a re-record is accepted only if, A lines and header removed, it is the pinned file)
        names = [n for n in names if n != '--a-only']
        if not names:
            sys.exit('[oracle] --a-only needs trace NAMEs (it checks re-records against their pins; a full run takes no flag)')
        js = [j for j in js if j['name'] in names]
        if len(js) != len(names):
            sys.exit(f'[oracle] unknown traces: {sorted(set(names) - {j["name"] for j in js})}')
        stage = os.path.join(TRACES, '.new')   # (recorded and replayed here; a trace moves into traces/ only once it passed)
        os.makedirs(stage, exist_ok=True)
        with cf.ThreadPoolExecutor(JOBS) as ex:
            done = list(ex.map(lambda j: record(j, stage), js))
        for j in done:
            print(f"{j['name']}: {j.get('steps')} steps, last tick {j.get('last_tick')}, sha1 {j.get('sha1')}{', ERROR ' + j['error'] if 'error' in j else ''}", flush=True)
        recorded = [j for j in done if 'error' not in j]
        failed = set(replay([j['name'] for j in recorded], into=stage))
        path = os.path.join(OUT, 'INDEX.json')
        index = json.load(open(path))
        pinned = {t['name']: t for t in index['traces']}
        good = []
        for j in recorded:
            src = os.path.join(stage, j['name'] + '.trace')
            if j['name'] in failed:
                print(f"{j['name']}: replay FAILED, left in {os.path.relpath(src, ROOT)}; INDEX and traces/ keep the pinned one", flush=True)
                continue
            if a_only:
                got = hashlib.sha1(strip_a(open(src, 'rb').read())).hexdigest()
                pin = pinned.get(j['name'], {})
                want = pin.get('sha1_no_a', pin.get('sha1'))   # (once accepted, sha1 is the file with A: its A-less pin stays in sha1_no_a)
                print(f"{j['name']}: without A, sha1 {got} {'==' if got == want else '!='} pinned {want}", flush=True)
                if got != want:
                    continue
                j['sha1_no_a'] = got
            os.replace(src, os.path.join(TRACES, j['name'] + '.trace'))
            good.append(j)
        if not os.listdir(stage):
            os.rmdir(stage)
        new = {j['name']: j for j in good}
        tags = {j['name'][-2:]: [f'{j["name"][-2:]} {l}' for l in j.pop('tag_lines', [])] for j in good if j['kind'] == 'cvc-tag'}
        index['traces'] = [new.pop(t['name'], t) for t in index['traces']] + list(new.values())
        if tags.keys() & TAG_H.keys():
            index['cvc_tag_h'] = 'cvc-tag-h.txt'
        if tags.keys() & TAG_Y.keys():
            index['cvc_tag_y'] = 'cvc-tag-y.txt'
        with open(path, 'w') as f:
            json.dump(index, f, indent=1)
        head = subprocess.run(['git', 'rev-parse', '--short', 'HEAD'], cwd=ROOT, capture_output=True, text=True).stdout.strip()
        for fname, table in TAG_FILES:   # (its own pair's lines replaced, the header and the other pairs kept)
            if not tags.keys() & table.keys():
                continue
            tpath = os.path.join(OUT, fname)
            lines = open(tpath).read().splitlines() if os.path.exists(tpath) else [tag_head(fname, head, *provenance())]
            hd, body = [l for l in lines if l.startswith('#')], [l for l in lines if not l.startswith('#')]
            body = [l for p in table for l in (tags[p] if p in tags else [x for x in body if x.startswith(p + ' ')])]
            with open(tpath, 'w') as f:
                f.write('\n'.join(hd + body) + '\n')
        print(f'[oracle] merged {len(good)} of {len(names)} into INDEX.json; cvc-tag pairs rewritten: {sorted(tags) or "none"}', flush=True)
        sys.exit(0 if len(good) == len(names) else 1)
    with cf.ThreadPoolExecutor(JOBS) as ex:
        done = list(ex.map(record, js))
    for j in done:
        print(f"{j['name']}: {j.get('steps')} steps, {j.get('bytes', 0) / 1e6:.1f} MB, start-miss {j.get('start_miss')}, "
              f"post-draw {j.get('post_draw')}{', ERROR ' + j['error'] if 'error' in j else ''}", flush=True)
    tag_lines = {fname: [f'{j["name"][-2:]} {l}' for j in done if j['kind'] == 'cvc-tag' and j['name'][-2:] in table
                         for l in j.get('tag_lines', [])] for fname, table in TAG_FILES}
    for j in done:
        j.pop('tag_lines', None)
    head = subprocess.run(['git', 'rev-parse', '--short', 'HEAD'], cwd=ROOT, capture_output=True, text=True).stdout.strip()
    freeze, same = provenance()
    for fname, _t in TAG_FILES:
        with open(os.path.join(OUT, fname), 'w') as f:
            f.write(tag_head(fname, head, freeze, same) + '\n' + '\n'.join(tag_lines[fname]) + '\n')
    with open(os.path.join(ROOT, 'tests/style-cvc-ref.txt')) as f:
        ref = [l.rstrip('\n') for l in f if not l.startswith('#')]
    ok = tag_lines['cvc-tag.txt'] == ref
    print(f'[oracle] cvc-tag.txt: {len(tag_lines["cvc-tag.txt"])} lines, {"equal to" if ok else "DIFFERENT from"} tests/style-cvc-ref.txt\'s; '
          f'cvc-tag-h.txt: {len(tag_lines["cvc-tag-h.txt"])} lines; cvc-tag-y.txt: {len(tag_lines["cvc-tag-y.txt"])} lines', flush=True)
    index = {'generated': str(datetime.date.today()), 'commit': head, 'lisp_freeze': freeze, 'sources_equal_tag': same, 'format': 'tools/port/oracle/trace.lisp (header)',
             'image': 'build/simgate/duel.fas (replay); build/oracle/rec/duel.fas (record: the same unit plus *oracle-brain-hook*)',
             'cvc_tag': 'cvc-tag.txt', 'cvc_tag_h': 'cvc-tag-h.txt', 'cvc_tag_y': 'cvc-tag-y.txt', 'traces': done, 'excluded': EXCLUDED,
             'deferred': 'tests/scripts/*.json (browser scripts): M1 brings the scripted-input path on the native image'}
    with open(os.path.join(OUT, 'INDEX.json'), 'w') as f:
        json.dump(index, f, indent=1)
    errors = [j['name'] for j in done if 'error' in j] + ([] if ok else ['cvc-tag.txt'])
    total = sum(j.get('bytes', 0) for j in done)
    print(f'[oracle] {len(done)} traces, {sum(j.get("steps", 0) for j in done)} steps, {total / 1e6:.0f} MB; errors: {errors or "none"}')
    bad = replay([p for p in PICKS if p not in errors])
    sys.exit(1 if errors or bad else 0)


FK, SOUND, STILLS = (os.path.join(OUT, d) for d in ('fk', 'sound', 'stills'))
FROZEN_DIST = os.path.join(OUT, 'frozen-dist') if os.path.isdir(os.path.join(OUT, 'frozen-dist')) else '/media/8tsp/projects/ai-cl-game-next/dist/duel'   # the frozen browser build (index.wasm sha256 e35032a7...)
N_SOUNDS, N_STILLS, FK_JOBS = 51, 83, 6


def look_check():
    """The look side of the key is complete: one FK file per clip of clips.json, 51 nonzero finite sounds, 83 stills."""
    import math, struct
    bad = []
    clips = json.load(open(os.path.join(ROOT, 'rs/duel-data/data/clips.json')))
    have = {f[:-5] for f in os.listdir(FK) if f.endswith('.json') and f != 'INDEX.json'} if os.path.isdir(FK) else set()
    if have != set(clips):
        bad.append(f'fk: {len(have)} files, {len(set(clips) - have)} clips missing, {len(have - set(clips))} extra')
    snd = sorted(f for f in os.listdir(SOUND) if f.endswith('.f32')) if os.path.isdir(SOUND) else []
    if len(snd) != N_SOUNDS:
        bad.append(f'sound: {len(snd)} files, want {N_SOUNDS}')
    for f in snd:
        data = open(os.path.join(SOUND, f), 'rb').read()
        xs = struct.unpack(f'<{len(data) // 4}f', data)
        if not xs or len(data) % 4 or not all(map(math.isfinite, xs)) or not any(xs):
            bad.append(f'sound {f}: empty, not finite or all zero')
    st = [f for f in os.listdir(STILLS) if f.endswith('.png')] if os.path.isdir(STILLS) else []
    if len(st) != N_STILLS:
        bad.append(f'stills: {len(st)}, want {N_STILLS}')
    print(f'[oracle] look check: {len(have)} FK files / {len(clips)} clips, {len(snd)} sounds, {len(st)} stills; '
          f'{"PASS" if not bad else "FAIL: " + "; ".join(bad)}', flush=True)
    return not bad


def look_sound(out):
    """look.lisp sound into OUT (a fresh process); -> {key: (samples, loop, peak, bad)}."""
    shutil.rmtree(out, ignore_errors=True)
    r = lisp('tools/port/oracle/look.lisp', FAS, ['sound', out])
    if r.returncode:
        sys.exit(r.stdout[-2000:] + r.stderr[-2000:] + '\n[oracle] look sound FAILED')
    return {m[0]: (int(m[1]), m[2] != 'NIL', m[3], int(m[4])) for m in re.findall(r'^sound (\S+) (\d+) (\S+) (\S+) (\d+)$', r.stdout, re.M)}


def look_stills(render):
    """The frozen dist's looks-gate stills (style-gates looks BASE = NEW = the frozen dist: three renders) -> build/oracle/stills/.
    RENDER false: reuse the render already in build/style/looks/ (its log: build/oracle/looks-gate.log). Stills already in place
    (83, e.g. copied from the pinned key: the browser's, never the native image's) are kept."""
    if os.path.isdir(STILLS) and len([f for f in os.listdir(STILLS) if f.endswith('.png')]) == N_STILLS:
        print(f'[oracle] stills: {N_STILLS} already in {STILLS}, kept', flush=True)
        return
    wasm = hashlib.sha256(open(os.path.join(FROZEN_DIST, 'index.wasm'), 'rb').read()).hexdigest()
    if not wasm.startswith('e35032a7'):
        sys.exit(f'[oracle] {FROZEN_DIST}/index.wasm is {wasm[:8]}, not the frozen build e35032a7')
    src = os.path.join(ROOT, 'build/style/looks')
    rc = 'not run (--no-stills)'
    if render:
        shutil.rmtree(src, ignore_errors=True)
        r = subprocess.run([sys.executable, 'tests/style-gates.py', 'looks', FROZEN_DIST, FROZEN_DIST, '--jobs', '4'], cwd=ROOT,
                           capture_output=True, text=True, timeout=TIMEOUT)
        with open(os.path.join(OUT, 'looks-gate.log'), 'w') as f:
            f.write(r.stdout + r.stderr)
        rc = r.returncode
    shutil.rmtree(STILLS, ignore_errors=True)
    os.makedirs(STILLS)
    for p in glob.glob(os.path.join(src, 'base1', '*.png')):
        shutil.copy2(p, STILLS)
    same = sum(open(p, 'rb').read() == open(os.path.join(src, t, os.path.basename(p)), 'rb').read()
               for p in glob.glob(os.path.join(src, 'base1', '*.png')) for t in ('base2', 'new'))
    print(f'[oracle] stills: {len(os.listdir(STILLS))} copied (frozen dist {wasm[:8]}); byte-identical to the other two renders: '
          f'{same} of {2 * len(os.listdir(STILLS))}; style-gates exit {rc} (build/oracle/looks-gate.log)', flush=True)


def look():
    build()
    look_stills('--no-stills' not in sys.argv)
    a, b = look_sound(SOUND), look_sound(os.path.join(OUT, 'sound-2'))
    diff = [k for k in a if open(os.path.join(SOUND, k + '.f32'), 'rb').read() != open(os.path.join(OUT, 'sound-2', k + '.f32'), 'rb').read()]
    print(f'[oracle] sound: {len(a)} rendered twice in two fresh processes; {len(a) - len(diff)} identical'
          f'{", DIFFER: " + " ".join(diff) if diff or a.keys() != b.keys() else ""}', flush=True)
    shutil.rmtree(os.path.join(OUT, 'sound-2'))
    with open(os.path.join(SOUND, 'INDEX.json'), 'w') as f:
        json.dump({k: {'samples': n, 'loop': lp, 'peak': pk, 'nan_inf_zeroed': bad,
                       'sha1': hashlib.sha1(open(os.path.join(SOUND, k + '.f32'), 'rb').read()).hexdigest()}
                   for k, (n, lp, pk, bad) in a.items()}, f, indent=1)
    shutil.rmtree(FK, ignore_errors=True)
    with cf.ThreadPoolExecutor(FK_JOBS) as ex:
        rs = list(ex.map(lambda s: lisp('tools/port/oracle/look.lisp', FAS, ['fk', FK, s, FK_JOBS]), range(FK_JOBS)))
    for r in rs:
        if r.returncode:
            sys.exit(r.stdout[-2000:] + r.stderr[-2000:] + '\n[oracle] look fk FAILED')
    lines = [l for r in rs for l in r.stdout.splitlines() if l.startswith('fk ')]
    size = sum(os.path.getsize(os.path.join(FK, f)) for f in os.listdir(FK))
    index = {}
    for f in sorted(os.listdir(FK)):
        d = json.load(open(os.path.join(FK, f)))
        index[d['clip']] = {'frames': d['frames'], 'dur': d['dur'], 'loop': d['loop'], 'rigs': [r['bodies'] for r in d['rigs']],
                            'forms': [[x['form'], x['by'], x['weapon']] for x in d['forms']]}
    with open(os.path.join(FK, 'INDEX.json'), 'w') as f:
        json.dump(index, f, indent=1)
    by = {}
    for c in index.values():
        k = c['forms'][0][1] if c['forms'] else 'none'
        by[k] = by.get(k, 0) + 1
    print(f'[oracle] fk: {len(lines)} clips, {size / 1e6:.0f} MB; clips by attribution {by} (fk/INDEX.json)', flush=True)
    sys.exit(0 if look_check() and not diff and a.keys() == b.keys() else 1)


DRAW = os.path.join(OUT, 'draw')
# (realpath, M5 Task 1: the image is loaded by its argv path, and ECL's TRUENAME of a path through a symlink, a worktree's build/oracle,
# allocates before the fas loads: the keyword symbols' addresses move and with them *WEAPONS*' EQ order, the startup's mesh ids; the
# key's scenes were drawn from its own build/oracle, no symlink)
DRAW_FAS = os.path.realpath(os.path.join(OUT, 'draw-img/duel.fas'))
DRAW_STUBS = 'tools/port/oracle/stubs-draw.c'
DRAW_SCENES = os.path.join(ROOT, 'tools/port/oracle/draw-scenes.json')
# (name, the fixed length of fu / p, else the stride the array's length is a multiple of: render.lisp 309-311, ui.lisp 55, paint.lisp 38,
# paint-shapes.lisp 50), in the file's order
DRAW_ARRAYS = (('fu', 160), ('p', 30), ('dq', 32), ('fxa', 9), ('fxb', 9), ('ui', 8), ('ft', 9), ('hb', 16), ('hk', 16))


def draw_frames(spec):
    """DRAW_FRAMES (stubs-draw.c's grammar: "a", "a-b", "a-b/k", comma separated) -> the sorted frame numbers."""
    out = set()
    for item in spec.split(','):
        m = re.fullmatch(r'(\d+)(?:-(\d+))?(?:/(\d+))?', item)
        if not m:
            sys.exit(f'[oracle] bad frame item {item!r}')
        a = int(m[1])
        out.update(range(a, int(m[2] or a) + 1, int(m[3] or 1)))
    return sorted(out)


def build_draw():
    """The draw recorder's image: tools/simgate/build.lisp's unit with SG_STUBS=stubs-draw.c (-> OUT/draw-img/duel.fas)."""
    from simlib import sources
    src = sources() + [os.path.join(ROOT, p) for p in (DRAW_STUBS, 'tools/port/oracle/sdl-audio-shim.h', 'engine/c/audio.c',
                                                       'duel/hud-font/atlas.r8', 'duel/hud-font/metrics.bin')]
    if os.path.exists(DRAW_FAS) and os.path.getmtime(DRAW_FAS) >= max(map(os.path.getmtime, src)):
        return
    print(f'[oracle] building the draw image {os.path.relpath(DRAW_FAS, ROOT)} (~2.5 min)', file=sys.stderr, flush=True)
    r = subprocess.run([ECL, '--norc', '--load', 'tools/simgate/build.lisp', '--', os.path.relpath(DRAW_FAS, ROOT)], cwd=ROOT,
                       stdin=subprocess.DEVNULL, capture_output=True, text=True, env=dict(os.environ, SG_STUBS=DRAW_STUBS), timeout=TIMEOUT)
    if r.returncode or not os.path.exists(DRAW_FAS):
        sys.exit(r.stdout[-3000:] + r.stderr[-3000:] + '\n[oracle] draw image BUILD FAILED')


# run.mjs key steps name DOM `code`s; the native image's pf_key_down wants SDL3 scancodes (vendor/sdl3-webgpu/include/SDL3/SDL_scancode.h,
# the positions SDL3's emscripten keyboard maps each code to; engine/lisp/platform.lisp *SCANCODES* reads the same numbers)
KEYMAP = ({f'Key{c}': 4 + i for i, c in enumerate('ABCDEFGHIJKLMNOPQRSTUVWXYZ')} | {f'Digit{d}': 30 + i for i, d in enumerate('1234567890')}
          | {'Enter': 40, 'Escape': 41, 'Backspace': 42, 'Tab': 43, 'Space': 44, 'Minus': 45, 'Equal': 46, 'ArrowRight': 79,
             'ArrowLeft': 80, 'ArrowDown': 81, 'ArrowUp': 82, 'NumpadDivide': 84, 'NumpadMultiply': 85, 'NumpadSubtract': 86,
             'NumpadAdd': 87, 'NumpadEnter': 88, 'NumpadDecimal': 99, 'ControlLeft': 224, 'ShiftLeft': 225, 'AltLeft': 226,
             'ControlRight': 228, 'ShiftRight': 229, 'AltRight': 230}
          | {f'Numpad{d}': 89 + i for i, d in enumerate('123456789')} | {'Numpad0': 98})
# SDL3 gamepad buttons (SDL_gamepad.h; platform.c PF_NBTN: 16 LT, 17 RT; platform.lisp PAD-BUTTON)
PADMAP = {'a': 0, 'b': 1, 'x': 2, 'y': 3, 'back': 4, 'start': 6, 'ls': 7, 'rs': 8, 'lb': 9, 'rb': 10, 'dpad-up': 11, 'dpad-down': 12,
          'dpad-left': 13, 'dpad-right': 14, 'lt': 16, 'rt': 17}
PRESS = 5   # a "press" item: down at F, up at F + 5 (run.mjs scripts hold a key 0.08 s = 4.8 frames)
TAP = 3     # a "tap" item: start at F, end at F + 3 (the scripts' 0.05 s)
AUDIO_RULE = ('after each r_frame (keyed or not) the mixer runs n = lround((double)raw_dt * 48000) frames, raw_dt the f32 that frame\'s '
              'pf_pump wrote to f[11] (the stub\'s clock, or the page clock for "dt": "page"), by au_mix in chunks of AU_CHUNK 256; the '
              'au_* calls between two r_frames belong to the later frame (startup\'s loads and first volumes to frame 0)')


def script_steps(sc):
    """A scene's run.mjs steps (tests/style-gates.py looks_scenarios() by "from_looks", or a tests/scripts/*.json by "from_script"), read
    only -> (keys, touch, cmds, dropped) in frames: a step at virtual second t acts in frame F0 + floor(60 t) - floor(60 t0) (t0 the
    first step's time; F0 = "script_frame0", default 60): the page holds at t after floor(60 t) frames, and the next frame reads it.
    Key steps -> [F, code, down|up]; touch steps -> [F, id, phase, x, y] (CSS px); Module._debug_cmd(n) evals -> [F, n]; shots and
    other evals are dropped (listed)."""
    if 'from_looks' in sc:
        spec = importlib.util.spec_from_file_location('style_gates', os.path.join(ROOT, 'tests/style-gates.py'))
        m = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(m)
        steps = m.looks_scenarios()[sc['from_looks']][0]
    elif 'from_script' in sc:
        steps = json.load(open(os.path.join(ROOT, sc['from_script'])))
    else:
        return [], [], [], []
    steps = sorted(steps, key=lambda x: x['at'])   # (run.mjs sorts them the same way: a stable sort by time)
    t0, f0 = steps[0]['at'], sc.get('script_frame0', 60)
    fr = lambda t: f0 + int(t * 60 + 1e-6) - int(t0 * 60 + 1e-6)
    keys, touch, cmds, dropped = [], [], [], []
    for st in steps:
        f = fr(st['at'])
        if 'key' in st:
            keys.append([f, st['key'], 'down' if st.get('down', True) else 'up'])
        elif 'touch' in st:
            touch.append([f, st.get('id', 0), st['touch'], st['x'], st['y']])
        elif 'eval' in st and re.fullmatch(r'Module\._debug_cmd\((\d+)\)', st['eval']):
            cmds.append([f, int(re.fullmatch(r'Module\._debug_cmd\((\d+)\)', st['eval'])[1])])
        elif 'shot' not in st:
            dropped.append(st)
    return keys, touch, cmds, dropped


def draw_devices(sc):
    """Scene SC's devices, page values and view changes -> (env {name: value}, resolved {name: list}) (stubs-draw.c's header)."""
    keys, touch, cmds, dropped = script_steps(sc)
    for f0, f1, x, y in sc.get('touch_xy', []):   # (a script's touch events in frames F0..F1 moved to X Y: SELECT taps on a ported card)
        touch = [[f, i, ph, x, y] if f0 <= f <= f1 else [f, i, ph, tx, ty] for f, i, ph, tx, ty in touch]
    keys = keys + [list(k) for k in sc.get('keys', [])]
    for f, k in sc.get('press', []):
        keys += [[f, k, 'down'], [f + PRESS, k, 'up']]
    touch = touch + [list(t) for t in sc.get('touch', [])]
    for f, x, y in sc.get('taps', []):
        touch += [[f, 0, 'start', x, y], [f + TAP, 0, 'end', x, y]]
    pad = [list(p) for p in sc.get('pad', [])]
    for f, b in sc.get('pad_press', []):
        pad += [[f, b, 'down'], [f + PRESS, b, 'up']]
    keys.sort(key=lambda k: k[0]); touch.sort(key=lambda t: t[0]); pad.sort(key=lambda p: p[0])   # (stable: same-frame order kept)
    num = lambda x: str(int(x)) if float(x).is_integer() else repr(float(x))
    env = {'DRAW_KEYS': ','.join(f'{f}:{KEYMAP[k]}:{d}' for f, k, d in keys),
           'DRAW_TOUCH': ','.join(f'{f}:{i}:{ph}:{num(x)}:{num(y)}' for f, i, ph, x, y in touch),
           'DRAW_PAD': ','.join(f'{f}:{PADMAP[b]}:{d}' for f, b, d in pad),
           'DRAW_PAGE': ','.join(f'{k}={v}' for k, v in sc.get('page', {}).items()),
           'DRAW_FOCUS': ','.join(str(f) for f in sc.get('focus', [])),
           'DRAW_VIEW': ','.join(f'{f}:{num(w)}:{num(h)}:{num(d)}' for f, w, h, d in sc.get('view', [])),
           'DRAW_CSS': ':'.join(num(v) for v in sc['css']) if 'css' in sc else ''}
    res = {'keys': keys, 'touch': touch, 'pad': pad, 'script_cmds': cmds, 'dropped_steps': dropped}
    return {k: v for k, v in env.items() if v}, {k: v for k, v in res.items() if v}


def draw_cmds(sc):
    """The scene's commands as draw.lisp takes them (C at frame 0, or [F, C]), its own and its script's, in frame order."""
    cmds = [[0, c] if isinstance(c, int) else list(c) for c in sc.get('cmds', [])] + script_steps(sc)[2]
    return sorted(cmds, key=lambda c: c[0])


def draw_run(sc, out):
    """One fresh process of scene SC writing OUT (+ .au, .vpad beside it) -> (error or None, stdout)."""
    frames = draw_frames(sc['frames'])
    au_frames = draw_frames(sc.get('au_frames', sc['frames']))
    w, h, dpr = sc['viewport']
    au, vpad = out[:-4] + '.au', out[:-4] + '.vpad'
    env = {k: v for k, v in os.environ.items() if not k.startswith('DRAW_')}
    env |= dict(LD_PRELOAD=MUSLM, DRAW_FRAMES=sc['frames'], DRAW_OUT=out, DRAW_W=str(w), DRAW_H=str(h), DRAW_DPR=str(dpr),
                DRAW_AU=au, DRAW_AU_FRAMES=sc.get('au_frames', sc['frames']), DRAW_VPAD=vpad)
    if sc.get('dt', 'raw') == 'page':   # (the frozen page's whole-ms clock: stubs-draw.c DRAW_DT; every scene before it: the stub's)
        env['DRAW_DT'] = 'page'
    env |= draw_devices(sc)[0]
    # the commands through env DRAW_CMDS, only the budget on argv: argv's length moves the startup's weapon mesh ids (draw.lisp *DW-CMDS*)
    env['DRAW_CMDS'] = ' '.join(str(c) if f == 0 else f'{f}:{c}' for f, c in draw_cmds(sc))
    args = [max(frames[-1], au_frames[-1]) + 120]
    for p in (out, au, vpad):
        if os.path.exists(p):
            os.remove(p)
    try:
        r = subprocess.run([ECL, '--norc', '--load', 'tools/port/oracle/draw.lisp', '--', DRAW_FAS] + [str(a) for a in args], cwd=ROOT,
                           stdin=subprocess.DEVNULL, capture_output=True, text=True, env=env, timeout=TIMEOUT)
    except subprocess.TimeoutExpired:
        return 'timeout', ''
    m = re.search(r'draw: (\d+) meshes made, (\d+) drawn, (\d+) frames -> ', r.stdout)
    ma = re.search(r'draw: au (\d+) frames', r.stdout)
    if (r.returncode or not m or int(m[3]) != len(frames) or not os.path.exists(out)   # (an ECL error lands in the debugger: exit 0)
            or not ma or int(ma[1]) != len(au_frames) or not os.path.exists(au)):
        return (f'exit {r.returncode}, {m[0] if m else "no draw: line"} (want {len(frames)} frames), {ma[0] if ma else "no au line"} '
                f'(want {len(au_frames)}): ' + (r.stdout + r.stderr)[-1500:]), r.stdout
    return None, r.stdout


def draw_scene(sc):
    """Scene SC run twice in fresh processes; the two .bin / .au / .vpad files must be byte-identical. -> its INDEX entry (+ '_meshes',
    '_inputs')."""
    name, t0 = sc['name'], datetime.datetime.now()
    out, out2 = os.path.join(DRAW, name + '.bin'), os.path.join(DRAW, '.run2', name + '.bin')
    with cf.ThreadPoolExecutor(2) as ex:
        (e1, o1), (e2, o2) = ex.map(lambda p: draw_run(sc, p), (out, out2))
    j = {k: sc[k] for k in ('name', 'group', 'about', 'viewport', 'css', 'cmds', 'frames', 'au_frames', 'dt', 'page', 'focus', 'view',
                            'from_looks', 'from_script') if k in sc} | {'named': sc.get('named', {})}
    env, res = draw_devices(sc)
    if env or res:
        j['devices'] = {'env': env} | res
    j['all_cmds'] = draw_cmds(sc)
    j['audio_rule'] = {'rate': 48000, 'chunk': 256, 'clock': 'page' if sc.get('dt') == 'page' else 'stub raw_dt',
                       'au_frames': sc.get('au_frames', sc['frames']), 'rule': 'INDEX audio_rule'}
    if e1 or e2:
        return j | {'error': e1 or e2}
    with open(os.path.join(DRAW, name + '.log'), 'w') as f:   # run 1's stdout: the per-frame state lines (draw.lisp's header)
        f.write(o1)
    differ = []
    for p in glob.glob(glob.escape(out[:-4]) + '.run2.*'):   # (an earlier failed run's diagnosis files: this run replaces them)
        os.remove(p)
    for ext in ('.bin', '.au', '.vpad'):
        a, b = out[:-4] + ext, out2[:-4] + ext
        if os.path.exists(a) != os.path.exists(b) or (os.path.exists(a) and open(a, 'rb').read() != open(b, 'rb').read()):
            differ.append(ext)
            if os.path.exists(b):   # (kept for the diagnosis beside run 1's: <scene>.run2.bin / .au / .vpad, and run 2's log)
                shutil.copy2(b, out[:-4] + '.run2' + ext)
                with open(out[:-4] + '.run2.log', 'w') as f:
                    f.write(o2)
        if os.path.exists(b):
            os.remove(b)
        if ext != '.bin' and os.path.exists(a):
            data = open(a, 'rb').read()
            j[ext[1:]] = {'bytes': len(data), 'sha1': hashlib.sha1(data).hexdigest()}
    data = open(out, 'rb').read()
    j['identical'] = not differ
    mesh = lambda o: {int(m[1]): (int(m[2]), m[3]) for m in re.finditer(r'^draw mesh (\d+) (\d+) (.+)$', o, re.M)}
    m = re.search(r'draw: (\d+) meshes made, (\d+) drawn, (\d+) frames', o1)
    j |= {'n_frames': int(m[3]), 'meshes_made': int(m[1]), 'meshes_drawn': int(m[2]), 'bytes': len(data),
          'sha1': hashlib.sha1(data).hexdigest(), 'rng_start': re.search(r'draw: rng at start (0x[0-9a-f]+)', o1)[1],
          'match_seed': [[int(a), int(b)] for a, b in re.findall(r'^draw seed (\d+) (-?\d+)$', o1, re.M)],
          'page_sets': len(re.findall(r'^draw: page-set ', o1, re.M)),
          'inputs_read': sorted(set(re.findall(r'^draw inputs \S+ (.+)$', o1, re.M))),
          'seconds': round((datetime.datetime.now() - t0).total_seconds(), 1), '_meshes': mesh(o1),
          '_inputs': re.findall(r'^draw inputs \S+ (.+)$', o1, re.M)}
    if differ or mesh(o1) != mesh(o2):
        j['error'] = 'the two runs differ' + (f' (the {" ".join(differ)} files)' if differ else '')
    return j


def draw_read(path):
    """A draw .bin -> (w, h, {id: floats}, [{frame, tick, rng, fu .. hk}]), arrays as array('f'); stubs-draw.c's header is the format."""
    import array, struct
    data = open(path, 'rb').read()
    if data[:8] != b'SDDRW1\0\0':
        raise ValueError(f'{path}: bad magic')
    w, h, nm, nf = struct.unpack_from('<4I', data, 8)
    at, meshes, frames = 24, {}, []
    def u32s(n):
        nonlocal at
        at += 4 * n
        return struct.unpack_from(f'<{n}I', data, at - 4 * n)
    def floats(n):
        nonlocal at
        a = array.array('f', data[at:at + 4 * n])
        at += 4 * n
        return a
    for _ in range(nm):
        mid, n = u32s(2)
        meshes[mid] = floats(n)
    for _ in range(nf):
        fr = dict(zip(('frame', 'tick', 'rng'), u32s(3)))
        for a, _k in DRAW_ARRAYS:
            fr[a] = floats(u32s(1)[0])
        frames.append(fr)
    if at != len(data):
        raise ValueError(f'{path}: {len(data) - at} bytes after the last frame')
    return w, h, meshes, frames


def au_read(path):
    """A .au -> (rate, chunk, [(slot, n)] loads, [{frame, calls: [(op, args)], pcm: array('f')}]); stubs-draw.c's header is the format."""
    import array, struct
    data = open(path, 'rb').read()
    if data[:8] != b'SDAU1\0\0\0':
        raise ValueError(f'{path}: bad magic')
    rate, chunk, nl, nf = struct.unpack_from('<4I', data, 8)
    at = 24
    loads = [struct.unpack_from('<2i', data, at + 8 * i) for i in range(nl)]
    at += 8 * nl
    fmt = {1: '<ifffiii', 2: '<ii', 3: '<if', 4: '<if', 5: '<ii'}
    frames = []
    for _ in range(nf):
        fr, nc = struct.unpack_from('<2I', data, at)
        at += 8
        calls = []
        for _ in range(nc):
            op = data[at]
            args = struct.unpack_from(fmt[op], data, at + 1)
            at += 1 + struct.calcsize(fmt[op])
            calls.append((op, args))
        n = struct.unpack_from('<I', data, at)[0]
        pcm = array.array('f', data[at + 4:at + 4 + 8 * n])
        at += 4 + 8 * n
        frames.append({'frame': fr, 'calls': calls, 'n': n, 'pcm': pcm})
    if at != len(data):
        raise ValueError(f'{path}: {len(data) - at} bytes after the last frame')
    return rate, chunk, loads, frames


def au_expected(frames, page):
    """The audio rule's frame count for each of FRAMES (r_frame counts): n = lround(raw_dt * 48000), raw_dt the f32 the frame's pump
    wrote (pump F + 1: the stub's clock, tools/simgate/stubs.c pf_pump, or the page clock, stubs-draw.c DRAW_DT=page)."""
    import math, struct
    f32 = lambda x: struct.unpack('<f', struct.pack('<f', x))[0]
    e9 = f32(1e-9)
    want, last = {}, max(frames) if frames else 0
    vt, prev = 16.666667, 17000000   # (the page clock after the startup's browser frame: stubs-draw.c DRAW_DT)
    keyed = set(frames)
    for fr in range(last + 1):
        if page:
            vt += 16.666667
            ns = int(vt + 0.5) * 1000000
            d, prev = ns - prev, ns
        else:
            d = int((fr + 1) * (50.0 / 3.0) * 1e6) - int(fr * (50.0 / 3.0) * 1e6)
        raw = f32(f32(float(d)) * e9)
        if fr in keyed:
            want[fr] = math.floor(raw * 48000.0 + 0.5)
    return want


HUMAN = re.compile(r'^duel match seed -?\d+ (VS-CPU|VS-PLAYER|PRACTICE) ', re.M)   # a match with a human side (the game's log line)


def draw_check():
    """Counts and sanity: every scene of INDEX present with its sha1; fu 160 and p 30 per frame; every stream a whole number of its
    records; every dq record's mesh id in the file and in meshes.json (and every mesh a whole number of vertices); no NaN; the keyed
    frames are the scene's list; hb non-empty in every BATTLE frame of a battle scene with no cinematic running at its end or the two frames' before (per its log)."""
    import math
    bad = []
    index = json.load(open(os.path.join(DRAW, 'INDEX.json')))
    names = json.load(open(os.path.join(DRAW, 'meshes.json')))['meshes']
    nfr = nfl = nau = nplay = 0
    for sc in index['scenes']:
        n = sc['name']
        path = os.path.join(DRAW, n + '.bin')
        if 'error' in sc or not os.path.exists(path):
            bad.append(f'{n}: missing or failed')
            continue
        if hashlib.sha1(open(path, 'rb').read()).hexdigest() != sc['sha1']:
            bad.append(f'{n}: sha1 differs from INDEX')
        w, h, meshes, frames = draw_read(path)
        if [w, h] != sc['viewport'][:2]:
            bad.append(f'{n}: header viewport {w}x{h}')
        for mid, v in meshes.items():
            nfl += len(v)
            if len(v) % 9 or str(mid) not in names or any(map(math.isnan, v)):
                bad.append(f'{n}: mesh {mid} ({len(v)} floats, named {str(mid) in names}) bad')
        if [f['frame'] for f in frames] != draw_frames(sc['frames']):
            bad.append(f'{n}: keyed frames differ from its list')
        flow = {int(m[1]): (m[2], m[3]) for m in re.finditer(r'^draw f (\d+) \S+ \S+ (\S+) (\S+)', open(os.path.join(DRAW, n + '.log')).read(), re.M)}
        for f in frames:
            nfr += 1
            for a, k in DRAW_ARRAYS:
                v = f[a]
                nfl += len(v)
                if (len(v) != k) if a in ('fu', 'p') else (len(v) % k):
                    bad.append(f'{n} frame {f["frame"]}: {a} has {len(v)} floats')
                if any(map(math.isnan, v)):
                    bad.append(f'{n} frame {f["frame"]}: NaN in {a}')
            ids = {int(f['dq'][32 * r + 23]) for r in range(len(f['dq']) // 32)}
            if ids - meshes.keys():
                bad.append(f'{n} frame {f["frame"]}: dq draws meshes {sorted(ids - meshes.keys())[:5]} not in the file')
            # (no HUD in a cinematic, nor on the frame it ends, nor the next: the HUD's boxes come back on the second step after it,
            # which only a scene keyed on every frame after a cinematic sees, M4a's battles after HS-AWAKEN-CINE: M4A_NOTES §1)
            quiet = all(flow.get(f['frame'] - d) == ('BATTLE', '-') for d in (0, 1, 2))
            if sc.get('group') == 'battle' and quiet and not f['hb']:
                bad.append(f'{n} frame {f["frame"]}: hb empty in a battle frame')
        # the shell key (M3b Task 1): the .au's mix lengths follow the audio rule, every play names a loaded slot; a .vpad for every
        # scene whose log starts a match with a human side
        apath = os.path.join(DRAW, n + '.au')
        if not os.path.exists(apath) or 'au' not in sc or hashlib.sha1(open(apath, 'rb').read()).hexdigest() != sc['au']['sha1']:
            bad.append(f'{n}: .au missing or its sha1 differs from INDEX')
        else:
            rate, chunk, loads, afr = au_read(apath)
            want = au_expected(draw_frames(sc.get('au_frames', sc['frames'])), sc.get('dt') == 'page')
            slots = {sl for sl, k in loads if k > 0}
            if (rate, chunk) != (48000, 256) or [f['frame'] for f in afr] != sorted(want):
                bad.append(f'{n}: .au rate / chunk / keyed frames differ')
            for f in afr:
                nau += 1
                if f['n'] != want.get(f['frame']):
                    bad.append(f'{n} au frame {f["frame"]}: mixed {f["n"]}, the audio rule says {want.get(f["frame"])}')
                for op, args in f['calls']:
                    nplay += op == 1
                    if op == 1 and args[0] not in slots:
                        bad.append(f'{n} au frame {f["frame"]}: play of slot {args[0]}, never loaded')
                if any(map(math.isnan, f['pcm'])):
                    bad.append(f'{n} au frame {f["frame"]}: NaN in the mix')
        log = open(os.path.join(DRAW, n + '.log')).read()
        vpath = os.path.join(DRAW, n + '.vpad')
        if HUMAN.search(log) and (not os.path.exists(vpath) or 'vpad' not in sc
                                  or hashlib.sha1(open(vpath, 'rb').read()).hexdigest() != sc['vpad']['sha1']):
            bad.append(f'{n}: a human side but no .vpad (or its sha1 differs from INDEX)')
        if os.path.exists(vpath):
            v = open(vpath, 'rb').read()
            if v[:8] != b'SDVPD1\0\0' or (len(v) - 8) % 24:
                bad.append(f'{n}: .vpad malformed')
    print(f'[oracle] draw check: {len(index["scenes"])} scenes, {nfr} frames, {nfl / 1e6:.1f} M floats, {len(names)} named meshes, '
          f'{nau} .au frames ({nplay} plays); '
          f'{"PASS" if not bad else "FAIL: " + "; ".join(bad[:20]) + (f" (+{len(bad) - 20} more)" if len(bad) > 20 else "")}', flush=True)
    return not bad


def draw(names=()):
    t0 = datetime.datetime.now()
    build()
    build_draw()
    spec = json.load(open(DRAW_SCENES))
    scenes = [s for s in spec['scenes'] if not names or s['name'] in names]
    if names and len(scenes) != len(names):
        sys.exit(f'[oracle] unknown scenes: {sorted(set(names) - {s["name"] for s in scenes})}')
    os.makedirs(os.path.join(DRAW, '.run2'), exist_ok=True)
    with cf.ThreadPoolExecutor(max(1, JOBS // 2)) as ex:   # (each scene runs its two processes at once)
        done = list(ex.map(draw_scene, scenes))
    for j in done:
        print(f"{j['name']}: " + (f"ERROR {j['error']}" if 'error' in j else
                                  f"draw OK twice, identical, {j['n_frames']} frames, {j['bytes'] / 1e6:.1f} MB, {j['seconds']} s"), flush=True)
    shutil.rmtree(os.path.join(DRAW, '.run2'), ignore_errors=True)   # (a scene that stopped early leaves its run 2 files there)
    errors = [j['name'] for j in done if 'error' in j]
    # meshes.json: id -> what made it, the same in every scene and both runs (ids are per process: a lazily built mesh could differ)
    mpath = os.path.join(DRAW, 'meshes.json')
    merged = ({int(k): (v['verts'], v['made_by']) for k, v in json.load(open(mpath))['meshes'].items()}
              if names and os.path.exists(mpath) else {})
    for j in done:
        for mid, v in j.pop('_meshes', {}).items():
            if merged.setdefault(mid, v) != v:
                errors.append(f'mesh {mid}: {merged[mid]} vs {v} in {j["name"]}')
        if 'meshes_made' in j and any(k not in merged for k in range(j['meshes_made'])):
            errors.append(f'{j["name"]}: a mesh with no name ("?")')
    inputs = {i for j in done for i in j.pop('_inputs', []) if 'devices' not in j}   # (a scene with page values reads its own)
    with open(mpath, 'w') as f:
        json.dump({'about': "mesh id (r_mesh_new's order in the native image) -> what made it: the shortest path to its MESH struct from a "
                            'DUEL / ENGINE special variable (draw.lisp DW-NAME-MESHES), and its vertex count',
                   'meshes': {str(k): {'made_by': p, 'verts': n} for k, (n, p) in sorted(merged.items())}}, f, indent=1)
    head = subprocess.run(['git', 'rev-parse', '--short', 'HEAD'], cwd=ROOT, capture_output=True, text=True).stdout.strip()
    freeze, same = provenance()
    ipath = os.path.join(DRAW, 'INDEX.json')
    new = ({s['name']: s for s in json.load(open(ipath))['scenes']} if names and os.path.exists(ipath) else {}) | {j['name']: j for j in done}
    # (a partial run keeps the other scenes' readings: their INDEX inputs_read)
    inputs = sorted(inputs | {i for s in new.values() if 'devices' not in s for i in s.get('inputs_read', [])})
    if len(inputs) > 1:
        errors.append(f'the fixed inputs differ between scenes or over a scene: {inputs}')
    index = {'generated': str(datetime.date.today()), 'commit': head, 'lisp_freeze': freeze, 'sources_equal_tag': same,
             'format': 'tools/port/oracle/stubs-draw.c (header)', 'scenes_file': 'tools/port/oracle/draw-scenes.json',
             'image': os.path.relpath(DRAW_FAS, ROOT), 'image_sha1': hashlib.sha1(open(DRAW_FAS, 'rb').read()).hexdigest(),
             'stubs_sha1': hashlib.sha1(open(os.path.join(ROOT, DRAW_STUBS), 'rb').read()).hexdigest(),
             'fixed_inputs': spec['fixed_inputs'] | {'read_from_image': inputs}, 'devices': spec.get('devices', {}),
             'audio_rule': AUDIO_RULE, 'key_map': KEYMAP, 'pad_map': PADMAP, 'press_frames': PRESS, 'tap_frames': TAP,
             'commands': spec['commands'], 'scenes': [new[s['name']] for s in spec['scenes'] if s['name'] in new]}
    if names and os.path.exists(ipath):   # (M5 Task 1: a partial run adds its scenes and leaves the key's header as it was; each new scene says when)
        old = json.load(open(ipath))
        index |= {k: old[k] for k in ('generated', 'commit', 'lisp_freeze', 'sources_equal_tag') if k in old}
        for j in done:
            index['scenes'][[x['name'] for x in index['scenes']].index(j['name'])]['recorded'] = f'{datetime.date.today()} at {head}'
    index['total_bytes'] = (sum(s.get('bytes', 0) + s.get('au', {}).get('bytes', 0) + s.get('vpad', {}).get('bytes', 0)
                                for s in index['scenes']) + os.path.getsize(mpath))
    with open(ipath, 'w') as f:
        json.dump(index, f, indent=1)
    print(f'[oracle] draw: {len(done)} scenes, {sum(j.get("n_frames", 0) for j in done)} frames, {index["total_bytes"] / 1e6:.0f} MB '
          f'in the key, {(datetime.datetime.now() - t0).total_seconds():.0f} s; errors: {errors or "none"}', flush=True)
    sys.exit(0 if not errors and draw_check() else 1)


PAGES = os.path.join(OUT, 'pages')


def pages(names=(), jobs=6, rejudge=False):
    """The frozen page's script logs (the docstring's `pages`; tools/port/script-sweep.py has the shared parts)."""
    import threading, time
    spec = importlib.util.spec_from_file_location('script_sweep', os.path.join(ROOT, 'tools/port/script-sweep.py'))
    ss = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(ss)
    wasm = hashlib.sha256(open(os.path.join(FROZEN_DIST, 'index.wasm'), 'rb').read()).hexdigest()
    if not wasm.startswith('e35032a7'):
        sys.exit(f'[oracle] {FROZEN_DIST}/index.wasm is {wasm[:8]}, not the frozen build e35032a7')
    every = ss.scripts()
    todo = list(names) or every
    if set(todo) - set(every):
        sys.exit(f'[oracle] not a game script: {sorted(set(todo) - set(every))}')
    runs, unst = os.path.join(PAGES, '.runs'), os.path.join(PAGES, 'unstable')
    os.makedirs(runs, exist_ok=True)
    os.makedirs(unst, exist_ok=True)
    ipath = os.path.join(PAGES, 'INDEX.json')
    head = subprocess.run(['git', 'rev-parse', '--short', 'HEAD'], cwd=ROOT, capture_output=True, text=True).stdout.strip()
    index = json.load(open(ipath)) if os.path.exists(ipath) else {'scripts': []}
    index |= {'about': 'M5-R5: the frozen page\'s script logs (tools/port/oracle/gen.py pages; tools/port/script-sweep.py compares the Rust '
                       'page with them). <script>.log: the frozen console\'s combat / trace lines, HASH-LOG lines and LOG-MSG / debug cmd '
                       'lines (script-sweep.py STREAMS), in console order, shots stripped',
              'frozen_dist_wasm_sha256': wasm, 'run_mjs_sha1': hashlib.sha1(open(os.path.join(ROOT, 'tools/run.mjs'), 'rb').read()).hexdigest(),
              'streams': {'combat': ss.TICK.pattern, 'hash': ss.HASH.pattern, 'msg': ss.MSG.pattern + ' (but hash, trace, debug and '
                          + ss.WALL.pattern + ')', 'debug': ss.DEBUG.pattern}}
    done, lock, rcs = {}, threading.Lock(), {}

    def judge(n):
        fl = ss.script_flags(n)
        logs = [os.path.join(runs, f'{n}.run{k}.log') for k in (1, 2)]
        t1, t2 = (open(p, errors='replace').read() for p in logs)
        (r1, w1), (r2, w2) = rcs[(n, 1)], rcs[(n, 2)]
        e = {'name': n, 'flags': fl, 'run_mjs_args': ss.flag_args(fl), 'exits': [r1, r2], 'wall_s': [w1, w2],
             'recorded': f'{datetime.date.today()} at {head}'}
        k1, k2 = ss.key_text(t1), ss.key_text(t2)
        c = None
        if k1 != k2:
            c = min(ss.last_tick(t1), ss.last_tick(t2))
            k1, k2 = ss.key_text(t1, c), ss.key_text(t2, c)
        if r1 or r2:
            e |= {'stable': False, 'reason': f'the frozen run exits {r1} / {r2} (124: timeout; 1: run.mjs: a JS / WebGPU error, a 404, the heap)'}
        elif k1 != k2:
            diff, _ = ss.compare(k1, t2, rust=False)
            e |= {'stable': False, 'reason': 'the two frozen runs differ: ' + '; '.join(f'{s} {d}' for s, d in diff.items() if d)}
        else:
            with open(os.path.join(PAGES, n + '.log'), 'w') as f:
                f.write(k1)
            cs, hs, ms, ds = ss.streams(k1)
            e |= {'stable': True, 'cut_below_tick': c, 'last_tick': ss.last_tick(k1),
                  'lines': {'combat': len(cs), 'hash': len(hs), 'msg': len(ms), 'debug': len(ds)},
                  'sha1': hashlib.sha1(k1.encode()).hexdigest(), 'bytes': len(k1.encode())}
        for k, p in enumerate(logs, 1):
            if e['stable']:
                os.remove(p)
            else:
                os.replace(p, os.path.join(unst, f'{n}.run{k}.log'))
        with lock:
            index['scripts'] = [x for x in index['scripts'] if x['name'] != n] + [e]
            index['scripts'].sort(key=lambda x: x['name'])
            with open(ipath, 'w') as f:
                json.dump(index, f, indent=1)
        print(f"{n}: {'stable' if e['stable'] else 'UNSTABLE'} " + (json.dumps(e.get('lines')) if e['stable'] else e['reason'][:300])
              + f" (exits {r1} / {r2}, {w1:.0f} / {w2:.0f} s)", flush=True)

    def one(task):
        n, k = task
        t0 = time.time()
        rc = ss.run(FROZEN_DIST, n, os.path.join(runs, f'{n}.run{k}.log'))
        with lock:
            rcs[task] = (rc, round(time.time() - t0, 1))
            both = (n, 3 - k) in rcs
        if both:
            judge(n)

    if rejudge:   # (the logs a run left in unstable/ judged again, e.g. after a stream rule changed; no page runs)
        for n in todo:
            e = next((x for x in index['scripts'] if x['name'] == n), None)
            logs = [os.path.join(unst, f'{n}.run{k}.log') for k in (1, 2)]
            if e and not e['stable'] and all(map(os.path.exists, logs)):
                for k, p in enumerate(logs, 1):
                    os.replace(p, os.path.join(runs, f'{n}.run{k}.log'))
                    rcs[(n, k)] = (e['exits'][k - 1], e['wall_s'][k - 1])
                judge(n)
        return
    tasks = sorted([(n, k) for n in todo for k in (1, 2)], key=lambda t: float(ss.script_flags(t[0])['secs']))   # (the shortest first: the most scripts keyed per hour)
    with cf.ThreadPoolExecutor(jobs) as ex:
        list(ex.map(one, tasks))
    for p in glob.glob(os.path.join(runs, '*.script.json')):
        os.remove(p)
    st = [x for x in index['scripts'] if x['name'] in todo]
    print(f"[oracle] pages: {len(st)} scripts, {sum(x['stable'] for x in st)} stable, {sum(not x['stable'] for x in st)} unstable "
          f"({os.path.relpath(ipath, ROOT)})", flush=True)


def main():
    cmd = sys.argv[1] if len(sys.argv) > 1 else ''
    if cmd == 'draw':
        if '--check' in sys.argv:
            sys.exit(0 if draw_check() else 1)
        draw([a for a in sys.argv[2:] if not a.startswith('--')])
    if cmd == 'look':
        if '--check' in sys.argv:
            sys.exit(0 if look_check() else 1)
        look()
    if cmd == 'pages':
        a = sys.argv[2:]
        jobs = int(a[a.index('--jobs') + 1]) if '--jobs' in a else 6
        pages([x for i, x in enumerate(a) if not x.startswith('--') and (i == 0 or a[i - 1] != '--jobs')], jobs, '--rejudge' in a)
        sys.exit(0)
    if cmd == 'sim':
        sim(sys.argv[2:])
    elif cmd == 'replay':
        live = '--live' in sys.argv
        names = [a for a in sys.argv[2:] if a != '--live'] or [j['name'] for j in json.load(open(os.path.join(OUT, 'INDEX.json')))['traces'] if 'error' not in j]
        sys.exit(1 if replay(names, live) else 0)
    else:
        sys.exit(__doc__)


if __name__ == '__main__':
    main()
