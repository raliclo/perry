import { LRUCache } from "lru-cache";
const c = new LRUCache<number, number>({ max: 500 }); const n = Number(process.argv[2]); let t = 0;
const run = (n: number) => { for (let i = 0; i < n; i++) { const k = (i * 7) % 900; const v = c.get(k); if (v === undefined) c.set(k, i); else t = (t + v) | 0; } };
run(n / 5 | 0); const t0 = performance.now(); run(n); console.log(`sum=${t} size=${c.size} ms=${(performance.now() - t0).toFixed(2)}`);
