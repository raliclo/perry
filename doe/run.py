#!/usr/bin/env python3
"""run.py KIT OUT ROUNDS SEED: 2^2 (A, B) plus the probe C on one machine (= one block); all factors are compile-time letters in PERRY_DOE.
Order: compile (time, size, digest) -> outputs against Node -> instruction counts -> time in random order."""
import hashlib, json, os, random, re, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
kit, out, rounds, seed = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4])
here = os.path.dirname(os.path.abspath(__file__)); os.makedirs(out + '/bin', exist_ok=True); MAC = sys.platform == 'darwin'
ARMS = ['off', 'A', 'B', 'AB', 'C']; PROGS = ['slots', 'edge', 'npm', 'plain']
base = {k: v for k, v in os.environ.items() if not k.startswith('PERRY_')}
b = lambda p, a: f'{out}/bin/{p}.{a}'
R = {'arms': ARMS, 'rounds': rounds, 'seed': seed, 'compile': [], 'size': {}, 'sha': {}, 'edge': {}, 'keys': {}, 'counts': {}, 'time': {}}
def spent(cmd, env):
    p = subprocess.Popen(cmd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, cwd=here); o = p.stdout.read(); _, st, ru = os.wait4(p.pid, 0); p.returncode = st
    return o.decode(errors='replace'), ru.ru_utime + ru.ru_stime, st
random.seed(seed)
jobs = [(p, a) for p in PROGS for a in ARMS] * 3; random.shuffle(jobs)
for p, a in jobs:
    env = {**base, 'PERRY_NO_CACHE': '1', 'PERRY_NO_AUTO_OPTIMIZE': '1', **({} if a == 'off' else {'PERRY_DOE': a})}
    o, cpu, st = spent([kit + '/perry', 'compile', f'{here}/{p}.ts', '-o', b(p, a)], env)
    if st: sys.exit(f'compile {p} {a}: {o[-3000:]}')
    R['compile'].append([p, a, cpu]); R['size'][f'{p}|{a}'] = os.path.getsize(b(p, a)); R['sha'][f'{p}|{a}'] = hashlib.sha256(open(b(p, a), 'rb').read()).hexdigest()
node = lambda *a: subprocess.run(['node', *a], cwd=here, capture_output=True, text=True, env=base).stdout
run = lambda *a: subprocess.run(a, cwd=here, capture_output=True, text=True, env=base).stdout
want = node('edge.ts').splitlines()
for a in ARMS:
    got = run(b('edge', a)).splitlines()
    R['edge'][a] = [[i, w, g] for i, (w, g) in enumerate(zip(want, got)) if w != g] + ([['length', len(want), len(got)]] if len(want) != len(got) else [])
    print('edge', a, 'lines that differ from Node:', len(R['edge'][a]), flush=True)
def facts_off(a):
    f = b('edge', a) + '.nofacts'; env = {**base, 'PERRY_PROGRAM_FACTS': '0', 'PERRY_NO_CACHE': '1', 'PERRY_NO_AUTO_OPTIMIZE': '1', **({} if a == 'off' else {'PERRY_DOE': a})}
    spent([kit + '/perry', 'compile', here + '/edge.ts', '-o', f], env); got = run(f).splitlines()
    return [[i, w, g] for i, (w, g) in enumerate(zip(want, got)) if w != g] + ([['length', len(want), len(got)]] if len(want) != len(got) else [])
R['edge_nofacts'] = {a: facts_off(a) for a in ARMS}; print('facts off', {a: len(v) for a, v in R['edge_nofacts'].items()}, flush=True)
LOOPS = node('slots.ts', 'list').split(); N = lambda w: 60000 if w.startswith('new_') else 1000000
for a in ARMS:
    for w in LOOPS:
        x, y = node('slots.ts', w, '1000'), run(b('slots', a), w, '1000')
        if x != y: R.setdefault('wrong', []).append([a, w, x, y]); print('WRONG', a, w, x, y)
    for p in ('npm', 'plain'):
        if node(p + '.ts', 'x', '3') != run(b(p, a), 'x', '3'): R.setdefault('wrong', []).append([a, p])
print('wrong answers', R.get('wrong'), flush=True)
def count(p, a, w, k):
    if MAC:
        r = subprocess.run(['/usr/bin/time', '-l', b(p, a), w, str(k)], env=base, capture_output=True, text=True); m = re.search(r'(\d+)\s+instructions retired', r.stderr); return int(m[1]) if m else 0
    f = f'{out}/cg.{p}.{a}.{w}.{k}'
    r = subprocess.run(['valgrind', '--tool=callgrind', '--callgrind-out-file=' + f, b(p, a), w, str(k)], env=base, capture_output=True, text=True)
    m = re.search(r'Collected : (\d+)', r.stderr); os.path.exists(f) and os.remove(f); return int(m[1]) if m else 0
def marginal(t):
    p, a, w = t; lo, hi = {'npm': (2, 8), 'plain': (2, 12)}.get(p, (1000, 6000) if w.startswith('new_') else (5000, 45000))
    if MAC and p == 'slots': lo, hi = lo * 40, hi * 40
    x, y = count(p, a, w, lo), count(p, a, w, hi); return p, a, w, (y - x) / (hi - lo) if x and y else None, x
with ThreadPoolExecutor(1 if MAC else os.cpu_count()) as ex:
    for p, a, w, v, x in ex.map(marginal, [('slots', a, w) for a in ARMS for w in LOOPS] + [(p, a, p) for p in ('npm', 'plain') for a in ARMS]):
        R['counts'].setdefault(w, {})[a] = v
        if w == 'none': R['counts'].setdefault('start', {})[a] = x
json.dump(R, open(out + '/result.json', 'w')); print('counts done', flush=True)
env = {**base, 'TIMING': '1'}
def ns(cmd):
    r = subprocess.run(cmd, cwd=here, env=env, capture_output=True, text=True); m = re.search(r'ns ([\d.e+-]+)', r.stderr); return float(m[1])
T = [('slots', w, str(N(w))) for w in LOOPS if w != 'none'] + [('npm', 'npm', '20'), ('plain', 'plain', '60')]
for r in range(rounds):
    order = [(p, w, n, a) for p, w, n in T for a in ARMS]; random.shuffle(order)
    for p, w, n, a in order: R['time'].setdefault(w, {}).setdefault(a, []).append(ns([b(p, a), w, n]))
    if r % 3 == 0:
        for p, w, n in T: R['time'][w].setdefault('node', []).append(ns(['node', p + '.ts', w, n]))
    json.dump(R, open(out + '/result.json', 'w')); print('round', r, flush=True)
