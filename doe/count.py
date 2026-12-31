"""count.py OUT.json: reads, hits and instructions a render or request, with the table off and on.

One counting build (PERRY_DOE_ARM=2) for both settings. Programs lie in bin/,
the finished demo in site/. Every number is the difference of two run lengths.
"""
import http.client, json, os, re, signal, struct, subprocess, sys, time, zlib
OUT = os.path.abspath(sys.argv[1]); PORT = 4800; res, bad = {}, 0
NAMES = 'reads own_miss overflow no_proof null owned_miss asked hit no_place filled filled_no_place voids'.split()
SITES = 'own_two abs_two inh_two abs_many inh_many inh_four stored changed garbage'.split()
PAGES = {'/about': 40, '/': 100}  # rendered for each request (prepare: force-dynamic); prerendered
# The functions that answer an inherited or an absent read.
WALK = re.compile(r'layout_probe::(inherited|chain_glue|read_table)|chain_desc::|1[23]layout_probe.*(9inherited|10chain_glue|10read_table)|10chain_desc')
WRITE = re.compile(r'rebuild|publish|establish|prune|own_keys|link')
def env(table, **more): return {**os.environ, 'NODE_ENV': 'production', 'HOSTNAME': 'localhost', 'PORT': str(PORT), 'PERRY_DOE_TABLE': str(table), 'PERRY_GC_IDLE_RECLAIM': '0', **more}
def counters(f): return struct.unpack('<12Q', open(f, 'rb').read(96))
def fresh(f):
    if os.path.exists(f): os.remove(f)
    return f
def table_of(f):
    t = subprocess.run(['callgrind_annotate', '--threshold=100', '--auto=no', f], capture_output=True, text=True, check=True).stdout
    rows = {}
    for n, name in re.findall(r'^\s*([\d,]+) \([^)]*\)\s+(\S.*)$', t, re.M):
        if 'PROGRAM TOTALS' not in name:
            name = re.sub(r'^\S*?:(?=\S)', '', name, count=1) if name.startswith('???:') else name
            rows[name] = rows.get(name, 0) + int(n.replace(',', ''))
    return rows
def report(key, units, on, off_rows, on_rows):
    """The counters and both instruction tables of `units` renders."""
    off, tab = sum(off_rows.values()) / units, sum(on_rows.values()) / units
    walk = {n: v / units for n, v in off_rows.items() if WALK.search(n) and not WRITE.search(n)}
    c = {n: v / units for n, v in zip(NAMES, on)}
    answered = c['hit'] / c['asked'] if c['asked'] else 0
    res[key] = {'counters': c, 'hit_rate': answered, 'instructions_off': off, 'instructions_on': tab, 'change_percent': 100 * (tab / off - 1), 'walk': sum(walk.values()), 'walk_percent': 100 * sum(walk.values()) / off,
                'walk_rows': dict(sorted(walk.items(), key=lambda x: -x[1])[:25]), 'top': dict(sorted(((n, v / units) for n, v in off_rows.items()), key=lambda x: -x[1])[:60])}
    json.dump(res, open(OUT, 'w'), indent=1)
    line = f"{key}: {off:,.0f} instructions, table {100 * (tab / off - 1):+.2f} %, walk {res[key]['walk_percent']:.2f} %, " + ' '.join(f'{n}={v:,.1f}' for n, v in c.items()) + f' hit rate {100 * answered:.1f} %'
    print(line, flush=True)
    if os.environ.get('GITHUB_STEP_SUMMARY'): open(os.environ['GITHUB_STEP_SUMMARY'], 'a').write('- ' + line + '\n')
minus = lambda a, b: {n: a.get(n, 0) - b.get(n, 0) for n in {*a, *b}}

def program(key, cmd, node, lo, hi, grind=True):
    global bad
    def run(n, table, **more):
        p = subprocess.run([*cmd, str(n)], env=env(table, **more), capture_output=True, text=True)
        if p.returncode: sys.exit(f'{key}: {p.returncode} {p.stderr[-800:]}')
        return re.sub(r'ms=[\d.]+', '', p.stdout)
    want = re.sub(r'ms=[\d.]+', '', subprocess.run([*node, str(hi)], capture_output=True, text=True, check=True).stdout)
    if {run(hi, 0), run(hi, 1)} != {want}: print(f'::error::{key} differs from Node'); bad = 1
    c = []
    for n in (lo, hi): f = fresh('/tmp/counters'); run(n, 1, PERRY_DOE_COUNT=f); c.append(counters(f))
    rows = {}
    for t in (0, 1):
        two = []
        for n in (lo, hi):
            f = fresh('/tmp/callgrind.x')
            p = subprocess.run(['valgrind', '--tool=callgrind', f'--callgrind-out-file={f}', *cmd, str(n)], env=env(t), capture_output=True, text=True)
            if p.returncode: sys.exit(f'{key}: {p.stderr[-800:]}')
            two.append(table_of(f))
        rows[t] = minus(two[1], two[0])
    report(key, hi - lo, [b - a for a, b in zip(*c)], rows[0], rows[1])

def server(cmd, patience, e):
    p = subprocess.Popen(cmd, cwd='site', env=e, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True); end = time.time() + patience
    while True:
        try: get('/', 1); return p
        except OSError:
            if p.poll() is not None or time.time() > end: p.kill(); sys.exit(f'{cmd} does not answer: {p.communicate()[1][-800:]}')
            time.sleep(0.2)
def get(path, n):
    c, crc = http.client.HTTPConnection('localhost', PORT, timeout=600), 0
    for _ in range(n):
        c.request('GET', path, headers={'accept': 'text/html', 'accept-encoding': 'identity'}); r = c.getresponse(); body = r.read()
        if r.status != 200: sys.exit(f'{path}: status {r.status}')
        crc = zlib.crc32(re.sub(rb'"[A-Za-z0-9_-]{21,22}"', b'"KEY"', body), crc)
    c.close(); return crc
def stop(p):
    p.send_signal(signal.SIGTERM)
    try: return p.communicate(timeout=600)[1]
    except subprocess.TimeoutExpired: p.kill(); return p.communicate()[1]
def site():
    global bad
    exe = [os.path.abspath('site/server-perry')]; answers = []
    for cmd, t in ((['node', 'server.js'], 0), (exe, 0), (exe, 1)):
        p = server(cmd, 120, env(t)); answers.append([get(x, 5) for x in PAGES]); stop(p)
    if answers[1:] != [answers[0]] * 2: print(f'::error::the site differs from Node: {answers}'); bad = 1
    f = fresh('/tmp/counters'); p = server(exe, 120, env(1, PERRY_DOE_COUNT=f)); per = {}
    for x, n in PAGES.items(): get(x, 30); a = counters(f); get(x, n); per[x] = [v - u for u, v in zip(a, counters(f))]
    stop(p)
    def grind(t, more):
        f = fresh('/tmp/callgrind.x'); p = server(['valgrind', '--tool=callgrind', f'--callgrind-out-file={f}', *exe], 900, env(t))
        for x, n in PAGES.items(): get(x, 30 + (n if x == more else 0))
        stop(p); return table_of(f)
    base = [grind(t, None) for t in (0, 1)]; again = grind(0, None)
    res['site_repeat_percent'] = 100 * (sum(again.values()) / sum(base[0].values()) - 1); print('repeat of the base count', res['site_repeat_percent'], '%')
    for x, n in PAGES.items(): report(f'site {x}', n, per[x], *(minus(grind(t, x), base[t]) for t in (0, 1)))

for k, lo, hi in (('ssr', 10, 40), ('stream', 10, 40)): program(k, [f'bin/{k}'], ['node', f'doe/{k}.cjs'], lo, hi)
for v in SITES: program(f'sites {v}', ['bin/sites', v], ['node', 'doe/sites.ts', v], 20000, 60000)
if os.path.exists('site/server-perry'): site()
else: print('::error::no site'); bad = 1
sys.exit(bad)
