// one 1 KB Buffer of a Readable with for await, 1000 per unit
import { Readable } from "node:stream";
const N = Number(process.argv[2] ?? 1);
const block = Buffer.alloc(1024, 7);
let i = 0, sum = 0;
const source = new Readable({ read() { this.push(i++ < N * 1000 ? block : null); } });
for await (const chunk of source) sum += chunk.length;
console.log(sum);
