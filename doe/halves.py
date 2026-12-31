"""halves.py OUT.json ARM...: instructions of one step for each arm (kits/ARM), and answers against Node."""
import json, os, re, subprocess, sys
out, arms = sys.argv[1], sys.argv[2:]; res, bad = {}, 0
L = [('bench', ['proto_data3', 'N']), ('split', ['inh_late', 'N']), ('split', ['inh_cls', 'N'])]
L += [('short', [v, 'N', str(l)]) for v in 'cls methods fn lit lit3 created error int16 int16view bool weakref iter promise'.split() for l in (1, 3)]
strip = lambda s: re.sub(r'ms[:=][\d.]+', '', s)
for a in arms:
    for src in ('bench', 'split', 'short'):
        env = {**os.environ, 'PERRY_RUNTIME_DIR': f'{os.getcwd()}/kits/{a}', 'PERRY_NO_CACHE': '1', 'PERRY_NO_AUTO_OPTIMIZE': '1'}
        c = subprocess.run([f'kits/{a}/perry', 'compile', '--facts', 'off', f'doe/{src}.ts', '-o', f'{src}.{a}'], capture_output=True, text=True, env=env)
        if c.returncode: sys.exit(f'{a} {src}: {c.stderr[-800:]}')
for src, args in L:
    row = {}; want = strip(subprocess.run(['node', f'doe/{src}.ts', *[x.replace('N', '20000') for x in args]], capture_output=True, text=True).stdout)
    for a in arms:
        ins = []
        for n in ('20000', '120000'):
            p = subprocess.run(['valgrind', '--tool=callgrind', '--callgrind-out-file=/dev/null', f'./{src}.{a}', *[n if x == 'N' else x for x in args]], capture_output=True, text=True)
            if n == '20000' and strip(p.stdout) != want: print(f'::error::{a} {src} {args}: {p.stdout!r} but Node {want!r}'); bad = 1
            m = re.search(r'Collected : (\d+)', p.stderr); ins.append(int(m[1]) if m else 0)
        row[a] = round((ins[1] - ins[0]) / 1e5, 1)
    res[' '.join([src, *args])] = row; print(src, *args, row, flush=True); json.dump(res, open(out, 'w'))
sys.exit(bad)
