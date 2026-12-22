// A defaulted parameter that a closure captures: the default replaces the
// `undefined` of a call that gives no value, whatever the default's kind and
// whatever the closure does with the binding.

function plain(d = 21) { return () => d; }
console.log("plain", plain()(), plain(5)(), plain(undefined)());

function nested(d = 21) { return (e = d) => () => e + d; }
console.log("nested", nested()()(), nested(2)(3)());

function written(d = 21) { const f = () => { d += 1; return d; }; f(); return f(); }
console.log("written", written(), written(3));

function pool(alphabet: string, d = 21) {
  let used = 0;
  return (n = d) => { n |= 0; used += n; return n === 0 ? "" : alphabet.repeat(n).length + used; };
}
console.log("pool", pool("ab")(), pool("ab")(10), pool("ab", 5)());

function toInt(d = 6) { return () => d | 0; }
console.log("toint", toInt()(), toInt(2)());

function truthy(d = 6) { return () => (d ? "y" : "n"); }
console.log("truthy", truthy()(), truthy(0)());

function loop(n = 3) { let t = 0; const add = () => { for (let i = 0; i < n; i++) t += n; }; add(); return t; }
console.log("loop", loop(), loop(2));

function fraction(d = 0.5) { return () => d; }
console.log("fraction", fraction()(), fraction(1.25)());

function negativeZero(d = -0) { return () => Object.is(d, -0); }
console.log("negative zero", negativeZero()(), negativeZero(0)());

function orNull(d: number | null = 6) { return () => (d ? 1 : 0); }
console.log("null", orNull()(), orNull(null)(), orNull(3)());

function big(d = 5n) { return () => d; }
console.log("bigint", big()(), big(7n)());

function text(d = "ab") { return () => d; }
console.log("string", text()(), text("c")());

function flag(d = true) { return () => d; }
console.log("boolean", flag()(), flag(false)());

function record(o = { a: 1, b: 2 }) { return () => o.a + o.b; }
console.log("record", record()(), record({ a: 5, b: 6 })());

function sum(a = 1, b = a + 1) { return () => a + b; }
console.log("earlier parameter", sum()(), sum(4)(), sum(4, 1)());

function thunk(a = 1, b = () => a) { return b(); }
console.log("closure default", thunk(), thunk(4));

const arrow = (q = 4) => () => q;
console.log("arrow", arrow()(), arrow(6)());

const expression = function (d = 12) { const g = () => d * 2; return g(); };
console.log("expression", expression(), expression(4));

class K {
  v: number;
  constructor(d = 7) { this.v = (() => d)(); }
  static of(d = 9) { return () => d; }
  get(d = 2) { let n = 0; const f = () => { n += d; }; f(); f(); return n; }
}
console.log("class", new K().v, new K(1).v, K.of()(), K.of(1)(), new K().get(), new K().get(5));

function* gen(d = 8) { const f = () => d; yield f(); }
console.log("generator", [...gen()], [...gen(3)]);

async function later(d = 13) { const g = () => d; await null; return g(); }
later().then((v) => { console.log("async", v); return later(1); }).then((v) => console.log("async", v));

const viaCall: any = plain;
console.log("indirect", viaCall.call(null)(), viaCall.apply(null, [])(), viaCall.bind(null)()(), Reflect.apply(viaCall, null, [3])());
