// one 1 KB Buffer through gzip and gunzip, 100 per unit
import { Readable, Writable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { createGunzip, createGzip } from "node:zlib";
const N = Number(process.argv[2] ?? 1);
const block = Buffer.alloc(1024, 7);
let i = 0, sum = 0;
await pipeline(
  new Readable({ read() { this.push(i++ < N * 100 ? block : null); } }),
  createGzip({ level: 1 }),
  createGunzip(),
  new Writable({ write(chunk, _enc, done) { sum += chunk.length; done(); } }),
);
console.log(sum);
