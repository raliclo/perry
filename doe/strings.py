"""strings.py BINDIR: instructions of strings.ts, each form in the four arms, answers compared with Node."""
import json, re, subprocess, sys, tempfile
CONTROL = 'keep once short flatreads slices scan scanfield scanidx scanuni tok1k tok600 three five shortfive regexlong regex1k eqscan forof uniTwo notValid scan100 toklines'.split()
CONSUME = 'local localuse field tokens code charat indexof trim field-uni tokens-uni char-uni queue'.split()
bad = 0
print('| form | base | step | held | new |\n|---|---|---|---|---|')
for form in CONTROL + CONSUME:
    n = '100000' if form in CONTROL else '25000'; want = json.loads(subprocess.run(['node', 'doe/strings.ts', form, n], capture_output=True, text=True, check=True).stdout)['c']; c = []
    for a in ('base', 'step', 'held', 'new'):
        with tempfile.TemporaryDirectory() as d: p = subprocess.run(['valgrind', '--tool=callgrind', f'--callgrind-out-file={d}/o', f'{sys.argv[1]}/s-{a}', form, n], capture_output=True, text=True, timeout=900)
        if p.returncode or json.loads(p.stdout)['c'] != want: print(f'::error::{a} {form}: unlike Node'); bad = 1
        c.append(int(re.search(r'Collected : (\d+)', p.stderr)[1]))
    print(f'| {form} | {c[0]} | ' + ' | '.join(f'{100 * (x / c[0] - 1):+.2f} %' for x in c[1:]) + ' |', flush=True)
sys.exit(bad)
