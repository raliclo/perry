"""gc.py KIT OUT.json: cases under the page heap's checkers, a collection at every birth of a small cell, freed cells poisoned.
Fails when a run crashes, prints something else than Node, or does not report its collections."""
import json, os, re, subprocess, sys
kit, out = os.path.abspath(sys.argv[1]), sys.argv[2]
CASES = [('tests/parity/language/regexp/exec-result-in-one-pass.ts', [], 'everyalloc'), ('tests/parity/language/number/parse-int-short-decimal.ts', [], 'everyalloc'), ('doe/generated.js', ['3'], 'everyslow')]
clean = {k: v for k, v in os.environ.items() if not k.startswith(('PERRY_GC', 'PHEAP'))}
def run(cmd, env, t):
    try: p = subprocess.run(cmd, env=env, capture_output=True, text=True, errors='replace', timeout=t); return p.returncode, p.stdout, p.stderr
    except subprocess.TimeoutExpired: return 'timeout', '', ''
os.makedirs('gcbin', exist_ok=True); res = {}; bad = 0
for path, args, stress in CASES:
    for facts in ('on', 'off'):
        name = f'{os.path.basename(path)}.{facts}'; exe = os.path.abspath(f'gcbin/{name}'); r = res[name] = {'bad': [], 'runs': []}
        c = run([f'{kit}/perry', 'compile', *(['--facts', 'off'] if facts == 'off' else []), path, '-o', exe], {**clean, 'PERRY_RUNTIME_DIR': kit, 'PERRY_NO_AUTO_OPTIMIZE': '1', 'PERRY_NO_CACHE': '1'}, 900)
        if c[0] != 0: r['bad'].append(f'compile {c[0]} {(c[1] + c[2])[-600:]}')
        else:
            node = run(['node', path, *args], clean, 300)
            if node[0] != 0: r['bad'].append('node failed: ' + node[2][-200:])
            for knobs in ({}, {'PHEAP_STRESS': stress, 'PHEAP_POISON': '1'}, *([] if args else [{'PHEAP_STRESS': 'everyslow', 'PHEAP_VERIFY': '1'}])):
                g = run([exe, *args], {**clean, **knobs, **({'PHEAP_EXIT_REPORT': '1'} if knobs else {})}, 2400)
                m = re.search(r'\[pheap-exit\].*', g[2]); n = int((re.search(r' youngs=(\d+)', m[0]) or [0, 0])[1]) if m else 0
                r['runs'].append([' '.join(f'{k[6:].lower()}={v}' for k, v in knobs.items()), g[0], n])
                if g[0] != 0 or g[1] != node[1] or node[0] != 0: r['bad'].append(f'{knobs}: exit {g[0]}, as node {g[1] == node[1]} {g[2][-300:]}')
                elif knobs and n < 10: r['bad'].append(f'{knobs}: no proof, {n} collections')
        bad += bool(r['bad']); json.dump(res, open(out, 'w')); print('BAD' if r['bad'] else 'ok ', name, r['runs'], *r['bad'], flush=True)
sys.exit(bool(bad))
