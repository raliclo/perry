import { createHistogram } from "node:perf_hooks";
const h: any = createHistogram(); h.record(5); const p: any = h.percentiles;
p.forEach((v: any, k: any) => console.log(typeof k, v)); console.log([...p.keys()].length, p.foo, "size" in p);
