// #12209: an arrow returned by an object-literal method captures the method
// activation's `this`, not the literal, with and without a spread in the literal.
const p: any = { ...{}, key: "p", use() { return () => this.key; } };
class T {}
Object.setPrototypeOf(T, p);
(T as any).key = "class";
console.log((T as any).use()());
const q: any = { key: "q", use() { return () => this.key; } };
const o: any = Object.create(q);
o.key = "o";
console.log(o.use()());
const r: any = { ...{ x: 1 }, key: "r", use() { return () => this.key; } };
const s: any = Object.create(r);
s.key = "s";
console.log(s.use()(), r.use()());
