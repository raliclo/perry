"""run.py BINDIR OUT.json SEED: forms.ts of every arm and Node, interleaved; time and instructions per code unit."""
import json, os, random, re, subprocess, sys, tempfile
bindir, out, seed = sys.argv[1], sys.argv[2], int(sys.argv[3])
rnd = random.Random(seed)
ARMS = {'node': ['node', 'doe/forms.ts'], **{f'u{a}': [f'{bindir}/u{a}'] for a in (0, 1)}}
SLOW = ('back', 'ends', 'gap', 'halves', 'rand', 'cpback', 'cp')
CASES = [(f, k, n) for f in SLOW for k in ('ascii', 'page', 'cjk') for n in (100, 500, 2000)]
CASES += [(f, k, 20000) for f in ('escape', 'bytes', 'limbs') for k in ('ascii', 'page', 'mixed', 'cjk')]
def go(cmd):
    p = subprocess.run(cmd, capture_output=True, text=True, timeout=900)
    if p.returncode: sys.exit(f'{cmd}: {p.returncode}\n{p.stderr[-800:]}')
    return json.loads(p.stdout), p.stderr
def count(arm, args):
    with tempfile.TemporaryDirectory() as d:
        return int(re.search(r'Collected : (\d+)', go(['valgrind', '--tool=callgrind', f'--callgrind-out-file={d}/o', *ARMS[arm], *args])[1])[1])
res, bad = {}, 0
for form, kind, n in CASES:
    rounds = (200_000 if form in SLOW else 20_000_000) // n + 20; rows = {a: [] for a in ARMS}
    for _ in range(5):
        arms = list(ARMS); rnd.shuffle(arms)
        for a in arms: rows[a].append(go([*ARMS[a], form, kind, str(n), str(rounds)])[0])
    want = rows['node'][0]['c']
    for a, r in rows.items():
        if {x['c'] for x in r} != {want}: print(f'::error::{a} {form} {kind} {n}: {r[0]["c"]} but Node {want}'); bad = 1
    few, many = max(rounds // 20, 1), max(rounds // 10, 2)
    res[f'{form} {kind} {n}'] = v = {a: {'ns': min(x['ms'] for x in r) * 1e6 / rounds / n} for a, r in rows.items()}
    for a in ARMS:
        if a != 'node': v[a]['ins'] = (count(a, [form, kind, str(n), str(many)]) - count(a, [form, kind, str(n), str(few)])) / (many - few) / n
    json.dump(res, open(out, 'w')); print(form, kind, n, {a: (round(x['ns'], 2), round(x.get('ins', 0), 2)) for a, x in v.items()}, flush=True)
sys.exit(bad)
