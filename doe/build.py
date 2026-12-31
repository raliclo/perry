"""build.py KIT BIN OUT.json: each program under each switch and facts mode; five interleaved compiles; seconds, size, folded reads."""
import glob, json, os, random, re, resource, subprocess, sys, time
kit, bindir, out = sys.argv[1:4]; os.makedirs(bindir, exist_ok=True); rnd = random.Random(1); res = {}
ARMS = {'base-on': ('', 1), 'base2-on': ('', 1), 'absent-on': ('absent', 1), 'inherited-on': ('inherited', 1), 'both-on': ('absent,inherited', 1), 'base-off': ('', 0), 'both-off': ('absent,inherited', 0)}
srcs = ['doe/bench.ts', *sorted(glob.glob('doe/one/*.ts')), *sorted(glob.glob('doe/pkg/*.ts'))]
for src in srcs:
    prog = os.path.basename(src)[:-3]; pkg = '/pkg/' in src; rows = {a: {'s': [], 'cpu': []} for a in ARMS}
    for r in range(5 if pkg or prog == 'bench' else 1):
        arms = list(ARMS); rnd.shuffle(arms)
        for a in arms:
            mode, facts = ARMS[a]; x = f'{bindir}/{a}.{prog}'
            env = {**os.environ, 'PERRY_RUNTIME_DIR': kit, 'DOE_KNOWN_READS': mode + (',log' if mode else '')}
            u = resource.getrusage(resource.RUSAGE_CHILDREN); t = time.perf_counter()
            c = subprocess.run([f'{kit}/perry', 'compile', *([] if facts else ['--facts', 'off']), src, '-o', x], capture_output=True, text=True, env=env)
            t = time.perf_counter() - t; v = resource.getrusage(resource.RUSAGE_CHILDREN)
            if c.returncode: rows[a]['error'] = c.stderr[-600:]; print(a, prog, c.stderr[-600:]); continue
            rows[a]['s'].append(t); rows[a]['cpu'].append(v.ru_utime + v.ru_stime - u.ru_utime - u.ru_stime)
            rows[a]['size'] = os.path.getsize(x); rows[a]['known'] = sorted(set(re.findall(r'KNOWN_READ (.*)', c.stderr + c.stdout)))
    res[prog] = rows; print(prog, {a: (round(min(r['cpu']), 2), r['size'], len(r['known'])) if r['s'] else 'failed' for a, r in rows.items()}, flush=True)
    if not pkg and any(not r['s'] for r in rows.values()): sys.exit(1)
json.dump(res, open(out, 'w'))
