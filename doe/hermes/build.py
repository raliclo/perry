"""build.py perry KITDIR | hermes BUILDDIR, SRC BIN OUT.json: compiles every program; CPU and wall seconds, size with and without symbols. L files five times."""
import glob, json, os, resource, shutil, subprocess, sys, time
what, kit, src, bindir, out = sys.argv[1:6]; os.makedirs(bindir, exist_ok=True); res, bad = {}, 0
R = resource.RUSAGE_CHILDREN
def one(arm, name, cmd, x, times):
    global bad
    r = res[f'{arm} {name}'] = dict(cpu=[], wall=[])
    for _ in range(times):
        u, t = resource.getrusage(R), time.perf_counter()
        p = subprocess.run(cmd, capture_output=True, text=True, env={**os.environ, 'PERRY_RUNTIME_DIR': kit})
        v = resource.getrusage(R); r['wall'].append(time.perf_counter() - t); r['cpu'].append(v.ru_utime + v.ru_stime - u.ru_utime - u.ru_stime)
        if p.returncode or not os.path.exists(x): r['error'] = (p.stdout + p.stderr)[-1500:]; print('COMPILE FAILED', arm, name, r['error'], flush=True); bad += 1; return
    r['size'] = os.path.getsize(x)
    if not x.endswith('.hbc'): subprocess.run(['strip', '-o', x + '.s', x], check=True); r['stripped'] = os.path.getsize(x + '.s'); os.remove(x + '.s')
    r['peak_kb'] = resource.getrusage(R).ru_maxrss
for f in sorted(glob.glob(f'{src}/*.*s')):
    name = os.path.basename(f).rsplit('.', 1)[0]; ts = f.endswith('.ts'); times = 5 if name.endswith('.L') else 1
    if what == 'perry':
        for arm, extra in (('perry', []), ('nofacts', ['--facts', 'off'])): x = f'{bindir}/{arm}.{name}'; one(arm, name, [f'{kit}/perry', 'compile', *extra, f, '-o', x], x, times)
    else:
        if not ts: x = f'{bindir}/hermes.{name}.hbc'; one('hermes', name, [f'{kit}/bin/hermesc', '-O', '-emit-binary', '-out', x, f], x, times)
        x = f'{bindir}/shermes.{name}'; one('shermes', name, [f'{kit}/bin/shermes', '-O', '-static-link', *(['-typed', '-parse-ts'] if ts else []), '-o', x, f], x, times)
json.dump(res, open(out, 'w')); print(len(res), 'compiled,', bad, 'failed')
