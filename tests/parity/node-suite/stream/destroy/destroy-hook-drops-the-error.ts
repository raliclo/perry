// `_destroy` calls back without the error `destroy()` was given, so no 'error'
// comes: finished() and pipeline() report the error at 'close'. When `_destroy`
// has an error of its own, the event brings that one.
import { Duplex, PassThrough, Readable, Transform, Writable, finished, pipeline } from "node:stream";

const later = (ms = 10) => new Promise<void>((resolve) => setTimeout(resolve, ms));
const outcomes: Record<string, Error | null> = { dropped: null, own: new Error("own") };
const hooks = (outcome: Error | null, late: boolean) => ({
  destroy(_err: any, cb: any) {
    if (late) setTimeout(cb, 1, outcome);
    else cb(outcome);
  },
});
const read = () => {};
const write = (_chunk: any, _enc: any, cb: any) => cb();
const transform = (chunk: any, _enc: any, cb: any) => cb(null, chunk);

for (const [name, outcome] of Object.entries(outcomes)) {
  for (const late of [false, true]) {
    const hook = hooks(outcome, late);
    const kinds: Record<string, any> = {
      readable: new Readable({ read, ...hook }),
      writable: new Writable({ write, ...hook }),
      duplex: new Duplex({ read, write, ...hook }),
      transform: new Transform({ transform, ...hook }),
    };
    for (const [kind, stream] of Object.entries(kinds)) {
      const log: string[] = [];
      stream.on("error", (e: any) => log.push("event " + e.message));
      finished(stream, (e: any) => log.push("finished " + e?.message));
      finished(stream, { error: false }, (e: any) => log.push("without 'error' " + e?.message));
      stream.destroy(new Error("given"));
      await later();
      console.log(`finished, ${kind}, ${name}, ${late ? "late" : "at once"}:`, log.join(", "));
    }

    for (const place of ["source", "middle", "last", "before a function"]) {
      const at = (p: string) => (place === p ? hook : {});
      const source = new Readable({ read, ...at("source"), ...at("before a function") });
      const middle = new Transform({ transform, ...at("middle") });
      const last = new Writable({ write, ...at("last") });
      const log: string[] = [];
      const done = (e: any) => log.push("callback " + e?.message);
      if (place === "before a function") {
        pipeline(source, new PassThrough(), async function* (chunks: any) { yield* chunks; }, last, done);
      } else pipeline(source, middle, last, done);
      source.push("a");
      await later(3);
      (place === "middle" ? middle : place === "last" ? last : source).destroy(new Error("given"));
      await later();
      console.log(`pipeline, ${place}, ${name}, ${late ? "late" : "at once"}:`, log.join(", "));
    }
  }
}
