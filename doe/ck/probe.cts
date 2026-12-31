// Not a parity case: which strictness copies of a body made by the compiler keep.
const f: any = Object.freeze({ a: 1 }); const K = ["a"];
const t = (n: string, r: () => unknown) => { try { console.log(n, String(r())); } catch (e: any) { console.log(n, e.message); } };
class A { v: any; constructor(o: any) { o.a = 2; this.v = 1; } }
class B { v: any; constructor(o: any, k: string) { o[k] += 1; this.v = 1; } }
class C { v = 1; put(o: any) { o.a = 2; return this.v; } static put(o: any) { o.a = 2; return 1; } get g() { f.a = 2; return this.v; } set s(o: any) { o.a = 3; } }
class D extends A { constructor(o: any) { super(o); } }
t("ctor named", () => new A(f).v); t("ctor keyed", () => new B(f, K[0]).v); t("ctor super", () => new D(f).v);
t("method", () => { const c = new C(); return c.put(f); }); t("static", () => C.put(f));
t("getter", () => { const c = new C(); return c.g; }); t("setter", () => { const c = new C(); c.s = f; return 1; });
t("iife", () => (function (o: any) { "use strict"; o.a = 2; return 1; })(f)); t("iife sloppy", () => { "use strict"; return ((o: any) => { return 1; })(f); });
t("callback", () => { let n = 0; [1, 2].forEach(function (x) { "use strict"; f.a = x; n++; }); return n; });
t("literal method", () => { const o = { put(p: any) { "use strict"; p.a = 2; return 1; } }; return o.put(f); });
