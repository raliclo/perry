"""gen.py OUTDIR: each program in four sizes (L, S for time; b, a for instruction counts) plus empty and gc_pause. Plain strict JS, one file, no arguments."""
import glob, os, re, sys
here = os.path.dirname(os.path.abspath(__file__)); out = sys.argv[1]; os.makedirs(out, exist_ok=True)
open(f'{out}/package.json', 'w').write('{"type":"module"}\n')
P = 'const out_ = globalThis.print || console.log;\n'
for src in sorted(glob.glob(f'{here}/p/*.js') + glob.glob(f'{here}/typed/*.ts')):
    t = open(src).read(); size = int(re.search(r'// size: (\d+)', t)[1]); name, ext = os.path.splitext(os.path.basename(src))
    name = ('typed_' if ext == '.ts' else '') + name
    run = 'main({n}).then((r) => out_("R " + r));\n' if name == 'async' else 'out_("R " + String(main({n})));\n' if ext == '.ts' else 'out_("R " + main({n}));\n'
    for tag, div in (('L', 1), ('S', 4), ('b', 24), ('a', 48)):
        n = max(size // div, 1 if tag == 'a' else 2)
        if tag == 'S' and n == size: n = size // 2
        open(f'{out}/{name}.{tag}{ext}', 'w').write('"use strict";\n' + t + P + run.format(n=n))
open(f'{out}/empty.L.js', 'w').write('"use strict";\n')
open(f'{out}/hello.L.js', 'w').write('"use strict";\n' + P + 'out_("R hello");\n')
open(f'{out}/gc_pause.L.js', 'w').write('"use strict";\n' + open(f'{here}/gc_pause.js').read())
