"""run.py BIN OUT BLOCK: counts (Callgrind) and times of every arm, each output compared with Node's."""
import json, os, random, re, resource, statistics as st, subprocess, sys
bins, out, block = os.path.abspath(sys.argv[1]), sys.argv[2], int(sys.argv[3])
here = os.path.dirname(os.path.abspath(__file__))
ARMS = ['off', 'constkey', 'colour', 'seqbirth', 'constkey+colour', 'constkey+seqbirth', 'colour+seqbirth', 'constkey+colour+seqbirth']
ALL = ARMS[-1]
# row: program, arguments for n units, units of the two counts, units of the timed run
ROWS = {
    'fiber': ('fiber.ts', lambda n: [n], (400, 1400), 60000),
    'react-stream': ('react.ts', lambda n: [n, 0], (4, 24), 300),
    'react-switch': ('react.ts', lambda n: [4, n], (1, 4), 30),
    'ssr': ('ssr.cjs', lambda n: [n], (5, 20), 200),
    'chained-copy': ('chained.cjs', lambda n: ['copy', n], (2000, 12000), 3000000),
    'chained-new': ('chained.cjs', lambda n: ['newFiber', n], (2000, 12000), 1000000),
    'comma-copy': ('comma.cjs', lambda n: ['copy', n], (2000, 12000), 3000000),
    'comma-new': ('comma.cjs', lambda n: ['newFiber', n], (2000, 12000), 1000000),
}
env = dict(os.environ, NODE_ENV='production')
clean = lambda s: re.sub(r'"phases":\{[^}]*\}', '', s)
def node(row, n):
    f, a, _, _ = ROWS[row]
    return clean(subprocess.run(['node', f'{here}/{f}', *map(str, a(n))], env=env, capture_output=True, text=True, check=True).stdout)
def cmd(row, arm, facts, n):
    f, a, _, _ = ROWS[row]
    return [f'{bins}/{f.split(".")[0]}.{arm}.{facts}', *map(str, a(n))]
def count(row, arm, facts, n):
    p = subprocess.run(['valgrind', '--tool=callgrind', '--callgrind-out-file=/dev/null', *cmd(row, arm, facts, n)], env=env, capture_output=True, text=True)
    m = re.search(r'Collected : (\d+)', p.stderr)
    if p.returncode or not m: sys.exit(f'{row} {arm} {facts}: exit {p.returncode}\n{p.stderr[-1500:]}')
    if clean(p.stdout) != want[row, n]: wrong.append([row, arm, facts, n])
    return int(m[1])
def cpu(command, expect, tag):
    a = resource.getrusage(resource.RUSAGE_CHILDREN); p = subprocess.run(command, env=env, capture_output=True, text=True); b = resource.getrusage(resource.RUSAGE_CHILDREN)
    if p.returncode or clean(p.stdout) != expect: wrong.append(tag)
    return b.ru_utime + b.ru_stime - a.ru_utime - a.ru_stime
want, wrong, counts, times = {}, [], {}, {}
for row, (_, _, (lo, hi), big) in ROWS.items():
    for n in (lo, hi, big): want[row, n] = node(row, n)
if block == 1:  # counts do not depend on the machine
    for row, (_, _, (lo, hi), _) in ROWS.items():
        for facts, arms in (('off', ARMS), ('on', ['off', ALL])):
            for arm in arms:
                counts[f'{row}|{facts}|{arm}'] = (count(row, arm, facts, hi) - count(row, arm, facts, lo)) / (hi - lo)
rng = random.Random(1230 + block)
timed = [(r, a, f) for r in ROWS for f, arms in (('off', ['off', 'constkey', 'colour', 'seqbirth', ALL]), ('on', ['off', ALL])) for a in arms] + [(r, 'node', '-') for r in ROWS]
for _ in range(12):
    rng.shuffle(timed)
    for row, arm, facts in timed:
        f, a, _, big = ROWS[row]
        c = ['node', f'{here}/{f}', *map(str, a(big))] if arm == 'node' else cmd(row, arm, facts, big)
        times.setdefault(f'{row}|{facts}|{arm}', []).append(cpu(c, want[row, big], [row, arm, facts, big]))
json.dump({'counts': counts, 'times': times, 'wrong': wrong}, open(out, 'w'), indent=1)
lines = ['| row | facts | arm | instructions a unit | against off | CPU s, median | against off |', '|---|---|---|---|---|---|---|']
for k in sorted(set(counts) | set(times)):
    row, facts, arm = k.split('|'); b = f'{row}|{facts}|off'; c, t = counts.get(k), times.get(k)
    lines.append(f'| {row} | {facts} | {arm} | ' + (f'{c:,.0f} | {100 * (c / counts[b] - 1):+.2f} %' if c else '- | -') + ' | ' + (f'{st.median(t):.3f} | ' + (f'{100 * (st.median([x / y for x, y in zip(t, times[b])]) - 1):+.1f} %' if b in times else '-') if t else '- | -') + ' |')
print('\n'.join(lines)); print('wrong answers:', wrong)
if os.environ.get('GITHUB_STEP_SUMMARY'): open(os.environ['GITHUB_STEP_SUMMARY'], 'a').write('\n'.join(lines) + f'\n\nwrong answers: {wrong}\n')
sys.exit(1 if wrong else 0)
