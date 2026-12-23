// ReadableStream.from(asyncSource) asks for one item per read and takes it on
// whatever turn it arrives. It used to read the whole source at once, running
// microtasks only, so the stream ended at the first real wait. A request that
// a server receives is such a source.
import { Readable } from "node:stream";
const encoder = new TextEncoder();
const wait = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));
const from = (source: any): ReadableStream<any> => (ReadableStream as any).from(source);
async function* letters() {
  for (const letter of ["x", "y", "z"]) {
    await wait(2);
    yield encoder.encode(letter);
  }
}
const show = async (label: string, run: () => any) => {
  try {
    console.log(label, JSON.stringify(await run()));
  } catch (error: any) {
    console.log(label, error.name, error.message);
  }
};
const all = async (stream: ReadableStream<any>) => {
  const values: any[] = [];
  for await (const value of stream as any) values.push(value);
  return values;
};

await show("late items", async () => (await all(from(letters()))).map((b) => new TextDecoder().decode(b)));
await show("Response", () => new Response(letters() as any).text());
await show("Response of a Node stream", () => {
  const source = new Readable({ read() {} });
  setTimeout(() => source.push("one "), 2);
  setTimeout(() => { source.push("two"); source.push(null); }, 6);
  return new Response(source as any).text();
});
await show("reads no further than asked", async () => {
  let count = 0;
  const reader = from((async function* () { while (count < 50) yield ++count; })()).getReader();
  await wait(2);
  const before = count;
  const first = await reader.read();
  await wait(2);
  return [before, first, count];
});
await show("throws late", async () => {
  const reader = from((async function* () { yield 1; await wait(1); throw new RangeError("late"); })()).getReader();
  console.log(JSON.stringify(await reader.read()));
  return reader.read();
});
await show("next() throws", () => all(from({ [Symbol.asyncIterator]: () => ({ next() { throw new RangeError("now"); } }) })));
await show("next() gives no object", () => all(from({ [Symbol.asyncIterator]: () => ({ next: async () => 1 }) })));
await show("cancel", async () => {
  const seen: any[] = [];
  const reader = from({
    [Symbol.asyncIterator]: () => ({
      next: async () => ({ done: false, value: 1 }),
      return: async (reason: any) => { seen.push(reason); return {}; },
    }),
  }).getReader();
  await reader.read();
  seen.push((await reader.cancel("enough")) === undefined);
  return [...seen, await reader.read()];
});
await show("cancel runs finally", async () => {
  let cleaned = false;
  const reader = from((async function* () { try { yield 1; yield 2; } finally { cleaned = true; } })()).getReader();
  await reader.read();
  await reader.cancel();
  return cleaned;
});
await show("cancel while waiting", async () => {
  let release: any;
  const reader = from({ [Symbol.asyncIterator]: () => ({ next: () => new Promise((resolve) => (release = resolve)) }) }).getReader();
  const pending = reader.read();
  await wait(1);
  await reader.cancel();
  release({ done: false, value: 1 });
  return [await pending, await reader.read()];
});
await show("tee", async () => {
  const [a, b] = from(letters()).tee();
  return Promise.all([new Response(a).text(), new Response(b).text()]);
});
await show("pipeThrough", async () => {
  const upper = new TransformStream({ transform(chunk: string, c: any) { c.enqueue(chunk.toUpperCase()); } });
  return all(from((async function* () { yield "a"; await wait(1); yield "b"; })()).pipeThrough(upper));
});
await show("empty", () => all(from((async function* () {})())));
