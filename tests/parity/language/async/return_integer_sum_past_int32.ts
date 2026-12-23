// An integer expression that an async function returns, awaits or yields after a
// suspension keeps its value past 2^31.
const [max, min, zero, minusFive] = ["2147483647", "-2147483648", "0", "-5"].map(Number);
const show = (name: string, v: unknown) => console.log(name, Object.is(v, -0) ? "-0" : v);
const big = 1099511627776;

async function plusOne(x: number) { await null; return (x | 0) + 1; }
async function sum(x: number, y: number) { await null; return (x | 0) + (y | 0); }
async function difference(x: number, y: number) { await null; return (x | 0) - (y | 0); }
async function product(x: number) { await null; return (x | 0) * 3; }
async function negativeZero(x: number, y: number) { await null; return (x | 0) * (y | 0); }
async function innerAwait(x: number) { const v = await ((x | 0) + 1); return v; }
async function unsigned(x: number) { await null; return x >>> 0; }
async function small(x: number) { await null; return (x & 255) + 1; }
async function elements(a: Int32Array) { await null; const i = 0; return a[i] + a[i + 1]; }
async function unsignedLocal(x: number) { await null; let v = x >>> 0; v = (v ^ 1) >>> 0; return v; }
async function local(x: number) { await null; let v = x | 0; v += 1; return v; }
async function square(x: number) { await null; const v = x | 0; return v * v; }
async function increment(o: { n: number }) { await null; return o.n++; }
async function negated(x: number) { await null; return -(x | 0); }
async function magnitude(x: number) { await null; return Math.abs(x | 0); }
async function either(x: number, y: number) { await null; return x > 0 ? (x | 0) + (y | 0) : y >>> 0; }
async function smallProduct(x: number, y: number) { await null; return x > 0 ? (x & 3) * ((y & 3) - 2) : 1; }
async function int32s(x: number) { await null; return [await (x | 0), await ~x, await Math.imul(x, 3), await Math.clz32(x), await (x > 0 ? x | 0 : 7)]; }

// Typed-array elements: a Uint32Array holds more than an int32 does.
const words = new Uint32Array([4294967295, 3000000000]);
const view = new DataView(words.buffer);
async function word(i: number) { await null; return words[i]; }
async function wordOf(a: Uint32Array, i: number) { await null; return a[i]; }
async function added(a: Uint32Array) { await null; a[0] += 1; return a[0]; }
async function viewed(i: number) { await null; return view.getUint32(i * 4, true); }
async function wordInLoop(a: Uint32Array) { await null; let last = 0; for (let i = 0; i < a.length; i++) last = a[i]; return last; }
async function int32Of(a: Int32Array, i: number) { await null; return a[i]; }
async function byteOf(a: Uint8Array, i: number) { await null; return a[i]; }
async function shortOf(a: Uint16Array, i: number) { await null; return a[i & 1]; }
async function floatOf(a: Float64Array, i: number) { await null; return a[i]; }
class Counter {
  total = 0;
  async next(x: number) { await null; return (x | 0) - (this.total | 0) + 10; }
}
async function inTry(x: number) { try { await null; return (x | 0) + 1; } finally { show("finally", 1); } }
async function afterCatch(x: number) { try { await Promise.reject(0); } catch { return (x | 0) + 1; } return 0; }
async function inLoop(x: number) { for (let i = 0; i < 3; i++) { await null; if (i === 1) return (x | 0) + i; } return 0; }
async function forAwait(x: number) { for await (const v of [1]) return (x | 0) + v; return 0; }
function* yields(x: number) { yield (x | 0) + 1; return (x | 0) + 2; }
async function* asyncYields(x: number) { yield (x | 0) + 1; await null; yield (x | 0) + 2; }

// A module binding written during the suspension, read into a local.
let base = 1;
async function reads() { await null; const v = base; return (v | 0) + v; }
async function readsBehindGuard(n: number) { if (base + n > 1000) return -1; await null; const v = base; return (v | 0) + v; }

const first = reads();
const second = readsBehindGuard(5);
base = big + 11;
show("module binding", await first);
show("behind a guard", await second);
show("plus one", await plusOne(max));
show("sum", await sum(max, max));
show("difference", await difference(min, max));
show("product", await product(max));
show("negative zero", await negativeZero(minusFive, zero));
show("inner await", await innerAwait(max));
show("unsigned", await unsigned(-1));
show("small", await small(255));
show("elements", await elements(new Int32Array([max, max])));
show("unsigned local", await unsignedLocal(-1));
show("local", await local(max));
show("square", [await square(65536), await square(max)]);
show("increment", await increment({ n: max }));
show("negated", await negated(zero));
show("negated minimum", await negated(min));
show("magnitude", await magnitude(min));
show("either", [await either(max, 1), await either(-1, -1)]);
show("small product", await smallProduct(4, 1));
show("int32s", await int32s(max));
show("word", [await word(0), await word(1), await word(2)]);
show("word of", [await wordOf(words, 0), await wordOf(words, 1), await wordOf(words, 9)]);
show("added", await added(new Uint32Array([max])));
show("viewed", await viewed(1));
show("word in loop", await wordInLoop(words));
show("int32 of", [await int32Of(new Int32Array([min]), 0), await int32Of(new Int32Array(1), 1)]);
show("byte of", [await byteOf(new Uint8Array([255]), 0), await byteOf(new Uint8Array(1), 1)]);
show("short of", [await shortOf(new Uint16Array([65535]), 0), await shortOf(new Uint16Array(1), 1)]);
show("float of", [await floatOf(new Float64Array([1e12]), 0), await floatOf(new Float64Array(1), 1)]);
show("method", await new Counter().next(max));
show("try", await inTry(max));
show("catch", await afterCatch(max));
show("loop", await inLoop(max));
show("for await", await forAwait(max));
show("generator", [...yields(max)][0]);
const it = yields(max);
it.next();
show("generator return", it.next().value);
for await (const v of asyncYields(max)) show("async generator", v);
export {};
