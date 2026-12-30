// The fixture of the 2026-09-21 comment of #10496: the object escapes before its keys are added. t4 - t1 = three added keys.
const variant = process.argv[2]; const N = Number(process.argv[3]);
const SINK = [0];
function t1(n) { let h = 0; for (let k = 0; k < n; k++) { const o = {}; SINK[0] = o; o.a = k; h += o.a; } return h; }
function t4(n) { let h = 0; for (let k = 0; k < n; k++) { const o = {}; SINK[0] = o; o.a = k; o.b = k; o.c = k; o.d = k; h += o.a; } return h; }
const run = variant === "t1" ? t1 : t4;
run(N / 5 | 0); const t0 = performance.now(); const cs = run(N);
console.log(`variant=${variant} checksum=${cs} ms=${(performance.now() - t0).toFixed(2)}`);
