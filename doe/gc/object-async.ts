// one object through a Transform and a Writable that answer later, 1000 per unit
import { Readable, Transform, Writable } from "node:stream";
import { pipeline } from "node:stream/promises";
const N = Number(process.argv[2] ?? 1);
// Loops that allocate, so that a collection can come inside each callback.
let kept: { k: number }[] = [];
function churn() { kept = []; for (let k = 0; k < 4; k++) kept.push({ k }); return kept.length - 4; }
let i = 0, sum = 0;
await pipeline(
  new Readable({ objectMode: true, read() { i += churn(); this.push(i < N * 1000 ? { id: i++ } : null); } }),
  new Transform({ objectMode: true, transform(row, _enc, done) { sum += churn(); queueMicrotask(() => done(null, { double: row.id * 2 })); } }),
  new Writable({ objectMode: true, write(row, _enc, done) { sum += churn(); sum += row.double; process.nextTick(done); } }),
);
console.log(sum);
