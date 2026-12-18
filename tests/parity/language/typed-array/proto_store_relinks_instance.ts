// #17220: a `__proto__` store on a typed array instance changes its
// [[Prototype]], as `Object.setPrototypeOf` does.
class X {}
const u = new Uint8Array(4);
(u as any).__proto__ = { constructor: X, tag: 1 };
console.log((u as any).tag, Object.getPrototypeOf(u) === Uint8Array.prototype);
console.log(Object.keys(u).join(","), Object.prototype.hasOwnProperty.call(u, "__proto__"));

const f = new Float64Array(2);
const p = { tag: "f" };
(f as any).__proto__ = p;
console.log((f as any).tag, Object.getPrototypeOf(f) === p, f instanceof Float64Array);

const s = new Int16Array(1);
Object.setPrototypeOf(s, { tag: "s" });
console.log((s as any).tag, Object.getPrototypeOf(s) === Int16Array.prototype);
