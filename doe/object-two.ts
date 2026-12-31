// one object through two Transforms and a PassThrough into a Writable, 1000 per unit
import { PassThrough, Readable, Transform, Writable } from "node:stream";
import { pipeline } from "node:stream/promises";
const N = Number(process.argv[2] ?? 1);
let i = 0, sum = 0;
const add = (n: number) => new Transform({ objectMode: true, transform(row, _enc, done) { done(null, { id: row.id + n }); } });
await pipeline(
  new Readable({ objectMode: true, read() { this.push(i < N * 1000 ? { id: i++ } : null); } }),
  add(1), new PassThrough({ objectMode: true }), add(2),
  new Writable({ objectMode: true, write(row, _enc, done) { sum += row.id; done(); } }),
);
console.log(sum);
