import { createHistogram } from "node:perf_hooks";
const h: any = createHistogram(); h.record(5); const p: any = h.percentiles;
console.log(p.size, p.get(100), p.has(100), p.set(1, 2) === p, p.delete(1));
console.log(h.percentiles.size, h.percentiles.get(100));
