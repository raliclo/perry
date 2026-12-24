// A buffered write destroys the stream and completes before it returns: the
// writes behind it never start and get ERR_STREAM_DESTROYED, and a waiting
// end() gets the error of the stream.
import { Writable } from "node:stream";

const later = () => new Promise<void>((resolve) => setTimeout(resolve, 10));

for (const behind of ["corked", "corked, end", "slow", "slow, end"]) {
  for (const reason of [undefined, new Error("given")]) {
    for (const failure of [new Error("failed"), null]) {
      const log: string[] = [];
      const note = (name: string) => (e: any) => log.push(`${name} ${e?.code ?? e?.message ?? "ok"}`);
      const w: Writable = new Writable({
        write(chunk, _enc, cb) {
          log.push("_write " + chunk);
          if (String(chunk) === "slow") return void setTimeout(cb, 1);
          if (String(chunk) === "last") w.destroy(reason);
          cb(String(chunk) === "last" ? failure : null);
        },
      });
      w.on("error", note("error"));
      w.on("close", () => log.push("close"));
      if (behind.startsWith("slow")) w.write("slow", note("slow"));
      else w.cork();
      for (const name of ["a", "last", "b", "c"]) w.write(name, note(name));
      if (behind.endsWith("end")) w.end(note("end"));
      else if (behind === "corked") w.uncork();
      await later();
      console.log(`${behind}, ${reason?.message}, ${failure?.message}:`, log.join(", "), "|", (w as any).errored?.code ?? (w as any).errored?.message, w.writableLength);
    }
  }
}

// uncork() starts the buffered writes even when a write has just failed.
{
  const log: string[] = [];
  const w = new Writable({
    write(chunk, _enc, cb) {
      log.push("_write " + chunk);
      cb(String(chunk) === "bad" ? new Error("bad") : null);
    },
  });
  w.on("error", (e) => log.push("error " + e.message));
  w.write("bad", (e) => log.push("bad " + e?.message));
  w.cork();
  w.write("c", (e) => log.push("c " + (e?.message ?? "ok")));
  w.uncork();
  await later();
  console.log("uncork after a failure:", log.join(", "));
}
