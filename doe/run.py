#!/usr/bin/env python3
"""run.py KIT OUT ROUNDS SEED: the 2^4 experiment of doe/re10-1229 on one machine (= one block).
Compile-time factors: charhold, spechold (4 binaries per program); run-time factors: cursor, rxsite.
Order: compile (time, size) -> every treatment against Node -> instruction counts -> CPU time and peak memory in random order."""
import itertools, json, os, random, re, resource, shutil, statistics, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
kit, out, rounds, seed = sys.argv[1], os.path.abspath(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4])
here = os.path.dirname(os.path.abspath(__file__)); kit = os.path.abspath(kit); os.makedirs(out + '/bin', exist_ok=True)
MAC = sys.platform == 'darwin'
#        program    N for time, (N1, N2) for counts
PROG = {'u8issue': (600000, (4000, 24000)), 'u8ascii': (1000000, (4000, 24000)), 'u8owned': (1500000, (4000, 24000)),
        'u8short': (16000000, (40000, 240000)), 'rxworker': (1500000, (3000, 18000)), 'rxmain': (1500000, (3000, 18000)), 'mapstore': (300, (20, 60))}
CT = {'charhold': 'PERRY_DOE_CHARHOLD', 'spechold': 'PERRY_DOE_SPECHOLD'}; RT = ['cursor', 'rxsite']; F = [*CT, *RT]
subsets = lambda l: [c for n in range(len(l) + 1) for c in itertools.combinations(l, n)]
TREAT = [c + r for c in subsets(list(CT)) for r in subsets(RT)]
base = {k: v for k, v in os.environ.items() if not k.startswith('PERRY_')}
name = lambda t: '+'.join(t) or 'off'
binary = lambda p, t: f"{out}/bin/{p}.{name([f for f in t if f in CT])}"
renv = lambda t: {**base, 'PERRY_DOE': ','.join(f for f in t if f in RT)}
R = {'factors': F, 'rounds': rounds, 'seed': seed, 'compile': [], 'counts': {}, 'time': {}, 'rss': {}, 'size': {}}
def spent(cmd, env):
    t0 = time.time(); p = subprocess.Popen(cmd, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    o = p.stdout.read(); e = p.stderr.read(); _, st, ru = os.wait4(p.pid, 0); p.returncode = st
    if st: sys.exit(f'{cmd} status {st}\n{o[-500:]}\n{e[-2000:]}')
    return o.decode(), ru.ru_utime + ru.ru_stime, ru.ru_maxrss * (1 if MAC else 1024), time.time() - t0
random.seed(seed)
jobs = [(p, c) for p in PROG for c in subsets(list(CT))] * 3; random.shuffle(jobs)
for p, c in jobs:
    env = {**base, 'PERRY_NO_CACHE': '1', 'PERRY_NO_AUTO_OPTIMIZE': '1', **{CT[f]: '1' for f in c}}
    _, cpu, rss, wall = spent([kit + '/perry', 'compile', f'{here}/{p}.ts', '-o', binary(p, c)], env)
    R['compile'].append([p, name(c), cpu, rss]); R['size'][f'{p}|{name(c)}'] = os.path.getsize(binary(p, c))
for p, (n, few) in PROG.items():
    src = f'{out}/{p}.mts'; shutil.copy(f'{here}/{p}.ts', src)
    for k in (n, *few):
        want = spent(['node', src, str(k)], base)[0]
        for t in TREAT:
            got = spent([binary(p, t), str(k)], renv(t))[0]
            if got != want: sys.exit(f'WRONG ANSWER {p} {name(t)} n={k}\n got {got!r}\nwant {want!r}')
print('every treatment answers as Node', flush=True)
def count(p, t, k):
    if MAC:
        r = subprocess.run(['/usr/bin/time', '-l', binary(p, t), str(k)], env=renv(t), capture_output=True, text=True)
        m = re.search(r'(\d+)\s+instructions retired', r.stderr); return int(m[1]) if m else 0
    f = f'{out}/cg.{p}.{name(t)}.{k}'
    r = subprocess.run(['valgrind', '--tool=callgrind', '--callgrind-out-file=' + f, binary(p, t), str(k)], env=renv(t), capture_output=True, text=True)
    m = re.search(r'Collected : (\d+)', r.stderr); os.path.exists(f) and os.remove(f)
    if r.returncode or not m: print('no count', p, name(t), k, r.returncode, r.stderr[-600:], flush=True); return 0
    return int(m[1])
def marginal(a):
    p, t, again = a; lo, hi = (PROG[p][1] if not MAC else (PROG[p][0] // 10, PROG[p][0] // 2))
    x, y = count(p, t, lo), count(p, t, hi); return p, name(t) + again, (y - x) / (hi - lo) if x and y else None
with ThreadPoolExecutor(1 if MAC else os.cpu_count()) as ex:
    for p, t, v in ex.map(marginal, [(p, t, '') for p in PROG for t in TREAT] + [(p, (), '#2') for p in PROG]):
        R['counts'].setdefault(p, {})[t] = v
print('counts', json.dumps(R['counts']), flush=True)
json.dump(R, open(out + '/result.json', 'w'))
for r in range(rounds):
    order = [(p, t) for p in PROG for t in TREAT]; random.shuffle(order)
    for p, t in order:
        _, cpu, rss, _ = spent([binary(p, t), str(PROG[p][0])], renv(t))
        R['time'].setdefault(p, {}).setdefault(name(t), []).append(cpu); R['rss'].setdefault(p, {}).setdefault(name(t), []).append(rss)
    for p in PROG:
        R['time'][p].setdefault('node', []).append(spent(['node', f'{out}/{p}.mts', str(PROG[p][0])], base)[1])
    json.dump(R, open(out + '/result.json', 'w')); print('round', r, flush=True)
shutil.rmtree(out + '/bin')
