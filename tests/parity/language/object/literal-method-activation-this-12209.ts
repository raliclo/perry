// #12209: an object-literal method's `this` is the receiver of the activation,
// not the literal that defined it -- seen through a nested arrow, with and
// without a spread in the literal, across the shapes the issue's acceptance
// list names. Lexical `this` (arrows) and bound functions keep their binding.
const spread: any = { ...{}, key: "spread", use() { return () => this.key; } };
const plain: any = { key: "plain", use() { return () => this.key; } };

// Inherited function and class statics.
function Fn() {}
Object.setPrototypeOf(Fn, spread);
(Fn as any).key = "fn";
class Base {}
Object.setPrototypeOf(Base, spread);
(Base as any).key = "base";
class Derived extends Base {}
(Derived as any).key = "derived";
console.log((Fn as any).use()(), (Base as any).use()(), (Derived as any).use()());

// Object.create inheritance, spread and non-spread.
const a: any = Object.create(spread);
a.key = "a";
const b: any = Object.create(plain);
b.key = "b";
console.log(a.use()(), b.use()(), spread.use()(), plain.use()());

// Constructor prototype relinking.
function Ctor(this: any) { this.key = "ctor-instance"; }
Ctor.prototype = spread;
const inst: any = new (Ctor as any)();
console.log(inst.use()());

// Function.prototype call / apply / bind.
const other = { key: "other" };
console.log(spread.use.call(other)(), plain.use.apply(other, [])());
const bound = spread.use.bind({ key: "bound" });
console.log(bound()(), bound.call(other)());

// Object-literal super keeps the home object while `this` follows the receiver.
const home: any = {
  ...{},
  key: "home",
  who() { return "super:" + this.key; },
};
const child: any = {
  __proto__: home,
  key: "child",
  who() { return () => super.who() + "/" + this.key; },
};
const grand: any = Object.create(child);
grand.key = "grand";
console.log(child.who()(), grand.who()());

// Arrow and bound statics keep their own `this`.
const lexical = { key: "lexical", make() { return { ...{}, key: "inner", arrow: () => this.key }; } };
const made: any = lexical.make();
const viaCreate: any = Object.create(made);
viaCreate.key = "viaCreate";
console.log(made.arrow(), viaCreate.arrow(), made.arrow.call(other));

// Generator and async-generator methods resume with the activation's receiver.
const gen: any = {
  ...{},
  key: "gen",
  *items() { yield this.key; yield (() => this.key)(); },
  async *aitems() { yield this.key; await null; yield (() => this.key)(); },
};
const g2: any = Object.create(gen);
g2.key = "g2";
console.log([...g2.items()].join(","), [...gen.items()].join(","));
(async () => {
  const out: string[] = [];
  for await (const v of g2.aitems()) out.push(v);
  console.log(out.join(","));
})();
