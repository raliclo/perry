//! An array binding pattern of `const` identifiers on the web target: one
//! `rt_arrayRecordTake` bridge for a plain array, the record's own steps otherwise.

use super::*;

// A plain array takes one bridge per pattern, with or without a hole or a rest element.
// A `Set` takes the same bridge, which declines it, and then the iterator protocol. The
// program runs from a timer, after `after_boot` has wrapped the bridges.
#[test]
fn a_const_array_pattern_on_a_plain_array_is_one_bridge() {
    assert_eq!(
        run_web_source_then(
            r#"
function take(a: any) { const [x, , z] = a; const [p, ...r] = a; return x + z + p + r.length; }
setTimeout(() => {
  const counts: any = (globalThis as any).counts;
  console.log(take([4, 5, 6]), counts());
  console.log(take(new Set([4, 5, 6])), counts());
}, 0);
"#,
            r#"
let seen = {};
for (const k of ["rt_arrayRecordTake", "rt_arrayRecordLength", "rt_getIterator"]) {
  const f = __memDispatch[k];
  __memDispatch[k] = (...a) => { seen[k] = (seen[k] || 0) + 1; return f(...a); };
}
// The id-indexed dispatch cache was built at boot; rebuild it so it calls the wrappers.
if (typeof __buildMemDispatchCache === "function") __buildMemDispatchCache();
globalThis.counts = () => {
  const s = Object.keys(seen).sort().map((k) => k + ":" + seen[k]).join(" ");
  seen = {};
  return s;
};
"#
        ),
        "16 rt_arrayRecordTake:2\n16 rt_arrayRecordTake:2 rt_getIterator:2"
    );
}

// Plain arrays (short, long, holes, rest, an inherited element, a getter that shortens
// the array), strings, `Set`, `Map` entries, generators, nullish sources and object
// patterns. Expected output is Node's.
#[test]
fn const_array_patterns_match_node() {
    assert_eq!(
        run_web_source(r#"
function show(label: string, v: any): void { console.log(label + ": " + JSON.stringify(v)); }
{ const a = [1, 2, 3]; const [x, , z] = a; show("short", [x, z]); }
{ const a = [1]; const [x, y, z] = a; show("tooShort", [x, y === undefined, z === undefined]); }
{ const a: number[] = []; for (let i = 0; i < 50; i++) a.push(i * 2); const [p, q, , r] = a; show("long", [p, q, r]); }
{ const a = [1, , 3]; const [x, y, z] = a; show("hole", [x, y === undefined, z]); }
{ const a = [1, 2, 3, 4]; const [x, ...rest] = a; show("rest", [x, rest]); }
{ const a = [1]; const [x, ...rest] = a; show("restEmpty", [x, rest]); }
{ const a = [1, , 3]; const [...rest] = a; show("restHole", rest.length + ":" + (1 in rest)); }
{ (Array.prototype as any)[1] = "inh"; const a = [1, , 3]; const [x, y, z] = a; show("holeInherited", [x, y, z]); delete (Array.prototype as any)[1]; }
{ const log: string[] = []; const a: any[] = [1, 2, 3, 4];
  Object.defineProperty(a, 1, { get() { log.push("get1"); a.length = 2; return "two"; }, configurable: true });
  const [w, x, y, z] = a; show("ownGetterShrinks", [w, x, y === undefined, z === undefined, log]); }
{ const s = "héllo"; const [c0, c1, ...cr] = s; show("string", [c0, c1, cr]); }
{ const st = new Set([7, 8, 9]); const [x, , z] = st; show("set", [x, z]); }
{ const m = new Map<string, number>([["a", 1], ["b", 2]]); const [[k0, v0], second] = m; show("map", [k0, v0, second]); }
{ const log: string[] = [];
  function* g() { try { log.push("y1"); yield 1; log.push("y2"); yield 2; log.push("y3"); yield 3; } finally { log.push("fin"); } }
  const [a, b] = g(); show("generatorReturn", [a, b, log]); }
{ function* g() { yield 1; yield 2; yield 3; } const [a, ...r] = g(); show("generatorRest", [a, r]); }
{ try { const v: any = null; const [x] = v; show("null", x); } catch (e) { show("null", (e as any) instanceof TypeError); } }
{ try { const v: any = undefined; const [x] = v; show("undefined", x); } catch (e) { show("undefined", (e as any) instanceof TypeError); } }
{ const o: any = { a: 1, b: 2, c: 3 }; const { a, b } = o; show("object", [a, b]); }
{ try { const o: any = null; const { a } = o; show("objectNull", a); } catch (e) { show("objectNull", (e as any) instanceof TypeError); } }
{ try { const o: any = undefined; const { a } = o; show("objectUndefined", a); } catch (e) { show("objectUndefined", (e as any) instanceof TypeError); } }
{ const a: number[] = []; a[5] = 5; const [p, , , , , q, r] = a; show("sparse", [p === undefined, q, r === undefined]); }
{ const ta = new Int32Array([3, 4, 5]); const [p, , q] = ta; show("typedArray", [p, q]); }
{ let s = 0; const srcs: any[] = [[1, 2], new Set([3, 4]), "56", [7]]; for (const src of srcs) { const [p, q] = src; s += Number(p) + (q === undefined ? 0 : Number(q)); } show("mixedSources", s); }
{ let s = 0; for (const [k, v] of [[1, 2], [3, 4]]) s += k * v; show("forOf", s); }
"#),
        "short: [1,3]\ntooShort: [1,true,true]\nlong: [0,2,6]\nhole: [1,true,3]\nrest: [1,[2,3,4]]\nrestEmpty: [1,[]]\nrestHole: \"3:true\"\nholeInherited: [1,\"inh\",3]\nownGetterShrinks: [1,\"two\",true,true,[\"get1\"]]\nstring: [\"h\",\"é\",[\"l\",\"l\",\"o\"]]\nset: [7,9]\nmap: [\"a\",1,[\"b\",2]]\ngeneratorReturn: [1,2,[\"y1\",\"y2\",\"fin\"]]\ngeneratorRest: [1,[2,3]]\nnull: true\nundefined: true\nobject: [1,2]\nobjectNull: true\nobjectUndefined: true\nsparse: [true,5,true]\ntypedArray: [3,5]\nmixedSources: 28\nforOf: 14"
    );
}

/// Patches the program can apply to the intrinsics array destructuring consults.
const PATCHES: &str = r#"
const AIP = Object.getPrototypeOf([][Symbol.iterator]());
const values = Array.prototype[Symbol.iterator];
const next = AIP.next;
const log = [];
globalThis.patches = {
  addReturn() { AIP.return = function () { log.push("return"); return {}; }; },
  dropReturn() { delete AIP.return; },
  patchIterator() { Array.prototype[Symbol.iterator] = function () { if (this[0] === 7) log.push("iterator"); return values.call(this); }; },
  restoreIterator() { Array.prototype[Symbol.iterator] = values; },
  patchNext() { AIP.next = function () { if (log.length < 9) log.push("next"); return next.call(this); }; },
  restoreNext() { AIP.next = next; },
  sub() { class Sub extends Array {} Sub.prototype[Symbol.iterator] = function* () { yield "sub"; }; return Sub.of(1); },
  log() { const s = log.join(","); log.length = 0; return s; },
};
"#;

// `return` on %ArrayIteratorPrototype% closes a pattern that stops early, and only that
// one. A patched `Array.prototype[Symbol.iterator]` or `%ArrayIteratorPrototype%.next`,
// or a subclass with its own iterator, runs the iterator protocol.
#[test]
fn const_array_patterns_honour_patched_array_iteration() {
    assert_eq!(
        run_web_source_with_dom(
            r#"
const P: any = (globalThis as any).patches;
function one(a: any) { const [x] = a; return x; }
function four(a: any) { const [p, , , s] = a; return String(p) + String(s); }
P.addReturn();
console.log(one([1, 2, 3]), four([1, 2, 3]), P.log());
P.dropReturn();
P.patchIterator();
console.log(one([7, 8]), P.log().includes("iterator"));
P.restoreIterator();
P.patchNext();
console.log(one([5]), P.log().includes("next"));
P.restoreNext();
P.log();
console.log(one(P.sub()), one([9, 8]));
"#,
            &format!("{STUB_DOM}{PATCHES}"),
            "",
        ),
        "1 1undefined return\n7 true\n5 true\nsub 9"
    );
}
