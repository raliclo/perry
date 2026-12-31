import { createHistogram } from "node:perf_hooks";
import * as http from "node:http";
const h: any = createHistogram(); h.record(5); const p: any = h.percentiles; let n = 0;
const next = () => { n++; return n; };
console.log(p.get(next()), p.has(next()), p.set(next(), next()) === p, p.get(3), p.delete(next() - 2), p.size);
const s: any = (http.createServer as any)({ uniqueHeaders: ["A", "b"] }, () => {});
const u: any = s[Object.getOwnPropertySymbols(s).find((x) => x.description === "kUniqueHeaders")!];
console.log(u.has("a" + (next() ? "" : "x")), u.add("c" + (next() ? "" : "x")) === u, u.delete("b"), u.size);
