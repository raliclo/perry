"""run.py BINDIR OUT.json SEED: every program of each arm and Node, interleaved; time and instructions."""
import json, os, random, re, subprocess, sys, tempfile
bindir, out, seed = sys.argv[1], sys.argv[2], int(sys.argv[3])
rnd = random.Random(seed)
CONTROLS = ['props', 'userMethod', 'stringSlice', 'stringMethods', 'arraySlice', 'arrayMethods', 'numberToString', 'u8Subarray']
RX = subprocess.run(['node', 'doe/rx.js', 'list'], capture_output=True, text=True, check=True).stdout.split()
# program, arguments, count of a timed run, the two counts of a counted run, operations per count
LOADS = [('wire', f'{n} {z}', 200000 // n, (3, 9) if n == 1000 else (20, 60), n) for n in (100, 1000) for z in (0, 8)]
LOADS += [('rx', c, 200, (3, 9), 1000) for c in RX]
LOADS += [('render', '', 200, (10, 30), 1)]
LOADS += [('controls', c, 300, (5, 25), 4000) for c in CONTROLS]
KITS = sorted({f.split('.')[0] for f in os.listdir(bindir)})
ARMS = ['node', *(k for k in KITS if not k.startswith('first'))]
env = dict(os.environ, NODE_ENV='production', TZ='UTC', WIRE='doe/wire')
def cmd(arm, prog, args): return (['node', 'doe/' + (prog + '.cjs' if prog == 'wire' else prog + '.js')] if arm == 'node' else [f'{bindir}/{arm}.{prog}']) + args.split()
def run(arm, prog, args):
    p = subprocess.run(cmd(arm, prog, args), capture_output=True, text=True, timeout=600, env=env)
    if p.returncode: sys.exit(f'{arm} {prog} {args}: {p.returncode}\n{p.stderr[-800:]}')
    return re.sub(r'ms=[\d.]+', '', p.stdout), float(re.search(r'ms=([\d.]+)', p.stdout)[1])
def count(arm, prog, args):
    with tempfile.TemporaryDirectory() as d:
        p = subprocess.run(['valgrind', '--tool=callgrind', f'--callgrind-out-file={d}/o', *cmd(arm, prog, args)], capture_output=True, text=True, timeout=1800, env=env)
    return int(re.search(r'Collected : (\d+)', p.stderr)[1])
res, bad = {}, 0
for prog, args, timed, small, ops in LOADS:
    rows = {a: [] for a in ARMS}
    for _ in range(10):
        arms = list(ARMS); rnd.shuffle(arms)
        for a in arms: rows[a].append(run(a, prog, f'{args} {timed}'))
    want = {r[0] for r in rows['node']}; key = f'{prog} {args}'.strip()
    for a, r in rows.items():
        if {x[0] for x in r} != want: print(f'::error::{a} {key}: {r[0][0]!r} but Node {want}'); bad = 1
    # Nanoseconds and instructions of one operation: a row, a page, a call.
    res[key] = {a: {'ns': [x[1] * 1e6 / timed / ops for x in r], 'ins': 0} for a, r in rows.items()}
    if seed == 1:
        for a in KITS:
            if not a.startswith('base2'):
                lo, hi = (count(a, prog, f'{args} {n}') for n in small)
                res[key].setdefault(a, {'ns': [], 'ins': 0})['ins'] = round((hi - lo) / (small[1] - small[0]) / ops, 2)
    json.dump(res, open(out, 'w')); print(key, {a: (round(min(x['ns'] or [0]), 1), x['ins']) for a, x in res[key].items()}, flush=True)
sys.exit(bad)
