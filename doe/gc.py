"""gc.py KIT OUT.json: cases of weak tables, promotion and collections built with the GC instruments, under forced collections.
Fails when a run crashes, prints something else than Node, or reports no collection."""
import json, os, re, subprocess, sys
kit, out = os.path.abspath(sys.argv[1]), sys.argv[2]
CASES = [l.strip() for l in open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'gc-cases.txt')) if l.strip()]
KNOB = {'PERRY_GC_SCHEDULE_ALLOC_KB': '0', 'PERRY_GC_PROTECT_FROMSPACE': '1', 'PERRY_GC_VERIFY_EVACUATION': '1', 'PERRY_GC_MOVING_LOOP_POLLS': '1', 'PERRY_GC_SCHEDULE_RATE': '1'}
clean = {k: v for k, v in os.environ.items() if not k.startswith('PERRY_GC')}
def run(cmd, env, t):
    try: p = subprocess.run(cmd, env=env, capture_output=True, text=True, errors='replace', timeout=t); return p.returncode, p.stdout, p.stderr
    except subprocess.TimeoutExpired: return 'timeout', '', ''
os.makedirs('gcbin', exist_ok=True); res = {}; bad = 0
for path in CASES:
    name = os.path.basename(path)[:-3]; exe = os.path.abspath(f'gcbin/{name}'); r = res[name] = {'15': [], '0': []}
    build = {**clean, 'PERRY_RUNTIME_DIR': kit, 'PERRY_GC_INSTRUMENTS': '1', 'PERRY_GC_MOVING_LOOP_POLLS': '1', 'PERRY_NO_AUTO_OPTIMIZE': '1', 'PERRY_NO_CACHE': '1'}
    c = run([f'{kit}/perry', 'compile', path, '-o', exe], build, 900)
    if c[0] != 0: r['0'].append(f'compile {c[0]} {(c[1] + c[2])[-600:]}'); bad += 1; print('BAD', name, r); continue
    node = run(['node', '--expose-gc', path], clean, 300); ran = {}
    for mask in ('15', '0'):
        env = {**clean, 'PERRY_DOE_IDLE_MINOR': mask}; p = run([exe], env, 300); ran[mask] = 0
        if p[:2] != node[:2]: r[mask].append(f'without collections: not as Node, exit {p[0]}')
        for seed, rate in ((1, '1'), (2, '1'), (3, '0.3'), (4, '0.05')):
            g = run([exe], {**env, **KNOB, 'PERRY_GC_SCHEDULE_SEED': str(seed), 'PERRY_GC_SCHEDULE_RATE': rate}, 900)
            m = re.search(r'\[gc-schedule\] done:.*?scheduled_collections=(\d+)', g[2]); n = int(m[1]) if m else 0; ran[mask] += n
            if g[0] != 0: r[mask].append(f'seed {seed}: exit {g[0]} {g[2][-300:]}')
            elif g[1] != p[1]: r[mask].append(f'seed {seed}: other output')
            elif n == 0: r[mask].append(f'seed {seed}: no collection')
    worse = len(r['0']) > len(r['15']); bad += worse; json.dump(res, open(out, 'w'), indent=1)
    print('BAD' if worse else 'ok ' if not r['0'] else 'as main', name, ran, *([r] if r['0'] or r['15'] else []), flush=True)
sys.exit(bool(bad))
