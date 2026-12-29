// Methods of typed arrays and Buffers held in untyped places, after enough
// calls for a runtime to have learned their prototypes.
const any = (x) => [x][0];
const log = (...a) => console.log(...a);
const tryIt = (name, f) => { try { log(name, f()); } catch (e) { log(name, e.name, e.message); } };
// The wording of these errors is not what is tested.
const tryKind = (name, f) => { try { log(name, f()); } catch (e) { log(name, e.name); } };
const src = new Uint8Array([1, 2, 3]);
const make = () => ({ u: any(new Uint8Array(8)), b: any(Buffer.from("a small buffer")), f: any(new Float64Array(8)), c: any(new Uint8ClampedArray(8)), i: any(new BigInt64Array(4)) });
let { u, b, f, c, i } = make();
let sum = 0;
for (let n = 0; n < 3000; n++) {
  u.set(src, n % 5); f.set(src, n % 5); c.set([300, -4], n % 5); i.set([BigInt(n)], n % 4);
  sum += u.subarray(n % 8).length + u.indexOf(3) + b.indexOf("small") + b.toString("utf8", 0, 3).length + b.subarray(n % 4).length;
  sum += f.subarray(1, 4).length + b.slice(2, 5).length + b.readUInt16LE(n % 3) + u.fill(n, 6).length + b.equals(b) + b.compare(b);
}
log(sum, u, f, c, i, b);

log("-- arguments");
tryIt("no args", () => u.set());
tryIt("null", () => u.set(null));
tryIt("range", () => u.set(src, 7));
tryIt("negative", () => u.set(src, -1));
tryIt("fraction", () => (u.set(src, 1.9), u.join()));
tryIt("array-like", () => (u.set({ length: 2, 0: "7", 1: { valueOf: () => 8 } }, "2"), u.join()));
tryIt("string", () => (u.set("45"), u.join()));
tryIt("order", () => { const o = []; u.set({ get length() { o.push("length"); return 1; }, get 0() { o.push("0"); return 5; } }, { valueOf() { o.push("offset"); return 1; } }); return o.join(); });
tryIt("throwing valueOf", () => u.subarray({ valueOf() { throw new RangeError("from valueOf"); } }));
tryIt("subarray negative", () => u.subarray(-3, -1).length);
tryIt("subarray undefined", () => u.subarray(undefined, undefined).length);
tryIt("subarray shares", () => { u.subarray(1)[0] = 99; return u[1]; });
tryIt("subarray of Buffer", () => Buffer.isBuffer(b.subarray(1)) + " " + b.slice(-6).toString());
tryIt("bigint mix", () => i.set([1]));
tryIt("overlap", () => { const o = any(new Uint8Array([1, 2, 3, 4])); o.set(o.subarray(0, 3), 1); return o.join(); });
tryIt("lastIndexOf", () => [u.lastIndexOf(99), u.lastIndexOf(99, undefined), u.lastIndexOf(99, 0)].join());

log("-- names that are not methods");
tryIt("missing", () => u.nosuch());
tryIt("missing on Buffer", () => b.nosuch(1));
tryIt("push", () => u.push(1));
tryIt("length()", () => u.length());
const from = () => "inherited";
Uint8Array.prototype.NaN = from; Uint8Array.prototype.Infinity = from; Uint8Array.prototype["-0"] = from; Uint8Array.prototype["1.5"] = from; Uint8Array.prototype.nosuch = from; Uint8Array.prototype.lower = from;
tryIt("NaN", () => [typeof u.NaN, typeof b.NaN].join());
tryIt("Infinity", () => typeof u.Infinity); tryIt("-0", () => typeof u["-0"]); tryIt("1.5", () => typeof u["1.5"]);
tryIt("nosuch", () => u.nosuch() + b.nosuch()); tryIt("lower", () => u.lower());
delete Uint8Array.prototype.NaN; delete Uint8Array.prototype.Infinity; delete Uint8Array.prototype["-0"]; delete Uint8Array.prototype["1.5"]; delete Uint8Array.prototype.nosuch; delete Uint8Array.prototype.lower;
tryIt("gone", () => typeof u.nosuch); tryIt("others", () => [typeof u.constructor, typeof u.buffer, typeof b.parent, u.constructor === Uint8Array, b.constructor === Buffer].join());

log("-- own properties");
const own = any(new Uint8Array(4)); own.set = function (x) { return "own set " + (this === own) + x; };
tryIt("own", () => own.set(1)); delete own.set; tryIt("own deleted", () => (own.set([5]), own.join()));
const ownGet = any(new Uint8Array(4)); let reads = 0;
Object.defineProperty(ownGet, "subarray", { configurable: true, get() { reads++; return function (...a) { return [this === ownGet, a.length, reads]; }; } });
tryIt("own getter", () => ownGet.subarray(1, 2).join());
const nul = any(Object.setPrototypeOf(new Uint8Array(2), null)); tryIt("null prototype", () => nul.set([1]));
const other = any(Object.setPrototypeOf(new Uint8Array(2), { set: () => "other set" })); tryIt("other prototype", () => other.set([1]));
const bufOwn = any(Buffer.from("abc")); bufOwn.indexOf = () => "own indexOf"; tryIt("own on Buffer", () => bufOwn.indexOf("b"));

log("-- subclasses");
class Sub extends Uint8Array { set(...a) { super.set(...a); return "sub " + this.length; } twice() { return this.length * 2; } }
const s = any(new Sub(4));
tryIt("override", () => s.set([1, 2]) + s.join()); tryIt("own method", () => s.twice()); tryIt("species", () => s.subarray(1) instanceof Sub);

log("-- prototypes written while running");
const setBefore = Uint8Array.prototype.set, subBefore = Uint8Array.prototype.subarray;
const TA = Object.getPrototypeOf(Uint8Array.prototype);
const call = () => { let r; for (let n = 0; n < 5; n++) r = u.set(src, n % 5); return r; };
TA.set = function (...a) { return ["patched", this === u, a.length].join(); };
tryIt("shared", call); tryIt("shared, float", () => f.set(src)); tryIt("shared, Buffer", () => b.set(src));
Uint8Array.prototype.set = () => "kind"; tryIt("kind", call); tryIt("kind, float", () => f.set(src)); tryIt("kind, Buffer", () => b.set(src));
Buffer.prototype.set = () => "buffer"; tryIt("Buffer first", () => b.set(src)); tryIt("Buffer first, u8", call);
delete Buffer.prototype.set; delete Uint8Array.prototype.set; TA.set = setBefore; tryIt("back", () => String(call()));
Object.defineProperty(TA, "set", { configurable: true, get() { return () => "getter " + (this === u); } });
tryIt("getter", call); Object.defineProperty(TA, "set", { configurable: true, writable: true, value: setBefore }); tryIt("back again", () => String(call()));
TA.set = 5; tryIt("not callable", call); TA.set = setBefore;
delete TA.subarray; tryIt("deleted", () => u.subarray(1)); TA.subarray = subBefore; tryIt("restored", () => u.subarray(1).length);
const swap = () => { TA.subarray = () => "late"; return 1; };
tryIt("replaced by its own argument", () => u.subarray(swap()).length); tryIt("then", () => u.subarray(1)); TA.subarray = subBefore;
const idx = Buffer.prototype.indexOf; Buffer.prototype.indexOf = function (x) { return "patched " + x; };
tryIt("Buffer patched", () => b.indexOf("small")); Buffer.prototype.indexOf = idx; tryIt("Buffer back", () => b.indexOf("small"));
const link = Object.getPrototypeOf(Uint8Array.prototype);
Object.setPrototypeOf(Uint8Array.prototype, { subarray: () => "relinked" }); let linked; try { linked = u.subarray(1); } finally { Object.setPrototypeOf(Uint8Array.prototype, link); }
log("relinked", linked);
tryIt("relinked back", () => u.subarray(1).length);

log("-- borrowed and bound");
tryIt("call", () => (setBefore.call(u, [9]), u[0])); tryKind("wrong this", () => setBefore.call([], [1])); tryKind("wrong this, subarray", () => subBefore.call({}, 1));
const bound = subBefore.bind(u, 2); tryIt("bound", () => bound(4).length);
tryIt("DataView", () => any(new DataView(new ArrayBuffer(4))).set([1])); tryIt("ArrayBuffer", () => any(new ArrayBuffer(4)).slice(1).byteLength); tryIt("ArrayBuffer set", () => any(new ArrayBuffer(4)).set([1]));
const p = any(new Proxy(new Uint8Array(4), { get: (t, k) => (k === "set" ? () => "trapped" : Reflect.get(t, k)) })); tryIt("proxy", () => p.set([1])); tryKind("proxy subarray", () => p.subarray(1));
tryIt("callback throws", () => u.forEach((x, n) => { if (n === 2) throw new Error("at " + n); }));
tryIt("callback this", () => { let seen; u.forEach(function () { seen = this; }, src); return seen === src; });

log("-- detached and resized");
const d = any(new Uint8Array(4)); structuredClone(d.buffer, { transfer: [d.buffer] });
tryKind("detached set", () => d.set([1])); tryKind("detached subarray", () => d.subarray(0).length); tryKind("detached fill", () => d.fill(1));
const rab = new ArrayBuffer(4, { maxByteLength: 8 }), t = any(new Uint8Array(rab)); const tail = t.subarray(2); rab.resize(8);
tryIt("tracking", () => [t.length, tail.length, t.subarray(1).length].join()); rab.resize(1); tryIt("shrunk", () => [t.length, tail.length].join());
const during = any(new Uint8Array(new ArrayBuffer(8, { maxByteLength: 8 }))); tryIt("shrunk by an argument", () => { during.set([1, { valueOf() { during.buffer.resize(2); return 7; } }, 3]); return during.join(); });
