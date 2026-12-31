// a file of 100 KB per unit copied with streams of 4 KB
import { createReadStream, createWriteStream, statSync, unlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { pipeline } from "node:stream/promises";
const N = Number(process.argv[2] ?? 1);
const from = `${tmpdir()}/doe-${process.pid}.in`, to = `${tmpdir()}/doe-${process.pid}.out`;
writeFileSync(from, Buffer.alloc(N * 100 * 1024, 7));
await pipeline(createReadStream(from, { highWaterMark: 4096 }), createWriteStream(to));
console.log(statSync(to).size);
unlinkSync(from); unlinkSync(to);
