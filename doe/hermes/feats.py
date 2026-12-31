"""feats.py ENGINE KIT OUT.json: 30 small language probes; each prints "ok" when the language rule holds."""
import json, os, subprocess, sys, tempfile
eng, kit, out = sys.argv[1:4]; kit = os.path.abspath(kit)
F = {
 'tdz': 'let r = "no"; try { x; } catch (e) { r = e instanceof ReferenceError ? "ok" : "no"; } let x = 1; P(r);',
 'tdz_function': 'function f() { return y; } let r = "no"; try { f(); } catch (e) { r = "ok"; } let y = 1; P(r);',
 'direct_eval_local': 'function f() { const a = 41; return eval("a + 1"); } P(f() === 42 ? "ok" : "no");',
 'indirect_eval': 'P((0, eval)("1 + 1") === 2 ? "ok" : "no");',
 'new_function': 'P(new Function("a", "return a * 2")(4) === 8 ? "ok" : "no");',
 'with': 'const o = { a: 5 }; with (o) { P(a === 5 ? "ok" : "no"); }',
 'arguments_mapped': 'function f(a) { arguments[0] = 9; return a; } P(f(1) === 9 ? "ok" : "no");',
 'species': 'P(typeof Symbol.species === "symbol" ? "ok" : "no");',
 'subclass_array_map': 'class S extends Array {} const s = S.from([1, 2]); P(s.map((x) => x) instanceof S ? "ok" : "no");',
 'async_generator': 'async function* g() { yield 1; yield 2; } (async () => { let s = 0; for await (const x of g()) s += x; P(s === 3 ? "ok" : "no"); })();',
 'private_methods': 'class A { #x = 1; #m() { return this.#x; } static has(o) { return #x in o; } v() { return this.#m(); } } P(new A().v() === 1 && A.has(new A()) && !A.has({}) ? "ok" : "no");',
 'class_static_block': 'class A { static v; static { A.v = 3; } } P(A.v === 3 ? "ok" : "no");',
 'proxy': 'const p = new Proxy({}, { get: (t, k) => k, has: () => true }); P(p.abc === "abc" && "z" in p ? "ok" : "no");',
 'weakref': 'const o = {}; P(new WeakRef(o).deref() === o ? "ok" : "no");',
 'bigint': 'P((2n ** 100n).toString() === "1267650600228229401496703205376" ? "ok" : "no");',
 'regex_lookbehind': 'P("a1b2".replace(/(?<=b)\\d/, "X") === "a1bX" ? "ok" : "no");',
 'regex_named_unicode': 'const m = /(?<y>\\p{Lu}+)/u.exec("abCDe"); P(m.groups.y === "CD" ? "ok" : "no");',
 'regex_v_flag': 'P(new RegExp("[\\\\p{L}--[a-z]]", "v").test("A") ? "ok" : "no");',
 'intl': 'P(new Intl.NumberFormat("de-DE").format(1234.5) === "1.234,5" ? "ok" : "no");',
 'locale_string': 'P((1234.5).toLocaleString("en-US") === "1,234.5" ? "ok" : "no");',
 'atomics': 'P(Atomics.add(new Int32Array(new SharedArrayBuffer(8)), 0, 5) === 0 ? "ok" : "no");',
 'resizable_buffer': 'const b = new ArrayBuffer(8, { maxByteLength: 16 }); b.resize(12); P(b.byteLength === 12 ? "ok" : "no");',
 'using': 'let r = "no"; { using x = { [Symbol.dispose]() { r = "ok"; } }; } P(r);',
 'temporal': 'P(typeof Temporal === "object" ? "ok" : "no");',
 'iterator_helpers': 'P([1, 2, 3].values().map((x) => x * 2).toArray().join() === "2,4,6" ? "ok" : "no");',
 'set_methods': 'P(new Set([1, 2]).union(new Set([3])).size === 3 ? "ok" : "no");',
 'array_from_async': 'Array.fromAsync([1, Promise.resolve(2)]).then((a) => P(a.join() === "1,2" ? "ok" : "no"));',
 'loop_closures': 'const f = []; for (let i = 0; i < 3; i++) f.push(() => i); P(f.map((g) => g()).join() === "0,1,2" ? "ok" : "no");',
 'function_tostring': 'function abc(a) { return a + 1; } P(String(abc).includes("a + 1") ? "ok" : "no");',
 'modules': 'import { v } from "./dep.mjs"; P(v === 7 ? "ok" : "no");',
 'dynamic_import': 'import("./dep.mjs").then((m) => P(m.v === 7 ? "ok" : "no"));',
 'proper_tail_depth': 'function d(n) { return n === 0 ? 0 : 1 + d(n - 1); } P(d(5000) === 5000 ? "ok" : "no");',
}
res = {}
with tempfile.TemporaryDirectory() as d:
    open(f'{d}/dep.mjs', 'w').write('export const v = 7;\n')
    for k, body in F.items():
        f = f'{d}/{k}.{"mjs" if k == "modules" else "cjs"}'; open(f, 'w').write('const P = globalThis.print || console.log;\n' if k != 'modules' else ''); open(f, 'a').write(body + ('\nfunction P(x) { (globalThis.print || console.log)(x); }' if k == 'modules' else '') + '\n')
        env = {**os.environ, 'PERRY_RUNTIME_DIR': kit}; x = f'{d}/{k}.' + ('hbc' if eng == 'hermes' else 'x')
        c = {'perry': [f'{kit}/perry', 'compile', f, '-o', x], 'hermes': [f'{kit}/bin/hermesc', '-O', '-emit-binary', '-out', x, f], 'shermes': [f'{kit}/bin/shermes', '-O', '-o', x, f]}.get(eng)
        if c:
            p = subprocess.run(c, capture_output=True, text=True, env=env)
            if p.returncode: res[k] = 'compile: ' + next((l for l in (p.stderr + p.stdout).splitlines() if 'error' in l.lower()), (p.stderr + p.stdout)[-200:])[-200:].replace(d, ''); print(eng, k, res[k], flush=True); continue
        try: p = subprocess.run({'node': ['node', f], 'bun': ['bun', f], 'hermes': [f'{kit}/bin/hermes', x]}.get(eng, [x]), capture_output=True, text=True, timeout=30)
        except subprocess.TimeoutExpired: res[k] = 'timeout'; continue
        o = p.stdout.strip(); res[k] = 'ok' if o == 'ok' else (o + ' | ' + p.stderr.strip()[-160:]).replace(d, '')
        if o != 'ok': print(eng, k, res[k], flush=True)
json.dump(res, open(out, 'w')); print(eng, sum(v == 'ok' for v in res.values()), 'of', len(F))
