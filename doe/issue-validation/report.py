#!/usr/bin/env python3
"""report.py DIR: DIR holds one folder per runner (hw-info.json, result.json, counts-*.json). Prints the runners, every case and the verdict per claim.

Time: per runner the median of the rounds, Perry / Node on the same runner; per architecture the median over its runners, with the range.
Instructions: x64 from callgrind (user code), arm64 from the count of the processor when a counts-time.json is there."""
import glob, json, os, statistics as st, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from claims import C
ROOT = sys.argv[1]; ARCH = {'x86_64': 'x64', 'arm64': 'arm64', 'aarch64': 'arm64'}
T, I, HW = {}, {}, []            # T[arch] = [ {case#part: {arm: {median, min, user, wall, rss}}} per runner ];  I[arch] = {case: {arm: count}}
wrong = {}
for d in sorted(x.rstrip('/') for x in glob.glob(os.path.join(ROOT, '*/'))):
    if not os.path.exists(d + '/hw-info.json'): sys.exit(f'{d}: no hw-info.json, not used')
    hw = json.load(open(d + '/hw-info.json')); arch = ARCH[hw['arch']]; HW.append(f"- {os.path.basename(d)}: {hw['cpu_model']}, {hw['arch']}, {hw['cores']} cores, {hw['memory_bytes'] >> 30} GiB, {hw['os']} {hw['os_release']}")
    for f in glob.glob(d + '/counts-*.json'):
        c = json.load(open(f))
        if c['tool'] != 'perf': I.setdefault(arch, {}).update(c['counts'])
        else: I.setdefault(arch + ' perf', {}).update(c['counts'])
    if not os.path.exists(d + '/result.json'): continue
    one = {}
    for x in json.load(open(d + '/result.json'))['cases']:
        node = {r['check'] for r in x['runs']['node']}
        for arm, rs in x['runs'].items():
            bad = [r for r in rs if r.get('error') or {r['check']} != node]
            if bad: wrong[(x['id'], arm)] = bad[0].get('error', 'other output'); continue
            parts = {'': [r['user'] for r in rs]} if x['read'] == 'proc' else {}
            for k in rs[0]['times']: parts['' if k == 'loop' else '#' + k] = [r['times'][k] for r in rs]
            parts['#wall'] = [r['wall'] for r in rs]; parts['#user'] = [r['user'] for r in rs]; parts['#rss'] = [r['rss'] for r in rs]
            for k, v in parts.items(): one.setdefault(x['id'] + k, {})[arm] = (st.median(v), min(v))
        g = x.get('growth', {})
        for arm, t in g.items():
            if t and t[0]: one.setdefault(x['id'] + '#growth', {})[arm] = (t[1] / t[0], t[2] / t[0])
    T.setdefault(arch, []).append(one)
print('## Runners\n' + '\n'.join(HW))
if wrong: print('\n## Output differs from Node or the program failed (not used)\n' + '\n'.join(f'- {i} {a}: {e[:200]!r}' for (i, a), e in sorted(wrong.items())))
f = lambda v: f'{v:.3g}' if v < 100 else f'{v:,.0f}'

def value(arch, kind, case, other, build):
    """-> (value, list of the values per runner) or None"""
    if kind in ('isn', 'abs'):
        c = I.get(arch, {}); a = c.get(case, {}).get(build); b = c.get(other, {}).get(build) if other else 1
        return (a / b, [a / b]) if a is not None and b else None
    v = []
    for one in T.get(arch, []):
        a = one.get(case, {}); b = one.get(other, {}) if other else a
        if build not in a: continue
        if kind == 'node': d = a.get('node')
        elif kind == 'self': d = b.get(build)
        else: d = a.get('nofacts')
        if d and d[0]: v.append(a[build][0] / d[0])
    return (st.median(v), v) if v else None

issues = sorted({c[0] for c in C}); verdicts = {}
print('\n## Claims\n\n| issue | claim | limit | x64 | arm64 | met |\n|---|---|---:|---:|---:|---|')
for c in C:
    issue, text, kind, case, other, limit, build = c; cells = []; ok = []
    for arch in ('x64', 'arm64'):
        if kind == 'open': cells.append('not measured'); ok.append(None); continue
        if kind == 'same':
            ran = any(case in o and 'main' in o[case] for o in T.get(arch, [])); r = ran and (case, 'main') not in wrong
            cells.append('equal' if r else 'DIFFERS' if (case, 'main') in wrong else 'no result'); ok.append(r if ran or (case, 'main') in wrong else None); continue
        r = value(arch, kind, case, other, build)
        if r is None: cells.append('no result'); ok.append(None); continue
        cells.append(f(r[0]) + (f' [{f(min(r[1]))}-{f(max(r[1]))}]' if len(r[1]) > 1 else '')); ok.append(r[0] <= limit)
    met = 'NO' if False in ok else 'open' if None in ok else 'yes'; verdicts.setdefault(issue, []).append((met, text))
    print(f"| {issue} | {text} | {'' if limit is None else f(limit)} | {cells[0]} | {cells[1]} | {met} |")
print('\n## Verdicts\n')
for i in issues:
    v = [m for m, _ in verdicts[i]]
    print(f"- {i}: {'SOLVED' if set(v) == {'yes'} else 'NOT' if 'yes' not in v else 'PARTLY'}: {v.count('yes')} of {len(v)} claims met" + ''.join(f'; {m}: {t}' for m, t in verdicts[i] if m != 'yes'))
for arch in ('x64', 'arm64'):
    if arch not in T: continue
    print(f'\n## Every case, {arch}: ms, median (minimum) on the first runner; then the ratio to Node of the medians, median over {len(T[arch])} runners\n\n| case | Node | main | facts off | old v0.5.1665 | before 12-29 fixes |\n|---|---:|---:|---:|---:|---:|')
    keys = list(dict.fromkeys(k for o in T[arch] for k in o))
    for k in keys:
        o = T[arch][0].get(k, {}); row = []
        for arm in ('node', 'main', 'nofacts', 'old', 'before'):
            if arm not in o: row.append(''); continue
            if k.endswith('#growth'): row.append(f'{o[arm][0]:.2f}, {o[arm][1]:.2f}'); continue
            r = [x[k][arm][0] / x[k]['node'][0] for x in T[arch] if arm in x.get(k, {}) and x[k].get('node', (0,))[0]]
            row.append(f'{f(o[arm][0])} ({f(o[arm][1])})' + (f' **{st.median(r):.2f}x**' if arm != 'node' and r else ''))
        print(f'| {k} | ' + ' | '.join(row) + ' |')
for arch, c in I.items():
    print(f'\n## Instructions per step, {arch}\n\n| case | Node | main | facts off | old | before |\n|---|---:|---:|---:|---:|---:|')
    for k, v in c.items(): print(f'| {k} | ' + ' | '.join(f"{v[a]:,.1f}" if a in v else '' for a in ('node', 'main', 'nofacts', 'old', 'before')) + ' |')
