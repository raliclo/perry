// one object through classes that extend the streams, 1000 per unit
import { Readable, Transform, Writable } from "node:stream";
import { pipeline } from "node:stream/promises";
const N = Number(process.argv[2] ?? 1);
let i = 0, sum = 0;
class Source extends Readable { _read() { this.push(i < N * 1000 ? { id: i++ } : null); } }
class Double extends Transform { _transform(row: any, _enc: any, done: any) { done(null, { double: row.id * 2 }); } }
class Sink extends Writable { _write(row: any, _enc: any, done: any) { sum += row.double; done(); } }
await pipeline(new Source({ objectMode: true }), new Double({ objectMode: true }), new Sink({ objectMode: true }));
console.log(sum);
