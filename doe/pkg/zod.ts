import { z } from "zod";
const s = z.object({ a: z.string().min(2), b: z.number().int(), c: z.array(z.object({ d: z.boolean().optional() })) }); const n = Number(process.argv[2]); let t = 0;
const run = (n: number) => { for (let i = 0; i < n; i++) { const r = s.safeParse({ a: i % 3 ? "xx" : "x", b: i, c: [{ d: true }, {}] }); t += r.success ? 1 : 2; } };
run(n / 5 | 0); const t0 = performance.now(); run(n); console.log(`sum=${t} ms=${(performance.now() - t0).toFixed(2)}`);
