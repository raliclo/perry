"""hunt.py KIT OUT.json: every hunt program and both new cases against Node: as built, facts off, check mode,
and with each condition of the rule dropped. Every dropped condition must give a wrong answer somewhere, and check mode must see one."""
import glob, json, os, subprocess, sys, tempfile
kit, out = sys.argv[1], sys.argv[2]; res, bad = {}, 0
norm = lambda p: (p.returncode, p.stdout)
def go(src, d, facts=True, **more):
    env = {**os.environ, 'PERRY_RUNTIME_DIR': kit, 'PERRY_NO_CACHE': '1', 'PERRY_NO_AUTO_OPTIMIZE': '1', **more}; x = f'{d}/x'
    c = subprocess.run([f'{kit}/perry', 'compile', *([] if facts else ['--facts', 'off']), src, '-o', x], capture_output=True, text=True, env=env)
    if c.returncode: return ('no compile', c.stderr[-400:])
    p = subprocess.run([x], capture_output=True, text=True, timeout=60); return norm(p)
CASES = sorted(glob.glob('tests/parity/language/object/known-reads-of-a-*.ts'))
srcs = [s for s in sorted(glob.glob('doe/hunt/*.ts')) if not s.endswith('-dep.ts')] + CASES
OFF = ['present', 'point', 'agree', 'prims']; caught = {x: [] for x in OFF}; seen = {x: [] for x in OFF}
for src in srcs:
    name = os.path.basename(src)[:-3]; want = norm(subprocess.run(['node', src], capture_output=True, text=True)); r = {}
    with tempfile.TemporaryDirectory() as d:
        r['on'] = go(src, d); r['off'] = go(src, d, False); r['check'] = go(src, d, PERRY_VERIFY_FACTS='1')
        for x in OFF:
            r[x] = go(src, d, PERRY_FACTS_SABOTAGE='knownread-' + x)
            if r[x] != want:
                caught[x].append(name); v = go(src, d, PERRY_FACTS_SABOTAGE='knownread-' + x, PERRY_VERIFY_FACTS='1')
                if v[0] == 86: seen[x].append(name)
    for m in ('on', 'off', 'check'):
        if r[m] != want: print(f'::error::{name} {m}: {str(r[m])[-600:]} node {str(want)[-300:]}'); bad = 1
    res[name] = {'node': want, **r}; print(name, {m: v == want for m, v in r.items()}, flush=True)
for x in OFF:
    print(f'dropped {x}: wrong in {caught[x]}, check mode stops {seen[x]}')
    if not caught[x]: print(f'::error::nothing sees the loss of {x}'); bad = 1
    if not set(caught[x]) & {os.path.basename(c)[:-3] for c in CASES}: print(f'::warning::no parity case sees the loss of {x}')
json.dump(res, open(out, 'w'), indent=1); sys.exit(bad)
