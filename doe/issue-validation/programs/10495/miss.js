// The fixtures of the 2026-09-21 comment of #10495. miss_plain is its program; the other receivers are its table's.
const variant = process.argv[2]; const N = Number(process.argv[3]);
class K { constructor() { this.x = 0; this.a = 1; } }
const P = { p: 1 }; const C = Object.create(P); C.x = 0; C.a = 1;
const R = variant === "miss_class" ? new K() : variant === "miss_create" ? C : { x: 0, a: 1 };
function miss(n) { let h = 0; for (let i = 0; i < n; i++) { R.x = i; if (R.zzz === undefined) h++; } return h + R.x; }
function hit(n) { let h = 0; for (let i = 0; i < n; i++) { R.x = i; if (R.a === 1) h++; } return h + R.x; }
const run = variant === "hit_plain" ? hit : miss;
run(N / 5 | 0); const t0 = performance.now(); const cs = run(N);
console.log(`variant=${variant} checksum=${cs} ms=${(performance.now() - t0).toFixed(2)}`);
