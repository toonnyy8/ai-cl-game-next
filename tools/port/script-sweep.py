#!/usr/bin/env python3
"""script-sweep.py — the browser scripts on the Rust page against the frozen page's logs (Bevy port M5 Task 1, ruling M5-R5;
docs/bevy/M5_NOTES.md §1).

  python3 tools/port/script-sweep.py RUST_DIST [--only NAME ...] [--jobs N] [--logs DIR]
  python3 tools/port/script-sweep.py --selftest       (COMPARE's tick rule on made-up consoles)
  python3 tools/port/script-sweep.py --selftest-flags (the flags table against the scripts and the key's recorded run.mjs args: a
                                                     diff, exit 1 on any; M6-R6)
                                                     (--logs DIR: compare the Rust consoles a run left in DIR, <script>.log, without running)

Runs every tests/scripts/duel-*.json that has a key in build/oracle/pages/<name>.log (written by tools/port/oracle/gen.py pages from
the frozen dist, e35032a7) on the Rust page, with the script's own run.mjs flags and its shots stripped, and compares
three streams, each on its own (DIVERGENCES §4: within one frame the two pages interleave them differently):
  combat  the combat log `[tick] ...` and §30's per-tick `duel trace t ...` lines (made in the step),
  hash    HASH-LOG's `duel hash t=...` lines,
  msg     the LOG-MSG lines `duel ...` (but those two, and WALL's: the `duel mcfull` cost line's milliseconds),
  debug   DEBUG-COMMAND's LOG-MSG line `debug cmd N` (debug.lisp 479), a stream of its own (the Rust page printed `debug N`
          until M5's lead fix; it prints the Lisp's line from duel_sim::debug::debug_command since).
For a script at --fixed-dt (both pages run the same frames) the Rust page must reach the key's last match and last tick (else FAIL,
`ticks`: a stalled page, or one with no tick line, cannot pass on lines it never printed) and the tick streams are compared up to and
with that tick; a wall-clock script's are cut as tools/port/page-log-check.sh cuts them: below the last tick both pages reached, an
earlier match's lines (the tick falls back at a new match) kept whole. The frozen page prints its combat log and hash lines only after a debug command
(debug.lisp DEBUG-DISPATCH sets *COMBAT-LOG*), the Rust page (`?log`) from its start: the Rust page's tick lines before its first
debug command line are dropped (all of them for a script that sends none). The Rust page runs with `?stills&log&lisp` (run.mjs's title
frames, the logs, the user's rulings off) under the startup heap gate 128 MB (DEVLOG §929), as page-log-check's rows.
Prints `PASS name`, `FAIL name (stream: first differing line ...)`, `STALL name (...)` or `SKIP name (no key: ...)` per script, then a
summary. Exit 0 = no FAIL (a STALL is counted apart and quoted, never a pass in disguise: M6-R12).
STALL (ruling M6-R12, docs/bevy/M6_NOTES.md §4): a run that run.mjs's stall guard ends (exit 3, `stall: N rAF frames, M frames done`:
the page's updates stopped while its rAF loop moved the clock, M5's phone early end) is run once more, alone, after the pool; a clean
PASS alone makes it STALL, anything else FAIL. The first run's log is kept (<script>.log), the rerun's beside it (<script>.rerun.log).
Every run is bounded (timeout); logs stay in build/script-sweep/run.* (printed).

The flags (M6-R6): since M6 a run reads only tools/port/script-flags.json, {"<script>.json": {secs, fixed_dt (null: the wall clock),
size, mobile, dpr (null: run.mjs's default)}}, written once from a scan of the docs' and the Lisp generators' comments (so a docs
rewrite changes no run; the scan and gen.py pages, which shared this file's SCRIPTS / RUN / STREAMS / CUT for the frozen side, are on
lisp-archive since M6's switch); a script without a row is a FAIL, `no flags row`. A new script gets its row by hand.
"""
import concurrent.futures as cf, glob, json, os, re, subprocess, sys, tempfile, time

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..'))
# The key as every gate finds it (M6-R7): ORACLE, else this checkout's build/oracle; ORACLE=none skips the key's half of --selftest-flags.
ORACLE = os.environ.get('ORACLE') or os.path.join(ROOT, 'build', 'oracle')
PAGES = os.path.join(ROOT, ORACLE, 'pages')
NO_KEY = f'script-sweep: no answer key at {PAGES}/INDEX.json: get it as docs/bevy/M6_NOTES.md §1 says and point ORACLE at it'
TICK = re.compile(r'^\[ *\d+\] |^duel trace t ')
HASH = re.compile(r'^duel hash t=')
MSG = re.compile(r'^duel |^debug cmd ')
DEBUG = re.compile(r'^debug cmd ')
FIRST_CMD = re.compile(r'^debug (cmd )?\d+$')   # (a page's first debug command: `debug cmd N`; `debug N` from a pre-M5-fix Rust page)
WALL = re.compile(r'^duel mcfull ')   # (LOG-MSG lines that carry wall-clock milliseconds: MC-FULL's cost line; never compared)
STALL_RC = 3   # (run.mjs's stall guard's exit code, M6-R12)
STOPPED, STOP = re.compile(r'^engine fatal: game-frame: ', re.M), -100   # (run's code for a Rust page a Lisp error halted: its fatal line)
FLAGS = os.path.join(ROOT, 'tools/port/script-flags.json')


def scripts():
    """Every browser script of the game page: tests/scripts/duel-*.json but the art and VFX viewers' (duel-view*, M5-R6). (Until M6's
    switch a script whose documented run named another dist was left out too; none was.)"""
    out = []
    for p in sorted(glob.glob(os.path.join(ROOT, 'tests/scripts/duel-*.json'))):
        n = os.path.basename(p)[:-5]
        if n.startswith('duel-view'):
            continue
        out.append(n)
    return out


def row_args(r):
    """A table row -> its run.mjs flags."""
    s = lambda v: str(v) if isinstance(v, int) else repr(v)
    return (['--secs', s(r['secs'])] + (['--fixed-dt', s(r['fixed_dt'])] if r['fixed_dt'] is not None else []) + ['--size', r['size']]
            + (['--mobile'] if r['mobile'] else []) + (['--dpr', s(r['dpr'])] if r['dpr'] is not None else []))


_TABLE = None
def table():
    """tools/port/script-flags.json, {script name: row} (the .json dropped)."""
    global _TABLE
    if _TABLE is None:
        _TABLE = {k[:-len('.json')]: v for k, v in json.load(open(FLAGS)).items()}
    return _TABLE


def selftest_flags():
    """The table against the game scripts (SCRIPTS) and against the key's recorded run.mjs args (INDEX.json): prints each difference,
    exit 1 on any (python3 tools/port/script-sweep.py --selftest-flags). (Before M6's switch it also checked each row against a fresh
    scan of the docs' and the Lisp generators' run lines, the scan the table was written from; that scan left with the Lisp: it lives
    on lisp-archive.)"""
    tab, names, diff = table(), scripts(), []
    diff += [f'- {n}: a table row, no script' for n in sorted(set(tab) - set(names))]
    diff += [f'+ {n}: a script, no table row' for n in names if n not in tab]
    if ORACLE == 'none':
        print('script-sweep selftest-flags: ORACLE=none, the key\'s run.mjs args not checked', file=sys.stderr)
        idx = {}
    elif not os.path.exists(os.path.join(PAGES, 'INDEX.json')):
        sys.exit(NO_KEY)
    else:
        idx = {e['name']: e for e in json.load(open(os.path.join(PAGES, 'INDEX.json')))['scripts']}
    diff += [f'! {n}: run.mjs args, table {row_args(tab[n])} key {e["run_mjs_args"]}' for n, e in idx.items() if n in tab and row_args(tab[n]) != e['run_mjs_args']]
    print(''.join(d + '\n' for d in diff), end='')
    print(f'script-sweep selftest-flags: {len(tab)} rows, {len(names)} scripts, {len(idx)} key entries; {len(diff)} differences')
    sys.exit(1 if diff else 0)


def run(dist, name, log, rust=False):
    """SCRIPT NAME (its shots stripped) on DIST, its console into LOG -> run.mjs's exit code (124: our timeout)."""
    fl = table()[name]   # (M6-R6: the table only; main FAILs a script without a row before this)
    steps = [s for s in json.load(open(os.path.join(ROOT, 'tests/scripts', name + '.json'))) if 'shot' not in s]
    sc = log + '.script.json'
    json.dump(steps, open(sc, 'w'))
    secs = float(fl['secs'])
    wall = int(max(1800, secs * 60)) if fl['fixed_dt'] is not None else int(secs + 900)   # (SwiftShader at --fixed-dt: 5-40x slower than real time)
    env = {k: v for k, v in os.environ.items() if k != 'RUN_QUERY'}
    if rust:
        env['RUN_QUERY'] = '?stills&log&lisp'
    cmd = (['node', os.path.join(ROOT, 'tools/run.mjs'), dist, '--timeout', str(wall), '--script', sc] + row_args(fl)
           + (['--max-heap', '128'] if rust else []))
    with open(log, 'w') as f:
        p, t0 = subprocess.Popen(cmd, cwd=ROOT, stdout=f, stderr=subprocess.STDOUT, env=env), time.time()
        while True:
            try:
                return p.wait(timeout=5)
            except subprocess.TimeoutExpired:
                pass
            if rust and STOPPED.search(open(log, errors='replace').read()):   # (a halted Rust page draws nothing more: end its run, STOP)
                p.terminate()
                try:
                    p.wait(60)
                except subprocess.TimeoutExpired:
                    p.kill()
                    p.wait()
                return STOP
            if time.time() - t0 > wall + 120:
                p.kill()
                p.wait()
                return 124


def is_msg(l):
    return bool(MSG.match(l)) and not (HASH.match(l) or TICK.match(l) or WALL.match(l))


def tick(l):
    m = re.match(r'^(?:duel hash t=|duel trace t |\[ *)(\d+)', l)
    return int(m[1])


def streams(text, rust=False):
    """A console's four streams: (combat, hash, msg, debug), each a list of lines in console order. RUST: its tick lines before its first
    `debug cmd` line dropped (the frozen page's combat log starts at a debug command)."""
    lines = text.splitlines()
    if rust:
        first = next((i for i, l in enumerate(lines) if FIRST_CMD.match(l)), len(lines))
        lines = [l for i, l in enumerate(lines) if i >= first or not (TICK.match(l) or HASH.match(l))]
    return ([l for l in lines if TICK.match(l)], [l for l in lines if HASH.match(l)],
            [l for l in lines if is_msg(l) and not DEBUG.match(l)], [l for l in lines if DEBUG.match(l)])


def _ticks(text, rust=False):
    """[(line index, line)] of TEXT's combat and hash lines in console order (RUST: from its first `debug cmd` line)."""
    lines = text.splitlines()
    first = next((i for i, l in enumerate(lines) if FIRST_CMD.match(l)), len(lines)) if rust else 0
    return [(i, l) for i, l in enumerate(lines) if i >= first and (TICK.match(l) or HASH.match(l))]


def last_tick(text, rust=False):
    t = _ticks(text, rust)
    return tick(t[-1][1]) if t else 0


def _segs(t):
    """The indices in T (_TICKS) where a match begins (the tick falls back), the first at 0."""
    return [0] + [k for k in range(1, len(t)) if tick(t[k][1]) < tick(t[k - 1][1])]


def progress(text, rust=False):
    """How far TEXT's tick lines reach: (matches, the last match's last tick); (0, -1) without a tick line."""
    t = _ticks(text, rust)
    return (len(_segs(t)), tick(t[-1][1])) if t else (0, -1)


def _kept(text, c, rust=False, upto=False):
    """The line indices of TEXT's tick lines below tick C (UPTO: at C too), an earlier match's whole (page-log-check's rule: the last
    match begins after the last line whose tick is lower than the line before's); C None: all."""
    t = _ticks(text, rust)
    seg = _segs(t)[-1] if t else 0
    return {i for k, (i, l) in enumerate(t) if c is None or k < seg or tick(l) < c or (upto and tick(l) == c)}


def cut(text, c, rust=False, upto=False):
    """TEXT's (combat, hash) lines kept by _KEPT."""
    lines, keep = text.splitlines(), _kept(text, c, rust, upto)
    kept = [lines[i] for i in sorted(keep)]
    return [l for l in kept if TICK.match(l)], [l for l in kept if HASH.match(l)]


def compare(key, got, rust=True, fixed=False):
    """Key text (the frozen page's, already stripped) against a console -> ({stream: None or its first differing line}, the cut).
    FIXED (a script at --fixed-dt, which both pages run to the same frame): the console must reach the key's last match and last tick
    (else a `ticks` failure: a page that stalls or prints no tick line cannot pass on the lines it never printed), and the tick streams
    are compared up to and with that tick. A wall-clock script is cut below the last tick both reached, as page-log-check cuts it."""
    out = {}
    kp, gp = progress(key), progress(got, rust)
    if fixed:
        c = kp[1]
        if gp < kp:
            out['ticks'] = f'the page reaches match {gp[0]} tick {gp[1]}, the key match {kp[0]} tick {kp[1]}'
        (kc, kh), (gc, gh) = cut(key, c, upto=True), cut(got, c, rust, upto=True)
    else:
        c = min(last_tick(key), last_tick(got, rust))
        (kc, kh), (gc, gh) = cut(key, c), cut(got, c, rust)
    (km, kd), (gm, gd) = streams(key)[2:], streams(got, rust)[2:]
    for s, a, b in (('combat', kc, gc), ('hash', kh, gh), ('msg', km, gm), ('debug', kd, gd)):
        if a == b:
            out[s] = None
            continue
        i = next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))
        out[s] = (f'line {i + 1} of {len(a)} / {len(b)}: key {a[i] if i < len(a) else "(ends)"!r} vs '
                  f'{b[i] if i < len(b) else "(ends)"!r}')
    return out, c


def key_text(text, c=None):
    """The lines of a frozen console the key keeps, in console order: its tick lines cut below C (all if None), its msg lines."""
    lines, keep = text.splitlines(), _kept(text, c)
    return ''.join(l + '\n' for i, l in enumerate(lines) if i in keep or is_msg(l))


def selftest():
    """COMPARE's tick rule on made-up consoles (python3 tools/port/script-sweep.py --selftest)."""
    key = 'debug cmd 2005\n' + ''.join(f'[{t:6d}] P1 move X\nduel hash t={t} | a\n' for t in range(0, 601, 100))
    rust = 'debug 2005\n' + key                                           # (the Rust page's own line, then the LOG-MSG one)
    same, c = compare(key, rust, fixed=True)
    assert not any(same.values()) and c == 600, same
    stalled = 'debug 2005\ndebug cmd 2005\n' + ''.join(f'[{t:6d}] P1 move X\nduel hash t={t} | a\n' for t in range(0, 301, 100))
    r, _ = compare(key, stalled, fixed=True)
    assert r['ticks'] and r['combat'] and r['hash'], r                   # (stopped short: FAIL, the key's later lines missing)
    r, _ = compare(key, 'debug 2005\ndebug cmd 2005\nduel -> BATTLE\n', fixed=True)
    assert r['ticks'], r                                                   # (no tick line at all: FAIL)
    last = rust.replace('[   600] P1 move X', '[   600] P1 move Y')
    r, _ = compare(key, last, fixed=True)
    assert r['combat'], r                                                  # (the final tick's lines are compared)
    r, _ = compare(key, stalled, fixed=False)
    assert not any(r.values()), r                                          # (the wall clock: cut below the last tick both reached)
    # the stall rule (M6-R12): exit 3 in the pool, then the verdict of the rerun alone
    runs = {('a', False): (['ticks: short'], 3), ('a', True): ([], 0),          # stalled, clean alone: STALL
            ('b', False): (['ticks: short'], 3), ('b', True): (['ticks: short'], 3),  # stalled twice: FAIL
            ('c', False): ([], 3), ('c', True): (['combat: line 9'], 0),       # stalled, a diff alone: FAIL
            ('d', False): (['run.mjs exit 1'], 1),                               # exit 1: FAIL, no rerun
            ('e', False): ([], STOP), ('f', False): ([], 0)}                     # a halt's STOP (no why): as before; a clean PASS
    seen, got = [], {}
    def fake(n, rerun=False):
        seen.append((n, rerun))
        why, rc = runs[(n, rerun)]
        return n, list(why), 600, rc
    sweep(list('abcdef'), fake, 3, lambda st, n, why, c: got.__setitem__(n, st))
    assert got == {'a': 'STALL', 'b': 'FAIL', 'c': 'FAIL', 'd': 'FAIL', 'e': 'PASS', 'f': 'PASS'}, got
    assert sorted(r for r in seen if r[1]) == [('a', True), ('b', True), ('c', True)], seen   # (only the stalled runs rerun)
    assert seen.index(('a', True)) > max(seen.index((n, False)) for n in 'abcdef'), seen       # (alone: after the pool drained)
    print('script-sweep selftest: OK')


def sweep(todo, one, jobs, report):
    """ONE(name, rerun=False) -> (name, why, tick, run.mjs's code) over TODO in a pool of JOBS; REPORT(status, name, why, tick) for each,
    PASS / FAIL as the pool yields them; a run the stall guard ended (STALL_RC) is run again alone once the pool is done: STALL if that
    is a clean PASS (exit 0, no difference), else FAIL with both runs' reasons (M6-R12)."""
    stalled = []
    with cf.ThreadPoolExecutor(jobs) as ex:
        for n, why, c, rc in ex.map(one, todo):
            if rc == STALL_RC:
                stalled.append((n, why))
            else:
                report('FAIL' if why else 'PASS', n, why, c)
    for n, why in stalled:
        _, why2, c, rc = one(n, rerun=True)
        if rc == 0 and not why2:
            report('STALL', n, [f'in the pool: {"; ".join(why)}', 'alone: PASS'], c)
        else:
            report('FAIL', n, [f'stalled in the pool ({"; ".join(why)})', f'alone: {"; ".join(why2) or f"run.mjs exit {rc}"}'], c)


def main():
    a = sys.argv[1:]
    if a == ['--selftest']:
        return selftest()
    if a == ['--selftest-flags']:
        return selftest_flags()
    if not a or a[0].startswith('-'):
        sys.exit(__doc__)
    dist, only, jobs, logs = os.path.abspath(a[0]), [], 4, None
    i = 1
    while i < len(a):
        if a[i] == '--jobs':
            jobs, i = int(a[i + 1]), i + 2
        elif a[i] == '--logs':
            logs, i = os.path.abspath(a[i + 1]), i + 2
        elif a[i] == '--only':
            i += 1
            while i < len(a) and not a[i].startswith('--'):
                only.append(a[i])
                i += 1
        else:
            sys.exit(f'script-sweep: unknown argument {a[i]}')
    if not os.path.exists(os.path.join(PAGES, 'INDEX.json')):
        sys.exit(NO_KEY)
    index = json.load(open(os.path.join(PAGES, 'INDEX.json')))
    entries = {e['name']: e for e in index['scripts']}
    names = only or [e['name'] for e in index['scripts']]
    bad = [n for n in names if n not in entries]
    if bad:
        sys.exit(f'script-sweep: no such script in the key: {bad}')
    os.makedirs(os.path.join(ROOT, 'build', 'script-sweep'), exist_ok=True)
    tmp = tempfile.mkdtemp(prefix='run.', dir=os.path.join(ROOT, 'build', 'script-sweep'))
    todo = [n for n in names if entries[n].get('stable')]
    tab = table()
    todo.sort(key=lambda n: -float(tab[n]['secs']) if n in tab else 0)   # (the longest first; a script without a row fails at once)

    def one(n, rerun=False):
        if n not in tab:
            return n, [f'no flags row: add "{n}.json" to tools/port/script-flags.json (M6-R6)'], None, 0
        log = os.path.join(logs or tmp, n + ('.rerun' if rerun else '') + '.log')
        rc = 0 if logs else run(dist, n, log, rust=True)
        got = open(log, errors='replace').read()
        key = open(os.path.join(PAGES, n + '.log')).read()
        stop = re.search(r'^engine fatal: game-frame: .*$', got, re.M)
        res, c = compare(key, got, fixed=tab[n]['fixed_dt'] is not None)
        why = [f'{s}: {d}' for s, d in res.items() if d]
        if stop:
            why.insert(0, f'the page stopped: {stop[0]}')
        if rc and rc != STOP:
            why.insert(0, f'run.mjs exit {rc}')
        if rc == STALL_RC:
            why.insert(1, (re.search(r'^stall: .*$', got, re.M) or ['stall: (no line)'])[0])
        return n, why, c, rc

    count, by = {'PASS': 0, 'FAIL': 0, 'STALL': 0}, {}

    def report(st, n, why, c):
        count[st] += 1
        if st == 'FAIL':
            for w in why:
                k = w.split(':')[0] if w.split(':')[0] in ('ticks', 'combat', 'hash', 'msg', 'debug', 'no flags row') else 'stopped' if w.startswith('the page') else 'stall' if w.startswith('stalled') else 'exit'
                by[k] = by.get(k, 0) + 1
            if all(w.startswith('debug:') for w in why):
                by['debug only'] = by.get('debug only', 0) + 1
        print(f'{st} {n} (tick {c}' + ''.join('; ' + w for w in why) + ')', flush=True)

    sweep(todo, one, jobs, report)
    for n in names:
        if not entries[n].get('stable'):
            print(f'SKIP {n} (no key: {entries[n].get("reason")})', flush=True)
    skipped = len(names) - len(todo)
    fails = count['FAIL']
    print(f'script-sweep: {count["PASS"]} PASS, {fails} FAIL, {count["STALL"]} STALL, {skipped} SKIP of {len(names)}; FAILs by cause (a script may count '
          f'under several): {json.dumps(by, sort_keys=True)} ({tmp})', flush=True)
    sys.exit(1 if fails else 0)


if __name__ == '__main__':
    main()
