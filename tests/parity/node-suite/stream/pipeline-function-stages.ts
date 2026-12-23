// pipeline() with function stages over sources that are complete at the call:
// every chunk reaches a destination that takes its time.
import { PassThrough, Readable, Transform, Writable } from "node:stream";
import { pipeline } from "node:stream/promises";

const slow = (seen: string[], highWaterMark = 16) =>
  new Writable({
    highWaterMark,
    write(chunk, _encoding, done) {
      seen.push(String(chunk));
      setTimeout(done, 2);
    },
  });
const same = async function* (source: AsyncIterable<any>) {
  yield* source;
};
const upper = async function* (source: AsyncIterable<any>) {
  for await (const chunk of source) yield String(chunk).toUpperCase();
};
const attempt = async (label: string, call: (seen: string[]) => Promise<unknown>) => {
  const seen: string[] = [];
  try {
    const value = await call(seen);
    console.log(label, seen.join(), value === undefined ? "" : JSON.stringify(value));
  } catch (error: any) {
    console.log(label, seen.join(), "rejected", error.name, error.message);
  }
};
const abc = ["a", "b", "c"];

await attempt("Readable.from", (seen) => pipeline(Readable.from(abc), same, slow(seen)));
await attempt("array", (seen) => pipeline(abc, upper, slow(seen)));
await attempt("generator function", (seen) =>
  pipeline(function* () { yield* abc; }, upper, slow(seen)));
await attempt("async generator function", (seen) =>
  pipeline(async function* () { yield* abc; }, upper, slow(seen)));
await attempt("generator object", (seen) =>
  pipeline((async function* () { yield* abc; })(), upper, slow(seen)));
await attempt("ended stream", (seen) => {
  const source = new PassThrough();
  source.end("abc");
  return pipeline(source, upper, slow(seen));
});
await attempt("through a transform", (seen) => {
  const twice = new Transform({ transform: (chunk, _encoding, done) => done(null, chunk + chunk) });
  return pipeline(Readable.from(abc), upper, twice, slow(seen));
});
await attempt("many chunks, small buffer", async (seen) => {
  const chunks = Array.from({ length: 50 }, (_, i) => `${i};`);
  await pipeline(Readable.from(chunks), same, slow(seen, 1));
  return [seen.length, seen.splice(0).join("") === chunks.join("")];
});
await attempt("ends in a function", () =>
  pipeline(abc, upper, async (source: any) => {
    let all = "";
    for await (const chunk of source) all += chunk;
    return all;
  }));
await attempt("source function to function", () =>
  pipeline(function* () { yield* abc; }, async (source: any) => {
    let n = 0;
    for await (const _ of source) n++;
    return n;
  }));
await attempt("generator throws", (seen) =>
  pipeline(Readable.from(abc), async function* (source: any) {
    for await (const chunk of source) {
      if (String(chunk) === "b") throw new Error("no b");
      yield chunk;
    }
  }, slow(seen)));
await attempt("source function throws", (seen) =>
  pipeline(() => { throw new Error("no source"); }, same as any, slow(seen)));
await attempt("destination fails", () =>
  pipeline(Readable.from(abc), same, new Writable({
    write: (_chunk, _encoding, done) => done(new Error("disk full")),
  })));
process.exit(0);
