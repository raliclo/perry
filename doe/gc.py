"""gc.py KIT OUT.json: every program of doe/ and of the gc folders, built with the GC instruments, under forced collections.
Fails when a run crashes, prints something else than its run without forced collections, or reports no collection."""
import concurrent.futures as cf, glob, json, os, re, subprocess, sys, time
sys.path.insert(0, 'scripts'); import parity
kit, out = os.path.abspath(sys.argv[1]), sys.argv[2]
OWN = ['added', 'gcadd', 'revw', 'revw2', 'reva']; ARMED = ('added', 'gcadd', 'revw2', 'reva')
CASES = [f'doe/{p}.ts' for p in OWN] + sorted(glob.glob('tests/parity/language/object/gc/*.ts') + glob.glob('tests/parity/language/class/gc/*.ts'))
KNOB = {'PERRY_GC_SCHEDULE_ALLOC_KB': '0', 'PERRY_GC_PROTECT_FROMSPACE': '1', 'PERRY_GC_VERIFY_EVACUATION': '1', 'PERRY_GC_MOVING_LOOP_POLLS': '1'}
clean = {k: v for k, v in os.environ.items() if not k.startswith('PERRY_GC')}
def run(cmd, env, t):
    try: p = subprocess.run(cmd, env=env, capture_output=True, text=True, errors='replace', timeout=t); return p.returncode, p.stdout, p.stderr
    except subprocess.TimeoutExpired: return 'timeout', '', ''
def case(path):
    own = path.startswith('doe/'); name = os.path.basename(path)[:-3] if own else path[len('tests/parity/language/'):-3]
    h = parity.parse_headers(open(path).read()); exe = os.path.abspath('gcbin/' + name.replace('/', '_')); r = {'bad': [], 'runs': []}
    build = {**clean, 'PERRY_RUNTIME_DIR': kit, 'PERRY_GC_INSTRUMENTS': '1', 'PERRY_GC_MOVING_LOOP_POLLS': '1', 'PERRY_KEEP_SYMBOLS': '1', 'PERRY_NO_AUTO_OPTIMIZE': '1', 'PERRY_NO_CACHE': '1'}
    c = run([f'{kit}/perry', 'compile', *h['compile_argv'], path, '-o', exe], build, 900)
    if c[0] != 0: r['bad'].append(f'compile {c[0]} {(c[1] + c[2])[-300:]}'); return name, r
    node = run(['node', *h['node_argv'], path, *h['argv']], clean, 300); plain = run([exe, *h['argv']], clean, 300)
    r['node'] = plain[1] == node[1]; r['plain'] = plain[1]
    if plain[0] != 0: r['bad'].append(f'plain exit {plain[0]} {plain[2][-200:]}'); return name, r
    for seed in (1, 2, 3):
        for rate in ('1', '0.02', '0.0005'):
            t0 = time.time(); g = run([exe, *h['argv']], {**clean, **KNOB, 'PERRY_GC_SCHEDULE_SEED': str(seed), 'PERRY_GC_SCHEDULE_RATE': rate}, 600 if own else 240)
            if g[0] != 'timeout': break
        m = re.search(r'\[gc-schedule\] done:.*?scheduled_collections=(\d+).*?moved_objects=(\d+)', g[2])
        n, moved = map(int, m.groups()) if m else (0, 0)
        r['runs'].append([seed, rate, g[0], n, moved, round(time.time() - t0, 1)])
        if g[0] != 0: r['bad'].append(f'seed {seed} rate {rate}: exit {g[0]} {g[2][-400:]}')
        elif g[1] != plain[1]: r['bad'].append(f'seed {seed} rate {rate}: other output')
        elif n == 0 or (own and moved == 0): r['bad'].append(f'seed {seed} rate {rate}: no proof, collections {n} moved {moved}')
    if own:
        for f in ('perry_hole_fill_admits', 'perry_store_or_put'):
            g = run(['gdb', '-batch', '-ex', f'break {f}', '-ex', 'ignore 1 100000000', '-ex', 'run', '-ex', 'info breakpoints', exe], clean, 900)
            m = re.search(r'already hit (\d+) time', g[1]); r[f] = int(m[1]) if m else 0
        if os.environ['ARM'] == 'fix' and name in ARMED and not r['perry_hole_fill_admits']: r['bad'].append('the new path was never asked')
    return name, r
os.makedirs('gcbin', exist_ok=True); res = {}
with cf.ThreadPoolExecutor(4) as ex:
    for name, r in ex.map(case, CASES):
        res[name] = r; json.dump(res, open(out, 'w'))
        print('BAD' if r['bad'] else 'ok ', name, 'node' if r.get('node') else 'not as node', r['runs'], {k: v for k, v in r.items() if k.startswith('perry_')}, *r['bad'], flush=True)
bad = [n for n, r in res.items() if r['bad']]; print(len(res), 'programs,', len(bad), 'bad:', *bad)
sys.exit(bool(bad) or not res)
