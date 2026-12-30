// A class with private methods or accessors is born on one layout that lists
// its brand and private fields as absent until each is defined. Nothing may
// see an element earlier, later, or on another object than Node does.
const attempt = (label: string, f: () => unknown) => {
  try {
    console.log(label, f());
  } catch (e: any) {
    console.log(label, e.name + ": " + e.message);
  }
};

class Point {
  #x = 1;
  y = 2;
  #z;
  #sum(k: number) { return this.#x + this.y + k; }
  get #twice() { return this.#x * 2; }
  set #twice(v: number) { this.#x = v / 2; }
  get #readOnly() { return 7; }
  set #writeOnly(v: number) { this.y = v; }
  static has(o: any) { return [#x in o, #sum in o, #twice in o].join(); }
  static sum(o: any, k: number) { return o.#sum(k); }
  static twice(o: any) { return o.#twice; }
  static setX(o: any, v: number) { o.#x = v; return o.#x; }
  bump() { this.#twice += 2; return this.#sum(10); }
  z() { return this.#z; }
  badRead() { return (this as any).#writeOnly; }
  badWrite() { (this as any).#readOnly = 1; }
  badMethod() { (this as any).#sum = 1; }
  w(v: number) { this.#writeOnly = v; return this.y; }
}
const p = new Point();
console.log(Point.has(p), p.bump(), p.z(), p.w(5), JSON.stringify(p), Object.keys(p), p);
for (const [name, o] of [
  ["plain", {}], ["array", []], ["fn", () => 1], ["proxy", new Proxy(p, {})], ["child", Object.create(p)],
  ["proto", Point.prototype],
] as [string, any][]) {
  attempt(name + " has", () => Point.has(o));
  attempt(name + " sum", () => Point.sum(o, 1));
  attempt(name + " twice", () => Point.twice(o));
  attempt(name + " setX", () => Point.setX(o, 1));
}
attempt("primitive in", () => Point.has(3));
attempt("undefined sum", () => Point.sum(undefined, 1));
attempt("badRead", () => p.badRead());
attempt("badWrite", () => p.badWrite());
attempt("badMethod", () => p.badMethod());

// A parent constructor runs before the subclass's brand and fields exist.
const seen: string[] = [];
class Base {
  a = 1;
  #own = "base";
  #hidden() { return this.#own; }
  constructor(mode?: string) {
    seen.push(Derived.probe(this));
    if (mode === "call") seen.push(attemptText(() => Derived.call(this)));
    if (mode === "keys") for (let i = 0; i < 20; i++) (this as any)["k" + i] = i;
    if (mode === "delete") delete (this as any).a;
  }
  reveal() { return this.#hidden(); }
}
const attemptText = (f: () => unknown) => {
  try { return String(f()); } catch (e: any) { return e.name + ": " + e.message; }
};
class Derived extends Base {
  #own = "derived";
  b = 2;
  #hidden() { return this.#own; }
  static probe(o: any) { return [#own in o, #hidden in o].join(); }
  static call(o: any) { return o.#hidden(); }
  show() { return this.#hidden() + "/" + this.reveal(); }
}
class Leaf extends Derived { c = 3; }
for (const mode of [undefined, "call", "keys", "delete"]) {
  const d = new Derived(mode);
  console.log(mode, seen.splice(0).join(" | "), Derived.probe(d), d.show(), Object.keys(d).join());
}
const leaf = new Leaf();
console.log(seen.splice(0).join(" | "), Derived.probe(leaf), leaf.show(), Object.keys(leaf).join(), leaf);

// A private element is no property: a frozen object still takes it.
class Frozen { constructor() { Object.freeze(this); } }
class OnFrozen extends Frozen {
  #v = 1;
  #m() { return ++this.#v; }
  run() { return this.#m(); }
}
const onFrozen = new OnFrozen();
console.log(onFrozen.run(), onFrozen.run(), Object.isFrozen(onFrozen));

// Reflect.construct with another newTarget runs only the target's elements.
const target: any = Derived;
const half: any = Reflect.construct(Base, [], target);
seen.length = 0;
console.log(half instanceof Derived, Derived.probe(half), half.reveal(), attemptText(() => half.show()));

// A returned object takes the elements, once.
class Returns { constructor(o?: any) { if (o) return o; } }
class Stamp extends Returns {
  #m() { return "stamped"; }
  static has(o: any) { return #m in o; }
  static call(o: any) { return o.#m(); }
}
const other: any = { q: 1 };
new Stamp(other);
console.log(Stamp.has(other), Stamp.call(other), Object.keys(other).join(), other);
attempt("twice", () => new Stamp(other));
const own = new Stamp();
console.log(Stamp.has(own), Stamp.call(own));
attempt("own twice", () => new Stamp(own));
const arr: any = [1, 2];
new Stamp(arr);
console.log(Stamp.has(arr), Stamp.call(arr), arr);

// An initializer that throws leaves the elements defined so far.
let leaked: any;
class Throws {
  #first = 1;
  #second = (() => { leaked = this; throw new Error("half way"); })();
  #third = 3;
  #m() { return "m"; }
  static state(o: any) { return [#first in o, #second in o, #third in o, #m in o].join(); }
  static third(o: any) { return o.#third; }
  static m(o: any) { return o.#m(); }
}
attempt("throws", () => new Throws());
console.log(Throws.state(leaked), Throws.m(leaked));
attempt("third", () => Throws.third(leaked));

// Nested classes own their names; an inner class reads the outer's.
class Outer {
  #v = "outer";
  #name() { return "outer." + this.#v; }
  Inner = class {
    #v = "inner";
    #name() { return "inner." + this.#v; }
    both(o: Outer) { return this.#name() + "," + (#v in (o as any)); }
  };
  run() { const i = new this.Inner(); return this.#name() + " " + i.both(this) + " " + i.both(i as any); }
}
console.log(new Outer().run());

// Each evaluation of one class expression has names of its own.
const make = () => class Made {
  #m() { return "ok"; }
  static has(o: any) { return #m in o; }
  call(o: any) { return o.#m(); }
};
const A = make(), B = make();
const a = new A(), b = new B();
console.log(A.has(a), A.has(b), B.has(b), B.has(a), a.call(a), attemptText(() => a.call(b)));

// The same for a declaration in a function, and for its accessors.
function declare(tag: string) {
  class Local {
    #v = tag;
    get #w() { return this.#v; }
    set #w(x: string) { this.#v = x; }
    static has(o: any) { return [#v in o, #w in o].join(); }
    static read(o: any) { return o.#w; }
    static write(o: any, x: string) { return (o.#w = x) + o.#w; }
  }
  return Local;
}
const L1 = declare("one"), L2 = declare("two");
const l1 = new L1(), l2 = new L2();
console.log(L1.has(l1), L1.has(l2), L1.read(l1), L2.read(l2), L1.write(l1, "x"));
attempt("other read", () => L1.read(l2));
attempt("other write", () => L2.write(l1, "y"));

// Accessors: each operand once, the receiver's check after the value.
const order: string[] = [];
const note = <T>(what: string, v: T): T => { order.push(what); return v; };
class Access {
  #n = 1;
  get #v() { order.push("get"); return this.#n; }
  set #v(x: number) { order.push("set"); if (x < 0) throw new RangeError("negative"); this.#n = x; }
  get #only() { return "only"; }
  static set(o: any, x: number) { return note("target", o).#v = note("value", x); }
  static add(o: any) { return (o.#v += 5); }
  static post(o: any) { return o.#v++; }
  static opt(o: any) { return o?.#v; }
  static only(o: any) { return o.#only; }
}
class SubAccess extends Access { extra = 1; }
const access = new Access(), subAccess = new SubAccess();
for (const o of [access, subAccess]) {
  console.log(Access.set(o, 7), Access.add(o), Access.post(o), Access.opt(o), Access.only(o));
}
attempt("set foreign", () => Access.set({}, 1));
// The value of an assignment is evaluated before the receiver is refused.
const before = order.length;
attempt("order on a foreign receiver", () => Access.set({}, 1));
console.log("evaluated first:", order.slice(before).join());
attempt("set negative", () => Access.set(access, -1));
attempt("opt undefined", () => Access.opt(undefined));
attempt("get null", () => Access.only(null));
console.log(order.join());

// Static private members are the constructor's alone.
class Counter {
  static #count = 0;
  static #next() { return ++Counter.#count; }
  #id = Counter.#next();
  #show() { return "#" + this.#id; }
  toString() { return this.#show(); }
  static peek(o: any) { return o.#count; }
}
console.log(String(new Counter()), String(new Counter()), Counter.peek(Counter));
attempt("static on instance", () => Counter.peek(new Counter()));

// Later changes of the object keep its elements.
const q: any = new Point();
q.extra = 1; delete q.y; q.y = 9;
Object.freeze(q);
console.log(Point.has(q), Point.setX(q, 41), Point.sum(q, 0), Object.keys(q).join());

// Two objects that left the layout alike, one before it had the brand.
let early: any;
class Wide {
  constructor(fail: boolean) {
    for (let i = 0; i < 40; i++) (this as any)["w" + i] = i;
    early = this;
    if (fail) throw new Error("no brand");
  }
}
class Late extends Wide {
  #v = 1;
  #m() { return this.#v; }
  static has(o: any) { return [#m in o, #v in o].join(); }
  static call(o: any) { return o.#m(); }
}
const wide = new Late(false);
attempt("fails", () => new Late(true));
for (let i = 0; i < 3; i++) console.log(Late.has(wide), Late.call(wide), Late.has(early), attemptText(() => Late.call(early)));
const wider: any = new Point(), bare: any = Object.create(Point.prototype);
for (let i = 0; i < 40; i++) wider["w" + i] = bare["w" + i] = i;
for (let i = 0; i < 3; i++) console.log(Point.has(wider), Point.sum(wider, 1), Point.has(bare), attemptText(() => Point.sum(bare, 1)));
