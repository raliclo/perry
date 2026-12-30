"""run.py BINDIR OUT.json SEED: forms.ts of both arms and Node, interleaved; time, peak memory and, on Linux, instructions."""
import json, os, random, re, subprocess, sys, tempfile
bindir, out, seed = sys.argv[1], sys.argv[2], int(sys.argv[3])
mac = sys.platform == 'darwin'; rnd = random.Random(seed)
CONSUME = 'local localuse captured module modslice modsubstr varn any param field tokens starts char code charat indexof trim regex field-uni tokens-uni char-uni trim-uni queue'.split()
CONTROL = 'keep once short flatreads slices scan scanfield scanidx scanuni tok1k tok600 three five shortfive regexlong regex1k eqscan forof uniTwo notValid keepmany keephalf scan100 scanidx100 toklong tok4k toklines'.split()
ARMS = {'node': ['node', 'doe/forms.ts'], **{f'{a}-{f}': [f'{bindir}/{a}-{f}'] for a in ('base', 'new') for f in ('on', 'off')}}
def run(arm, form, n):
    p = subprocess.run(['/usr/bin/time', '-l' if mac else '-v', *ARMS[arm], form, str(n)], capture_output=True, text=True, timeout=300)
    if p.returncode: sys.exit(f'{arm} {form}: {p.returncode}\n{p.stderr[-800:]}')
    r = json.loads(p.stdout); e = p.stderr
    peak = int(re.search(r'(\d+)\s+peak memory footprint', e)[1]) / 2**20 if mac else int(re.search(r'Maximum resident set size \(kbytes\): (\d+)', e)[1]) / 1024
    i = re.search(r'(\d+)\s+instructions retired', e)
    return r['c'], r['ms'], peak, int(i[1]) if i else 0
def count(arm, form, n):
    with tempfile.TemporaryDirectory() as d:
        p = subprocess.run(['valgrind', '--tool=callgrind', f'--callgrind-out-file={d}/o', *ARMS[arm], form, str(n)], capture_output=True, text=True, timeout=900)
    m = re.search(r'Collected : (\d+)', p.stderr)
    return int(m[1]) if m else 0
res, bad = {}, 0
for form in CONSUME + CONTROL:
    for n in ((25000, 100000, 200000) if form in CONSUME else (100000,)):
        rows = {a: [] for a in ARMS}
        for _ in range(7):
            arms = list(ARMS); rnd.shuffle(arms)
            for a in arms: rows[a].append(run(a, form, n))
        want = {r[0] for r in rows['node']}
        for a, r in rows.items():
            if {x[0] for x in r} != want: print(f'::error::{a} {form} {n}: {r[0][0]} but Node {want}'); bad = 1
        res[f'{form} {n}'] = {a: {'ms': [x[1] for x in r], 'mb': [x[2] for x in r], 'ins': min(x[3] for x in r)} for a, r in rows.items()}
        if not mac and seed in (1, 5) and (form in CONTROL or n == 25000):
            for a in ARMS:
                if a != 'node': res[f'{form} {n}'][a]['ins'] = count(a, form, n)
        json.dump(res, open(out, 'w')); print(form, n, {a: min(x['ms']) for a, x in res[f'{form} {n}'].items()}, flush=True)
sys.exit(bad)
