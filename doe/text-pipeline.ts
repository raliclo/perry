// one string through a Transform into a Writable, both of bytes, 1000 per unit
import { Readable, Transform, Writable } from "node:stream";
import { pipeline } from "node:stream/promises";
const N = Number(process.argv[2] ?? 1);
let i = 0, sum = 0;
await pipeline(
  new Readable({ read() { this.push(i < N * 1000 ? "line " + i++ + "\n" : null); } }),
  new Transform({ transform(chunk, _enc, done) { done(null, chunk.toString().toUpperCase()); } }),
  new Writable({ write(chunk, _enc, done) { sum += chunk.length; done(); } }),
);
console.log(sum);
