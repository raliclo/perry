// The issue's program with receivers that no compile-time fact names (opaque()). Not from the issue.
// opaque(): one object holds values of eight kinds under run-time keys, so no compile-time fact names the result.
const BAG: any = { a: 1, b: "s", c: [1, 2], d: { q: 1 }, e: () => 1, f: new Uint8Array(2), g: new Date(0), h: null };
function opaque(v: any): any { const k = "k" + process.argv.length; BAG[k] = v; return BAG[process.argv[9] || k]; }
// Dynamic method calls on untyped receivers: prototype methods (lodash Stack/MapCache, decimal.js P.plus),
// Function.prototype.call trampolines (hasOwnProperty.call, iteratee.call), Array push on `any`.
const variant = process.argv[2]; const N = Number(process.argv[3]);
function Cache(this: any) { this.size = 0; }
Cache.prototype.fetch = function (v: number) { return v + 1; };
const hasOwnProperty = Object.prototype.hasOwnProperty;
const add: any = opaque(function (a: number, b: number) { return a + b; });
const fnc: any = opaque(new (Cache as any)());
const obj: any = opaque({ a: 1, b: 2, c: 3 });
const arrAny: any = opaque([]); const arrTyped: number[] = [];
function run(n: number): number {
  let s = 0;
  if (variant === "fnproto_any") for (let i = 0; i < n; i++) s += fnc.fetch(i);            // function-ctor instance, prototype method
  else if (variant === "hasown_call") for (let i = 0; i < n; i++) s += hasOwnProperty.call(obj, "b") ? 1 : 0;
  else if (variant === "hasown_method") for (let i = 0; i < n; i++) s += obj.hasOwnProperty("b") ? 1 : 0;
  else if (variant === "fn_call") for (let i = 0; i < n; i++) s += add.call(null, i, 1);
  else if (variant === "fn_direct") for (let i = 0; i < n; i++) s += add(i, 1);           // control
  else if (variant === "push_any") for (let i = 0; i < n; i++) { arrAny.push(i); if (arrAny.length > 8) arrAny.length = 0; s += arrAny.length; }
  else if (variant === "push_typed") for (let i = 0; i < n; i++) { arrTyped.push(i); if (arrTyped.length > 8) arrTyped.length = 0; s += arrTyped.length; }
  return s;
}
run(N / 5 | 0); const t0 = performance.now(); const cs = run(N);
console.log(`variant=${variant} checksum=${cs} ms=${(performance.now() - t0).toFixed(2)}`);
