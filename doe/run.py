"""run.py BINDIR OUT.json SEED: every program of each arm and Node, interleaved; time, peak memory and instructions."""
import gzip, json, os, random, re, subprocess, sys, tempfile, time
bindir, out, seed = sys.argv[1], sys.argv[2], int(sys.argv[3])
rnd = random.Random(seed)
PROGRAMS = ['object-pipeline', 'object-two', 'object-async', 'object-read', 'byte-pipeline', 'byte-read', 'byte-async', 'byte-write', 'text-pipeline', 'class-pipeline', 'gzip', 'file-copy']
SHORT, LONG, SMALL = 20, 320, (2, 12)
KITS = sorted({f.split('.')[0] for f in os.listdir(bindir)}); ARMS = ['node', *KITS]
def cmd(arm, prog, n): return (['node', f'doe/{prog}.ts'] if arm == 'node' else [f'{bindir}/{arm}.{prog}']) + [str(n)]
def run(arm, prog, n):
    t = time.perf_counter(); p = subprocess.run(['/usr/bin/time', '-v', *cmd(arm, prog, n)], capture_output=True, text=True, timeout=600); wall = (time.perf_counter() - t) * 1000
    if p.returncode: sys.exit(f'{arm} {prog}: {p.returncode}\n{p.stderr[-800:]}')
    return p.stdout, wall, int(re.search(r'Maximum resident set size \(kbytes\): (\d+)', p.stderr)[1])
def count(arm, prog, n):
    keep = f'{os.path.dirname(out)}/{arm}.{prog}.{n}.cg'
    p = subprocess.run(['valgrind', '--tool=callgrind', f'--callgrind-out-file={keep}', *cmd(arm, prog, n)], capture_output=True, text=True, timeout=1800)
    if p.returncode: sys.exit(f'callgrind {arm} {prog} {n}: {p.returncode}\n{p.stderr[-800:]}')
    with open(keep, 'rb') as f, gzip.open(keep + '.gz', 'wb') as g: g.write(f.read())
    os.remove(keep); return int(re.search(r'Collected : (\d+)', p.stderr)[1])
res, bad = {}, 0
for prog in PROGRAMS:
    rows, short = {a: [] for a in ARMS}, {a: [] for a in ARMS}
    for _ in range(10):
        arms = list(ARMS); rnd.shuffle(arms)
        for a in arms: rows[a].append(run(a, prog, LONG)); short[a].append(run(a, prog, SHORT)[1])
    want = {r[0] for r in rows['node']}
    for a, r in rows.items():
        if {x[0] for x in r} != want: print(f'::error::{a} {prog}: {r[0][0]!r} but Node {want}'); bad = 1
    res[prog] = {a: {'ms': [x[1] for x in r], 'short': short[a], 'kb': [x[2] for x in r]} for a, r in rows.items()}
    if seed == 1:
        for a in KITS:
            lo, hi = (count(a, prog, n) for n in SMALL)
            res[prog][a]['ins'] = round((hi - lo) / (1000 * (SMALL[1] - SMALL[0])), 1)
    json.dump(res, open(out, 'w')); print(prog, {a: (round(min(x['ms']), 1), min(x['kb']), x.get('ins')) for a, x in res[prog].items()}, flush=True)
sys.exit(bad)
