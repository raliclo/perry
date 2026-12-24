import { Duplex, PassThrough, Readable, Transform } from "node:stream";
// Once 'end' is due, a destroy() does not cancel it: only an error does, or a
// 'close' that came first.
const later = () => new Promise<void>((resolve) => setTimeout(resolve, 5));
const watch = (s: any, log: string[]): any => {
  s.on("data", (d: any) => log.push("data " + String(d)));
  s.on("end", () => log.push("end"));
  s.on("error", (e: Error) => log.push("error " + e.message));
  s.on("close", () => log.push("close"));
  return s;
};
const errors = (): (Error | undefined)[] => [undefined, new Error("given")];

const kinds: Record<string, [() => any, (s: any) => void]> = {
  readable: [() => new Readable({ read() {} }), (s) => { s.push("a"); s.push(null); }],
  "no data": [() => new Readable({ read() {} }), (s) => { s.push(null); }],
  passthrough: [() => new PassThrough(), (s) => { s.end("a"); }],
  flush: [
    () => new Transform({ transform(c, _e, cb) { cb(null, c); }, flush(cb) { cb(null, "z"); } }),
    (s) => { s.end("a"); },
  ],
  duplex: [
    () => new Duplex({ read() {}, write(_c, _e, cb) { cb(); } }),
    (s) => { s.push("a"); s.push(null); },
  ],
  "slow _destroy": [
    () => new Readable({ read() {}, destroy(e, cb) { setTimeout(() => cb(e), 1); } }),
    (s) => { s.push("a"); s.push(null); },
  ],
  "_destroy fails": [
    () => new Readable({ read() {}, destroy(e, cb) { cb(e ?? new Error("hook")); } }),
    (s) => { s.push("a"); s.push(null); },
  ],
};
const moments: Record<string, (s: any, e?: Error) => any> = {
  "same turn": (s, e) => { s.destroy(e); },
  "one await": async (s, e) => { await null; s.destroy(e); },
  tick: (s, e) => { process.nextTick(() => s.destroy(e)); },
};
for (const [kind, [make, fill]] of Object.entries(kinds)) {
  for (const [moment, destroy] of Object.entries(moments)) {
    for (const e of errors()) {
      // The stream flows already: the end is due as the EOF is pushed.
      const flowing: string[] = [];
      const a = watch(make(), flowing);
      await later();
      fill(a);
      await destroy(a, e);
      await later();
      // It does not flow yet: the end is due when the flow took the data.
      const fresh: string[] = [];
      const b = make();
      fill(b);
      watch(b, fresh);
      await destroy(b, e);
      await later();
      console.log(`${kind}, ${moment}, ${e?.message}:`, flowing.join(", "), "|", fresh.join(", "));
    }
  }
}

// From a listener of 'data', or one promise reaction after it.
const sources: Record<string, () => any> = {
  readable: () => { const r = new Readable({ read() {} }); r.push("a"); r.push("b"); r.push(null); return r; },
  passthrough: () => { const p = new PassThrough(); p.write("a"); p.end("b"); return p; },
  "Readable.from": () => Readable.from(["a", "b"]),
};
for (const [name, make] of Object.entries(sources)) {
  for (const at of [1, 2]) {
    for (const wait of [false, true]) {
      for (const e of errors()) {
        const log: string[] = [];
        const s = watch(make(), log);
        let seen = 0;
        s.on("data", async () => {
          if (++seen !== at) return;
          if (wait) await null;
          s.destroy(e);
        });
        await later();
        console.log(`${name}, data ${at}, await ${wait}, ${e?.message}:`, log.join(", "));
      }
    }
  }
}

// The end is queued before the last 'data', so a pause() there does not hold it.
for (const name of ["readable", "passthrough"]) {
  const log: string[] = [];
  const s = watch(sources[name](), log);
  s.on("data", (d: any) => {
    if (String(d) !== "b") return;
    process.nextTick(() => log.push("tick"));
    s.pause();
  });
  await later();
  console.log(`${name}, paused:`, log.join(", "));
}

// read() that takes the last chunk.
for (const e of errors()) {
  const log: string[] = [];
  const r = new Readable({ read() {} });
  for (const event of ["end", "error", "close"]) r.on(event, () => log.push(event));
  r.push("a");
  r.push(null);
  log.push(String(r.read()));
  await null;
  r.destroy(e);
  await later();
  console.log(`read(), ${e?.message}:`, log.join(", "));
}

// An 'error' that the program emits is not an error of the stream; a failed
// write is one, also when it does not destroy the stream.
{
  const log: string[] = [];
  const r = watch(new Readable({ read() {} }), log);
  await later();
  r.push(null);
  r.emit("error", new Error("by hand"));
  await later();
  console.log("emitted:", log.join(", "));
  const failed: string[] = [];
  const d = watch(new Duplex({ autoDestroy: false, read() {}, write(_c, _e, cb) { cb(new Error("write")); } }), failed);
  await later();
  d.write("a");
  await later();
  d.push(null);
  await later();
  // Not compared: without autoDestroy this stream still closes after 'end', node's does not.
  console.log("failed write:", failed.filter((e) => e !== "close").join(", "));
}

// The destination of a pipe is ended by that 'end'.
{
  const log: string[] = [];
  const r = watch(new Readable({ read() {} }), log);
  const p = new PassThrough();
  p.on("finish", () => log.push("destination finish"));
  r.pipe(p);
  await later();
  r.push("a");
  r.push(null);
  await null;
  r.destroy();
  await later();
  console.log("piped:", log.join(", "));
}
