"""gen.py DIR: one program per form of a computed-key store; each takes its number of steps as argument."""
import os, sys
out = sys.argv[1]; os.makedirs(out, exist_ok=True)
open(f'{out}/package.json', 'w').write('{"type":"module"}\n')
K = 'const keys = []; for (let i = 0; i < 512; i++) keys.push("key" + i * 7);\n'
D = 'const d = {}; for (const k of keys) d[k] = 1;\n'
W = 'const keys = "the quick brown fox jumps over the lazy dog and the cat sleeps all day long".split(" "); const d = {};\n'
N = 'const keys = [7]; '
AT = 'd[keys[(i * 31) & 511]]'
F = {
 'pluseq': (K + D, AT + ' += 1;'), 'eqplus': (K + D, f'{AT} = {AT} + 1;'), 'constkey': (K + D, 'const k = keys[(i * 31) & 511]; d[k] += 1;'),
 'incr': (K + D, AT + '++;'), 'nullish_hit': (K + D, AT + ' ??= 1;'), 'or_store': (K + D.replace('= 1', '= 0'), AT + ' ||= 0;'),
 'and_store': (K + D, AT + ' &&= 2;'), 'value': (K + D, f's += ({AT} += 1);'),
 'small': ('const keys = ["a", "b", "c", "d", "e", "f"]; const d = { a: 1, b: 1, c: 1, d: 1, e: 1, f: 1 };\n', 'd[keys[i % 6]] += 1;'),
 'words': (W, 'const k = keys[i % 17]; d[k] ??= 0; d[k] += 1;'),
 'madekey': (K + D, 'const k = "key" + ((i & 511) * 7); d[k] += 1;'), 'madekey_eq': (K + D, 'const k = "key" + ((i & 511) * 7); d[k] = d[k] + 1;'),
 'param': (K + D + 'function bump(o, k) { o[k] += 1; }\n', 'bump(d, keys[(i * 31) & 511]);'),
 'symbol': ('const keys = [Symbol("a"), Symbol("b"), Symbol("c")]; const d = {}; for (const k of keys) d[k] = 1;\n', 'd[keys[i % 3]] += 1;'),
 'numkey': (N + 'const d = {}; for (let i = 0; i < 512; i++) d[i * 7] = 1;\n', 'd[((i * 31) & 511) * 7] += 1;'),
 'numkey_incr': (N + 'const d = {}; for (let i = 0; i < 512; i++) d[i * 7] = 1;\n', 'd[((i * 31) & 511) * 7]++;'),
 'array': (N + 'const d = []; for (let i = 0; i < 512; i++) d[i] = 1;\n', 'd[(i * 31) & 511] += 1;'),
 'array_incr': ('const keys = []; const d = []; for (let i = 0; i < 512; i++) { d[i] = 1; keys.push((i * 31) & 511); }\n', 'd[keys[i & 511]]++;'),
 'typedarray': (N + 'const d = new Float64Array(512);\n', 'd[(i * 31) & 511] += 1;'),
 'classfield': ('class A { constructor() { this.a = 1; this.b = 2; this.c = 3; } add(k) { this[k] += 1; } }\nconst keys = ["a", "b", "c"]; const d = new A();\n', 'd.add(keys[i % 3]);'),
}
for n, (pre, body) in F.items():
    open(f'{out}/{n}.js', 'w').write('function main(n) {\n' + pre + 'let s = 0;\nfor (let i = 0; i < n; i++) { ' + body + ' }\nreturn s + ":" + String(d[keys[0]]) + ":" + Object.values(d).reduce((a, b) => a + Number(b), 0);\n}\nconsole.log(main(Number(process.argv[2])));\n')
