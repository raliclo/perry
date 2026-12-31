"""gen.py DIR: one program per form of an ordinary store; each takes its number of steps as argument."""
import os, sys
out = sys.argv[1]; os.makedirs(out, exist_ok=True)
open(f'{out}/package.json', 'w').write('{"type":"module"}\n')
K = 'const keys = []; for (let i = 0; i < 512; i++) keys.push("key" + i * 7);\n'
D = 'const d = {}; for (const k of keys) d[k] = 1;\n'
S = 'const keys = ["a", "b", "c", "d", "e", "f"]; const d = { a: 1, b: 1, c: 1, d: 1, e: 1, f: 1 };\n'
F = {
 'keyed_table': (K + D, 'd[keys[(i * 31) & 511]] = i;'),
 'keyed_small': (S, 'd[keys[i % 6]] = i;'),
 'keyed_text': (S + 'const v = ["x1", "x2"];\n', 'd[keys[i % 6]] = v[i & 1];'),
 'keyed_add': ('const keys = ["a", "b", "c", "d", "e", "f"]; let d = {};\n', 'if (i % 6 === 0) d = {}; d[keys[i % 6]] = i;'),
 'named': ('const keys = ["zz"]; const all = [{ zz: 1 }, { a: 1, zz: 1 }, { b: 1, zz: 1 }, { c: 1, d: 1, zz: 1 }]; const d = all[0];\nfunction put(o, v) { o.zz = v; }\n', 'put(all[i & 3], i);'),
 'named_table': (K + D + 'd.zz = 0; function put(o, v) { o.zz = v; }\n', 'put(d, i);'),
 'named_add': ('const keys = ["p"]; let d = {}; function put(o, v) { o.p = v; o.q = v; o.r = v; }\n', 'd = {}; put(d, i);'),
 'incr': (K + D, 'd[keys[(i * 31) & 511]]++;'),
 'assign': ('const keys = ["a"]; const d = { a: 0, b: 0 }; \n', 'Object.assign(d, { a: i, b: 2 });'),
 'reflect': (S, 'Reflect.set(d, keys[i % 6], i);'),
 'define': (S, 'Object.defineProperty(d, keys[i % 6], { value: i, writable: true, enumerable: true, configurable: true });'),
 'delete_add': (K + D, 'const k = keys[(i * 31) & 511]; delete d[k]; d[k] = i;'),
 'wrapper': ('const keys = ["x"]; const d = new String("abc"); d.x = 0;\n', 'd[keys[0]] = i;'),
 'response': ('const keys = ["x"]; const d = new Response("a"); d.x = 0;\n', 'd[keys[0]] = i;'),
 'headers': ('const keys = ["x"]; const d = new Headers(); function put(o, v) { o.x = v; }\n', 'put(d, i);'),
 'env_same': ('const keys = ["EXO_T"]; const d = { EXO_T: 1 }; const e = process.env;\n', 'e[keys[0]] = "v"; if ((i & 1023) === 0) s += e.EXO_T.length;'),
}
for n, (pre, body) in F.items():
    open(f'{out}/{n}.js', 'w').write('function main(n) {\n' + pre + 'let s = 0;\nfor (let i = 0; i < n; i++) { ' + body + ' }\nreturn s + ":" + String(d[keys[0]]) + ":" + Object.keys(d).length;\n}\nconsole.log(main(Number(process.argv[2])));\n')
