// A write after end() on a stream the program destroyed reaches only its
// callback. One that merely ended, and that nobody reads, still emits 'error'.
// And destroy() during a write leaves the callbacks behind it to its end.
import { PassThrough, Writable } from "node:stream";

const later = () => new Promise<void>((resolve) => setTimeout(resolve, 5));

for (const how of ["end", "end destroy", "end wait destroy", "destroy end"]) {
  const p = new PassThrough();
  const log: string[] = [];
  p.on("error", (e: any) => log.push("error " + e.code));
  for (const step of how.split(" ")) {
    if (step === "end") p.end();
    else if (step === "destroy") p.destroy();
    else await later();
  }
  await later();
  log.push(String(p.write("x", (e: any) => log.push("callback " + e?.code))));
  await later();
  console.log(`${how}:`, log.join(", "));
}

// The first late write destroyed the stream; the second reaches only its callback.
{
  const p = new PassThrough();
  const log: string[] = [];
  p.on("error", (e: any) => log.push("error " + e.code));
  p.end();
  for (const name of ["first", "second"]) {
    await later();
    p.write("x", (e: any) => log.push(`${name} ${e?.code}`));
  }
  await later();
  console.log("two late writes:", log.join(", "));
}

for (const failure of [new Error("late"), null]) {
  for (const reason of [undefined, new Error("given")]) {
    const log: string[] = [];
    const note = (name: string) => (e: any) => log.push(`${name} ${e?.code ?? e?.message}`);
    let done!: (e: Error | null) => void;
    const w = new Writable({ write(_chunk, _enc, cb) { done = cb; } });
    w.on("error", note("error"));
    w.on("close", () => log.push("close"));
    w.write("a", note("a"));
    w.write("b", note("b"));
    w.write("c", note("c"));
    w.end(note("end"));
    w.destroy(reason);
    await later();
    done(failure);
    await later();
    console.log(`in flight, ${failure?.message}, ${reason?.message}:`, log.join(", "), w.writableLength);
  }
}

// `_destroy` reports another error than `destroy()` was given: the callbacks get
// the first one, the event the second.
{
  const log: string[] = [];
  const note = (name: string) => (e: any) => log.push(`${name} ${e?.message}`);
  let done!: () => void;
  const w = new Writable({
    write(_chunk, _enc, cb) { done = cb; },
    destroy(_err, cb) { cb(new Error("second")); },
  });
  w.on("error", note("error"));
  w.write("a", note("a"));
  w.write("b", note("b"));
  w.end(note("end"));
  w.destroy(new Error("first"));
  await later();
  done();
  await later();
  console.log("another error:", log.join(", "));
}

// The callback destroys the stream with the error it got: one 'error' event.
process.on("uncaughtException", (e: any) => console.log("uncaught", e.code ?? e.message));
for (const own of [false, true]) {
  const log: string[] = [];
  const w = new Writable({ autoDestroy: false, write(_chunk, _enc, cb) { cb(); } });
  w.once("error", (e: any) => log.push("error " + (e.code ?? e.message)));
  w.on("close", () => log.push("close"));
  w.end();
  await later();
  w.write("x", (e: any) => { log.push("callback " + e.code); w.destroy(own ? new Error("own") : e); });
  await later();
  console.log("destroyed in the callback:", log.join(", "), (w as any).errored?.code);
}
// An 'error' the program emits itself does not count.
{
  const log: string[] = [];
  const w = new Writable({ write(_chunk, _enc, cb) { cb(); } });
  w.on("error", (e: any) => log.push("error " + e.message));
  w.emit("error", new Error("by hand"));
  w.destroy(new Error("destroy"));
  await later();
  console.log("emitted by hand:", log.join(", "));
}
