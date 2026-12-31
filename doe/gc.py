"""gc.py KIT OUT.json: the programs built with the GC instruments, under forced collections.
Fails when a run crashes, prints something else than Node, or reports no collection."""
import json, os, re, subprocess, sys
kit, out = os.path.abspath(sys.argv[1]), sys.argv[2]
CASES = ['object-pipeline', 'object-two', 'object-async', 'object-read', 'byte-pipeline', 'byte-read', *sorted(f[:-3] for f in os.listdir('doe/gc') if f.startswith('r'))]; N = '0.05'
KNOB = {'PERRY_GC_SCHEDULE_ALLOC_KB': '0', 'PERRY_GC_PROTECT_FROMSPACE': '1', 'PERRY_GC_VERIFY_EVACUATION': '1', 'PERRY_GC_MOVING_LOOP_POLLS': '1', 'PERRY_GC_SCHEDULE_RATE': '1'}
clean = {k: v for k, v in os.environ.items() if not k.startswith('PERRY_GC')}
def run(cmd, env, t):
    try: p = subprocess.run(cmd, env=env, capture_output=True, text=True, errors='replace', timeout=t); return p.returncode, p.stdout, p.stderr
    except subprocess.TimeoutExpired: return 'timeout', '', ''
os.makedirs('gcbin', exist_ok=True); res = {}; bad = 0
for name in CASES:
    path, exe, r = f'doe/gc/{name}.ts', os.path.abspath(f'gcbin/{name}'), res.setdefault(name, {'bad': [], 'runs': []})
    build = {**clean, 'PERRY_RUNTIME_DIR': kit, 'PERRY_GC_INSTRUMENTS': '1', 'PERRY_GC_MOVING_LOOP_POLLS': '1', 'PERRY_NO_AUTO_OPTIMIZE': '1', 'PERRY_NO_CACHE': '1'}
    c = run([f'{kit}/perry', 'compile', path, '-o', exe], build, 900)
    if c[0] != 0: r['bad'].append(f'compile {c[0]} {(c[1] + c[2])[-600:]}')
    else:
        node = run(['node', path, N], clean, 300); plain = run([exe, N], clean, 300)
        if not name.startswith('r') and (node[0] != 0 or plain[:2] != node[:2]): r['bad'].append(f'without collections: not as Node, exit {plain[0]}')
        for seed in (1, 2, 3):
            g = run([exe, N], {**clean, **KNOB, 'PERRY_GC_SCHEDULE_SEED': str(seed)}, 1200)
            m = re.search(r'\[gc-schedule\] done:.*?scheduled_collections=(\d+).*?moved_objects=(\d+)', g[2]); n, moved = map(int, m.groups()) if m else (0, 0)
            p = re.search(r'loop_polls=(\d+)', g[2]); r['runs'].append([seed, g[0], n, moved, 'polls', int(p[1]) if p else None])
            if g[0] != 0: r['bad'].append(f'seed {seed}: exit {g[0]} {' / '.join(l for l in g[2].splitlines() if 'forced_collections' in l or 'cause' in l or 'panic' in l or 'fault' in l or 'EXERCISED' in l)[-600:]}')
            elif g[1] != (plain if name.startswith('r') else node)[1]: r['bad'].append(f'seed {seed}: other output')
            elif n == 0 or moved == 0: r['bad'].append(f'seed {seed}: no proof, collections {n} moved {moved}')
    bad += bool(r['bad']); json.dump(res, open(out, 'w')); print('BAD' if r['bad'] else 'ok ', name, r['runs'], *r['bad'], flush=True)
sys.exit(bool(bad))
