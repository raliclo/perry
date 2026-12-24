// `new C()` runs the constructor and the field initializers of C as instance code of C, wherever it
// stands: in a static member, whose own `super` is the parent, and in an arrow or a generator, which
// ended the process with a segmentation fault.
class X { v() { return "instance"; } static v() { return "static"; } get g() { return "instance get"; } static get g() { return "static get"; } }
class C extends X { x = super.v(); y = super.g; f = () => super.v(); z = [super.v(), super["v"]()].join(); }
class E extends X { x: any; constructor() { super(); this.x = super.v() + " " + super.g; } }
class F extends C { w = super.v(); }
class Outer {
  static escaping() { const c = new C(); return [c.x, c.y, c.f(), c.z].join("; "); }
  static direct() { return new C().x; }
  static kept() { const c = new C(); return [c]; }
  static constructed() { return new E().x; }
  static inherited() { const f = new F(); return f.w + " " + f.x; }
  static arrow() { return (() => new C().x)(); }
  static async waits() { await null; return new C().x; }
  static *yields(): any { yield new C().x; }
  static get read() { return new C().x; }
  static field = new C().x;
  static block: any;
  static { this.block = new C().x; }
}
// The static member's own `super` is still the parent.
class S extends X { static m() { const before = super.v(); const c = new C(); return [before, c.x, super.v(), super.g].join(); } static own() { return new S().n; } n = super.v(); }
class W extends X { w: any; constructor() { super(); super.s = 1; this.w = super.g; } set s(_: any) { this.w = "own"; } }
const seen: any[] = [];
Object.defineProperty(X.prototype, "s", { set(x: any) { seen.push(x); } });
function around(k: string) { return [1, 2].map((n) => [k, n, new C().y, new W().w].join()).join(" "); }
function* around2(k: string): any { const c = new C(); yield k + c.y; yield new C().z; }
class Y { get g() { return "other"; } }
class Method extends Y { m() { return [super.g, new C().y, (() => new C().y + "+" + super.g)()].join(); } }
console.log((() => new C().y)(), around("a"), [...around2("b")].join(), new Method().m(), seen.length);
console.log(Outer.escaping());
console.log(Outer.direct(), Outer.kept()[0].x, Outer.constructed(), Outer.inherited(), Outer.arrow(), Outer.yields().next().value, Outer.read, Outer.field, Outer.block);
console.log(S.m(), S.own());
Outer.waits().then((r) => console.log(r));
