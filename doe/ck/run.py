"""run.py SRC OUT.json SEED ROUNDS ARM=KIT...: builds every program with every kit, facts on and off; answers against Node, instructions per step (callgrind), time interleaved in random order."""
import glob, json, os, random, re, statistics as st, subprocess, sys, tempfile
src, out, seed, rounds = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]); kits = dict(a.split('=') for a in sys.argv[5:])
here = os.path.dirname(os.path.abspath(__file__)); rnd = random.Random(seed); tmp = tempfile.mkdtemp(); os.makedirs('bin', exist_ok=True)
progs = sorted(os.path.basename(f)[:-3] for f in glob.glob(f'{src}/*.js')); LOW, HIGH, LONG = 5000, 25000, 1000000
res = dict(seed=seed, bad=[], counts={}, runs={}, size={}); arms = []
for k, kit in kits.items():
    for facts in ('on', 'off'):
        arm = f'{k}.{facts}'; arms.append(arm)
        for p in progs:
            kitdir = os.path.abspath(kit); c = [f'{kitdir}/perry', 'compile', *(['--facts', 'off'] if facts == 'off' else []), '--no-cache', f'{src}/{p}.js', '-o', f'bin/{arm}-{p}']
            r = subprocess.run(c, capture_output=True, text=True, env={**os.environ, 'PERRY_RUNTIME_DIR': kitdir})
            if r.returncode: res['bad'].append([arm, p, 'compile', (r.stdout + r.stderr)[-500:]])
            else: res['size'][f'{arm} {p}'] = os.path.getsize(f'bin/{arm}-{p}')
def answer(c): return subprocess.run(c, capture_output=True, text=True).stdout
for p in progs:
    want = {n: answer(['node', f'{src}/{p}.js', str(n)]) for n in (LOW, HIGH, LONG)}
    for a in arms:
        if not os.path.exists(f'bin/{a}-{p}'): continue
        for n in want:
            got = answer([f'bin/{a}-{p}', str(n)])
            if got != want[n]: res['bad'].append([a, p, n, got[-200:], want[n][-200:]])
def grind(c):
    p = subprocess.run(['valgrind', '--tool=callgrind', '--smc-check=all-non-file', '--callgrind-out-file=/dev/null', *c], capture_output=True, text=True, timeout=1800)
    m = re.search(r'Collected : (\d+)', p.stderr); assert m and not p.returncode, (c, p.stderr[-800:]); return int(m[1])
if seed == 1:
    for p in progs:
        for a in arms:
            if os.path.exists(f'bin/{a}-{p}'): res['counts'][f'{a} {p}'] = (grind([f'bin/{a}-{p}', str(HIGH)]) - grind([f'bin/{a}-{p}', str(LOW)])) / (HIGH - LOW)
        print(p, {a: round(res['counts'].get(f'{a} {p}', -1)) for a in arms}, flush=True); json.dump(res, open(out, 'w'))
if rounds:
    for r in range(rounds):
        todo = [(a, p) for a in arms for p in progs if os.path.exists(f'bin/{a}-{p}')]; rnd.shuffle(todo)
        for a, p in todo:
            subprocess.run([f'{here}/launch', f'{tmp}/t', f'bin/{a}-{p}', str(LONG)], capture_output=True)
            w, u, s, m, code = map(int, open(f'{tmp}/t').read().split()); assert code == 0, (a, p, code)
            res['runs'].setdefault(f'{a} {p}', []).append([w, u + s, m])
    for p in progs: print('ms', p, {a: round(st.median(x[0] for x in res['runs'][f'{a} {p}']) / 1000, 1) for a in arms if f'{a} {p}' in res['runs']}, flush=True)
json.dump(res, open(out, 'w')); print('BAD', res['bad']); sys.exit(bool(res['bad']))
