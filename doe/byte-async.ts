// one 1 KB Buffer through a Transform and a Writable that answer later, 1000 per unit
import { Readable, Transform, Writable } from "node:stream";
import { pipeline } from "node:stream/promises";
const N = Number(process.argv[2] ?? 1);
const block = Buffer.alloc(1024, 7);
let i = 0, sum = 0;
await pipeline(
  new Readable({ read() { this.push(i++ < N * 1000 ? block : null); } }),
  new Transform({ transform(chunk, _enc, done) { queueMicrotask(() => done(null, chunk)); } }),
  new Writable({ write(chunk, _enc, done) { sum += chunk.length; process.nextTick(done); } }),
);
console.log(sum);
