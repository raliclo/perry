// `in` and Reflect.has on an exotic receiver whose [[Prototype]] was replaced
// are [[HasProperty]]: a Proxy prototype answers through `has` (never `get`),
// and an inherited `undefined` is present (#16409).
function mk(tag: string) {
  const log: string[] = [];
  const p = new Proxy({}, {
    has(t, k) { log.push("has"); return true; },
    get(t, k) { log.push("get"); return 7; },
  });
  return { p, log, tag };
}
function check(name: string, make: (p: object) => object) {
  const m = mk(name);
  const o = make(m.p);
  const r = Reflect.has(o, "zz");
  const i = "zz" in o;
  console.log(name, r, i, m.log.join(","));
}
check("plain2", (p) => Object.create(Object.create(p)));
check("array", (p) => Object.setPrototypeOf([1], p));
check("func", (p) => Object.setPrototypeOf(function () {}, p));
class C { a = 1; }
check("inst", (p) => Object.setPrototypeOf(new C(), p));
check("map", (p) => Object.setPrototypeOf(new Map(), p));
check("date", (p) => Object.setPrototypeOf(new Date(), p));
check("err", (p) => Object.setPrototypeOf(new Error("x"), p));
check("regexp", (p) => Object.setPrototypeOf(/a/, p));
check("arrow", (p) => Object.setPrototypeOf(() => 1, p));
function undef(name: string, make: (p: object) => object) {
  const proto: any = { u: undefined };
  const o = make(proto);
  console.log(name, Reflect.has(o, "u"), "u" in o);
}
undef("u-array", (p) => Object.setPrototypeOf([1], p));
undef("u-func", (p) => Object.setPrototypeOf(function () {}, p));
undef("u-inst", (p) => Object.setPrototypeOf(new C(), p));
undef("u-map", (p) => Object.setPrototypeOf(new Map(), p));
undef("u-date", (p) => Object.setPrototypeOf(new Date(), p));
undef("u-err", (p) => Object.setPrototypeOf(new Error("x"), p));
undef("u-regexp", (p) => Object.setPrototypeOf(/a/, p));
class D {} (D.prototype as any).u = undefined;
console.log("u-class-proto", Reflect.has(new D(), "u"), "u" in new D());
const g: any = {}; Object.defineProperty(g, "acc", { get() { console.log("getter ran"); return undefined; } });
console.log("acc", Reflect.has(Object.create(g), "acc"));
const proxyLog: string[] = [];
const viaProxy = new Proxy({}, {
  has(t, k) { proxyLog.push("has:" + String(k)); return k === "cause"; },
  get(t, k) { proxyLog.push("get:" + String(k)); return "c"; },
});
const e = new Error("m", Object.create(viaProxy));
console.log(Object.hasOwn(e, "cause"), proxyLog.join(","));
const inheritedUndefined = new Error("m", Object.create({ cause: undefined }));
console.log(Object.hasOwn(inheritedUndefined, "cause"), inheritedUndefined.cause);
// A miss asks a Proxy prototype's `has` trap once per Reflect.has / `in`,
// not again for every level after the receiver's own [[HasProperty]] walk.
function miss(name: string, make: (p: object) => object) {
  let calls = 0;
  const p = new Proxy({}, { has() { calls++; return false; } });
  const o = make(p);
  const r = Reflect.has(o, "zz");
  const afterReflect = calls;
  const i = "zz" in o;
  console.log("miss-" + name, r, i, afterReflect, calls - afterReflect);
}
miss("plain", (p) => Object.create(p));
miss("plain2", (p) => Object.create(Object.create(p)));
miss("array", (p) => Object.setPrototypeOf([1], p));
miss("func", (p) => Object.setPrototypeOf(function () {}, p));
miss("func2", (p) => Object.setPrototypeOf(function () {}, Object.create(p)));
miss("inst", (p) => Object.setPrototypeOf(new C(), p));
miss("map", (p) => Object.setPrototypeOf(new Map(), p));
miss("err", (p) => Object.setPrototypeOf(new Error("x"), p));
