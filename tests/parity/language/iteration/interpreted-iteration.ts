// Iteration, patterns, optional chains and templates of interpreted code.
const cases: Record<string, string> = {
  "for_of_map_and_set": "const out = []; for (const [k, v] of new Map([[\"a\", 1], [\"b\", 2]])) out.push(k + v); for (const v of new Set([3, 3, 4])) out.push(v); return out.join();",
  "for_of_string_by_code_point": "const out = []; for (const c of \"a\\u{1F600}b\") out.push(c.length); return out.join();",
  "for_of_array_sees_growth": "const a = [1, 2]; const out = []; for (const v of a) { out.push(v); if (a.length < 4) a.push(v * 10); } return out.join();",
  "for_of_closes_on_break": "const log = []; const it = { [Symbol.iterator]() { let n = 0; return { next() { log.push(\"next\"); return { value: n++, done: false }; }, return() { log.push(\"return\"); return {}; } }; } }; for (const v of it) { if (v === 1) break; } return log.join();",
  "for_of_closes_on_throw": "const log = []; const it = { [Symbol.iterator]() { return { next() { return { value: 1, done: false }; }, return() { log.push(\"return\"); throw new Error(\"from return\"); } }; } }; try { for (const v of it) throw new Error(\"body\"); } catch (e) { log.push(e.message); } return log.join();",
  "for_of_closes_on_return": "const log = []; const it = { [Symbol.iterator]() { return { next() { return { value: 1, done: false }; }, return() { log.push(\"return\"); return {}; } }; } }; const f = () => { for (const v of it) return v; }; return f() + log.join();",
  "for_of_does_not_close_a_failed_iterator": "const log = []; const it = { [Symbol.iterator]() { return { next() { throw new Error(\"next\"); }, return() { log.push(\"return\"); return {}; } }; } }; try { for (const v of it); } catch (e) { log.push(e.message); } return log.join();",
  "for_of_outer_continue_closes": "const log = []; const it = (n) => ({ [Symbol.iterator]() { return { next() { return { value: n, done: false }; }, return() { log.push(\"return\" + n); return {}; } }; } }); let i = 0; outer: for (const a of it(1)) { for (const b of it(2)) { if (++i < 3) continue outer; break outer; } } return log.join();",
  "for_of_not_iterable": "try { for (const v of { a: 1 }); } catch (e) { return e.name; }",
  "array_spread_of_iterables": "return [...new Set([1, 2]), ...\"ab\", ...new Map([[1, 2]]).keys(), ...[3, , 4]].map(String).join();",
  "call_spread_of_iterables": "return Math.max(...new Set([1, 5, 2]), ...[7]) + String.fromCharCode(...new Map([[65, 0]]).keys());",
  "array_pattern_of_an_iterator": "const log = []; const it = { [Symbol.iterator]() { let n = 0; return { next() { log.push(n); return { value: n++, done: false }; }, return() { log.push(\"return\"); return {}; } }; } }; const [a, , b] = it; return a + \",\" + b + \",\" + log.join();",
  "array_pattern_rest": "const [a, ...b] = [1, 2, 3]; const [c, ...[d, ...e]] = new Set([4, 5, 6, 7]); const [f, ...g] = []; return JSON.stringify([a, b, c, d, e, f, g]);",
  "array_pattern_defaults": "const [a = 1, b = a + 1, [c] = [3]] = new Set([undefined, undefined]); return [a, b, c].join();",
  "array_pattern_exhausted_does_not_close": "const log = []; const it = { [Symbol.iterator]() { return { next() { return { done: true }; }, return() { log.push(\"return\"); return {}; } }; } }; const [a, b] = it; return String(a) + b + log.length;",
  "array_pattern_closes_on_throw": "const log = []; const it = { [Symbol.iterator]() { return { next() { return { value: undefined, done: false }; }, return() { log.push(\"return\"); return {}; } }; } }; try { const [a = (() => { throw new Error(\"default\"); })()] = it; } catch (e) { log.push(e.message); } return log.join();",
  "array_pattern_swap": "let a = 1, b = 2; [a, b] = [b, a]; const o = {}; [o.x, ...o.y] = [1, 2, 3]; return a + \"\" + b + JSON.stringify(o);",
  "object_rest": "const s = Symbol(\"s\"); const { a, [\"b\" + 1]: b, 7: c, ...rest } = { a: 1, b1: 2, 7: 3, d: 4, [s]: 5 }; return [a, b, c, JSON.stringify(rest), rest[s], Object.getPrototypeOf(rest) === Object.prototype].join();",
  "object_rest_leaves_out_what_is_not_own_or_enumerable": "const p = { inherited: 1 }; const o = Object.create(p, { hidden: { value: 2 }, shown: { value: 3, enumerable: true } }); const { ...rest } = o; return JSON.stringify(rest) + (\"inherited\" in rest) + (\"hidden\" in rest);",
  "object_rest_in_parameters": "const f = ({ a, ...rest }, ...[b, ...more]) => JSON.stringify([a, rest, b, more]); return f({ a: 1, b: 2, c: 3 }, 4, 5, 6);",
  "object_spread_of_symbols_and_strings": "const s = Symbol(); const o = { ...{ [s]: 1, a: 2 }, ...\"hi\", ...null, ...[9] }; return JSON.stringify(o) + o[s];",
  "loop_closures_have_their_own_binding": "const f = []; for (let i = 0; i < 3; i++) f.push(() => i); return f.map((g) => g()).join();",
  "loop_closure_of_the_head": "let g; for (let i = 0, f = () => i; i < 2; i++) g = f; return g();",
  "loop_binding_changed_in_the_body": "const f = []; for (let i = 0; i < 4; i++) { f.push(() => i); i++; } return f.map((g) => g()).join();",
  "loop_continue_copies": "const f = []; for (let i = 0; i < 3; i++) { f.push(() => i); if (i === 1) continue; } return f.map((g) => g()).join();",
  "loop_var_is_shared": "const f = []; for (var i = 0; i < 3; i++) f.push(() => i); return f.map((g) => g()).join();",
  "optional_call_keeps_this": "const o = { n: 5, m() { return this.n; }, a: { b() { return this === o.a; } } }; return [o?.m(), o.m?.(), o?.[\"m\"]?.(), o.a?.b(), (o?.m)(), (o.m)()].join();",
  "optional_chain_ends_as_a_whole": "let n = 0; const o = null; return [o?.a.b.c, o?.a(n++).b, o?.[n++], ({}).f?.(n++), n, delete o?.a].join();",
  "optional_chain_throws_past_its_link": "const o = { a: undefined }; try { return o?.a.b; } catch (e) { return e.name; }",
  "optional_chain_in_parentheses_ends_there": "const o = null; try { return (o?.a).b; } catch (e) { return e.name; }",
  "optional_call_of_a_missing_method": "const o = {}; try { return o?.m(); } catch (e) { return e.name; }",
  "optional_call_on_primitives": "const s = \" x \"; return s?.trim() + s?.length + [3, 1]?.sort?.().join(\"\");",
  "bigint_literals": "const o = { 1n: \"k\" }; return [2n ** 70n, typeof 1n, 0xffn + 1n, o[1], -5n / 2n].join();",
  "tagged_template": "const t = (s, ...v) => s.join(\"|\") + \":\" + v.join() + \":\" + s.raw.join(\"|\") + Object.isFrozen(s) + Object.isFrozen(s.raw) + Array.isArray(s); return t`a\\n${1}b${2}`;",
  "tagged_template_invalid_escape": "const t = (s) => String(s[0]) + s.raw[0]; return t`\\unicode`;",
  "tagged_template_is_one_object_per_site": "const t = (s) => s; const f = () => t`x`; return [f() === f(), f() === t`x`].join();",
  "tagged_template_keeps_this": "const o = { n: 3, t(s) { return this.n + s[0]; } }; return o.t`a` + o?.[\"t\"](\"b\");",
  "overridden_iterator_of_an_array_subclass": "class L extends Array { *[Symbol.iterator]() { yield \"x\"; } } const l = new L(1, 2); const out = [...l]; for (const v of l) out.push(v); const [a, b] = l; const [...c] = l; const plain = new (class extends Array {})(4, 5); return [out.join(), a, b, c.join(), Math.max(...plain), ((...n) => n.length)(...l)].join(\"|\");",
  "own_iterator_of_an_array": "const a = [1, 2]; a[Symbol.iterator] = function* () { yield 9; }; const out = [...a]; for (const v of a) out.push(v); const [x, y] = a; return [out.join(), x, y, a.length].join(\"|\");",
  "tagged_template_objects_belong_to_the_function": "const t = (s) => s; const make = () => () => t`z`; class A { m() { return t`k`; } } const text = \"return (s) => s`a`\"; const [f, g] = [new Function(text)(), new Function(text)()]; return [make()() === make()(), new A().m() === new A().m(), [1, 2].map(() => t`q`).every((v, i, all) => v === all[0]), f(t) === f(t), f(t) === g(t)].join();",
  "tagged_templates_of_many_scripts": "const t = (s, ...v) => s.join(\"_\") + v; let wrong = 0; for (let i = 0; i < 400; i++) { if (eval(\"(() => t`x\" + i + \"${1}y`)()\") !== \"x\" + i + \"_y1\") wrong++; if (new Function(\"t\", \"return t`f\" + i + \"`\")(t) !== \"f\" + i) wrong++; } return wrong;",
  "an_assignment_pattern_keeps_its_functions_and_templates": "const t = (s) => s; let x, y; const out = [], seen = new Set(); for (let i = 0; i < 20; i++) { ([x = () => 1] = []); out.push(x()); ({ x = () => 2 } = {}); out.push(x()); ([y = t`a`] = []); seen.add(y); ({ y = t`b` } = {}); seen.add(y); } return [out.join(\"\"), seen.size, [...seen].join()].join(\"|\");"
};

// The text is only known when the program runs.
const suffix = process.argv.length > 100 ? "x" : "";
for (const [name, body] of Object.entries(cases)) {
  try {
    console.log(name, String(new Function(body + suffix)()));
  } catch (error: any) {
    console.log(name, `${error.name}: ${error.message}`);
  }
}
