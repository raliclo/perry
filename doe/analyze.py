"""analyze.py DIR: per block, instructions and ns per code unit of each arm."""
import glob, json, os, sys
for d in sorted(glob.glob(sys.argv[1] + '/block-*')):
    hw = json.load(open(d + '/hw-info.json')); print(f"\n### {os.path.basename(d)}: {hw['cpu_model']} {hw.get('arch', '')}\n\n| case | ins 0 | 1 | 2 | ns 0 | 1 | 2 | Node |\n" + '|---' * 8 + '|')
    for k, v in json.load(open(d + '/result.json')).items():
        print(f'| {k} | ' + ' | '.join(f"{v[f'u{a}'][w]:.2f}" for w in ('ins', 'ns') for a in (0, 1, 2)) + f" | {v['node']['ns']:.2f} |")
