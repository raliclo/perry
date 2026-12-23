// A branch of a tee can be tee'd again (`request.clone().clone()`): its chunks,
// close, error and cancel all come from the stream it was split from, and every
// read of an inner branch settles.
const encoder = new TextEncoder();
const decoder = new TextDecoder();
const wait = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));
const now = () => new ReadableStream({ start(c) { c.enqueue(encoder.encode("p")); c.enqueue(encoder.encode("q")); c.close(); } });
const late = () => new ReadableStream({
  async start(c) { for (const part of ["p", "q"]) { await wait(1); c.enqueue(encoder.encode(part)); } c.close(); },
});
const reader = async (stream: ReadableStream) => {
  const from = stream.getReader();
  let text = "";
  for (;;) {
    const { done, value } = await from.read();
    if (done) return text;
    text += decoder.decode(value);
  }
};
const body = (stream: ReadableStream) => new Response(stream).text();
const show = async (label: string, run: () => Promise<any>) => {
  let timer: any;
  const result = run().then((v) => JSON.stringify(v), (e) => `${e.name} ${e.message}`);
  const hang = new Promise<string>((resolve) => { timer = setTimeout(resolve, 2000, "HANGS"); });
  console.log(label, await Promise.race([result, hang]));
  clearTimeout(timer);
};

for (const [source, make] of Object.entries({ now, late })) {
  for (const [kind, read] of Object.entries({ reader, body })) {
    const inTurn = async (...streams: ReadableStream[]) => {
      const texts: string[] = [];
      for (const stream of streams) texts.push(await read(stream));
      return texts;
    };
    await show(`${source} ${kind} left`, async () => { const [a, b] = make().tee(); const [c, d] = a.tee(); return inTurn(c, d, b); });
    await show(`${source} ${kind} right`, async () => { const [a, b] = make().tee(); const [c, d] = b.tee(); return inTurn(d, a, c); });
    await show(`${source} ${kind} outer first`, async () => { const [a, b] = make().tee(); const [c, d] = b.tee(); return inTurn(a, c, d); });
    await show(`${source} ${kind} together`, async () => { const [a, b] = make().tee(); const [c, d] = b.tee(); return Promise.all([a, c, d].map(read)); });
    await show(`${source} ${kind} three deep`, async () => {
      const [a, b] = make().tee(); const [c, d] = b.tee(); const [e, f] = d.tee();
      return inTurn(f, e, c, a);
    });
  }
}
await show("error", async () => {
  const source = new ReadableStream({ async start(c) { await wait(1); c.enqueue(encoder.encode("x")); await wait(1); c.error(new RangeError("late")); } });
  const [a, b] = source.tee();
  const [c, d] = b.tee();
  const results = await Promise.allSettled([a, c, d].map(reader));
  return results.map((r: any) => r.reason?.name);
});
await show("one inner branch cancelled", async () => { const [a, b] = late().tee(); const [c, d] = b.tee(); c.cancel(); return [await reader(d), await reader(a)]; });
await show("both inner branches cancelled", async () => { const [a, b] = late().tee(); const [c, d] = b.tee(); c.cancel(); d.cancel(); return reader(a); });
await show("Response clone of a clone", async () => { const r = new Response(late()); const c = r.clone().clone(); return [await c.text(), await r.text()]; });

const bytes = (...sizes: number[]) => new ReadableStream({
  type: "bytes",
  async start(c: any) { for (const size of sizes) { await wait(1); c.enqueue(new Uint8Array(size).fill(size)); } c.close(); },
} as any);
const byob = async (stream: ReadableStream, View: any = Uint8Array) => {
  const from = (stream as any).getReader({ mode: "byob" });
  const read: any[] = [];
  for (;;) {
    const { done, value } = await from.read(new View(2));
    if (done) return read;
    read.push([...value]);
  }
};
await show("byob, inner branches in turn", async () => { const [a, b] = bytes(3, 1).tee(); const [c, d] = b.tee(); return [await byob(d), await byob(c), await byob(a)]; });
await show("byob, together", async () => { const [a, b] = bytes(3, 1).tee(); const [c, d] = b.tee(); return Promise.all([byob(a), byob(c), reader(d).then((text) => text.length)]); });
await show("byob, ends inside an element", async () => {
  const [a, b] = bytes(3).tee(); const [c, d] = b.tee();
  return (await Promise.allSettled([byob(a, Uint16Array), byob(c, Uint16Array), byob(d)])).map((r: any) => r.value ?? `${r.reason.name} ${r.reason.message}`);
});
