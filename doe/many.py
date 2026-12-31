"""many.py OUT.ts: a program of 4,000 read sites in 400 functions, for size, start-up and compile time."""
import sys
f = ['// 4,000 named reads, each of another key', 'const o: any = Object.create({ up: 1 }); o.own = 2;', 'let a = 0;']
for i in range(400):
    f.append(f'function f{i}(x: any) {{ let s = 0; ' + ' '.join(f's += x.k{i}_{j} === undefined ? 1 : 2;' for j in range(10)) + ' return s; }')
f.append('for (let n = 0; n < 3; n++) { ' + ' '.join(f'a += f{i}(o);' for i in range(400)) + ' }')
f.append('console.log("many", a);')
open(sys.argv[1], 'w').write('\n'.join(f) + '\n')
