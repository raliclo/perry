// one 1 KB Buffer through a Transform into a Writable, 1000 per unit
import { Readable, Transform, Writable } from "node:stream";
import { pipeline } from "node:stream/promises";
const N = Number(process.argv[2] ?? 1);
const block = Buffer.alloc(1024, 7);
// Loops that allocate, so that a collection can come inside each callback.
let kept: { k: number }[] = [];
function churn() { kept = []; for (let k = 0; k < 4; k++) kept.push({ k }); return kept.length - 4; }
let i = 0, sum = 0;
await pipeline(
  new Readable({ read() { i += churn(); this.push(i++ < N * 1000 ? block : null); } }),
  new Transform({ transform(chunk, _enc, done) { sum += churn(); done(null, chunk.subarray(1)); } }),
  new Writable({ write(chunk, _enc, done) { sum += churn(); sum += chunk.length; done(); } }),
);
console.log(sum);
