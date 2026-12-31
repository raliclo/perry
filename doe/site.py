"""site.py OUT.json: the finished demo of each arm (site-0, site-1, site-2) and Node: answers, instructions a request, requests a second."""
import http.client, json, os, random, re, signal, subprocess, sys, time, zlib
OUT = os.path.abspath(sys.argv[1]); PORT = 4800; res, bad = {}, 0
PAGES = {'/': 100, '/about': 40}
env = {**os.environ, 'NODE_ENV': 'production', 'HOSTNAME': 'localhost', 'PORT': str(PORT)}
exe = {f'u{a}': [os.path.abspath(f'site-{a}/server-perry')] for a in (0, 1, 2)}
def get(path, n):
    c, crc = http.client.HTTPConnection('localhost', PORT, timeout=600), 0
    for _ in range(n):
        c.request('GET', path, headers={'accept': 'text/html', 'accept-encoding': 'identity'}); r = c.getresponse(); body = r.read()
        if r.status != 200: sys.exit(f'{path}: status {r.status}')
        crc = zlib.crc32((r.getheader('etag') or '').encode() if path == '/' else b'', zlib.crc32(re.sub(rb'"[A-Za-z0-9_-]{21,22}"', b'"KEY"', body), crc))
    c.close(); return crc, len(body), len(body.decode().encode('utf-16-le')) // 2
def server(arm, wrap=(), patience=120, more={}):
    cmd = ['node', 'server.js'] if arm == 'node' else [*wrap, *exe[arm]]
    p = subprocess.Popen(cmd, cwd='site-0' if arm == 'node' else f'site-{arm[1]}', env={**env, **more}, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True); end = time.time() + patience
    while True:
        try: get('/', 1); return p
        except OSError:
            if p.poll() is not None or time.time() > end: p.kill(); sys.exit(f'{cmd} does not answer: {p.communicate()[1][-800:]}')
            time.sleep(0.2)
def stop(p):
    p.send_signal(signal.SIGTERM)
    try: p.communicate(timeout=600)
    except subprocess.TimeoutExpired: p.kill(); p.communicate()
def save(): json.dump(res, open(OUT, 'w'), indent=1)
def table_of(f):
    t = subprocess.run(['callgrind_annotate', '--threshold=100', '--auto=no', f], capture_output=True, text=True, check=True).stdout; rows = {}
    for n, name in re.findall(r'^\s*([\d,]+) \([^)]*\)\s+(\S.*)$', t, re.M):
        if 'PROGRAM TOTALS' not in name: rows[name] = rows.get(name, 0) + int(n.replace(',', ''))
    return rows
answers = {}
for a in ('node', *exe): p = server(a); answers[a] = [get(x, 5) for x in PAGES]; stop(p)
print(answers); res['answers'] = answers; save()
if len({json.dumps(v) for v in answers.values()}) != 1: print('::error::the site differs from Node'); bad = 1
# Requests a second: one connection at a time per core is enough to fill the one thread.
rates = {x: {a: [] for a in ('node', *exe)} for x in PAGES}; rnd = random.Random(1)
for _ in range(8):
    arms = ['node', *exe]; rnd.shuffle(arms)
    for a in arms:
        p = server(a)
        for x in PAGES:
            subprocess.run(['wrk', '-t1', '-c8', '-d3', f'http://localhost:{PORT}{x}'], capture_output=True)
            t = subprocess.run(['wrk', '-t1', '-c8', '-d6', f'http://localhost:{PORT}{x}'], capture_output=True, text=True, check=True).stdout
            if 'Non-2xx' in t or 'Socket errors' in t: print('::error::', a, x, t); bad = 1
            rates[x][a].append(float(re.search(r'Requests/sec:\s+([\d.]+)', t)[1]))
        stop(p)
for x, r in rates.items(): print(x, {a: (round(sorted(v)[len(v) // 2]), round(min(v)), round(max(v))) for a, v in r.items()}, flush=True)
res['rates'] = rates; save()
def grind(a, more):
    f = '/tmp/callgrind.x'
    if os.path.exists(f): os.remove(f)
    p = server(a, ['valgrind', '--tool=callgrind', f'--callgrind-out-file={f}'], 900, {'PERRY_GC_IDLE_RECLAIM': '0'})
    for x, n in PAGES.items(): get(x, 30 + (n if x == more else 0))
    stop(p); return table_of(f)
for a in exe:
    base = grind(a, None)
    for x, n in PAGES.items():
        rows = grind(a, x); d = {k: (rows.get(k, 0) - base.get(k, 0)) / n for k in {*rows, *base}}; total = sum(d.values())
        res[f'{a} {x}'] = {'instructions': total, 'top': dict(sorted(d.items(), key=lambda i: -i[1])[:25])}; save()
        line = f'{a} {x}: {total:,.0f} instructions a request'; print(line, [(k[-70:], round(v)) for k, v in list(res[f"{a} {x}"]['top'].items())[:4]], flush=True)
        if os.environ.get('GITHUB_STEP_SUMMARY'): open(os.environ['GITHUB_STEP_SUMMARY'], 'a').write('- ' + line + '\n')
sys.exit(bad)
