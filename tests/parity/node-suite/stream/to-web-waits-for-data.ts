// Readable.toWeb() over a source whose data comes later than the first pull:
// an empty buffer is not the end. An error or a close before the end rejects.
import { Duplex, PassThrough, Readable } from "node:stream";
import net from "node:net";
import http from "node:http";
import "node:stream/web";

const wait = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));
const count = async (web: any) => {
  const reader = web.getReader();
  for (let n = 0; ; ) {
    const { done, value } = await reader.read();
    if (done) return n;
    n += value.length;
  }
};
const parts = async (write: (part: string) => void, end: () => void) => {
  for (let i = 0; i < 4; i++) {
    await wait(5);
    write("abc");
  }
  await wait(5);
  end();
};
const attempt = async (label: string, call: () => Promise<unknown>) => {
  try {
    console.log(label, JSON.stringify(await call()));
  } catch (error: any) {
    console.log(label, "rejected", error.name, error.code, error.message);
  }
};

await attempt("PassThrough", () => {
  const source = new PassThrough();
  parts((part) => source.write(part), () => source.end());
  return count(Readable.toWeb(source));
});
await attempt("read() that pushes later", () => {
  let n = 0;
  const source = new Readable({
    read() {
      setTimeout(() => this.push(n++ < 4 ? "abc" : null), 3);
    },
  });
  return count(Readable.toWeb(source));
});
await attempt("Duplex", () => {
  const source = new Duplex({ read() {}, write(_chunk, _encoding, done) { done(); } });
  source.end();
  parts((part) => source.push(part), () => source.push(null));
  return count(Readable.toWeb(source));
});
await attempt("Duplex.toWeb", () => {
  const source = new PassThrough();
  const { readable } = Duplex.toWeb(source) as any;
  parts((part) => source.write(part), () => source.end());
  return count(readable);
});
await attempt("async generator", () => {
  const source = Readable.from((async function* () {
    for (let i = 0; i < 4; i++) {
      await wait(5);
      yield "abc";
    }
  })());
  return count(Readable.toWeb(source));
});
await attempt("there and back", async () => {
  const source = new PassThrough();
  parts((part) => source.write(part), () => source.end());
  let n = 0;
  for await (const chunk of Readable.fromWeb(Readable.toWeb(source) as any)) n += chunk.length;
  return n;
});
await attempt("objects", async () => {
  const source = new Readable({ objectMode: true, read() {} });
  const seen: any[] = [];
  setTimeout(() => source.push({ a: 1 }), 3);
  setTimeout(() => (source.push("text"), source.push(5), source.push(null)), 8);
  for await (const value of Readable.toWeb(source) as any) seen.push(value);
  return seen;
});

const server = net.createServer((socket) => {
  parts((part) => socket.write(part), () => socket.end());
});
await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
await attempt("net.Socket", () => {
  const socket = net.connect((server.address() as any).port, "127.0.0.1");
  return count(Readable.toWeb(socket));
});
server.close();
const web = http.createServer((_request, response) => {
  parts((part) => response.write(part.repeat(9000)), () => response.end());
});
await new Promise<void>((resolve) => web.listen(0, "127.0.0.1", resolve));
await attempt("client response", async () => {
  const port = (web.address() as any).port;
  const response = await new Promise<any>((resolve) => {
    http.get({ host: "127.0.0.1", port, agent: false }, resolve);
  });
  return count(Readable.toWeb(response));
});
web.close();

await attempt("ended before toWeb", async () => {
  const source = new PassThrough();
  source.end("abc");
  await wait(5);
  return count(Readable.toWeb(source));
});
await attempt("read to its end before toWeb", async () => {
  const source = new PassThrough();
  source.end("abc");
  source.resume();
  await new Promise((resolve) => source.once("end", resolve));
  return count(Readable.toWeb(source));
});
await attempt("error after data", () => {
  const source = new PassThrough();
  source.write("abc");
  setTimeout(() => source.destroy(new Error("boom")), 10);
  return count(Readable.toWeb(source));
});
await attempt("destroy after data", () => {
  const source = new PassThrough();
  source.write("abc");
  setTimeout(() => source.destroy(), 10);
  return count(Readable.toWeb(source));
});
await attempt("error before any data", () => {
  const source = new PassThrough();
  setTimeout(() => source.destroy(new Error("boom")), 10);
  return count(Readable.toWeb(source));
});
await attempt("destroy before any data", () => {
  const source = new PassThrough();
  setTimeout(() => source.destroy(), 10);
  return count(Readable.toWeb(source));
});
await attempt("Duplex.toWeb destroyed before any data", () => {
  const source = new PassThrough();
  setTimeout(() => source.destroy(), 10);
  return count((Duplex.toWeb(source) as any).readable);
});
await attempt("destroyed before toWeb", async () => {
  const source = new PassThrough();
  source.destroy();
  await wait(5);
  return count(Readable.toWeb(source));
});
await attempt("many destroyed sources", async () => {
  // Each error is born while its web stream's controller is live.
  let rejected = 0;
  for (let i = 0; i < 300; i++) {
    const source = new PassThrough();
    const reading = count(Readable.toWeb(source));
    source.write("abc");
    await null;
    source.destroy();
    await reading.catch((error) => (rejected += error.code === "ABORT_ERR" ? 1 : 0));
  }
  return rejected;
});
await attempt("error, there and back", async () => {
  const source = new PassThrough();
  source.write("abc");
  setTimeout(() => source.destroy(new Error("boom")), 10);
  let n = 0;
  for await (const chunk of Readable.fromWeb(Readable.toWeb(source) as any)) n += chunk.length;
  return n;
});
await attempt("cancel", async () => {
  const source = new PassThrough();
  const errors: string[] = [];
  source.on("error", (error) => errors.push(error.message));
  await Readable.toWeb(source).cancel(new Error("why"));
  await wait(5);
  return [source.destroyed, errors];
});
await attempt("cancel without a listener", async () => {
  const source = new PassThrough();
  source.write("abc");
  const reader = Readable.toWeb(source).getReader();
  await reader.read();
  await reader.cancel(new Error("why"));
  await wait(5);
  return source.destroyed;
});
await attempt("cancel returns the source iterator once", async () => {
  let returned = 0;
  const iterator = {
    next: () => new Promise(() => {}),
    return: () => {
      returned++;
      return { done: true };
    },
    [Symbol.asyncIterator]() {
      return this;
    },
  };
  await Readable.toWeb(Readable.from(iterator as any)).cancel();
  await wait(5);
  return returned;
});
await attempt("back pressure", async () => {
  let reads = 0;
  const source = new Readable({
    highWaterMark: 10,
    read() {
      reads++;
      setTimeout(() => this.push(Buffer.alloc(10)), 1);
    },
  });
  const web = Readable.toWeb(source);
  await wait(80);
  const seen = reads;
  await web.cancel();
  return seen < 10;
});
const reasonOf = (error: any) => `${error.name}: ${error.message}`;
const waiting = () => ({
  next: () => new Promise<any>(() => {}),
  return: () => ({ done: true }),
  [Symbol.asyncIterator]() {
    return this;
  },
});
for (const [name, make] of [
  ["an iterator", () => Readable.from(waiting() as any)],
  ["a transform", () => new PassThrough()],
] as [string, () => any][]) {
  for (const error of [new Error("boom"), undefined]) {
    await attempt(`destroy with a read waiting on ${name}, ${error?.message}`, async () => {
      const source = make();
      const reader = Readable.toWeb(source).getReader();
      const read = reader.read().then(() => "resolved", reasonOf);
      await wait(5);
      source.destroy(error);
      return Promise.race([read, wait(500).then(() => "still waiting")]);
    });
  }
}
await attempt("a promise as a chunk", async () => {
  const payload = Promise.resolve("payload");
  const queued = new PassThrough({ objectMode: true });
  queued.end(payload);
  const first = await Readable.toWeb(queued).getReader().read();
  const later = new PassThrough({ objectMode: true });
  const read = Readable.toWeb(later).getReader().read();
  await wait(2);
  later.end(payload);
  return [first.value === payload, (await read).value === payload];
});
await attempt("promises from an iterable", async () => {
  const seen: unknown[] = [];
  const values = function* () {
    yield Promise.resolve(1);
    yield 2;
  };
  for (const source of [[Promise.resolve(1), 2], values()]) {
    const reader = Readable.toWeb(Readable.from(source)).getReader();
    for (let r = await reader.read(); !r.done; r = await reader.read()) seen.push(r.value);
  }
  return seen;
});
await attempt("an iterator that fails", async () => {
  const reader = Readable.toWeb(
    Readable.from(
      (async function* () {
        yield "one";
        await wait(1);
        throw new Error("late");
      })(),
    ),
  ).getReader();
  const seen: string[] = [];
  for (;;) {
    const r = await reader.read().catch((e: any) => ({ done: true, value: reasonOf(e) }));
    seen.push(String(r.value));
    if (r.done) return seen;
  }
});
process.exit(0);
