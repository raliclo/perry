"""run.py BINDIR OUT.json SEED: every program of each arm and Node, interleaved; time and instructions."""
import json, os, random, re, shutil, subprocess, sys, tempfile, time
bindir, out, seed = sys.argv[1], sys.argv[2], int(sys.argv[3])
mac = sys.platform == 'darwin'; rnd = random.Random(seed)
# program, arguments of a timed run, arguments of a counted run (x64: valgrind)
BENCH = 'own3 absent3 literal_absent3 proto_data3 str_ctor_name str_length lru_get_opts lru_plain'.split()
ONE = 'cls_own cls_plain_abs cls_abs cls_inh cls_inh_sum fn_abs fn_inh'.split()
PKG = {'dayjs': (60000, 500, 2500), 'lru': (3000000, 20000, 120000), 'zod': (60000, 500, 2500)}
# The counted runs come in two sizes; their difference has no start-up in it.
LOADS = [('bench', f'{v} 3000000', (f'{v} 20000', f'{v} 120000'), 1e5) for v in BENCH] + [(v, '20000000', ('20000', '120000'), 1e5) for v in ONE]
LOADS += [('split', f'{v} 5000000', (f'{v} 20000', f'{v} 120000'), 1e5) for v in ('abs_late', 'inh_cls', 'inh_late')]
LOADS += [(p, str(n), (str(a), str(b)), b - a) for p, (n, a, b) in PKG.items() if os.path.exists(f'{bindir}/base-on.{p}')]
SRC = {'bench': 'doe/bench.ts', 'split': 'doe/split.ts', **{v: f'doe/one/{v}.ts' for v in ONE}, **{v: f'doe/pkg/{v}.ts' for v in PKG}}
KITS = sorted({f.split('.')[0] for f in os.listdir(bindir)})
ARMS = ['node', *KITS]
def cmd(arm, prog, args): return (['node', SRC[prog]] if arm == 'node' else [f'{bindir}/{arm}.{prog}']) + args.split()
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
for prog, args, small, steps in LOADS:
    rows = {a: [] for a in ARMS}
    for _ in range(10):
        arms = list(ARMS); rnd.shuffle(arms)
        for a in arms: rows[a].append(run(a, prog, args))
    want = {r[0] for r in rows['node']}; key = f'{prog} {args}'.strip()
    for a, r in rows.items():
        if {x[0] for x in r} != want: print(f'::error::{a} {key}: {r[0][0]!r} but Node {want}'); bad = 1
    res[key] = {a: {'ms': [x[1] for x in r], 'ins': min(x[2] for x in r)} for a, r in rows.items()}
    if not mac and seed == 1:
        for a in KITS: res[key][a]['per'] = (count(a, prog, small[1]) - count(a, prog, small[0])) / steps / 1.2
    json.dump(res, open(out, 'w')); print(key, {a: (round(min(x['ms']), 1), round(x.get('per', x['ins']), 1)) for a, x in res[key].items()}, flush=True)
sys.exit(bad)
