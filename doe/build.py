"""build.py ARM KIT BIN OUT.json: each program with facts on and off; five compiles; seconds, size."""
import glob, json, os, resource, statistics, subprocess, sys, time
arm, kit, bindir, out = sys.argv[1:5]; os.makedirs(bindir, exist_ok=True); res = {}
for src in ['doe/bench.ts', 'doe/split.ts', *sorted(glob.glob('doe/one/*.ts')), *sorted(glob.glob('doe/pkg/*.ts'))]:
    prog = os.path.basename(src)[:-3]
    for facts in ('on', 'off'):
        x = f'{bindir}/{arm}-{facts}.{prog}'; r = res[f'{prog}.{facts}'] = {'cpu': []}
        for _ in range(5 if '/pkg/' in src else 1):
            u = resource.getrusage(resource.RUSAGE_CHILDREN)
            c = subprocess.run([f'{kit}/perry', 'compile', *(['--facts', 'off'] if facts == 'off' else []), src, '-o', x], capture_output=True, text=True, env={**os.environ, 'PERRY_RUNTIME_DIR': kit})
            v = resource.getrusage(resource.RUSAGE_CHILDREN)
            if c.returncode: sys.exit(f'{prog} {facts}: {c.stderr[-900:]}')
            r['cpu'].append(v.ru_utime + v.ru_stime - u.ru_utime - u.ru_stime)
        r['size'] = os.path.getsize(x); print(arm, prog, facts, round(statistics.median(r['cpu']), 2), r['size'], flush=True)
json.dump(res, open(out, 'w'))
