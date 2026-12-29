// Methods of ordinary objects whose names are also String methods, and spread
// calls of methods.
const any = (x) => [x][0];
const log = (...a) => console.log(...a);
const tryIt = (name, f) => { try { log(name, f()); } catch (e) { log(name, e.name, e.message); } };
const text = (r) => r.normalize("NFC"), hit = (r, x) => r.match(x), str = (r) => r.toString(), sub = (r) => r.substring(1, 2);
class N { constructor(k) { this.k = k; } normalize(x) { return this.k + x; } match(x) { return x === this.k; } toString() { return "N" + this.k; } }
class M extends N { normalize(x) { return "M" + super.normalize(x); } }
const plain = { k: 1, normalize(x) { return this.k + x; }, match: (x) => typeof x, substring(...a) { return a.length; } };
let s = 0;
for (let n = 0; n < 2000; n++) s += text(new N(n)).length + text(plain).length + hit(new M(n), n) + str(new M(n)).length + sub(plain) + text("ab").length + hit("ab", /b/).length;
log(s);
tryIt("super", () => text(new M(3))); tryIt("string", () => text("e\u0301").length);
tryIt("missing", () => text({})); tryIt("missing, null proto", () => str(Object.create(null))); tryIt("null", () => text(null)); tryIt("undefined", () => hit(undefined, 1)); tryIt("number", () => sub(5));
tryIt("not callable", () => text({ normalize: 5 })); tryIt("array", () => str([1, [2]])); tryIt("function", () => str(function f() { return 1; })); tryIt("date", () => str(new Date(NaN))); tryIt("regexp", () => str(/a/g)); tryIt("symbol", () => str(Symbol("q")));
tryIt("object", () => str({})); tryIt("map", () => str(new Map())); tryIt("class", () => str(class Q {})); tryIt("error", () => str(new TypeError("m")));
let reads = 0;
const g = { get normalize() { reads++; return function (x) { return [this === g, x, reads].join(); }; } };
tryIt("getter", () => text(g)); tryIt("getter on the chain", () => text(Object.create(g))); tryIt("getter throws", () => text({ get normalize() { throw new RangeError("get"); } }));
tryIt("proxy", () => text(new Proxy(plain, { get: (t, k, r) => (k === "normalize" ? (x) => "trap " + x + (r !== t) : t[k]) })));
tryIt("proxy on the chain", () => text(Object.create(new Proxy({}, { get: (t, k) => () => "chain " + String(k) }))));
const swap = N.prototype.normalize; N.prototype.normalize = () => "replaced"; tryIt("replaced", () => text(new N(1))); tryIt("super replaced", () => text(new M(1)));
delete N.prototype.normalize; tryIt("deleted", () => text(new N(1))); N.prototype.normalize = swap; tryIt("restored", () => text(new N(1)));
const o = new N(5); o.normalize = () => "own"; tryIt("own", () => text(o)); delete o.normalize; tryIt("own deleted", () => text(o));
Object.setPrototypeOf(o, { normalize: () => "relinked" }); tryIt("relinked", () => text(o));
const lit = { normalize: String.prototype.normalize, toString() { return "from toString"; } }; tryIt("borrowed", () => text({ ...lit, normalize: String.prototype.toUpperCase }));
const bound = { normalize: function (x) { return this.q + x; }.bind({ q: "bound " }) }; tryIt("bound", () => text(bound));
tryIt("async", () => text({ async normalize() {} }) instanceof Promise); tryIt("generator", () => text({ *normalize(x) { yield x; } }).next().value); tryIt("class value", () => text({ normalize: class A {} }));
tryIt("rest", () => text({ normalize: (...r) => r.length })); tryIt("arguments", () => text({ normalize() { return arguments.length; } })); tryIt("default", () => text({ normalize(a, b = 7) { return a + b; } }));
tryIt("throws", () => text({ normalize() { throw new Error("body"); } }));

log("-- spread");
const f = any({ q: "q", m(a, b, ...r) { return [this.q, a, b, r.length, arguments.length].join(); }, two(a, b) { return [this && this.q, a, b].join(); }, arrow: (a) => a, get got() { return function (...a) { return [this === f, a.length].join(); }; }, no: 4 });
const wrap = (name) => (...a) => f[name](...a), opt = (name) => (...a) => f[name]?.(...a);
for (const a of [[], [1], [1, 2, 3], [, 2], [undefined, null], Array.from({ length: 16 }, (_, n) => n), Array.from({ length: 17 }, (_, n) => n), Array.from({ length: 300 }, (_, n) => n)]) for (const k of ["m", "two", "arrow", "got"]) tryIt(k + " " + a.length, () => [wrap(k)(...a), opt(k)(...a), f[k](0, ...a, "z"), f.two(...a, ...a)].join("|"));
tryIt("not callable", () => f.no(...[1])); tryIt("missing", () => f.nosuch(...[1])); tryIt("optional missing", () => f.nosuch?.(...[1]));
tryIt("set", () => f.m(...new Set([1, 2]))); tryIt("string", () => f.m(..."abc")); tryIt("typed array", () => f.m(...new Uint8Array([4, 5])));
tryIt("generator", () => f.m(...(function* () { yield 1; yield* [2, 3]; })())); tryIt("iterator throws", () => f.m(...(function* () { yield 1; throw new Error("mid"); })()));
tryIt("read first", () => { const h = { m: () => "first" }; return h.m(...[(h.m = () => "second")]); });
const bnd = { m: f.two.bind({ q: "B" }, 1) }; tryIt("bound", () => bnd.m(...[2, 3])); tryIt("builtin", () => Math.max(...[1, 5, 2])); tryIt("class", () => ({ C: class {} }).C(...[1]));
tryIt("proxy function", () => ({ p: new Proxy(f.two, { apply: (t, th, a) => "applied " + a.length }) }).p(...[1, 2]));
tryIt("body throws", () => ({ m() { throw new RangeError("body"); } }).m(...[1]));
class A { #p(...a) { return a.length + this.z; } z = 1; run(...a) { return this.#p(...a); } } tryIt("private", () => new A().run(1, 2));
class B extends A { run(...a) { return "B" + super.run(...a); } } tryIt("super spread", () => new B().run(1, 2, 3));
const keep = []; for (let n = 0; n < 3000; n++) { keep[n % 50] = f.m(...[{ n }, "s" + n, [n]]); } log(keep[7]);
