// The two loops of bench.ts alone in a file, as the comment of 2026-12-28 describes. Reconstructed.
const variant = process.argv[2] || "any"; const N = Number(process.argv[3] || "400000");
function fill(d: any, n: number): void { for (let j = 0; j < n; j++) d[j] = (j * 7) & 0xfffff; }
function sum(d: any, n: number): number { let s = 0; for (let j = 0; j < n; j++) s += d[j]; return s; }
const d: any = new Array(80).fill(0);
function run(n: number): number { let acc = 0; for (let r = 0; r < n; r++) { fill(d, 76); acc = (acc + sum(d, 76)) % 1000000007; } return acc; }
run(N / 5 | 0); const t0 = performance.now(); const cs = run(N);
console.log(`variant=${variant} checksum=${cs} ms=${(performance.now() - t0).toFixed(2)}`);
