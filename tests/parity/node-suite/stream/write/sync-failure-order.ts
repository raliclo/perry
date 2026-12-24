import { Writable, Duplex, Transform, finished } from "node:stream";
// A `_write` that fails before it returns: the stream is `errored` at once, the
// callback, buffered writes, `end()` and 'error' follow on the next tick.
const settle = () => new Promise((r) => setTimeout(r, 5));
const make: Record<string, () => any> = {
  writable: () => new Writable({ write(c, _e, cb) { console.log("  _write", String(c)); cb(new Error("w")); } }),
  duplex: () => new Duplex({ read() {}, write(c, _e, cb) { console.log("  _write", String(c)); cb(new Error("w")); } }),
  "second write fails": () => {
    let n = 0;
    return new Writable({
      write(c, _e, cb) { console.log("  _write", String(c)); cb(n++ === 1 ? new Error("w") : null); },
      final(cb) { console.log("  _final"); cb(); },
    });
  },
  transform: () => new Transform({
    transform(c, _e, cb) { console.log("  _transform", String(c)); String(c) === "b" ? cb(new Error("w")) : cb(null, c); },
    flush(cb) { console.log("  _flush"); cb(); },
  }),
  final: () => new Writable({ write(_c, _e, cb) { cb(new Error("w")); }, final(cb) { console.log("  _final"); cb(); } }),
};
const uses: Record<string, (s: any, cb: (n: string) => any) => void> = {
  "one write": (s, cb) => console.log("  returned", s.write("a", cb("a")), s.errored?.message, s.destroyed),
  "two writes": (s, cb) => console.log("  returned", s.write("a", cb("a")), s.write("b", cb("b"))),
  "write and end": (s, cb) => { s.write("a", cb("a")); s.end(cb("end")); console.log("  ended", s.writableEnded); },
  "two writes and end": (s, cb) => { s.write("a", cb("a")); s.write("b", cb("b")); s.end(cb("end")); },
  "write and end with a chunk": (s, cb) => { s.write("a", cb("a")); s.end("b", cb("end")); },
  "corked": (s, cb) => { s.cork(); for (const c of ["a", "b", "c"]) s.write(c, cb(c)); s.end(cb("end")); },
  "end with a chunk": (s, cb) => s.end("a", cb("end")),
  "write and destroy": (s, cb) => { s.write("a", cb("a")); s.destroy(); },
  "write and destroy(err)": (s, cb) => { s.write("a", cb("a")); s.destroy(new Error("other")); },
};
const places: Record<string, (f: () => void) => Promise<void>> = {
  job: async (f) => { await null; f(); },
  timer: (f) => new Promise((done) => setTimeout(() => { f(); done(); }, 1)),
};
async function main(): Promise<void> {
  for (const [place, run] of Object.entries(places)) {
    for (const [kind, create] of Object.entries(make)) {
      for (const [use, f] of Object.entries(uses)) {
        // These two fail in the second write only.
        const second = kind === "second write fails" || kind === "transform";
        if (second && !/^two|with a chunk$|corked/.test(use)) continue;
        if (second && use === "end with a chunk") continue;
        console.log(place, kind, use);
        const s = create();
        for (const event of ["error", "finish", "close"]) s.on(event, (e: any) => console.log("  " + event, e?.message ?? ""));
        await run(() => {
          f(s, (name) => (e: any) => console.log("  callback", name, e?.message));
          process.nextTick(() => console.log("  tick"));
          queueMicrotask(() => console.log("  microtask"));
        });
        await settle();
      }
    }
  }
  // A write made inside a `_writev` that fails at once waits in the buffer and
  // fails with the stream, whether it comes before or after the failure.
  for (const order of ["after", "before"]) {
    console.log("write inside a failing _writev,", order);
    const report = (name: string) => (e: any) => console.log("  callback", name, e?.message);
    const s = new Writable({
      write(c, _e, cb) { console.log("  _write", String(c)); cb(); },
      writev(chunks, cb) {
        console.log("  _writev", chunks.length);
        if (order === "after") cb(new Error("w"));
        console.log("  returned", s.write("late", report("late")));
        if (order === "before") cb(new Error("w"));
      },
    });
    for (const event of ["error", "finish", "close"]) s.on(event, (e: any) => console.log("  " + event, e?.message ?? ""));
    s.cork();
    s.write("a", report("a"));
    s.write("b", report("b"));
    s.uncork();
    await settle();
  }
  // `finished()` reports the failure, also when destroy() comes before 'error'.
  for (const [kind, create] of Object.entries(make)) {
    for (const [options, then] of [[{}, "destroy"], [{ error: false }, "destroy"], [{}, "destroy later"], [{}, "nothing"]] as [any, string][]) {
      console.log("finished", kind, JSON.stringify(options), then);
      const s = create();
      s.on("error", (e: any) => console.log("  error", e.message));
      finished(s, options, (e) => console.log("  finished", e?.message));
      s.write("a");
      s.write("b");
      if (then === "destroy") s.destroy();
      if (then === "destroy later") queueMicrotask(() => s.destroy());
      await settle();
    }
  }
}
main();
