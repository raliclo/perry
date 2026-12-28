#!/usr/bin/env python3
"""an.py DIR: blocks of doe/re11-1229. Effects of A and B (2^2), their interaction and the probe C."""
import glob, json, math, os, random, statistics as st, sys
B = []
for d in sorted(glob.glob(sys.argv[1] + '/block-*')):
    if not os.path.exists(d + '/hw-info.json'): sys.exit('no HW_INFO in ' + d)
    if not os.path.exists(d + '/result.json'): print('no result', d); continue
    B.append((os.path.basename(d), json.load(open(d + '/hw-info.json')), json.load(open(d + '/result.json'))))
for n, h, r in B: print(n, h['cpu_model'], h['arch'], h['cores'], 'cores L3', h['l3_bytes'], h['os_release'], 'rounds', len(r['time']['npm']['off']), 'wrong', r.get('wrong'), 'edge', {a: len(v) for a, v in r['edge'].items()})
pct = lambda x: f'{100 * (math.exp(x) - 1):+.1f}'
def eff(y):
    return {'A': ((y['A'] - y['off']) + (y['AB'] - y['B'])) / 2, 'B': ((y['B'] - y['off']) + (y['AB'] - y['A'])) / 2, 'AxB': y['AB'] - y['A'] - y['B'] + y['off'], 'C': y['C'] - y['off'], 'AB': y['AB'] - y['off']}
W = [w for w in B[0][2]['time']]
print('\nInstructions per iteration: off A B AB C (first block of each arch)')
for w in ['start'] + W:
    print(f'{w:14s}', ' | '.join(h['arch'] + ' ' + ' '.join(f"{(r['counts'][w][a] or 0):.0f}" for a in r['arms']) for n, h, r in {h['arch'] + h['os']: (n, h, r) for n, h, r in B}.values()))
print('\nTime, ns per iteration (median) off A B AB C node, then effects % with 95 % interval, then AB per block')
for arch in sorted({h['arch'] for _, h, _ in B}):
    bl = [(n, h, r) for n, h, r in B if h['arch'] == arch]; print('==', arch)
    for w in W:
        v = [r['time'][w] for _, _, r in bl]; per = [eff({a: math.log(st.median(x[a])) for a in x if a != 'node'}) for x in v]
        rnd = random.Random(1); bs = {k: [] for k in per[0]}
        for _ in range(400):
            zs = []
            for x in v:
                k = len(x['off']); pick = [rnd.randrange(k) for _ in range(k)]; zs.append(eff({a: math.log(st.median([x[a][i] for i in pick])) for a in x if a != 'node'}))
            for k in bs: bs[k].append(st.mean(z[k] for z in zs))
        s = []
        for k in ('A', 'B', 'AxB', 'C'):
            xs = sorted(bs[k]); s.append(f"{k} {pct(st.mean(p[k] for p in per))} [{pct(xs[10])}, {pct(xs[389])}]")
        print(f'{w:13s}', ' '.join(f'{st.median(v[0][a]):.2f}' for a in ('off', 'A', 'B', 'AB', 'C', 'node')), '|', '  '.join(s), '| AB', ' '.join(pct(p['AB']) for p in per))
print('\nCompile CPU s (median of 3) and size against off; same = binary identical to off')
for n, h, r in B:
    for p in ('slots', 'edge', 'npm', 'plain'):
        print(n, p, ' '.join(f"{a}:{st.median(c for q, x, c in r['compile'] if q == p and x == a):.2f}s{r['size'][p + '|' + a] - r['size'][p + '|off']:+d}{'(same)' if r['sha'][p + '|' + a] == r['sha'][p + '|off'] else ''}" for a in r['arms']))
