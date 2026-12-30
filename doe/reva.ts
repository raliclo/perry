"use strict";
const log = (l: string, v: unknown) => console.log(l, JSON.stringify(v));
const att = (f: () => unknown) => { try { return f(); } catch (e) { return (e as Error).constructor.name; } };
function put(o: any, v: any) { o.p = v; o.q = v; o.r = v; return o; }
class C { a = 1; put(v: any) { const s: any = this; s.p = v; s.q = v; s.r = v; return s; } }
class D extends C { b = 2; }
const vals: any[] = [1, 1.5, NaN, -0, Infinity, "s", "a long enough heap string", null, undefined, true, { x: 1 }, [1], 10n];
const ty = (v: any) => (typeof v === "bigint" ? "big" : Object.is(v, -0) ? "-0" : String(v));
for (const v of vals) for (const o of [put({}, v), new C().put(v), new D().put(v)]) log("val", [Object.keys(o), ty(o.p), ty(o.q), ty(o.r)]);
const sy = Symbol("z"); const so = put({}, sy); log("sym", [so.p === sy, so.r === sy]);
// user code between the stores of one run
function between(o: any, f: (o: any) => any) { o.p = 1; o.q = f(o); o.r = 3; return o; }
const acts: [string, (o: any) => any][] = [
  ["freeze", (o) => { Object.freeze(o); return 2; }], ["seal", (o) => { Object.seal(o); return 2; }],
  ["prevent", (o) => { Object.preventExtensions(o); return 2; }], ["r first", (o) => { o.r = 0; return 2; }],
  ["del p", (o) => { delete o.p; return 2; }], ["proto", (o) => { Object.setPrototypeOf(o, { set r(v: any) { log("setter", v); } }); return 2; }],
  ["proto ro", (o) => { Object.setPrototypeOf(o, Object.freeze({ q: 9 })); return 2; }],
  ["defq", (o) => { Object.defineProperty(o, "q", { value: 7, configurable: true }); return 2; }],
  ["asproto", (o) => { (globalThis as any).kid = Object.create(o); return 2; }],
  ["objproto", (_) => { Object.defineProperty(Object.prototype, "r", { set(v) { log("OP", v); }, configurable: true }); return 2; }],
];
for (let i = 0; i < 2; i++) for (const [n, f] of acts) for (const mk of [() => ({}), () => new D()] as any[]) {
  const o = mk(); log(n, [att(() => { between(o, f); return 0; }), Object.getOwnPropertyDescriptors(o)]);
  delete (Object.prototype as any).r;
}
// valueOf in the operand
function conv(o: any, x: any) { o.p = 1; o.q = x + 1; o.r = +x; return o; }
const oc: any = {}; log("conv", [att(() => conv(oc, { valueOf() { Object.freeze(oc); return 1; } })), oc]);
// class prototype setter added later, and removed, and a prototype object replaced key
const late = () => Object.keys(new C().put(1));
log("late0", late()); Object.defineProperty(C.prototype, "q", { get() { return 5; }, configurable: true }); log("late1", att(late));
delete (C.prototype as any).q; log("late2", late());
Object.defineProperty(C.prototype, "q", { value: 1, writable: false, configurable: true }); log("late3", att(late)); delete (C.prototype as any).q;
Object.setPrototypeOf(C.prototype, new Proxy({}, { set(t, k, v, r) { log("trap", String(k)); return Reflect.set(t, k, v, r); } })); log("late4", att(late));
Object.setPrototypeOf(C.prototype, null); log("late5", late());
// define on class fields
class F { p = 1; constructor() { Object.defineProperty(this, "q", { value: 2, enumerable: false, writable: true, configurable: true }); (this as any).r = 3; (this as any).q = 4; } }
log("F", [Object.keys(new F()), (new F() as any).q]);
class G { constructor(x: boolean) { if (x) (this as any).q = 1; (this as any).p = 2; (this as any).q = 3; } }
log("G", [Object.keys(new G(true)), Object.keys(new G(false))]);
// method names as own keys
class M { hi() { return "proto"; } own() { (this as any).hi = () => "own"; return this; } }
const m: any = new M(); log("M", [m.hi(), m.own().hi(), Object.keys(m)]);
