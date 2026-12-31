"""run.py BINDIR OUT.json SEED: every program of each arm and Node, interleaved; time and instructions."""
import json, os, random, re, shutil, subprocess, sys, tempfile, time
bindir, out, seed = sys.argv[1], sys.argv[2], int(sys.argv[3])
mac = sys.platform == 'darwin'; rnd = random.Random(seed)
# program, arguments of a timed run, the two counts of a counted run, operations per count
LOADS = [*[('b10515', f'{v} 1000', (5, 25), 32768) for v in ('u8', 'buffer', 'nanoid', 'u8cap', 'u8any', 'u16', 'u16any')],
         *[('b10527', f'{v} 5000', (20, 120), 69) for v in ('buffer', 'forin', 'object')],
         *[(f'c-{b}', '', None, 1) for b in 'write read typed-array-untyped nested-loops'.split()]]
KITS = sorted({f.split('.')[0] for f in os.listdir(bindir)})
ARMS = ['node', *KITS]
def cmd(arm, prog, args): return (['node', f'doe/{prog}.ts'] if arm == 'node' else [f'{bindir}/{arm}.{prog}']) + args.split()
strip = lambda s: re.sub(r'ms[:=][\d.]+', '', s)
def run(arm, prog, args):
    c = (['/usr/bin/time', '-l'] if mac else []) + cmd(arm, prog, args)
    t = time.perf_counter(); p = subprocess.run(c, capture_output=True, text=True, timeout=600); wall = (time.perf_counter() - t) * 1000
    if p.returncode: sys.exit(f'{arm} {prog} {args}: {p.returncode}\n{p.stderr[-800:]}')
    m = re.search(r'ms[:=]([\d.]+)', p.stdout); i = re.search(r'(\d+)\s+instructions retired', p.stderr)
    return strip(p.stdout), float(m[1]) if m else wall, int(i[1]) if i else 0
def count(arm, prog, args):
    with tempfile.TemporaryDirectory() as d:
        p = subprocess.run(['valgrind', '--tool=callgrind', f'--callgrind-out-file={d}/o', *cmd(arm, prog, args)], capture_output=True, text=True, timeout=1800)
    m = re.search(r'Collected : (\d+)', p.stderr); return int(m[1]) if m else 0
res, bad = {}, 0
for prog, args, small, ops in LOADS:
    rows = {a: [] for a in ARMS}
    for _ in range(10):
        arms = list(ARMS); rnd.shuffle(arms)
        for a in arms: rows[a].append(run(a, prog, args))
    want = {r[0] for r in rows['node']}; key = f'{prog} {args}'.strip()
    for a, r in rows.items():
        if {x[0] for x in r} != want: print(f'::error::{a} {key}: {r[0][0]!r} but Node {want}'); bad = 1
    res[key] = {a: {'ms': [x[1] for x in r], 'ins': min(x[2] for x in r)} for a, r in rows.items()}
    if not mac and small and seed == 1:
        # The program warms up with a fifth of its count: a step of n is 1.2 n runs.
        for a in KITS:
            if a.startswith('base2'): continue
            lo, hi = (count(a, prog, f'{args.split()[0]} {n}') for n in small)
            res[key][a]['ins'] = round((hi - lo) / (1.2 * (small[1] - small[0]) * ops), 2)
    json.dump(res, open(out, 'w')); print(key, {a: (round(min(x['ms']), 1), x['ins']) for a, x in res[key].items()}, flush=True)
sys.exit(bad)
