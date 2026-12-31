// one object through two Transforms and a PassThrough into a Writable, 1000 per unit
import { PassThrough, Readable, Transform, Writable } from "node:stream";
import { pipeline } from "node:stream/promises";
const N = Number(process.argv[2] ?? 1);
// Loops that allocate, so that a collection can come inside each callback.
type Link = { k: number, next: Link | null };
let kept: Link | null = null;
function churn() {
  let left = 4; kept = null;
  while (left > 0) { kept = { k: left, next: kept }; left -= 1; }
  let sum = 0, at = kept;
  while (at !== null) { sum += at.k; at = at.next; }
  return sum - 10;
}
let i = 0, sum = 0;
const add = (n: number) => new Transform({ objectMode: true, transform(row, _enc, done) { sum += churn(); done(null, { id: row.id + n }); } });
await pipeline(
  new Readable({ objectMode: true, read() { i += churn(); this.push(i < N * 1000 ? { id: i++ } : null); } }),
  add(1), new PassThrough({ objectMode: true }), add(2),
  new Writable({ objectMode: true, write(row, _enc, done) { sum += churn(); sum += row.id; done(); } }),
);
console.log(sum);
