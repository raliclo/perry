import { createWriteStream, mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os"; import { join } from "node:path";
import { PassThrough, Readable } from "node:stream"; import { pipeline } from "node:stream/promises";
const dir = mkdtempSync(join(tmpdir(), "p-")); let n = 0;
const some = async function* () { yield "a"; yield "b"; };
const through = async function* (s: AsyncIterable<unknown>) { for await (const c of s) yield c; };
for (let i = 0; i < 6; i++) {
  const p = join(dir, String(n++));
  const w = createWriteStream(p); const r = Readable.from(some());
  await new Promise((ok) => { w.on("finish", ok); r.pipe(w); }); console.log("pipe", readFileSync(p, "utf8"));
  const q = join(dir, String(n++)); await pipeline(Readable.from(some()), createWriteStream(q)); console.log("pipeline", readFileSync(q, "utf8"));
  const t = join(dir, String(n++)); await pipeline(some, through, createWriteStream(t)); console.log("stages", readFileSync(t, "utf8"));
  await pipeline(some, through, new PassThrough().resume()); console.log("pass");
}
