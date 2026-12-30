// `super(...args)` of a class without a constructor passes on exactly the
// arguments that `new` got: a trailing `undefined` counts, and so does the
// ninth. Every way to construct such a class, below parents that count.
const t = (label: string, f: () => any) => {
  try { console.log(label, String(f())); } catch (e: any) { console.log(label, "THROW", e.name, e.message); }
};
const u = undefined;
const lists: any[][] = [[], [u], [3], [3, u], [-1, u], [u, u, u], ["x", u], [1, 2, 3, 4, 5, 6, 7, 8], [1, 2, 3, 4, 5, 6, 7, u], [1, 2, 3, 4, 5, 6, 7, 8, 9], [1, 2, 3, 4, 5, 6, 7, 8, 9, u]];
const every = (K: any, show: (o: any) => any, all = lists) => all.map((a) => { try { return show(new K(...a)); } catch (e: any) { return e.name; } }).join();
const len = (o: any) => o.length;

{
  class Q extends Array<any> {}
  class R extends Q { b = this.length; }
  class S extends R {}
  t("block, literal arguments", () => [new R(), new R(u), new R(3), new R(3, u), new R(-1, u), new R(u, u, u), new R(1, 2, 3, 4, 5, 6, 7, 8, 9), new R(1, 2, 3, 4, 5, 6, 7, 8, 9, u)].map((o) => o.length + ":" + o.b));
  t("block, three levels", () => [new S(3, u), new S(1, 2, 3, 4, 5, 6, 7, 8, 9)].map(len));
  t("block, a value", () => every(R, len));
  t("block, a value of three levels", () => every(S, len));
  t("block, Reflect.construct", () => lists.slice(5).map((a) => Reflect.construct(R, a).length));
  t("block, another new.target", () => { const o: any = Reflect.construct(R, [3, u], S); return [o.length, o instanceof S]; });
  t("block, spread", () => { const a = [3, u] as const; return [new R(...a).length, new R(1, ...a, u).length]; });
  class W extends R { constructor(...a: any[]) { super(...a); } }
  class X extends R { constructor(a: any, b?: any) { super(a, b); } }
  class Y extends X {}
  class Z extends W {}
  t("block, below a spread super", () => every(W, len));
  t("block, below a written super", () => [new X(3).length, new X(3, 4).length, new Y(3).length]);
  t("block, a written constructor between", () => every(Z, len));
}

const inside = (tag: string) => {
  class Q extends Array<any> { tag() { return tag; } }
  class R extends Q { own = tag; }
  class S extends R {}
  return [Q, R, S];
};
for (const K of [...inside("p"), ...inside("q")] as any[]) t("function " + K.name, () => [every(K, len), new K(1, u).tag(), new K(1, u).own]);
const plain = () => { class Q extends Array<any> {} class R extends Q {} return [new R(3, u).length, new R(1, 2, 3, 4, 5, 6, 7, 8, 9).length, every(R, len)]; };
t("function, no captures", plain);
for (let i = 0; i < 2; i++) {
  class Q extends Array<any> { i = i; }
  class R extends Q {}
  t("loop", () => [every(R, len), new R(3, u).i]);
}

const E1 = class extends Array<any> {};
const E2 = class extends E1 {};
t("expressions", () => [every(E1, len), every(E2, len), new E2(3, u).length]);
const mix = (X: any) => class extends X { m = (this as any).length; };
t("mixins", () => every(class extends mix(mix(Array)) {}, (o) => o.length + ":" + o.m));

class A extends Array<any> { a = this.length; }
class B extends A {}
class C extends B { constructor(...x: any[]) { super(...x); } }
class D extends C {}
class F extends B { constructor(x: any) { super(x, undefined); } }
t("module, literal arguments", () => [new B(3, u), new B(-1, u), new B(1, 2, 3, 4, 5, 6, 7, 8, 9), new C(3, u), new D(3, u), new F(3)].map((o) => o.length + ":" + o.a));
for (const K of [A, B, C, D] as any[]) t("module " + K.name, () => every(K, len));
t("module, Reflect.construct", () => [A, B, C, D].map((K) => (Reflect.construct(K, [3, u]) as any).length));

// Other parents that tell a missing argument from `undefined`, or read a ninth.
const few: any[][] = [[], [u], [2020, 1], [2020, u], [u, u]];
const parents: [string, any, (o: any) => any, any[][]][] = [
  ["Date", Date, (o) => (isNaN(o.getTime()) ? "invalid" : o.getTime() > 1.7e12 ? "now" : o.getFullYear() + "/" + o.getMonth()), few],
  ["String", String, (o) => `<${o}>`, few],
  ["Number", Number, (o) => o.valueOf(), [[], [2020, 1], [2020, u]]],
  ["Boolean", Boolean, (o) => o.valueOf(), few],
  ["Error", Error, (o) => o.message + Object.hasOwn(o, "message") + Object.hasOwn(o, "cause"), [[], [u], ["m", u], ["m", { cause: u }]]],
  ["AggregateError", AggregateError, (o) => o.errors.length + o.message, [[[1, 2]], [[1], u], [[1], "m"]]],
  ["RegExp", RegExp, (o) => String(o), [[], [u], ["a", u], ["a", "g"]]],
  ["Map", Map, (o) => o.size, [[], [u], [[[1, 2]], u]]],
  ["Set", Set, (o) => o.size, [[], [u], [[1, 2], u]]],
  ["Uint8Array", Uint8Array, len, [[], [u], [4, u], [[1, 2], u], [new ArrayBuffer(8), 2, u], [new ArrayBuffer(8), u, 3]]],
  ["DataView", DataView, (o) => o.byteLength, [[new ArrayBuffer(8), 2, u], [new ArrayBuffer(8), u, 3]]],
  ["Promise", Promise, (o) => typeof o.then, [[], [u], [() => {}, u]]],
  ["URL", URL, String, [[], ["http://x.y/", u], ["/z", "http://x.y/"]]],
  ["Event", Event, (o) => o.type, [[], [u], ["e", u]]],
  ["a function", function (this: any) { this.n = arguments.length; }, (o) => o.n, lists],
  ["a rest parameter", class { n: number; constructor(...a: any[]) { this.n = a.length; } }, (o) => o.n, lists],
  ["arguments", class { n: number; constructor(_a?: any) { this.n = arguments.length; } }, (o) => o.n, lists],
];
for (const [name, P, show, all] of parents) {
  class Q extends P {}
  class R extends Q { own = 1; }
  class S extends R {}
  t(name, () => [every(Q, show, all), every(R, show, all), every(S, show, all)].join(" | "));
}
{
  class DQ extends Date {}
  class DR extends DQ {}
  class SQ extends String {}
  class SR extends SQ {}
  class NQ extends Number {}
  class NR extends NQ {}
  const now = (d: Date) => (isNaN(d.getTime()) ? "invalid" : d.getTime() > 1.7e12 ? "now" : d.getFullYear());
  t("block, Date String Number", () => [now(new DR()), now(new DR(u as any)), now(new (DR as any)(2020, u)), `<${new SR()}>`, `<${new SR(u)}>`, new NR().valueOf()]);
}
class DA extends Date {}
class DB extends DA {}
class SA extends String {}
class SB extends SA {}
class NA extends Number {}
class NB extends NA {}
t("module, Date String Number", () => [isNaN(new DB().getTime()), isNaN(new DB(u as any).getTime()), isNaN(new (DB as any)(2020, u).getTime()), `<${new SB()}>`, `<${new SB(u)}>`, new NB().valueOf()]);
