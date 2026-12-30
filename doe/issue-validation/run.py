#!/usr/bin/env python3
"""Compile and measure the programs of the issues.

run.py compile ARM=PERRY_BINARY [ARM=...] --bin DIR [--only 14978,10513]   facts are off in the arm "nofacts"
run.py measure --bin DIR --out result.json [--rounds 10] [--seed 1] [--only ...]
run.py count --bin DIR --out counts.json [--tool callgrind|time|perf]       instructions, two sizes

Every round runs every case with Node and every arm in a new random order, one process each. A run counts only when its
output (without the times) equals Node's. Kept per run: the program's own time, wall, user time, peak memory."""
import argparse, hashlib, json, os, platform, random, re, resource, shutil, subprocess, sys, tempfile, time
from cases import CASES
HERE = os.path.dirname(os.path.abspath(__file__)); PROG = os.path.join(HERE, 'programs')

def jobs(only, sized=True):
    for issue, f, variants, n, read, src, arms in CASES:
        if only and str(issue) not in only: continue
        for v in variants.split() or ['']:
            yield dict(id=f"{issue}/{f}{':' + v if v else ''}", issue=issue, file=f, variant=v, n=n, read=read, source=src, arms=arms.split(','))

def binary(bindir, arm, j): return os.path.join(bindir, arm, f"{j['issue']}-{j['file'].rsplit('.', 1)[0]}")

def command(bindir, arm, j, n):
    env = dict(os.environ); a = []
    if '=' in j['variant']: k, v = j['variant'].split('='); env[k] = v
    elif j['variant']: a.append(j['variant'])
    if n: a.append(str(n))
    return (['node', os.path.join(PROG, str(j['issue']), j['file'])] if arm == 'node' else [binary(bindir, arm, j)]) + a, env

def parse(read, out):
    """-> (what must equal Node's, {name: time})"""
    if read == 'proc': return hashlib.sha256(out.encode()).hexdigest()[:16], {}
    if read == 'ms':
        m = re.search(r'(.*?)checksum=(\S+) ms=([\d.]+)', out); return m.group(1) + m.group(2), {'loop': float(m.group(3))}
    if read == 'bench':
        d = json.loads(re.search(r'BENCH (\{.*\})', out).group(1)); return d['check'], dict(d['phases'], all=round(sum(d['phases'].values()), 1))
    if read == 'json': d = json.loads(out); return str(d['checksum']), {'loop': d['ms_per_run']}
    t = {re.sub(r' +', ' ', m.group(1)).strip(' :'): float(m.group(2)) for m in re.finditer(r'^(.*?)\s([\d.]+) (?:ms|ns)', out, re.M)}
    return re.sub(r'\s+[\d.]+ (ms|ns)', '', out), t

def once(cmd, env):
    with tempfile.TemporaryFile('w+') as o, tempfile.TemporaryFile('w+') as e:
        t = time.perf_counter(); p = subprocess.Popen(cmd, stdout=o, stderr=e, env=env, stdin=subprocess.DEVNULL)
        _, st, ru = os.wait4(p.pid, 0); wall = time.perf_counter() - t; p.returncode = os.waitstatus_to_exitcode(st)
        o.seek(0); e.seek(0)
        return p.returncode, o.read(), e.read(), dict(wall=round(wall * 1e3, 2), user=round(ru.ru_utime * 1e3, 2), rss=ru.ru_maxrss // (1024 if platform.system() == 'Darwin' else 1))

def compile_(a):
    bad = 0
    for arm, perry in (x.split('=') for x in a.arms):
        os.makedirs(os.path.join(a.bin, arm), exist_ok=True); done = set()
        for j in jobs(a.only):
            if arm not in j['arms'] or (b := binary(a.bin, arm, j)) in done: continue
            done.add(b); env = dict(os.environ, PERRY_NO_AUTO_OPTIMIZE='1', PERRY_NO_CACHE='1', PERRY_RUNTIME_DIR=os.path.dirname(perry))
            if os.environ.get('CLANG_' + arm): env['PERRY_LLVM_CLANG'] = os.environ['CLANG_' + arm]
            cmd = [perry, 'compile', os.path.join(PROG, str(j['issue']), j['file']), '-o', b] + (['--facts', 'off'] if arm == 'nofacts' else [])
            r = subprocess.run(cmd, env=env, capture_output=True, text=True)
            if r.returncode or not os.path.exists(b): bad += 1; print('COMPILE FAILED', arm, j['id'], (r.stdout + r.stderr)[-800:], flush=True)
        print(arm, len(done), 'programs', flush=True)
    return bad

def measure(a):
    J = list(jobs(a.only)); rng = random.Random(a.seed); res = {j['id']: dict(j, runs={}) for j in J}; want = {}; bad = 0
    for r in range(a.rounds):
        todo = [(j, arm) for j in J for arm in ['node'] + [x for x in j['arms'] if os.path.exists(binary(a.bin, x, j))]]; rng.shuffle(todo)
        for j, arm in todo:
            rc, out, err, d = once(*command(a.bin, arm, j, j['n']))
            try: check, d['times'] = parse(j['read'], out)
            except Exception: check = None
            if rc or check is None: d['error'] = f'exit {rc}: ' + (out + err)[-300:]
            d['check'] = check; res[j['id']]['runs'].setdefault(arm, []).append(d)
        print('round', r + 1, 'load', os.getloadavg()[0], flush=True)
    for x in res.values():
        node = {d['check'] for d in x['runs']['node']}
        for arm, ds in x['runs'].items():
            wrong = [d for d in ds if d.get('error') or {d['check']} != node]
            if wrong: bad += 1; print('WRONG OUTPUT', x['id'], arm, len(wrong), 'of', len(ds), wrong[0].get('error', wrong[0]['check']), node)
        # twice the work must take about twice the time, or the loop was removed
        if x['n'] and x['read'] in ('ms', 'bench'):
            x['growth'] = {}
            for arm in x['runs']:
                t = [min(parse(x['read'], once(*command(a.bin, arm, x, x['n'] * k // 2))[1])[1].get(p, 0) for _ in range(2)) for k in (1, 2, 4) for p in ('all' if x['read'] == 'bench' else 'loop',)] if not any(d.get('error') for d in x['runs'][arm]) else None
                x['growth'][arm] = t
    json.dump(dict(cases=list(res.values()), rounds=a.rounds, seed=a.seed, node=subprocess.check_output(['node', '--version'], text=True).strip()), open(a.out, 'w'))
    return bad

def instructions(tool, cmd, env):
    if tool == 'time':
        e = subprocess.run(['/usr/bin/time', '-l'] + cmd, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True).stderr
        return int(re.search(r'(\d+)\s+instructions retired', e).group(1))
    if tool == 'perf':
        e = subprocess.run(['perf', 'stat', '-x', ',', '-e', 'instructions:u'] + cmd, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True).stderr
        return int(re.search(r'^(\d+),+instructions', e, re.M).group(1))
    e = subprocess.run(['valgrind', '--tool=callgrind', '--callgrind-out-file=/dev/null'] + cmd, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True).stderr
    return int(re.search(r'Collected : (\d+)', e).group(1))

def count(a):
    """Instructions per step = the difference of two sizes, divided by the steps: start-up and compiling cancel. Programs with an N/5 warm-up do 1.2 N steps."""
    out = {}; bad = 0
    for j in jobs(a.only):
        if not j['n'] or j['read'] == 'bench': continue
        n = max(j['n'] // a.shrink, 200); warm = 1.0 if j['read'] == 'proc' else 1.2; out[j['id']] = {}
        for arm in ([] if a.tool == 'callgrind' else ['node']) + j['arms']:
            if arm != 'node' and not os.path.exists(binary(a.bin, arm, j)): continue
            try: lo, hi = (min(instructions(a.tool, *command(a.bin, arm, j, m)) for _ in range(1 if a.tool == 'callgrind' else 3)) for m in (n, 2 * n))
            except Exception as e: bad += 1; print('NO COUNT', j['id'], arm, repr(e)[:200]); continue
            out[j['id']][arm] = round((hi - lo) / (n * warm), 1)
        print(j['id'], out[j['id']], flush=True)
    json.dump(dict(tool=a.tool, counts=out), open(a.out, 'w')); return bad

ap = argparse.ArgumentParser(); ap.add_argument('what', choices=['compile', 'measure', 'count']); ap.add_argument('arms', nargs='*')
ap.add_argument('--bin', required=True); ap.add_argument('--out'); ap.add_argument('--rounds', type=int, default=10); ap.add_argument('--seed', type=int, default=1)
ap.add_argument('--only', type=lambda s: s.split(',')); ap.add_argument('--tool', default='callgrind'); ap.add_argument('--shrink', type=int, default=20)
a = ap.parse_args(); a.bin = os.path.abspath(a.bin)
bad = {'compile': compile_, 'measure': measure, 'count': count}[a.what](a)
if bad: print(f'::warning::{a.what}: {bad} problems')
