"""run.py BINDIR OUT.json SEED: forms.ts of every arm and Node, interleaved; time and instructions per character."""
import json, os, random, re, subprocess, sys, tempfile
bindir, out, seed = sys.argv[1], sys.argv[2], int(sys.argv[3])
mac = sys.platform == 'darwin'; rnd = random.Random(seed)
P = [a for a in ('base', 'step', 'held', 'new') if os.path.exists(f'{bindir}/{a}-on')]
ARMS = {'node': ['node', 'doe/forms.ts'], **{f'{a}-{f}': [f'{bindir}/{a}-{f}'] for a in P for f in ('on', 'off')}}
CASES = [(f, k, 20000) for f in ('limbs', 'key33', 'mix32', 'escape', 'bytes') for k in ('ascii', 'mixed', 'cjk')]
CASES += [(f, k, 20000) for f in 'sum count shl5 mul33 mul33or java xor shl5u mul33u xor33u fnvu fnv tmp adler limb2 wide sumw sumi mul33w tmpw limb2w limbsf bigf bigsum'.split() for k in ('ascii', 'mixed')] + [('lcg', 'ascii', 20000), ('words', 'ascii', 20000)]
CASES += [('limbs', k, n) for k in ('ascii', 'mixed') for n in (3, 6, 12, 40, 4000, 60000)] + [(f, 'ascii', n) for f in ('sum', 'mul33', 'sumw') for n in (3, 6, 12, 40)]
def go(cmd):
    p = subprocess.run(cmd, capture_output=True, text=True, timeout=900)
    if p.returncode: sys.exit(f'{cmd}: {p.returncode}\n{p.stderr[-800:]}')
    return json.loads(p.stdout), p.stderr
def count(arm, args):
    if mac: return min(int(re.search(r'(\d+)\s+instructions retired', go(['/usr/bin/time', '-l', *ARMS[arm], *args])[1])[1]) for _ in range(3))
    with tempfile.TemporaryDirectory() as d:
        return int(re.search(r'Collected : (\d+)', go(['valgrind', '--tool=callgrind', f'--callgrind-out-file={d}/o', *ARMS[arm], *args])[1])[1])
if os.environ.get('FORMS'): CASES = [c for c in CASES if c[2] == 20000 and c[0] not in ('escape', 'bytes')]
res, bad = {}, 0
for form, kind, n in CASES:
    rounds = 20_000_000 // max(n, 40) * (5 if kind == 'ascii' and form not in ('limbs', 'escape') else 1); rows = {a: [] for a in ARMS}
    for _ in range(10):
        arms = list(ARMS); rnd.shuffle(arms)
        for a in arms: rows[a].append(go([*ARMS[a], form, kind, str(n), str(rounds)])[0])
    want = rows['node'][0]['c']
    for a, r in rows.items():
        if {x['c'] for x in r} != {want}: print(f'::error::{a} {form} {kind} {n}: {r[0]["c"]} but Node {want}'); bad = 1
    few, many = (rounds // 20, rounds // 10) if not mac else (rounds // 10, rounds)
    res[f'{form} {kind} {n}'] = v = {a: {'ns': min(x['ms'] for x in r) * 1e6 / rounds / n} for a, r in rows.items()}
    for a in ARMS:
        if a != 'node' or mac: v[a]['ins'] = (count(a, [form, kind, str(n), str(many)]) - count(a, [form, kind, str(n), str(few)])) / (many - few) / n
    json.dump(res, open(out, 'w')); print(form, kind, n, {a: round(x['ns'], 2) for a, x in v.items()}, flush=True)
sys.exit(bad)
