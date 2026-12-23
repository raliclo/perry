// A destination that was ended or destroyed before the pipeline began takes
// nothing more: a pipeline with data for it fails, one without data resolves.
import { createWriteStream, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { PassThrough, Readable, Writable } from "node:stream";
import { pipeline } from "node:stream/promises";

const dir = mkdtempSync(join(tmpdir(), "perry-ended-"));
let files = 0;
const file = () => createWriteStream(join(dir, String(files++)));
const writable = () => new Writable({ write: (_chunk, _encoding, done) => done() });
const some = async function* () {
  yield "a";
  yield "b";
};
const none = async function* () {};
const through = async function* (source: AsyncIterable<unknown>) {
  for await (const chunk of source) yield chunk;
};
// Its first chunk comes after the destination has finished.
const late = () => {
  const source = new Readable({ read() {} });
  setTimeout(() => {
    if (source.destroyed) return;
    source.push("a");
    source.push(null);
  }, 100);
  return source;
};
const silent = () => new Readable({ read() {} });
const attempt = async (label: string, run: Promise<unknown>) => {
  let timer: any;
  const limit = new Promise((resolve) => (timer = setTimeout(() => resolve("hangs"), 2000)));
  const outcome = run.then(() => "resolved", (error) => error.code);
  console.log(label, await Promise.race([outcome, limit]));
  clearTimeout(timer);
};
const ended = <T extends Writable>(stream: T) => {
  stream.on("error", () => {});
  stream.end();
  return stream;
};
const destroyed = <T extends Writable>(stream: T) => {
  stream.on("error", () => {});
  stream.destroy();
  return stream;
};

await attempt("ended file, generator", pipeline(some, ended(file())));
await attempt("ended file, nothing", pipeline(none, ended(file())));
await attempt("ended file, array", pipeline(["a"], ended(file())));
await attempt("ended file, stream", pipeline(Readable.from(["a"]), ended(file())));
await attempt("ended file, function", pipeline(Readable.from(["a"]), through, ended(file())));
await attempt("ended writable, generator", pipeline(some, ended(writable())));
await attempt("ended writable, nothing", pipeline(none, ended(writable())));
await attempt("ended writable, array", pipeline(["a"], ended(writable())));
await attempt("ended writable, function", pipeline(Readable.from(["a"]), through, ended(writable())));
for (const [name, make] of [["file", file], ["writable", writable]] as const) {
  for (const [kind, source] of [["late", late], ["silent", silent]] as const) {
    const destination = ended(make());
    await attempt(`ended ${name}, ${kind} stream`, pipeline(source(), destination));
    console.log("error on the destination:", !!destination.errored);
  }
}
await attempt("destroyed file, generator", pipeline(some, destroyed(file())));
await attempt("destroyed file, function", pipeline(Readable.from(["a"]), through, destroyed(file())));
await attempt("destroyed writable, generator", pipeline(some, destroyed(writable())));
await attempt("destroyed writable, function", pipeline(Readable.from(["a"]), through, destroyed(writable())));
await attempt("destroyed writable, nothing", pipeline(none, destroyed(writable())));
await attempt("open file", pipeline(some, through, file()));
await attempt("open stream", pipeline(some, through, new PassThrough().resume()));
rmSync(dir, { recursive: true, force: true });
