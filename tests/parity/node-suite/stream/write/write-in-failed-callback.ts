import { Transform, Writable } from "node:stream";
// A write or an `end()` made in the callback of a failed write reaches no
// `_write` and no `_final`; it gets the same error.
const settle = () => new Promise((r) => setTimeout(r, 12));
const fails: Record<string, (cb: any) => void> = {
  sync: (cb) => cb(new Error("w")),
  async: (cb) => { setTimeout(() => cb(new Error("w")), 1); },
};
async function main(): Promise<void> {
  for (const [when, fail] of Object.entries(fails)) {
    const make: Record<string, (log: string[]) => any> = {
      writable: (log) => new Writable({ write(c, _e, cb) { log.push("_write " + c); String(c) === "a" ? fail(cb) : cb(); }, final(cb) { log.push("_final"); cb(); } }),
      transform: (log) => new Transform({ transform(c, _e, cb) { log.push("_transform " + c); String(c) === "a" ? fail(cb) : cb(null, c); }, flush(cb) { log.push("_flush"); cb(); } }),
    };
    for (const [kind, create] of Object.entries(make)) {
      for (const use of ["write", "end", "two writes", "write from a buffered one"]) {
        const log: string[] = [];
        const s = create(log);
        for (const event of ["error", "finish", "close"]) s.on(event, (e: any) => log.push(event + (e ? " " + e.message : "")));
        const cb = (name: string) => (e: any) => log.push("callback " + name + " " + (e?.message ?? "ok"));
        s.write("a", (e: any) => {
          cb("a")(e);
          if (use === "end") s.end(cb("end"));
          else if (use !== "write from a buffered one") s.write("b", cb("b"));
          if (use === "two writes") s.write("c", cb("c"));
        });
        if (use === "write from a buffered one") s.write("x", (e: any) => { cb("x")(e); s.write("y", cb("y")); });
        await settle();
        console.log(when, kind, use + ":", log.join(", "));
      }
    }
  }
}
main();
