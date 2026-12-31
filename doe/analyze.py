"""analyze.py DIR: per block, instructions and ns per character of each arm."""
import glob, json, os, sys
ALL = ('base', 'step', 'held', 'new')
for d in sorted(glob.glob(sys.argv[1] + '/block-*')):
    hw = json.load(open(d + '/hw-info.json')); print(f"\n### {os.path.basename(d)}: {hw['cpu_model']}, {hw.get('os', '')} {hw.get('arch', '')}")
    r = json.load(open(d + '/result.json'))
    A = [a for a in ALL if a + '-on' in next(iter(r.values()))]
    for what in ('ins', 'ns'):
        print(f"\n{what} per character\n\n| case | " + ' | '.join(f'{a} {f}' for f in ('on', 'off') for a in A) + ' | Node |\n' + '|---' * (2 * len(A) + 2) + '|')
        for k, v in r.items():
            print(f'| {k} | ' + ' | '.join(f"{v[a + '-' + f][what]:.2f}" for f in ('on', 'off') for a in A) + f" | {v['node'].get(what, 0):.2f} |")
