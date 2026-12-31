"""run.py BINDIR OUT.json SEED: every program of each arm and Node, interleaved; time and instructions."""
import json, os, random, re, shutil, subprocess, sys, tempfile, time
bindir, out, seed = sys.argv[1], sys.argv[2], int(sys.argv[3])
mac = sys.platform == 'darwin'; rnd = random.Random(seed)
# program, arguments of a timed run, arguments of a counted run (x64: valgrind)
BENCH = 'own3 absent3 literal_absent3 proto_data3 str_ctor_name str_length lru_get_opts lru_plain'.split()
SPLIT = 'empty own_cls own_lit own_wide abs_cls abs_sub abs_fn abs_lit abs_cre abs_nul abs_late abs_wide inh_cls inh_sub inh_fn inh_cre inh_late arith_own'.split()
SITES = 'own_two abs_two inh_two own_four inh_four own_many abs_many inh_many stored changed garbage'.split()
# The counted runs come in two sizes; their difference has no start-up in it.
LOADS = [('bench', f'{v} 3000000', (f'{v} 20000', f'{v} 120000')) for v in BENCH] + [('split', f'{v} 5000000', (f'{v} 20000', f'{v} 120000')) for v in SPLIT] + [('sites', f'{v} 3000000', (f'{v} 20000', f'{v} 120000')) for v in SITES]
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
for prog, args, small in LOADS:
    rows = {a: [] for a in ARMS}
    for _ in range(10):
        arms = list(ARMS); rnd.shuffle(arms)
        for a in arms: rows[a].append(run(a, prog, args))
    want = {r[0] for r in rows['node']}; key = f'{prog} {args}'.strip()
    for a, r in rows.items():
        if {x[0] for x in r} != want: print(f'::error::{a} {key}: {r[0][0]!r} but Node {want}'); bad = 1
    res[key] = {a: {'ms': [x[1] for x in r], 'ins': min(x[2] for x in r)} for a, r in rows.items()}
    if not mac and seed == 1:
        for a in KITS: res[key][a]['per'] = (count(a, prog, small[1]) - count(a, prog, small[0])) / 1e5 / (1.2 if prog == 'bench' else 1)
    json.dump(res, open(out, 'w')); print(key, {a: (round(min(x['ms']), 1), round(x.get('per', x['ins']), 1)) for a, x in res[key].items()}, flush=True)
sys.exit(bad)
