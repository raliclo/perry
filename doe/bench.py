"""bench.py PERRY OUT.json SEED ROUNDS: compile time, size, answers and top-level loops of every arm, interleaved."""
import glob, json, os, random, re, resource, subprocess, sys, time
perry, out, seed, rounds = os.path.abspath(sys.argv[1]), sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
SPLIT = {'PERRY_OUTLINE_ENTRY': '1', 'PERRY_OUTLINE_ENTRY_CHUNK_STMTS': '20'}
ARMS = {'a0': {}, 'a0b': {}, 'm1': {'PERRY_RUNONCE': '1'}, 'm3': {'PERRY_RUNONCE': '3'}, 'm4': {'PERRY_RUNONCE': '4'},
        'm7': {'PERRY_RUNONCE': '7'}, 'm15': {'PERRY_RUNONCE': '15'}, 's0': SPLIT, 's7': {**SPLIT, 'PERRY_RUNONCE': '7'}, 's15': {**SPLIT, 'PERRY_RUNONCE': '15'}}
ARMS |= {'a0': {}, 'a0b': {}, 'new': {}}
HOME = {a: os.path.abspath('p-new' if a == 'new' else 'p-base') for a in ARMS}
if len(sys.argv) > 5: ARMS = {a: ARMS[a] for a in sys.argv[5].split(',')}
rng = random.Random(seed)
os.makedirs('bin', exist_ok=True)
MAC = sys.platform == 'darwin'
def run(cmd, env=None, timeout=900):
    if MAC: cmd = ['/usr/bin/time', '-l'] + cmd
    b = resource.getrusage(resource.RUSAGE_CHILDREN); t = time.perf_counter()
    r = subprocess.run(cmd, env={**os.environ, **(env or {})}, capture_output=True, text=True, errors='replace', timeout=timeout)
    w = time.perf_counter() - t; e = resource.getrusage(resource.RUSAGE_CHILDREN)
    m = re.search(r'(\d+)\s+instructions retired', r.stderr) if MAC else None
    return r, {'wall': w, 'cpu': e.ru_utime + e.ru_stime - b.ru_utime - b.ru_stime, 'instr': int(m.group(1)) if m else None}
progs = {p: glob.glob(f'doe/src/{p}.*')[0] for p in ('one', 'issue', 'zod', 'three')}
progs['loops'] = 'doe/loops.ts'
sample = [f for i, f in enumerate(sorted(glob.glob('tests/parity/language/**/*.ts', recursive=True) + glob.glob('tests/parity/typescript/**/*.ts', recursive=True))) if i % 120 == 0]
res = {'compile': [], 'answers': {}, 'size': {}, 'stats': {}, 'runs': [], 'sample_files': len(sample)}
def compile_(arm, name, src, facts=False):
    exe = f'bin/{arm}-{name}'
    r, m = run([HOME[arm] + '/perry', 'compile'] + ([] if facts else ['--facts', 'off']) + ['--no-cache', src, '-o', exe], {**ARMS[arm], 'PERRY_RUNTIME_DIR': HOME[arm], 'PERRY_CODEGEN_UNIT_TIMINGS': '1'})
    if r.returncode: print('COMPILE FAILS', arm, name, (r.stdout + r.stderr)[-600:]); return None, None
    st = [re.sub(r'^.*unit \d+/\d+: ', '', l) for l in (r.stdout + r.stderr).split('\n') if ': unit ' in l and 'rs4gc' in l]
    if name not in ('zod', 'three') and st: res['stats'][f'{arm} {name}'] = st[0]
    return exe, m
want = {p: subprocess.run(['node', s] + (['1'] if p == 'loops' else []), capture_output=True, text=True).stdout for p, s in progs.items()}
bad = set()
for rnd in range(rounds):
    names = list(progs) + ['sample']
    for name in names:
        if name == 'three' and rnd >= 3: continue
        arms = list(ARMS); rng.shuffle(arms)
        for arm in arms:
            if name == 'sample':
                if rnd >= 3: continue
                tot = {'wall': 0, 'cpu': 0, 'instr': 0}
                for i, f in enumerate(sample):
                    if f in bad: continue
                    exe, m = compile_(arm, f's{i}', f)
                    if not m: bad.add(f); continue
                    for k in tot: tot[k] += m[k] or 0
                    os.unlink(exe)
                res['compile'].append({'round': rnd, 'arm': arm, 'prog': name, **tot}); continue
            exe, m = compile_(arm, name, progs[name])
            if not m: res['answers'][f'{arm} {name}'] = 'no compile'; continue
            res['compile'].append({'round': rnd, 'arm': arm, 'prog': name, **m})
            if rnd == 0:
                res['size'][f'{arm} {name}'] = os.path.getsize(exe)
                r, m = run([exe] + (['1'] if name == 'loops' else []))
                res['answers'][f'{arm} {name}'] = 'same' if r.stdout == want[name] and r.returncode == 0 else ('DIFFERS ' + r.stdout[-300:])
    json.dump(res, open(out, 'w'))
res['bad'] = sorted(bad)
lines = [l.split()[0] for l in want['loops'].split('\n') if l]
for rnd in range(15):
    arms = list(ARMS); rng.shuffle(arms)
    for arm in arms:
        exe = f'bin/{arm}-loops'
        if not os.path.exists(exe): continue
        for one in ('', ):
            r, m = run([exe, '4', one, 'time'])
            res['runs'].append({'round': rnd, 'arm': arm, 'laps': {l.split()[0]: float(l.split()[1]) for l in r.stdout.split('\n') if l}, **m})
        for p in ('issue', 'zod', 'three', 'one'):
            if os.path.exists(f'bin/{arm}-{p}'):
                r, m = run([f'bin/{arm}-{p}']); res['runs'].append({'round': rnd, 'arm': arm, 'start': p, **m})
json.dump(res, open(out, 'w'))
print({k: v for k, v in res['answers'].items() if v != 'same'}, 'bad', res['bad'])
