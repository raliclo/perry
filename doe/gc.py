"""gc.py KIT OUT.json: the element-store cases built with the GC instruments, under forced collections.
Fails when a run crashes, prints something else than Node, or reports no collection, or when a loop copy of the change is not entered."""
import json, os, re, subprocess, sys
kit, out = os.path.abspath(sys.argv[1]), sys.argv[2]
CASES = ['doe/gcstore.ts', *(f'doe/rev-{x}.ts' for x in 'bcdef'), 'tests/parity/language/array/packed-loop-untyped-store.ts', 'tests/parity/language/array/number-array-parameter.ts']
KNOB = {'PERRY_GC_SCHEDULE_ALLOC_KB': '0', 'PERRY_GC_PROTECT_FROMSPACE': '1', 'PERRY_GC_VERIFY_EVACUATION': '1', 'PERRY_GC_MOVING_LOOP_POLLS': '1', 'PERRY_GC_SCHEDULE_RATE': '1'}
clean = {k: v for k, v in os.environ.items() if not k.startswith('PERRY_GC')}
def run(cmd, env, t):
    try: p = subprocess.run(cmd, env=env, capture_output=True, text=True, errors='replace', timeout=t); return p.returncode, p.stdout, p.stderr
    except subprocess.TimeoutExpired: return 'timeout', '', ''
os.makedirs('gcbin', exist_ok=True); res = {}; bad = 0
for path in CASES:
    for facts in ('on', 'off'):
        name = f'{os.path.basename(path)[:-3]}.{facts}'; exe = os.path.abspath(f'gcbin/{name}'); r = res[name] = {'bad': [], 'runs': []}
        build = {**clean, 'PERRY_RUNTIME_DIR': kit, 'PERRY_GC_INSTRUMENTS': '1', 'PERRY_GC_MOVING_LOOP_POLLS': '1', 'PERRY_NO_AUTO_OPTIMIZE': '1', 'PERRY_NO_CACHE': '1', 'PERRY_PACKED_LOOP_TRACE': '1'}
        c = run([f'{kit}/perry', 'compile', *(['--facts', 'off'] if facts == 'off' else []), path, '-o', exe], build, 900)
        copies = re.findall(r'copy: .*?fn=(\S+) .*?entered=(\w+)', c[1] + c[2]); r['copies'] = copies
        r['entered'] = sum(e == 'true' for _, e in copies); r['dropped'] = len(copies) - r['entered']
        # The case must test the change: on the branch each of its store loops has a copy that is entered.
        if os.environ['ARM'] == 'both' and 'packed-loop-untyped-store' in path:
            for f in ('fill', 'shift', 'put', 'ahead'):
                if not any(f'__{f}$' in n and e == 'true' for n, e in copies): r['bad'].append(f'no entered copy of {f}: {copies}')
        if c[0] != 0: r['bad'].append(f'compile {c[0]} {(c[1] + c[2])[-600:]}')
        else:
            node = run(['node', path], clean, 300); plain = run([exe], clean, 300)
            if node[0] != 0 or plain[:2] != node[:2]: r['bad'].append(f'without collections: not as Node, exit {plain[0]}')
            for seed in (1, 2, 3):
                g = run([exe], {**clean, **KNOB, 'PERRY_GC_SCHEDULE_SEED': str(seed)}, 1200)
                m = re.search(r'\[gc-schedule\] done:.*?scheduled_collections=(\d+).*?moved_objects=(\d+)', g[2]); n, moved = map(int, m.groups()) if m else (0, 0)
                r['runs'].append([seed, g[0], n, moved])
                if g[0] != 0: r['bad'].append(f'seed {seed}: exit {g[0]} {g[2][-400:]}')
                elif g[1] != node[1]: r['bad'].append(f'seed {seed}: other output')
                elif n == 0 or moved == 0: r['bad'].append(f'seed {seed}: no proof, collections {n} moved {moved}')
        bad += bool(r['bad']); json.dump(res, open(out, 'w'))
        print('BAD' if r['bad'] else 'ok ', name, r['runs'], 'copies entered', r['entered'], 'dropped', r['dropped'], [n.split('__')[-1] + '=' + e for n, e in copies] if 'parity' in path else '', *r['bad'], flush=True)
sys.exit(bool(bad))
