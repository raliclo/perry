"""analyze.py DIR: one table per block."""
import glob, json, os, statistics, sys
for d in sorted(glob.glob(sys.argv[1] + '/block-*')):
    hw = json.load(open(d + '/hw-info.json')); print(f"\n### {os.path.basename(d)}: {hw.get('model')}, {hw.get('os', '')} {hw.get('arch', '')}\n")
    r = json.load(open(d + '/result.json'))
    print('| form | ms base on / off | ms new on / off | Node | new/base ms on, off | MB base / new / Node | instructions new/base on, off |\n|---|---|---|---|---|---|---|')
    over = []
    for k, v in r.items():
        m = lambda a: min(v[a]['ms']); b = lambda a: sorted(v[a]['mb'])[len(v[a]['mb']) // 2]
        t = lambda f: f"{statistics.median(x / y for x, y in zip(v['new-' + f]['ms'], v['base-' + f]['ms'])):.3f}"
        q = lambda f: f"{v['new-' + f]['ins'] / v['base-' + f]['ins']:.4f}" if v['base-' + f]['ins'] else '-'
        print(f"| {k} | {m('base-on'):.2f} / {m('base-off'):.2f} | {m('new-on'):.2f} / {m('new-off'):.2f} | {m('node'):.2f} | {t('on')}, {t('off')} | {b('base-off'):.1f} / {b('new-off'):.1f} / {b('node'):.1f} | {q('on')}, {q('off')} |")
        slow = [f"{f} {v['new-' + f]['ins'] / v['base-' + f]['ins']:.3f}" for f in ('on', 'off') if v['base-' + f]['ins'] and v['new-' + f]['ins'] > 1.03 * v['base-' + f]['ins']]
        if slow: over.append(f'{k}: ' + ', '.join(slow))
    print('\nMore than 3 % more instructions than base:', '; '.join(over) or 'none counted')
