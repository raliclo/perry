// The same loop with a receiver that no compile-time fact names. Not from the issue.
const variant = process.argv[2]; const N = Number(process.argv[3]);
// opaque(): one object holds values of eight kinds under run-time keys, so no compile-time fact names the result.
const BAG: any = { a: 1, b: "s", c: [1, 2], d: { q: 1 }, e: () => 1, f: new Uint8Array(2), g: new Date(0), h: null };
function opaque(v: any): any { const k = "k" + process.argv.length; BAG[k] = v; return BAG[process.argv[9] || k]; }
const O: any = { a: 1, b: 2, c: 3, d: 4 };
if (variant === "desc") Object.defineProperty(O, "z", { value: 7, writable: false, enumerable: false, configurable: false });
const o: any = opaque(O);
function loop(o: any, n: number): number { let h = 0; for (let k = 0; k < n; k++) { o.a = k; h += o.a; } return h; }
function run(n: number): number { return loop(o, n); }
run(N / 5 | 0); const t0 = performance.now(); const cs = run(N);
console.log(`variant=${variant} checksum=${cs} ms=${(performance.now() - t0).toFixed(2)}`);
