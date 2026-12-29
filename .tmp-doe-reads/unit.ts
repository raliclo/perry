// one case per process: unit CASE [N]. Prints a checksum; the count is read from outside.
import { EventEmitter } from "node:events";
import { createServer, get } from "node:http";
const which = process.argv[2] ?? "all";
const N = Number(process.argv[3] ?? 200000);
const run: Record<string, (n: number) => unknown> = {};
// The receiver comes out of an array, so that the compiler does not know its type.
const held: any[] = [];
const any = (v: any): any => { held.push(v); return held.pop(); };
run.none = (n) => { let s = 0; for (let i = 0; i < n; i++) s += i & 3; return s; };
run.data = (n) => { const o = any({ a: 1, b: 2 }); let s = 0; for (let i = 0; i < n; i++) s += o.b; return s; };
run.urlPathname = (n) => { const u = any(new URL("http://h.example:81/a/b?c=1#d")); let s = 0; for (let i = 0; i < n; i++) s += u.pathname.length; return s; };
run.urlSearch = (n) => { const u = any(new URL("http://h.example:81/a/b?c=1#d")); let s = 0; for (let i = 0; i < n; i++) s += u.search.length; return s; };
run.urlHref = (n) => { const u = any(new URL("http://h.example:81/a/b?c=1#d")); let s = 0; for (let i = 0; i < n; i++) s += u.href.length; return s; };
run.urlParams = (n) => { const u = any(new URL("http://h.example:81/a/b?c=1#d")); let s = 0; for (let i = 0; i < n; i++) s += u.searchParams === null ? 0 : 1; return s; };
run.reqHeaders = (n) => { const r = any(new Request("http://h.example/")); let s = 0; for (let i = 0; i < n; i++) s += r.headers === null ? 0 : 1; return s; };
run.reqUrl = (n) => { const r = any(new Request("http://h.example/")); let s = 0; for (let i = 0; i < n; i++) s += r.url.length; return s; };
run.missFn = (n) => { const f = any(function foo() {}); let s = 0; for (let i = 0; i < n; i++) s += f.$$typeof === undefined ? 1 : 0; return s; };
run.missArrow = (n) => { const f = any(() => 1); let s = 0; for (let i = 0; i < n; i++) s += f.defaultProps === undefined ? 1 : 0; return s; };
run.missClass = (n) => { class A { x = 1; } const f = any(A); let s = 0; for (let i = 0; i < n; i++) s += f.getDerived === undefined ? 1 : 0; return s; };
run.missSubclass = (n) => { class A { x = 1; } class B extends A {} class C extends B {} const f = any(C); let s = 0; for (let i = 0; i < n; i++) s += f.getDerived === undefined ? 1 : 0; return s; };
run.fnOwn = (n) => { const f = any(function foo() {}); f.displayName = "x"; let s = 0; for (let i = 0; i < n; i++) s += f.displayName.length; return s; };
run.fnName = (n) => { const f = any(function foo() {}); let s = 0; for (let i = 0; i < n; i++) s += f.name.length; return s; };
run.missMap = (n) => { const m = any(new Map()); let s = 0; for (let i = 0; i < n; i++) s += m.then === undefined ? 1 : 0; return s; };
run.missObj = (n) => { const m = any({ a: 1 }); let s = 0; for (let i = 0; i < n; i++) s += m.then === undefined ? 1 : 0; return s; };
run.missPromise = (n) => { const m = any(Promise.resolve(1)); let s = 0; for (let i = 0; i < n; i++) s += m.status === undefined ? 1 : 0; return s; };
run.promiseThen = (n) => { const m = any(Promise.resolve(1)); let s = 0; for (let i = 0; i < n; i++) s += m.then === undefined ? 0 : 1; return s; };
run.proxyNoTrap = (n) => { const p = any(new Proxy({ a: 1 } as any, {})); let s = 0; for (let i = 0; i < n; i++) s += p.a; return s; };
run.proxyMiss = (n) => { const p = any(new Proxy({ a: 1 } as any, {})); let s = 0; for (let i = 0; i < n; i++) s += p.zz === undefined ? 1 : 0; return s; };
run.proxyTrap = (n) => { const p = any(new Proxy({ a: 1 } as any, { get(t, k, r) { return Reflect.get(t, k, r); } })); let s = 0; for (let i = 0; i < n; i++) s += p.a; return s; };
run.emitterNew = (n) => { let s = 0; for (let i = 0; i < n; i++) { const e = any(new EventEmitter()); s += e._events === undefined ? 0 : 1; } return s; };
run.emitterOnly = (n) => { let s = 0; for (let i = 0; i < n; i++) { const e = any(new EventEmitter()); s += e === null ? 0 : 1; } return s; };
run.getter = (n) => { const o = any({ get x() { return 2; } }); let s = 0; for (let i = 0; i < n; i++) s += o.x; return s; };
if (which === "http") {
  const srv = createServer((req, res) => { const a = any(req), b = any(res); let s = 0;
    for (const f of [() => { let q = 0; for (let i = 0; i < N; i++) q += a.headers === null ? 0 : 1; return q; }, () => { let q = 0; for (let i = 0; i < N; i++) q += b.headersSent ? 1 : 0; return q; }]) if (process.argv[4] === undefined || Number(process.argv[4]) === s++) f();
    res.end("ok"); });
  srv.listen(0, () => get({ port: any(srv.address()).port }, (r) => { r.resume(); r.on("end", () => { console.log("http ok"); srv.close(); }); }));
} else if (which === "all") { for (const k of Object.keys(run)) console.log(k, run[k](50)); }
else console.log(which, run[which](N));
