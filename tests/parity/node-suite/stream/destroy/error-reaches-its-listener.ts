import { Readable, Writable } from "node:stream";
import { pipeline } from "node:stream/promises";
// destroy(err) sets `errored` at once, but whoever consumes the stream waits
// for the 'error' event. Giving up before it would leave the event unhandled.
const settle = () => new Promise((r) => setTimeout(r, 5));
process.on("uncaughtException", (e) => console.log("UNCAUGHT", e.message));
const source = (): any => {
  const s = new Readable({ read() {} });
  s.push("a");
  s.push("b");
  return s;
};
const report = async (name: string, run: () => Promise<unknown>): Promise<void> => {
  try {
    console.log(name, "done", await run());
  } catch (e: any) {
    console.log(name, "rejects", e.message);
  }
  await settle();
};
async function main(): Promise<void> {
  await report("destroy in the loop", async () => {
    const s = source();
    for await (const c of s) {
      console.log("chunk", String(c));
      s.destroy(new Error("x"));
      console.log("errored", s.errored?.message, s._readableState.errorEmitted);
    }
  });
  await report("destroy between two next() calls", async () => {
    const s = source();
    const it = s[Symbol.asyncIterator]();
    await it.next();
    s.destroy(new Error("x"));
    return it.next();
  });
  await report("destroy, then a loop", async () => {
    const s = source();
    s.destroy(new Error("x"));
    for await (const c of s) console.log("chunk", String(c));
  });
  await report("destroy, then toArray", async () => {
    const s = source();
    s.destroy(new Error("x"));
    return s.toArray();
  });
  await report("toArray, then destroy", async () => {
    const s = source();
    const all = s.toArray();
    s.destroy(new Error("x"));
    return all;
  });
  await report("pipeline", async () => {
    const s = source();
    const all = pipeline(s, new Writable({ write(_c, _e, cb) { cb(); } }));
    s.destroy(new Error("x"));
    return all;
  });
  // After 'end' the stream is destroyed too, but it was not cut short.
  for (const event of ["end", "close"]) {
    await report("loop after '" + event + "'", async () => {
      const s = source();
      s.push(null);
      s.resume();
      await new Promise((r) => s.once(event, r));
      for await (const c of s) console.log("chunk", String(c));
    });
  }
  await report("two loops", async () => {
    const s = source();
    s.push(null);
    for await (const c of s) console.log("chunk", String(c));
    for await (const c of s) console.log("again", String(c));
  });
  // Without a 'close' event to come.
  for (const err of [undefined, new Error("x")]) {
    await report("emitClose: false, " + (err ? "destroy(err)" : "destroy()"), async () => {
      const s: any = new Readable({ read() {}, emitClose: false });
      s.push("a");
      s.destroy(err);
      for await (const c of s) console.log("chunk", String(c));
    });
  }
  await report("after the event", async () => {
    const s = source();
    s.on("error", () => {});
    s.destroy(new Error("x"));
    await settle();
    console.log("errored", s.errored?.message, s._readableState.errorEmitted);
    return s.toArray();
  });
}
main();
