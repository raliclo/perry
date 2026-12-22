// A field keyed by a known symbol is defined in declaration order on the
// instance's own layout, and hides an inherited member from then on.
class Tagged {
  a = 1;
  [Symbol.toStringTag] = "Tagged";
  b = 2;
  #p = 3;
  [Symbol.for("app.kind")] = this.a + this.#p;
  constructor(late?: boolean) { if (late) (this as any).late = true; }
  p() { return this.#p; }
}
const t: any = new Tagged(true);
console.log(String(t), Object.prototype.toString.call(t), Object.keys(t).join(), t.p());
console.log(Object.getOwnPropertySymbols(t).map(String).join(), t[Symbol.for("app.kind")]);
console.log(Object.getOwnPropertyDescriptor(t, Symbol.toStringTag), Reflect.ownKeys(t).map(String).join());
console.log(JSON.stringify({ ...t }), Object.getOwnPropertySymbols({ ...t }).length, t);
delete t[Symbol.toStringTag];
console.log(String(t), Symbol.toStringTag in t, Object.getOwnPropertySymbols(t).length);
t[Symbol.toStringTag] = "Again";
console.log(String(t), String(new Tagged()));

class Iter {
  n: number;
  constructor(n: number) { this.n = n; }
  *[Symbol.iterator]() { for (let i = 0; i < this.n; i++) yield i; }
}
class Hides extends Iter {
  [Symbol.iterator] = function* () { yield "own"; } as any;
}
const read = (x: Iter) => [...x].join();
console.log(read(new Iter(3)), read(new Hides(3)), read(new Iter(2)));

class Spread { [Symbol.isConcatSpreadable] = true; length = 2; 0 = "x"; 1 = "y"; }
console.log(([] as any[]).concat(new Spread() as any));

const local = Symbol("local");
class Local { x = 1; [local] = 2; y = 3; }
const l: any = new Local();
console.log(Object.keys(l).join(), l[local], Object.getOwnPropertySymbols(l).length);

class Twice { [Symbol.toStringTag] = "one"; z = 0; }
class Child extends Twice { [Symbol.toStringTag] = "two"; w = 1; }
console.log(String(new Twice()), String(new Child()), Object.keys(new Child()).join());

// A field declared after a symbol-keyed one reads its own value.
class After {
  x = 1;
  [Symbol.toStringTag] = "After";
  y = 2;
  #m() { return this.x + this.y; }
  sum() { return this.#m(); }
}
const afters: After[] = [];
for (let i = 0; i < 3; i++) afters.push(new After());
console.log(afters.map((a) => a.sum() + a.y).join(), String(afters[0]));
