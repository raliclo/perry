// write() of one 1 KB Buffer by the program, 1000 per unit
import { Writable } from "node:stream";
const N = Number(process.argv[2] ?? 1);
const block = Buffer.alloc(1024, 7);
let sum = 0;
const sink = new Writable({ write(chunk, _enc, done) { sum += chunk.length; done(); } });
for (let i = 0; i < N * 1000; i++) if (!sink.write(block)) sum++;
sink.end(() => console.log(sum));
