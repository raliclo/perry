// compose() runs its stages live: data that comes later, backpressure, the end
// and errors all pass through the composed stream.
import { Duplex, PassThrough, Readable, Transform, Writable, compose } from "node:stream";
import { text } from "node:stream/consumers";

const wait = (ms: number) => new Promise<any>((r) => setTimeout(r, ms, "never settled"));
const upper = () => new Transform({ transform(c, _e, cb) { cb(null, String(c).toUpperCase()); } });
const slowUpper = () => new Transform({ transform(c, _e, cb) { setTimeout(() => cb(null, String(c).toUpperCase()), 1); } });
async function* mark(source: any) { for await (const chunk of source) yield String(chunk) + "!"; }
async function* count(source: any) { let n = 0; for await (const chunk of source) yield String(chunk) + n++; }
function late() {
  const source = new Readable({ read() {} });
  source.push("0");
  setTimeout(() => source.push("a"), 2);
  setTimeout(() => source.push(null), 5);
  return source;
}
const watch = (stream: any, log: string[]) => {
  for (const event of ["error", "end", "finish", "close"]) stream.on(event, (e: any) => log.push(event + (e ? " " + (e.code ?? e.message) : "")));
  return stream;
};

async function writable() {
  const kinds: Record<string, () => any> = {
    "two PassThroughs": () => compose(new PassThrough(), new PassThrough()),
    "Transform, PassThrough": () => compose(upper(), new PassThrough()),
    "slow Transform, PassThrough": () => compose(slowUpper(), new PassThrough()),
    "function": () => compose(mark as any),
    "function, PassThrough": () => compose(mark as any, new PassThrough()),
    "Transform, counting function": () => compose(upper(), count as any),
  };
  for (const [name, create] of Object.entries(kinds)) {
    const stream = create();
    const log: string[] = [];
    const seen: string[] = [];
    stream.on("data", (chunk: any) => seen.push(String(chunk)));
    watch(stream, log);
    console.log(name + ":", stream.readable, stream.writable, stream.readableObjectMode, stream.writableObjectMode);
    stream.write("a");
    await wait(5);
    stream.write("b");
    stream.end("c");
    await wait(30);
    console.log(" ", seen.join(" "), "|", log.join(", "), "|", stream.destroyed);
  }
}

async function readable() {
  const kinds: Record<string, () => any> = {
    "late source, Transform": () => compose(late(), upper()),
    "late source, slow Transform, function": () => compose(late(), slowUpper(), mark as any),
    "late source": () => compose(late()),
    "method": () => (late() as any).compose(upper()),
    "array, function": () => compose(["a", "b"] as any, mark as any),
    "generator object, Transform": () => compose((async function* () { yield "a"; await wait(2); yield "b"; })() as any, upper()),
    "empty, Transform": () => compose(Readable.from([]), upper()),
  };
  for (const [name, create] of Object.entries(kinds)) {
    const results: any[] = [];
    results.push(await Promise.race([text(create()), wait(200)]));
    results.push((await Promise.race([create().toArray(), wait(200)])).toString());
    const loop = async () => { const seen: string[] = []; for await (const chunk of create()) seen.push(String(chunk)); return seen.join(" "); };
    results.push(await Promise.race([loop(), wait(200)]));
    const stream = create();
    results.push(stream.readable, stream.writable);
    stream.resume();
    console.log(name + ":", results.join(" | "));
  }
}

async function failures() {
  const cases: Record<string, (log: string[]) => any> = {
    "destroy()": (log) => { watch(compose(upper(), new PassThrough()), log).destroy(); },
    "destroy(err)": async (log) => {
      const stages = [upper(), new PassThrough()];
      watch(compose(...(stages as [any, any])), log).destroy(new Error("d"));
      await wait(10);
      log.push(stages.map((s) => s.destroyed).join(" "));
    },
    "destroy() after the end": async (log) => {
      const stream = watch(compose(upper(), new PassThrough()), log);
      stream.resume();
      stream.end("x");
      await wait(10);
      stream.destroy();
    },
    "source fails": (log) => {
      const source = new Readable({ read() {} });
      watch(compose(source, upper()), log);
      source.push("a");
      setTimeout(() => source.destroy(new Error("s")), 2);
    },
    "source closes early": (log) => {
      const source = new Readable({ read() {} });
      watch(compose(source, upper()), log);
      setTimeout(() => source.destroy(), 2);
    },
    "last stage fails": (log) => {
      const stream = watch(compose(upper(), new Transform({ transform(_c, _e, cb) { cb(new Error("t")); } })), log);
      stream.write("a");
    },
    "function throws": (log) => {
      const stream = watch(compose(async function* (source: any) { for await (const chunk of source) { yield chunk; throw new Error("f"); } } as any), log);
      stream.on("data", (chunk: any) => log.push("data " + chunk));
      stream.write("a");
      stream.write("b");
    },
    "a loop that stops": async (log) => {
      const source = Readable.from(["a", "b", "c"]);
      const stream = compose(source, upper());
      for await (const chunk of stream) { log.push(String(chunk)); break; }
      await wait(10);
      log.push(`${stream.destroyed} ${source.destroyed}`);
    },
    "a sink as the last stage": (log) => {
      const stream = watch(compose(upper(), new Writable({ write(chunk, _e, cb) { log.push("write " + chunk); setTimeout(cb, 2); } })), log);
      log.push(`${stream.readable} ${stream.writable}`);
      stream.end("a");
    },
    "Readable as the last stage": () => { compose(upper(), new Readable({ read() {} }) as any); },
    "Writable in the middle": () => { compose(upper(), new Writable({ write() {} }) as any, upper()); },
    "a number as a stage": () => { compose(upper(), 5 as any); },
    "one Duplex": (log) => { const one = new Duplex({ read() {}, write(_c, _e, cb) { cb(); } }); log.push(String(compose(one) === one)); },
  };
  for (const [name, run] of Object.entries(cases)) {
    const log: string[] = [];
    try { await run(log); } catch (e: any) { log.push("throws " + e.code); }
    await wait(20);
    console.log(name + ":", log.join(", "));
  }
}

async function backpressure() {
  const stream = compose(new PassThrough(), new PassThrough());
  const chunk = Buffer.alloc(16384);
  let written = 0;
  while (stream.write(chunk) && written < 1000) written++;
  await wait(10);
  console.log("write() asks to wait:", written < 1000);
  let read = 0;
  stream.on("data", (c: any) => { read += c.length; });
  for (let i = 0; i < 100; i++) if (!stream.write(chunk)) await new Promise((r) => stream.once("drain", r));
  stream.end();
  await Promise.race([new Promise((r) => stream.on("close", r)), wait(1000)]);
  console.log("all bytes arrive:", read === (written + 101) * chunk.length);
}

async function main() {
  await writable();
  await readable();
  await failures();
  await backpressure();
}
main();
