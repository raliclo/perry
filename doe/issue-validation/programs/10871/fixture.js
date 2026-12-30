const variant = process.argv[2]; const N = Number(process.argv[3]);
const O = { a: 1, b: 2, c: 3, d: 4 };
if (variant === "desc") Object.defineProperty(O, 'z', { value: 7, writable: false, enumerable: false, configurable: false });
function run(n) { let h = 0; for (let k = 0; k < n; k++) { O.a = k; h += O.a; } return h; }
run(N / 5 | 0); const t0 = performance.now(); const cs = run(N);
console.log(`variant=${variant} checksum=${cs} ms=${(performance.now() - t0).toFixed(2)}`);
