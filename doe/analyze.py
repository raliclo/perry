"""analyze.py DIR: one table per block."""
import glob, json, os, sys
for d in sorted(glob.glob(sys.argv[1] + '/block-*')):
    hw = json.load(open(d + '/hw-info.json')); print(f"\n### {os.path.basename(d)}: {hw.get('model')}, {hw.get('os', '')} {hw.get('arch', '')}\n")
    r = json.load(open(d + '/result.json'))
    print('| form | ms base on / off | ms new on / off | Node | MB base / new / Node | instructions new/base on, off |\n|---|---|---|---|---|---|')
    for k, v in r.items():
        m = lambda a: min(v[a]['ms']); b = lambda a: sorted(v[a]['mb'])[len(v[a]['mb']) // 2]
        q = lambda f: f"{v['new-' + f]['ins'] / v['base-' + f]['ins']:.4f}" if v['base-' + f]['ins'] else '-'
        print(f"| {k} | {m('base-on'):.2f} / {m('base-off'):.2f} | {m('new-on'):.2f} / {m('new-off'):.2f} | {m('node'):.2f} | {b('base-off'):.1f} / {b('new-off'):.1f} / {b('node'):.1f} | {q('on')}, {q('off')} |")
