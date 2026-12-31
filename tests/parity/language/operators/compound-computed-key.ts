"use strict";
// Compound assignment, ++/-- and logical assignment through a computed key.
const log: string[] = [];
function show(label: string, value: unknown) { console.log(label, JSON.stringify(value), log.splice(0).join(",")); }
function attempt(label: string, run: () => unknown, words = true) {
  try { show(label, run()); } catch (e: any) { console.log(label, words ? e.name + ": " + e.message : e.name, log.splice(0).join(",")); }
}
const keys = ["a", "b", "2", "01", "-1", "", "missing"];
function pick(i: number) { log.push("key" + i); return keys[i]; }

// Every operator on a plain object, string keys of several kinds.
const plain: Record<string, any> = { a: 1, b: "s", "2": 5, "01": 7, "-1": 9 };
for (let i = 0; i < keys.length; i++) {
  plain[keys[i]] += 1;
  plain[keys[i]] -= 0;
  plain[keys[i]] ??= "filled";
  plain[keys[i]] ||= "or";
  plain[keys[i]] &&= plain[keys[i]] + "!";
}
show("plain", plain);
const counts: Record<string, number> = {};
for (const w of "the cat the dog the end".split(" ")) counts[w] = (counts[w] ?? 0) + 1;
for (const w of "the cat a dog".split(" ")) counts[w] += 1;
for (const w of "the cat".split(" ")) { counts[w]++; ++counts[w]; counts[w + ""]--; }
show("counts", counts);
show("value of the expression", [plain[pick(2)] += "x", counts[keys[0]] ??= 4, counts[keys[0]]++, --counts[keys[0]]]);

// An object as the key: how often its conversion runs is the reference's rule.
const viaToString = { toString() { log.push("toString"); return "a"; } };
const viaPrimitive = { [Symbol.toPrimitive](hint: string) { log.push("prim:" + hint); return "b"; } };
const viaSymbol = { [Symbol.toPrimitive]() { log.push("sym"); return tag; } };
const tag = Symbol("tag");
const target: any = { a: 1, b: 2, [tag]: 3 };
const typed: { [k: string]: number } = target;
const some: any[] = [viaToString, viaPrimitive, viaSymbol, tag];
for (const k of some) {
  attempt("object key +=", () => { typed[k] += 1; return typed[k]; });
  attempt("object key ++", () => typed[k]++);
  attempt("object key ??=", () => typed[k] ??= 1);
}
show("target", [target.a, target.b, target[tag]]);
attempt("key conversion throws", () => { const bad: any = { toString() { log.push("bad"); throw new RangeError("no key"); } }; typed[bad] += (log.push("rhs"), 1); return 0; });
attempt("key gives no primitive", () => { const bad: any = { toString() { return {}; }, valueOf() { return {}; } }; typed[bad] += 1; return 0; });

// Numeric keys on arrays, typed arrays and plain objects.
const arr = [1, 2, 3];
const at: any[] = [0, "1", 2, 5, "name", -1, 1.5];
for (const k of at) { (arr as any)[k] += 1; (arr as any)[k] ??= 0; }
show("array", [arr.length, Object.entries(arr).map(String)]);
const bytes = new Uint8Array([250, 1, 2]);
for (const k of [0, 1, 7, "2"] as any[]) { bytes[k] += 10; bytes[k]++; }
show("typed array", [Array.from(bytes), Object.keys(bytes)]);
const table: Record<number, number> = {};
for (const k of [3, 1, 1, -2, 1e21, 0.5]) table[k] = (table[k] ?? 0) + 1;
for (const k of [3, 1, -2, 1e21, 0.5, 4]) table[k] += 2;
for (const k of [3, 1]) table[k]++;
show("numeric table", Object.entries(table).map(String));

// Accessors, own and inherited.
class Box {
  store = 1;
  get v() { log.push("get"); return this.store; }
  set v(x: number) { log.push("set" + x); this.store = x; }
  get only() { log.push("only"); return 4; }
}
const box: { [k: string]: any } = new Box() as any;
const names = ["v", "only", "store"];
attempt("setter +=", () => box[names[0]] += 5);
attempt("setter ++", () => box[names[0]]++);
attempt("setter ??= keeps", () => box[names[0]] ??= 9);
attempt("setter &&= runs", () => box[names[0]] &&= 9);
attempt("getter only +=", () => box[names[1]] += 1);
attempt("getter only ??= keeps", () => box[names[1]] ??= 1);
attempt("getter only ++", () => box[names[1]]++);
const child: { [k: string]: any } = Object.create(box);
attempt("inherited setter", () => { child[names[0]] += 1; return Object.keys(child); });
attempt("inherited data", () => { child[names[2]] += 1; return [Object.keys(child), child.store, box.store]; });

// Proxies: one read, one write, the key as given.
const seen: { [k: string]: any } = new Proxy({ a: 1 } as any, {
  get(t, k, r) { log.push("get:" + String(k)); return Reflect.get(t, k, r); },
  set(t, k, v, r) { log.push("set:" + String(k) + "=" + v); return k === "missing" ? false : Reflect.set(t, k, v, r); },
});
attempt("proxy +=", () => seen[keys[0]] += 1);
attempt("proxy ++", () => seen[keys[0]]++);
attempt("proxy ??=", () => seen[keys[0]] ??= 1);
attempt("proxy refuses", () => seen[keys[6]] ??= 1, false);

// Read-only, frozen, sealed and non-extensible.
const frozen: Record<string, number> = Object.freeze({ a: 1, "2": 1 }) as any;
attempt("frozen +=", () => frozen[keys[0]] += 1);
attempt("frozen index +=", () => frozen[keys[2]] += 1);
attempt("frozen ++", () => frozen[keys[0]]++);
attempt("frozen ??= keeps", () => frozen[keys[0]] ??= 1);
attempt("frozen adds", () => frozen[keys[1]] ??= 1);
const table3: Record<number, number> = Object.freeze({ 3: 1 }) as any;
for (const n of [3, 4]) {
  attempt("frozen number key +=", () => table3[n] += 1);
  attempt("frozen number key ++", () => table3[n]++);
  attempt("frozen number key statement", () => { table3[n] += 1; return 0; });
}
const readonly: Record<string, number> = Object.defineProperty({ b: 1 } as any, "a", { value: 1 });
attempt("readonly +=", () => readonly[keys[0]] += 1);
attempt("readonly neighbour", () => readonly[keys[1]] += 1);
const sealed: Record<string, number> = Object.seal({ a: 1 }) as any;
attempt("sealed", () => { sealed[keys[0]] += 1; return sealed; });
attempt("sealed adds", () => { sealed[keys[1]] += 1; return sealed; });
attempt("inherited readonly", () => { const o: Record<string, number> = Object.create(readonly); o[keys[0]] += 1; return o; });

// The right side changes the object, the variables or throws.
attempt("right side adds the key", () => { const o: Record<string, any> = {}; o[keys[0]] += (o.a = 5, "x"); return o; });
attempt("right side deletes the key", () => { const o: Record<string, any> = { a: 1, b: 2 }; o[keys[0]] += (delete o.a, 1); return o; });
attempt("right side freezes", () => { const o: Record<string, any> = { a: 1 }; o[keys[0]] += (Object.freeze(o), 1); return o; });
attempt("right side rebinds", () => { let o: Record<string, any> = { a: 1 }; const first = o; let k = keys[0]; o[k] += (o = { b: 1 }, k = "b", 1); return [first, o]; });
attempt("right side throws", () => { const o: Record<string, any> = { a: 1 }; try { o[pick(0)] += (() => { throw new Error("rhs"); })(); } catch (e: any) { log.push(e.message); } return o; });
attempt("right side collects", () => { const o: Record<string, any> = {}; for (let i = 0; i < 300; i++) { const k = "k" + (i % 7); o[k] ??= []; o[k + "s"] ??= ""; o[k + "s"] += "ab".repeat(i % 5) + i; } return [Object.keys(o).length, o.k3s.length]; });

// A null or undefined base: the key expression runs, its conversion and the right side do not.
for (const base of [null, undefined]) {
  const none: Record<string, number> = base as any;
  attempt("no base +=", () => none[pick(0)] += (log.push("rhs"), 1));
  attempt("no base object key", () => none[viaToString as any] += (log.push("rhs"), 1), false);
  attempt("no base ++", () => none[pick(0)]++);
  attempt("no base ??=", () => none[pick(0)] ??= 1);
}

// The other stores that name their target by a computed key.
attempt("pattern", () => { const o: Record<string, any> = {}; [o[keys[0]], o[keys[1]]] = [1, 2]; ({ x: o[keys[2]] } = { x: 3 }); return o; });
attempt("for-of target", () => { const o: Record<string, any> = {}; for (o[keys[0]] of [1, 2, 3]); return o; });
attempt("for-of target frozen", () => { for (frozen[keys[0]] of [1]); return 0; });
attempt("for-of target of null", () => { const none: Record<string, any> = null as any; for (none[keys[0]] of [1]); return 0; });
for (const base of [null, undefined]) {
  const none: Record<any, any> = base as any;
  const key = { toString() { log.push("converted"); return "a"; } };
  attempt("for-of target, object key", () => { for (none[key as any] of [1]); return 0; });
  attempt("for-in target, object key", () => { for (none[key as any] in { x: 1 }); return 0; });
  attempt("pattern target, object key", () => { [none[key as any]] = [1]; return 0; });
  attempt("store, object key", () => { none[key as any] = (log.push("value"), 1); return 0; });
  attempt("for-of target, symbol key", () => { for (none[Symbol("q") as any] of [1]); return 0; });
}

// Primitives as the base.
attempt("string base", () => { const s: any = "abc"; const t: { [k: string]: any } = s; t[keys[0]] += 1; return t; });
attempt("number base", () => { const t: { [k: string]: any } = 5 as any; t[keys[0]] ??= 1; return t; });

// super[k], functions and classes as the base.
class Base { get n() { log.push("super get"); return 1; } set n(v: number) { log.push("super set" + v); } }
class Derived extends Base { run(k: string) { super[k as "n"] += 2; super[k as "n"]++; return super[k as "n"] ??= 1; } }
attempt("super", () => new Derived().run("n"));
const fn: { [k: string]: any } = function f() {} as any;
attempt("function", () => { fn[keys[0]] ??= 1; fn[keys[0]] += 1; return fn[keys[0]]; });
attempt("function name", () => { fn[["name"][0]] += "x"; return 0; }, false);
const cls: { [k: string]: any } = class K { static a = 1; } as any;
attempt("class", () => { cls[keys[0]] += 1; cls[keys[0]]++; return cls[keys[0]]; });
const map: { [k: string]: any } = new Map() as any;
attempt("map", () => { map[keys[0]] ??= 1; map[keys[0]] += 1; return map[keys[0]]; });

// BigInt, strings, undefined and objects as the old value.
const mixed: Record<string, any> = { a: 1n, b: undefined, "2": { valueOf() { log.push("valueOf"); return 4; } } };
attempt("bigint", () => { mixed[keys[0]] += 2n; mixed[keys[0]]++; return String(mixed.a); });
attempt("bigint and number", () => { mixed[keys[0]] += 1; return 0; });
attempt("undefined", () => { mixed[keys[1]] += 1; return String(mixed.b); });
attempt("valueOf", () => mixed[keys[2]] += 1);

// Many keys, so that the object keeps them in a table.
const many: Record<string, number> = {};
const all: string[] = [];
for (let i = 0; i < 300; i++) all.push("key" + i * 7);
for (const k of all) many[k] = 1;
for (let i = 0; i < 3000; i++) { many[all[(i * 31) % 300]] += 1; many[all[(i * 7) % 300]]++; many[all[i % 300]] ||= 3; }
delete many.key7;
many[all[1]] ??= 0;
let sum = 0;
for (const k of all) sum += many[k];
show("table", [sum, Object.keys(many).length, Object.keys(many)[299]]);
const proto: Record<string, number> = Object.create(null);
for (const k of ["__proto", "constructor", "toString", "a"]) { proto[k] ??= 0; proto[k] += 1; }
show("no prototype", Object.entries(proto).map(String));
