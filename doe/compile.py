"""compile.py KITS OUT.json: compile time, program size, start-up memory and time of each arm, on one machine, interleaved."""
import json, os, random, resource, statistics, subprocess, sys, time
kits, out = os.path.abspath(sys.argv[1]), sys.argv[2]; rnd = random.Random(7); arms = sorted(os.listdir(kits))
progs = ['doe/many.ts', 'doe/bench.ts']; res = {f'{a} {p}': {'wall': [], 'cpu': [], 'run_ms': [], 'rss_kb': []} for a in arms for p in progs}
def spent(cmd, env=None):
    b = resource.getrusage(resource.RUSAGE_CHILDREN); t = time.perf_counter()
    p = subprocess.run(cmd, env=env, capture_output=True, text=True); w = time.perf_counter() - t; e = resource.getrusage(resource.RUSAGE_CHILDREN)
    if p.returncode: sys.exit(f'{cmd}: {p.returncode}\n{p.stderr[-800:]}')
    return w, e.ru_utime + e.ru_stime - b.ru_utime - b.ru_stime, p
for _ in range(10):
    order = [(a, p) for a in arms for p in progs]; rnd.shuffle(order)
    for a, p in order:
        exe = f'/tmp/{a}.{os.path.basename(p)}.exe'; r = res[f'{a} {p}']
        w, c, _p = spent([f'{kits}/{a}/perry', 'compile', p, '-o', exe], {**os.environ, 'PERRY_RUNTIME_DIR': f'{kits}/{a}'}); r['wall'].append(w); r['cpu'].append(c)
        r['bytes'] = os.path.getsize(exe); r['sections'] = subprocess.run(['size', '-A', exe], capture_output=True, text=True).stdout.splitlines()
        args = [exe] + (['own3', '1000'] if 'bench' in p else [])
        w, c, q = spent(['/usr/bin/time', '-f', '%M', *args]); r['run_ms'].append(w * 1000); r['rss_kb'].append(int(q.stderr.split()[-1]))
for k, r in res.items():
    sec = {l.split()[0]: int(l.split()[1]) for l in r['sections'] if l.startswith('.')}; r['sections'] = sec
    print(k, 'compile wall', round(statistics.median(r['wall']), 3), 'cpu', round(statistics.median(r['cpu']), 3), 'bytes', r['bytes'], {s: sec.get(s) for s in ('.text', '.data', '.bss', '.tbss')}, 'rss', statistics.median(r['rss_kb']), 'run', round(statistics.median(r['run_ms']), 2))
json.dump(res, open(out, 'w'))
