// What the factors could break: every line must equal Node's.
import { Worker, isMainThread, parentPort } from "node:worker_threads";
const any = (v: any): any => v;
const out: string[] = [];
const p = (...a: unknown[]) => out.push(a.map((x) => String(x)).join(" "));
const t = (n: string, f: () => unknown) => { try { p(n, f()); } catch (e) { p(n, "throws", any(e).name); } };
const path = (o: any) => o.pathname, zz = (o: any) => o.zz, foo = (o: any) => o.foo, size = (o: any) => o.size, thenOf = (o: any) => o.then, hs = (o: any) => o.headers;
function urls() {
  const u = any(new URL("http://h.example/a?b#c"));
  for (let i = 0; i < 3; i++) p("url", path(u));
  const d = Object.getOwnPropertyDescriptor(URL.prototype, "pathname")!;
  Object.defineProperty(URL.prototype, "pathname", { configurable: true, enumerable: true, get() { return "new " + d.get!.call(this); } });
  p("replaced", path(u), path(u));
  Object.defineProperty(URL.prototype, "pathname", { configurable: true, enumerable: true, writable: true, value: "data" });
  p("data", path(u), path(u));
  delete (URL.prototype as any).pathname; p("deleted", path(u), path(u));
  Object.defineProperty(URL.prototype, "pathname", d); p("back", path(u), path(u));
  Object.defineProperty(u, "pathname", { configurable: true, value: "own" }); p("own", path(u), path(new URL("http://h.example/z")));
  delete u.pathname; p("own gone", path(u));
  class V extends URL { get pathname() { return "sub " + super.pathname; } }
  class W extends URL {}
  p("subclass", path(new V("http://h.example/q")), path(new W("http://h.example/w")), path(new W("http://h.example/w2")));
  const w = any(new W("http://h.example/w3")); path(w); Object.setPrototypeOf(w, { get pathname() { return "other"; } }); p("relinked", path(w));
  t("plain receiver", () => path(Object.create(URL.prototype)));
  t("proxy of url", () => path(new Proxy(new URL("http://h.example/p"), {})));
  const r = any(new Request("http://h.example/", { headers: { a: "1" } })); p("request", hs(r).get("a"), hs(r) === hs(r));
}
function getters() {
  let n = 0; const o = any({ get foo() { return ++n; } }); p("getter", foo(o), foo(o), foo(o));
  Object.defineProperty(o, "foo", { configurable: true, get() { return "second"; } }); p("getter 2", foo(o), foo(o));
  Object.defineProperty(o, "foo", { configurable: true, set() {}, get: undefined }); p("setter only", foo(o), foo(o));
  delete o.foo; p("getter gone", foo(o));
  class A { get foo() { return "A " + this.constructor.name; } } class B extends A {} class C extends B {}
  p("chain", foo(new C()), foo(new C()), foo(new B())); const c = any(new C()); foo(c);
  Object.defineProperty(B.prototype, "foo", { configurable: true, get() { return "between"; } }); p("between", foo(c), foo(new B()), foo(new A()));
  delete (B.prototype as any).foo; p("between gone", foo(c)); c.other = 1; p("grown", foo(c));
  const many = Array.from({ length: 600 }, (_, i) => { const x: any = {}; x["k" + i] = i; Object.defineProperty(x, "foo", { get() { return i; } }); return x; });
  let sum = 0; for (let k = 0; k < 3; k++) for (const x of many) sum += foo(x); p("many layouts", sum);
  t("getter throws", () => foo({ get foo() { throw new RangeError("x"); } }));
  const self = any({ get foo() { return this === self; } }); p("receiver", foo(self), foo(Object.create(self)));
  class S { static get foo() { return this.name; } } class S2 extends S {} p("static getter", foo(S), foo(S2), foo(S2));
}
function absent() {
  const m = any(new Map([[1, 2]])), s = any(new Set([1])), pr = any(Promise.resolve(1)), d = any(new Date(0));
  for (const [n, o] of [["map", m], ["set", s], ["promise", pr], ["date", d]] as const) {
    p(n, zz(o), zz(o), thenOf(o) === undefined, size(o), o.constructor.name, typeof o.hasOwnProperty, typeof o.toString, o.length, o.name, o.status);
    o.zz = "own"; p(n, "own", zz(o)); delete o.zz; p(n, "own gone", zz(o)); o.zz = undefined; p(n, "own undefined", zz(o), "zz" in o); delete o.zz;
  }
  (Map.prototype as any).zz = "map proto"; p("on the prototype", zz(m), zz(s)); delete (Map.prototype as any).zz; p("off", zz(m));
  Object.defineProperty(Promise.prototype, "zz", { configurable: true, get() { return this === pr; } }); p("getter on Promise.prototype", zz(pr)); delete (Promise.prototype as any).zz;
  p("off", zz(m), zz(s), zz(pr), zz(d), zz(class {}), zz(() => 1), zz(new Proxy({}, {})));
  class M extends Map { get zz() { return "sub"; } } class M2 extends Map {} p("subclass", zz(new M()), zz(new M2()), size(new M2([[1, 1]])));
  const r = any(new Map()); Object.setPrototypeOf(r, { zz: "linked" }); p("relinked", zz(r), size(r)); Object.setPrototypeOf(r, null); p("null", zz(r), r.get);
  class A { static foo = 1; static bar() {} m() {} } class B extends A {} class C extends B { static own = 2; } const c = any(C);
  p("class", foo(C), zz(C), zz(A), typeof c.bar, c.m, c.name, c.length, typeof c.call, typeof c.toString, c.own, any(A).own);
  any(A).zz = "A"; p("parent gains", zz(C), zz(B)); delete any(A).zz; p("parent loses", zz(C)); delete any(A).foo; p("static gone", foo(C));
  Object.setPrototypeOf(A, { zz: "moved", foo: "moved foo" }); p("class relinked", zz(C), foo(B), foo(A)); Object.setPrototypeOf(A, null); p("class null", zz(C), any(A).call);
  function Old(this: any) {} any(Old).zz = "old"; class N extends any(Old) {} p("extends function", zz(N), foo(N));
  class PX extends any(new Proxy(class { static q = 1; }, { get(t, k, r) { return k === "zz" ? "trap" : Reflect.get(t, k, r); } })) {} p("extends proxy", zz(PX), foo(PX));
  t("caller", () => any(class {}).caller); t("arguments", () => any(class {}).arguments); p("private name", any(class { static #x = 1; })["#x"]);
}
function proxies() {
  const target = any({ foo: 1, get zz() { return this === px; } }); const h: any = {}; const px: any = new Proxy(target, h);
  p("forward", foo(px), foo(px), zz(px), px.none, px.toString === Object.prototype.toString, px["foo"], px[Symbol.iterator]);
  h.get = (_t: any, k: any) => "trap " + String(k); p("trap added", foo(px), zz(px)); h.get = undefined; p("trap undefined", foo(px)); h.get = null; p("trap null", foo(px));
  delete h.get; p("trap gone", foo(px)); Object.defineProperty(h, "get", { configurable: true, get() { return () => "from a getter"; } }); p("trap by getter", foo(px)); delete h.get;
  Object.setPrototypeOf(h, { get: () => "inherited trap" }); p("inherited trap", foo(px)); Object.setPrototypeOf(h, Object.prototype); p("off", foo(px));
  p("handler is a proxy", foo(new Proxy(target, new Proxy({ get: () => "inner" }, {}))), foo(new Proxy(target, new Proxy({}, {}))));
  p("proxy of proxy", foo(new Proxy(px, {})), zz(new Proxy(px, {}))); const f = any(new Proxy(function g(a: any) {}, {})); p("function", f.name, f.length, typeof f.call, typeof f.bind, f.none);
  const a = any(new Proxy([1, 2], {})); p("array", a.length, a[1], a.none, typeof a.map); const m = any(new Proxy(new Map(), {})); t("map size", () => m.size); p("map none", m.none, typeof m.get);
  const cl = any(new Proxy(class { static foo = 3; }, {})); p("class", foo(cl), cl.none); class Sub { v = 1; get w() { return this.v; } } const sp = any(new Proxy(new Sub(), {})); p("instance", sp.v, sp.w, sp.constructor.name);
  const rv = Proxy.revocable({ foo: 1 }, {}); p("revocable", foo(rv.proxy)); rv.revoke(); t("revoked", () => foo(rv.proxy));
  const fz = Object.freeze({ foo: 1 }); t("invariant", () => foo(new Proxy(fz, { get: () => 2 }))); const kid = Object.create(px); p("on the prototype chain", foo(kid), zz(kid));
}
function all() {
  for (const f of [urls, getters, absent, proxies, absent, proxies, getters]) try { f(); } catch (e) { p(f.name, "stopped:", any(e).message); }
  return out.join("\n");
}
if (isMainThread) {
  console.log(all()); out.length = 0;
  const w = new Worker(new URL(import.meta.url)); w.on("message", (m) => console.log("worker\n" + m)); w.on("error", (e) => console.log("worker error", e.message));
} else parentPort!.postMessage(all());
