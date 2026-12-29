// the read of uuid.ts after a program assigned to a member of another module
import fs from "node:fs";
const N = Number(process.argv[3]); (fs as any).doeMember = 1; let acc = 0;
const t0 = performance.now();
for (let i = 0; i < N; i++) acc += crypto.randomUUID ? 36 : 0;
console.log(`checksum=${acc} ms=${(performance.now() - t0).toFixed(3)}`);
