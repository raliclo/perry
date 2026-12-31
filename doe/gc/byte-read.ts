// one 1 KB Buffer of a Readable with for await, 1000 per unit
import { Readable } from "node:stream";
const N = Number(process.argv[2] ?? 1);
const block = Buffer.alloc(1024, 7);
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
const source = new Readable({ read() { i += churn(); this.push(i++ < N * 1000 ? block : null); } });
for await (const chunk of source) sum += chunk.length;
console.log(sum);
