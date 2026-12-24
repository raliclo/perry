import assert, { Assert } from "node:assert";
import * as strict from "node:assert/strict";

// `super()` of a class that extends Assert makes the instance an Assert.

class My extends (assert as any).Assert {}
try { const m: any = new My(); m.strictEqual(1, 1); console.log("ok", m instanceof My); } catch (e: any) { console.log(e.name, e.code, e.message); }

const attempt = (name: string, run: () => void) => {
  try {
    run();
    console.log(name, "passes");
  } catch (error: any) {
    console.log(name, error.name, error.code, error instanceof assert.AssertionError);
  }
};

class Loose extends Assert {
  label: string;
  constructor(label: string) {
    super({ strict: false });
    this.label = label;
  }
  isLabel(text: string) {
    this.equal(this.label, text);
  }
}
class Counting extends Assert {
  static calls = 0;
  strictEqual(actual: unknown, expected: unknown) {
    Counting.calls++;
    super.strictEqual(actual, expected);
  }
}
class Below extends My {}
class OfStrict extends strict.Assert {}

for (const made of [new My(), new Loose("a"), new Below(), new OfStrict(), Reflect.construct(My, [{ strict: false }])] as any[]) {
  const name = made.constructor.name;
  console.log(name, made instanceof Assert, Object.keys(made).join());
  console.log(made.AssertionError === assert.AssertionError, made.equal === made.strictEqual);
  attempt(`${name} equal`, () => made.equal(1, "1"));
  attempt(`${name} deepEqual`, () => made.deepEqual({ a: 1 }, { a: "1" }));
  attempt(`${name} notEqual`, () => made.notEqual(1, "1"));
  attempt(`${name} strictEqual`, () => made.strictEqual(1, 2));
  attempt(`${name} throws`, () => made.throws(() => { throw new Error("x"); }, /x/));
}
attempt("isLabel", () => new Loose("a").isLabel("a"));
attempt("not isLabel", () => new Loose("a").isLabel("b"));

const counting: any = new Counting();
attempt("override", () => counting.equal(1, 1));
attempt("override", () => counting.equal(1, 2));
console.log("calls", Counting.calls);
attempt("without new", () => (Assert as any)());
