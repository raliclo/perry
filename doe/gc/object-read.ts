// sizes: 20 160
// operation: one object read from a Readable with for await, 1000 per unit
import { Readable } from "node:stream";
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
const source = new Readable({ objectMode: true, read() { i += churn(); this.push(i < N * 1000 ? { id: i++ } : null); } });
for await (const row of source) sum += row.id;
console.log(sum);
