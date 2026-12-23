// A Request built from a ReadableStream keeps the stream until the body is read,
// so the chunks may arrive on any later turn. A server that hands an incoming
// POST over this way needs it for `request.json()` and `request.formData()`.
const encoder = new TextEncoder();
const wait = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));
const later = (...parts: string[]) =>
  new ReadableStream({
    async start(controller) {
      for (const part of parts) {
        await wait(2);
        controller.enqueue(encoder.encode(part));
      }
      controller.close();
    },
  });
const post = (body: any, headers: any = {}) =>
  new Request("http://x/", { method: "POST", body, headers, duplex: "half" } as any);
const show = async (label: string, run: () => any) => {
  try {
    console.log(label, await run());
  } catch (error: any) {
    console.log(label, error.name, error.message);
  }
};

await show("json", () => post(later('{"a":', '[1,"稻"]}')).json());
await show("text", () => post(later("one ", "two")).text());
await show("arrayBuffer", async () => (await post(later("abc")).arrayBuffer()).byteLength);
await show("bytes", async () => [...(await post(later("abc")).bytes())]);
await show("blob", async () => {
  const blob = await post(later("abc"), { "content-type": "text/x" }).blob();
  return `${blob.size} ${blob.type}`;
});
await show("formData", async () => {
  const text = '--B\r\nContent-Disposition: form-data; name="n"\r\n\r\n稻 1\r\n--B--\r\n';
  const form = await post(later(text.slice(0, 20), text.slice(20)), {
    "content-type": "multipart/form-data; boundary=B",
  }).formData();
  return JSON.stringify([...form.entries()]);
});

await show("body is the stream", async () => {
  const request = post(later("a", "b"));
  const body: any = request.body;
  const before = [body instanceof ReadableStream, request.body === body, request.bodyUsed];
  const reader = body.getReader();
  let text = "";
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    text += new TextDecoder().decode(value);
  }
  return JSON.stringify([...before, text, request.bodyUsed]);
});
await show("used flag", async () => {
  const request = post(later("a"));
  const pending = request.text();
  const during = request.bodyUsed;
  return `${during} ${await pending} ${request.bodyUsed} ${(request.body as any).locked}`;
});
await show("clone", async () => {
  const request = post(later("a", "b"));
  const clone = request.clone();
  return `${await clone.text()} ${await request.text()}`;
});
await show("clone of a clone", async () => {
  const request = post(later("a", "b"));
  const clone = request.clone().clone();
  return `${await clone.text()} ${await request.text()}`;
});
await show("copy", async () => {
  const request = post(later("a", "b"));
  const copy = new Request(request);
  return `${request.bodyUsed} ${copy.bodyUsed} ${await copy.text()}`;
});
await show("subclass", () => {
  class Sub extends Request {}
  return new Sub("http://x/", { method: "POST", body: later("sub"), duplex: "half" } as any).text();
});
await show("queued", () => {
  const body = new ReadableStream({ start(c) { c.enqueue(encoder.encode("now")); c.close(); } });
  return post(body).text();
});
await show("async iterable", () => post((async function* () { yield encoder.encode("x"); yield encoder.encode("y"); })()).text());
const failing = async function* () { yield encoder.encode("x"); throw new RangeError("late"); };
await show("iterable that throws", () => post(failing()).text());
await show("response, iterable that throws", () => new Response(failing() as any).text());

const read = post(later("a"));
await read.text();
await show("second read", () => read.text());
await show("clone after read", () => read.clone());
const locked = post(later("a"));
(locked.body as any).getReader();
await show("locked", () => locked.text());
const taken = later("a");
taken.getReader();
await show("made from a locked stream", () => post(taken));
await show("copy with a locked stream", () =>
  new Request(post("x"), { body: taken, duplex: "half" } as any));
const begun = later("a", "b");
const first = begun.getReader();
await first.read();
first.releaseLock();
await show("made from a stream that was read", () => post(begun));
await show("copy with a stream that was read", () =>
  new Request(post("x"), { body: begun, duplex: "half" } as any));
const source = post(later("a"));
const reading = source.text();
await show("made from a body in use", () => post(source.body));
console.log(await reading);
await show("stream error", () =>
  post(new ReadableStream({ async pull(c) { await wait(1); c.error(new RangeError("boom")); } })).text());
