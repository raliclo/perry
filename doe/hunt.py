"""hunt.py KIT OUT.json: every program of doe/hunt with the switch off, on and blind, against Node and against the switch off."""
import glob, json, os, re, subprocess, sys, tempfile
kit, out = sys.argv[1], sys.argv[2]; res, bad, caught = {}, 0, []
norm = lambda p: (p.returncode, p.stdout, bool(p.stderr) and p.returncode != 0)
def go(src, mode, facts, d):
    env = {**os.environ, 'PERRY_RUNTIME_DIR': kit, 'PERRY_NO_CACHE': '1', 'PERRY_NO_AUTO_OPTIMIZE': '1', 'DOE_KNOWN_READS': mode}; x = f'{d}/x'
    c = subprocess.run([f'{kit}/perry', 'compile', *([] if facts else ['--facts', 'off']), src, '-o', x], capture_output=True, text=True, env=env)
    keys = sorted(set(re.findall(r'KNOWN_READ \S+ \.(\S+)', c.stderr + c.stdout)))
    if c.returncode: return ('no compile', re.sub(r'/\S+', '', c.stderr)[-300:], True), keys
    return norm(subprocess.run([x], capture_output=True, text=True, timeout=60)), keys
for src in sorted(glob.glob('doe/hunt/*.ts')):
    if src.endswith('-dep.ts'): continue
    name = os.path.basename(src)[:-3]; first = open(src).readline(); want = norm(subprocess.run(['node', src], capture_output=True, text=True))
    must = first.split(':')[1].split(); fold = first.startswith('// fold')
    with tempfile.TemporaryDirectory() as d:
        base, _ = go(src, '', True, d); on, keys = go(src, 'absent,inherited,log', True, d); off, _ = go(src, 'absent,inherited', False, d); blind, bk = go(src, 'absent,inherited,blind', True, d)
    row = {'node': base == want, 'on_node': on == want, 'on_base': on == base, 'facts_off_node': off == want, 'folded': keys, 'blind_wrong': blind != base}
    res[name] = {**row, 'out': {'node': want, 'base': base, 'on': on, 'facts_off': off}}
    if on != base and on != want: print(f'::error::{name}: wrong answer {on} base {base} node {want}'); bad = 1
    if first.startswith('// keep') and set(keys) & set(must): print(f'::error::{name}: folds {keys}'); bad = 1
    if fold and not set(must) <= set(keys): print(f'::warning::{name}: not folded, only {keys}')
    if row['blind_wrong']: caught.append(name)
    print(name, row, flush=True)
print('blind caught by', len(caught), caught)
if not caught: print('::error::the hunt sees nothing'); bad = 1
json.dump(res, open(out, 'w'), indent=1); sys.exit(bad)
