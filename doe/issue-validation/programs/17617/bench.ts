// uuid 14 v4(): `if (!buf && !options && crypto.randomUUID) return crypto.randomUUID();`
import { randomUUID as nodeRandomUUID } from "node:crypto";
const variant = process.argv[2] || "uuid_v4"; const N = Number(process.argv[3] || "300000");
const hoisted = crypto.randomUUID.bind(crypto);
const ops: Record<string, () => number> = {
  uuid_v4: () => (crypto.randomUUID ? crypto.randomUUID().length : 0), // two property reads + call (uuid shape)
  read_only: () => (crypto.randomUUID ? 36 : 0),                        // the property read alone
  hoisted: () => hoisted().length,                                      // no per-call read: call cost only
  node_crypto: () => nodeRandomUUID().length,                           // control: node:crypto export
};
const op = ops[variant];
function run(n: number): number { let acc = 0; for (let i = 0; i < n; i++) acc += op(); return acc; }
run(N / 5 | 0); const t0 = performance.now(); const cs = run(N);
console.log(`variant=${variant} checksum=${cs} ms=${(performance.now() - t0).toFixed(2)}`);
