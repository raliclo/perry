// finished() with a signal calls back once: for the stream's events or for the
// abort, whichever comes first.
import { Writable, finished } from "node:stream";

const later = () => new Promise<void>((resolve) => setTimeout(resolve, 5));
const show = (args: any[]) => `${args.length}:${args[0]?.message}`;

// Without 'close', the error event is what completes it.
for (const options of [{}, { readable: false }]) {
  const calls: string[] = [];
  const controller = new AbortController();
  const w = new Writable({ emitClose: false, write(_chunk, _enc, cb) { cb(); } });
  w.on("error", () => {});
  finished(w, { ...options, signal: controller.signal }, (...args: any[]) => calls.push(show(args)));
  w.destroy(new Error("boom"));
  await later();
  controller.abort();
  await later();
  console.log("error, then abort:", calls.join(" | "));
}

{
  const calls: string[] = [];
  const controller = new AbortController();
  const w = new Writable({ write(_chunk, _enc, cb) { cb(); } });
  w.on("error", () => {});
  finished(w, { signal: controller.signal }, (...args: any[]) => calls.push(show(args)));
  controller.abort();
  w.destroy(new Error("late"));
  await later();
  console.log("abort, then error:", calls.join(" | "));
}

{
  const calls: string[] = [];
  const controller = new AbortController();
  const w = new Writable({ write(_chunk, _enc, cb) { cb(); } });
  finished(w, { signal: controller.signal }, (...args: any[]) => calls.push(show(args)));
  w.end();
  await later();
  controller.abort();
  await later();
  console.log("finish, then abort:", calls.join(" | "));
}
