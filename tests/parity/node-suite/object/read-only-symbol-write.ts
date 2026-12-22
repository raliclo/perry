// A refused strict write under a Symbol key names the Symbol, and a built-in
// iterator prototype is named by its @@toStringTag.
function message(run: () => void) {
  try {
    run();
    console.log("stored");
  } catch (error) {
    console.log((error as Error).name, (error as Error).message);
  }
}
const mark = Symbol("mark");
const plain: any = Object.defineProperty({}, mark, { value: 1 });
message(() => { plain[mark] = 2; });
const inherited: any = Object.create(plain);
message(() => { inherited[mark] = 2; });
class Box {}
const box: any = Object.defineProperty(new Box(), mark, { value: 1 });
message(() => { box[mark] = 2; });
const tagged: any = Object.defineProperty({}, Symbol.toStringTag, { value: "Tagged" });
message(() => { tagged[Symbol.toStringTag] = "x"; });
message(() => { (Object.getPrototypeOf([].values()) as any)[Symbol.toStringTag] = "x"; });
// A tag of the program names no object, whatever it ends with.
const mine: any = Object.defineProperty({}, Symbol.toStringTag, { value: "My Iterator" });
message(() => { mine[Symbol.toStringTag] = "x"; });
class Q {}
const q: any = Object.defineProperty(new Q(), Symbol.toStringTag, { value: "My Iterator" });
message(() => { q[Symbol.toStringTag] = "x"; });

// Refusing a write runs no getter and no `get` trap. Node words these refusals
// otherwise, so only the error's type is compared.
let ran = 0;
function refused(run: () => void) {
  try {
    run();
    console.log("stored", ran);
  } catch (error) {
    console.log((error as Error).name, ran);
  }
}
const getter: any = Object.defineProperty({}, Symbol.toStringTag, {
  get() { ran++; throw new RangeError("getter ran"); },
});
refused(() => { getter[Symbol.toStringTag] = "x"; });
class Tagged {
  get [Symbol.toStringTag]() { ran++; return "Tagged Iterator"; }
}
const instance: any = new Tagged();
refused(() => { instance[Symbol.toStringTag] = "x"; });
const proxy: any = new Proxy({}, {
  get() { ran++; throw new RangeError("trap ran"); },
  set() { return false; },
});
refused(() => { proxy[Symbol.toStringTag] = "x"; });
export {};
