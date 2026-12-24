// `_destroy` may hand its callback another error, or none. `errored` keeps the
// one `destroy()` was given, and an iterator of a stream that emits no 'close'
// fails with it too.
import { Readable, Writable } from "node:stream";

const later = (ms = 5) => new Promise<void>((resolve) => setTimeout(resolve, ms));

for (const replace of [true, false]) {
  const first = new Error("first");
  const r = new Readable({
    read() {},
    destroy(_err, cb) {
      cb(replace ? new Error("second") : first);
    },
  });
  const seen: string[] = [];
  r.on("error", (e) => seen.push(`${e.message}/${(r as any).errored.message}`));
  r.destroy(first);
  seen.push((r as any).errored.message);
  await later();
  console.log("errored:", seen.join(), (r as any).errored.message);
}

{
  const w = new Writable({
    write() {},
    destroy(_err, cb) {
      cb(new Error("own"));
    },
  });
  const seen: string[] = [];
  w.on("error", (e) => seen.push(`${e.message}/${(w as any).errored.message}`));
  w.destroy();
  await later();
  console.log("destroy() without an error:", seen.join(), (w as any).errored.message);
}

// Nobody listens for 'error': the iterator does.
process.on("uncaughtException", (e) => console.log("uncaught:", e.message));
for (const outcome of ["none", "same", "other"]) {
  for (const async of [false, true]) {
    for (const how of ["next", "toArray"]) {
      const s = new Readable({
        read() {},
        emitClose: false,
        destroy(err, cb) {
          const out = outcome === "none" ? null : outcome === "same" ? err : new Error("other");
          if (async) setTimeout(() => cb(out), 1);
          else cb(out);
        },
      });
      s.destroy(new Error("given"));
      const result: Promise<any> = how === "next" ? s[Symbol.asyncIterator]().next() : s.toArray();
      const settled = await Promise.race([
        result.then(() => "resolved", (e: any) => "rejected " + e.message),
        later(200).then(() => "pending"),
      ]);
      console.log("iterator:", outcome, async ? "later" : "at once", how, settled);
      await later();
    }
  }
}

// The iterator is made when all of it is over.
for (const emitClose of [true, false]) {
  for (const how of ["next", "toArray"]) {
    const s = new Readable({ read() {}, emitClose, destroy(_err, cb) { cb(null); } });
    s.destroy(new Error("given"));
    await later();
    const result: Promise<any> = how === "next" ? s[Symbol.asyncIterator]().next() : s.toArray();
    const settled = await Promise.race([
      result.then(() => "resolved", (e: any) => "rejected " + e.message),
      later(200).then(() => "pending"),
    ]);
    console.log("iterator afterwards:", emitClose, how, settled);
  }
}

// Without autoDestroy the iterator stops listening, so a late 'error' is uncaught.
for (const autoDestroy of [true, false]) {
  const s = new Readable({
    read() {},
    emitClose: false,
    autoDestroy,
    destroy(err, cb) {
      setTimeout(() => cb(err), 1);
    },
  });
  s.destroy(new Error("given"));
  await s[Symbol.asyncIterator]().next().catch((e) => console.log("late error:", autoDestroy, e.message));
  await later();
}
