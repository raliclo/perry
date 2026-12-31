"""run.py SRC BIN HERMES OUT.json SEED: every engine, program and size L/S in a new random order each round; then start-up, instruction counts, GC steps."""
import glob, json, os, random, re, subprocess, sys, tempfile, time
src, bindir, hermes, out, seed = sys.argv[1:5] + [int(sys.argv[5])]; rnd = random.Random(seed); here = os.path.dirname(os.path.abspath(__file__)); T0 = time.time()
ENG = 'perry perry2 nofacts node nodejitless bun hermes hermesjit hermesforce shermes'.split()
def cmd(e, prog, tag):
    n = f'{prog}.{tag}'; ts = prog.startswith('typed_'); f = f'{src}/{n}.{"ts" if ts else "js"}'
    if e == 'node': return ['node', f]
    if e == 'nodejitless': return None if ts else ['node', '--jitless', f]
    if e == 'bun': return ['bun', f]
    if e in ('hermes', 'hermesjit', 'hermesforce'): x = f'{bindir}/hermes.{n}.hbc'; c = [f'{hermes}/bin/hermes', *({'hermesjit': ['-Xjit'], 'hermesforce': ['-Xjit=force']}.get(e, [])), x]
    else: x = f'{bindir}/{"perry" if e == "perry2" else e}.{n}'; c = [x]
    return c if os.path.exists(x) else None
tmp = tempfile.mkdtemp()
def run(c, limit=120):
    try: p = subprocess.run([f'{here}/launch', f'{tmp}/t', *c], capture_output=True, text=True, timeout=limit)
    except subprocess.TimeoutExpired: return None, 'timeout', ''
    w, u, s, m, st = map(int, open(f'{tmp}/t').read().split()); return (w, u, s, m, st), p.stdout, p.stderr
progs = sorted({os.path.basename(f).split('.')[0] for f in glob.glob(f'{src}/*.L.*')} - {'empty', 'hello', 'gc_pause'})
res = dict(seed=seed, engines=ENG, versions=dict(node=subprocess.getoutput('node --version'), bun=subprocess.getoutput('bun --version'), hermes=subprocess.getoutput(f'{hermes}/bin/hermes --version')), runs={}, start={}, counts={}, perf={}, pause={}, bad=[])
save = lambda: json.dump(res, open(out, 'w'))
want, dead = {}, set()
for p in progs:
    for t in 'LSab':
        m, o, _ = run(cmd('node', p, t)); want[p, t] = o.strip()
def good(e, p, t, m, o, err):
    if m and m[4] == 0 and o.strip() == want[p, t]: return True
    dead.add((e, p)); res['bad'].append([e, p, t, m, o[-200:], err[-400:]]); print('BAD', e, p, t, m, o[-100:], err[-300:], flush=True); return False
rounds = 0
while rounds < 10 and (rounds < 5 or time.time() - T0 < 5400):
    todo = [(e, p, t) for e in ENG for p in progs for t in 'LS']; rnd.shuffle(todo)
    for e, p, t in todo:
        c = cmd(e, p, t)
        if c and (e, p) not in dead:
            m, o, err = run(c)
            if good(e, p, t, m, o, err): res['runs'].setdefault(f'{e} {p} {t}', []).append(m[:4])
    rounds += 1; print('round', rounds, round(time.time() - T0), 's', flush=True); save()
for _ in range(40):
    todo = [(e, p) for e in ENG for p in ('empty', 'hello')]; rnd.shuffle(todo)
    for e, p in todo:
        c = cmd(e, p, 'L')
        if c:
            m, o, err = run(c)
            if m and m[4] == 0: res['start'].setdefault(f'{e} {p}', []).append(m[:4])
save()
for _ in range(7):
    todo = list(ENG); rnd.shuffle(todo)
    for e in todo:
        c = cmd(e, 'gc_pause', 'L')
        if c:
            m, o, err = run(c)
            if m and m[4] == 0: res['pause'].setdefault(e, []).append([*m[:4], *map(int, re.findall(r':(\d+)', o))])
res['hermes_gc'] = run([f'{hermes}/bin/hermes', '-gc-print-stats', f'{bindir}/hermes.gc_pause.L.hbc'])[1:]
save()
def perf(c):
    p = subprocess.run(['perf', 'stat', '-x', ',', '-e', 'instructions:u', *c], capture_output=True, text=True); m = re.search(r'^(\d+),+instructions', p.stderr, re.M); return int(m[1]) if m else 0
def grind(c):
    p = subprocess.run(['valgrind', '--tool=callgrind', '--smc-check=all-non-file', '--callgrind-out-file=/dev/null', *c], capture_output=True, text=True, timeout=1800); m = re.search(r'Collected : (\d+)', p.stderr); return int(m[1]) if m and not p.returncode else 0
try: res['pmu'] = perf(['true']) > 0
except FileNotFoundError: res['pmu'] = False
print('PMU', res['pmu'], flush=True)
if res['pmu']:
    for p in progs + ['empty', 'hello']:
        for e in ENG:
            for t in 'LS':
                c = cmd(e, p, t) if p in progs or t == 'L' else None
                if c and (e, p) not in dead: res['perf'][f'{e} {p} {t}'] = min(perf(c) for _ in range(3))
        save()
if seed == 1:
    for p in ['empty', 'hello', *progs]:
        for e in ('perry', 'nofacts', 'hermes', 'hermesjit', 'hermesforce', 'shermes'):
            for t in ('ab' if p in progs else 'L'):
                c = cmd(e, p, t)
                if c and (e, p) not in dead:
                    try: res['counts'][f'{e} {p} {t}'] = grind(c)
                    except subprocess.TimeoutExpired: res['counts'][f'{e} {p} {t}'] = 0
        print(p, {k.split()[0] + k[-2:]: v for k, v in res['counts'].items() if k.split()[1] == p}, flush=True); save()
save(); print(len(res['bad']), 'bad')
