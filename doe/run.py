#!/usr/bin/env python3
"""run.py BINS OUT ROUNDS SEED: 2 x 2 (cursor, rxsite) on one machine (= one block); one directory of programs per treatment, built from the commits themselves.
off2 is a copy of off: the noise of the comparison.
Order: every treatment against Node -> instruction counts -> CPU time and peak memory in random order."""
import json, os, random, re, shutil, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
bins, out, rounds, seed = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4])
here = os.path.dirname(os.path.abspath(__file__)); os.makedirs(out, exist_ok=True); MAC = sys.platform == 'darwin'
T = ['off', 'cursor', 'rxsite', 'cursor+rxsite', 'off2']
# workload: program, arguments before N, N for time, (N1, N2) for counts
W = {'u8issue': ('u8issue', [], 600000, (4000, 24000)), 'u8ascii': ('u8ascii', [], 1000000, (4000, 24000)),
     'rxworker': ('rxworker', [], 1500000, (3000, 18000)), 'rxmain': ('rxmain', [], 1500000, (3000, 18000))}
for k in 'cjk80 alternating cyrillic emoji issue mostlyascii mixedzh ascii'.split(): W['t.' + k] = ('text', [k], 800000 if k != 'ascii' else 8000000, (2000, 12000))
for k in 'tiny1 tiny2 tiny3'.split(): W['t.' + k] = ('text', [k], 30000000, (40000, 240000))
R = {'rounds': rounds, 'seed': seed, 'counts': {}, 'time': {}, 'rss': {}, 'size': {}}
binary = lambda p, t: f"{bins}/{'off' if t == 'off2' else t}/{p}"
def spent(cmd):
    p = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE); o = p.stdout.read(); e = p.stderr.read(); _, st, ru = os.wait4(p.pid, 0); p.returncode = st
    if st: sys.exit(f'{cmd} status {st}\n{o[-500:]}\n{e[-2000:]}')
    return o.decode(), ru.ru_utime + ru.ru_stime, ru.ru_maxrss * (1 if MAC else 1024)
random.seed(seed)
for p in {w[0] for w in W.values()}:
    shutil.copy(f'{here}/{p}.ts', f'{out}/{p}.mts')
    for t in T: R['size'][f'{p}|{t}'] = os.path.getsize(binary(p, t))
for w, (p, a, n, few) in W.items():
    for k in (n, *few):
        want = spent(['node', f'{out}/{p}.mts', *a, str(k)])[0]
        for t in T[:4]:
            got = spent([binary(p, t), *a, str(k)])[0]
            if got != want: sys.exit(f'WRONG ANSWER {w} {t} n={k}\n got {got!r}\nwant {want!r}')
print('every treatment answers as Node', flush=True)
def count(w, t, k):
    p, a, _, _ = W[w]; cmd = [binary(p, t), *a, str(k)]
    if MAC:
        m = re.search(r'(\d+)\s+instructions retired', subprocess.run(['/usr/bin/time', '-l', *cmd], capture_output=True, text=True).stderr); return int(m[1]) if m else 0
    f = f'{out}/cg.{w}.{t}.{k}'; r = subprocess.run(['valgrind', '--tool=callgrind', '--callgrind-out-file=' + f, *cmd], capture_output=True, text=True)
    m = re.search(r'Collected : (\d+)', r.stderr); os.path.exists(f) and os.remove(f)
    if r.returncode or not m: print('no count', w, t, k, r.returncode, r.stderr[-600:], flush=True); return 0
    return int(m[1])
def marginal(a):
    w, t = a; lo, hi = W[w][3] if not MAC else (W[w][2] // 10, W[w][2] // 2)
    x, y = count(w, t, lo), count(w, t, hi); return w, t, (y - x) / (hi - lo) if x and y else None
with ThreadPoolExecutor(1 if MAC else os.cpu_count()) as ex:
    for w, t, v in ex.map(marginal, [(w, t) for w in W for t in T]): R['counts'].setdefault(w, {})[t] = v
print('counts', json.dumps(R['counts']), flush=True)
for r in range(rounds):
    order = [(w, t) for w in W for t in T + ['node']]; random.shuffle(order)
    for w, t in order:
        p, a, n, _ = W[w]; _, cpu, rss = spent([*(['node', f'{out}/{p}.mts'] if t == 'node' else [binary(p, t)]), *a, str(n)])
        R['time'].setdefault(w, {}).setdefault(t, []).append(cpu); R['rss'].setdefault(w, {}).setdefault(t, []).append(rss)
    json.dump(R, open(out + '/result.json', 'w')); print('round', r, flush=True)
