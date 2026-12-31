"""random.py cmp NODE BASE LOOK: outputs of the random programs, one program at a time.
Fails when a program that base runs as Node does runs otherwise on look."""
import os, re, sys
node, base, look = sys.argv[1:]
def cases(d, f):
    try: t = open(f'{d}/{f}', errors='replace').read()
    except OSError: return {}
    parts = re.split(r'^#(\d+)$', t, flags=re.M); return dict(zip(map(int, parts[1::2]), parts[2::2]))
n = same = 0; worse, better, other = [], [], []
for f in sorted(os.listdir(node)):
    a, b, c = (cases(d, f) for d in (node, base, look))
    for k in a:
        n += 1
        if b.get(k) == a[k] == c.get(k): same += 1
        elif b.get(k) == a[k]: worse.append((f, k))
        elif c.get(k) == a[k]: better.append((f, k))
        elif b.get(k) != c.get(k): other.append((f, k))
print(f'programs {n}, all three equal {same}, only base equals Node {len(worse)}, only look equals Node {len(better)}, both differ from Node and from each other {len(other)}, both differ alike {n - same - len(worse) - len(better) - len(other)}')
for name, l in (('WORSE', worse), ('BETTER', better), ('OTHER', other)):
    for f, k in l[:60]: print(name, f, k)
sys.exit(bool(worse or other or n < 1000))
