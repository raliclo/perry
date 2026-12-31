"""sum.py RESULT.json...: the median of each arm over a0 of the same round, per program and machine."""
import json, os, sys
from statistics import median
for p in sys.argv[1:]:
    d = json.load(open(p)); hw = os.path.join(os.path.dirname(p), 'hw-info.json')
    print('\n==', p, json.load(open(hw))['cpu_model'] if os.path.exists(hw) else 'NO HW_INFO')
    arms = list(dict.fromkeys(x['arm'] for x in d['compile'])); arms = [a for a in ('a0', 'a0b', 'm1', 'm3', 'm4', 'm7', 'm15', 's0', 's7', 's15', 'new') if a in arms]
    print('%-26s %9s ' % ('', 'a0') + ' '.join('%7s' % a for a in arms[1:]))
    def table(label, rows, key):
        t = {(r['round'], r['arm']): r[key] for r in rows if r.get(key)}
        rs = sorted({r for r, _ in t})
        if not rs: return
        base = median(t[r, 'a0'] for r in rs if (r, 'a0') in t)
        print('%-26s %9.4g ' % (label, base) + ' '.join('%+6.1f%%' % (100 * (median(t[r, a] / t[r, 'a0'] for r in rs if (r, a) in t and (r, 'a0') in t) - 1)) if any((r, a) in t for r in rs) else '      -' for a in arms[1:]))
    for prog in dict.fromkeys(x['prog'] for x in d['compile']):
        for key in ('instr', 'cpu', 'wall'): table(f'compile {prog} {key}', [x for x in d['compile'] if x['prog'] == prog], key)
    for prog in dict.fromkeys(k.split()[1] for k in d['size']):
        b = d['size'].get(f'a0 {prog}'); print('%-26s %9d ' % (f'size {prog}', b) + ' '.join('%+6.2f%%' % (100 * (d['size'].get(f'{a} {prog}', b) / b - 1)) for a in arms[1:]))
    for prog in dict.fromkeys(x['start'] for x in d['runs'] if 'start' in x):
        for key in ('instr', 'cpu'): table(f'run {prog} {key}', [x for x in d['runs'] if x.get('start') == prog], key)
    laps = [x for x in d['runs'] if 'laps' in x]
    for key in ('instr', 'cpu'): table(f'run loops {key}', laps, key)
    for n in (laps[0]['laps'] if laps else ()): table(f'  loop {n} ms', [{**x, 'v': x['laps'].get(n)} for x in laps], 'v')
    print('answers that differ:', {k: v[:80] for k, v in d['answers'].items() if v != 'same'}, 'bad', d.get('bad'))
    for a in arms: print('  ', a, d['stats'].get(f'{a} issue', '')[:230])
