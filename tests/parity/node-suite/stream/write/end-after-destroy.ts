import { Transform, Writable } from "node:stream";
// `end()` on a destroyed stream runs neither `_final` nor `flush`, and its
// callback learns that the stream was destroyed.
const settle = () => new Promise((r) => setTimeout(r, 12));
const kinds: Record<string, (log: string[]) => any> = {
  "writable with final": (log) => new Writable({
    write(c, _e, cb) { log.push("_write " + c); String(c) === "bad" ? cb(new Error("w")) : cb(); },
    final(cb) { log.push("_final"); cb(); },
  }),
  "transform with flush": (log) => new Transform({
    transform(c, _e, cb) { log.push("_transform " + c); String(c) === "bad" ? cb(new Error("w")) : cb(null, c); },
    flush(cb) { log.push("_flush"); cb(); },
  }),
  "transform with final": (log) => new Transform({
    transform(c, _e, cb) { log.push("_transform " + c); String(c) === "bad" ? cb(new Error("w")) : cb(null, c); },
    final(cb) { log.push("_final"); cb(); },
  }),
};
type Use = (s: any, cb: (e: any) => void) => unknown;
const uses: Record<string, Use> = {
  // Node never calls the callback of this one, so it has none.
  "destroy(), end()": (s) => { s.destroy(); s.end(); },
  "destroy(), end(chunk, cb)": (s, cb) => { s.destroy(); s.end("x", cb); },
  "destroy(err), end(cb)": (s, cb) => { s.destroy(new Error("d")); s.end(cb); },
  "destroy(err), later end(cb)": async (s, cb) => { s.destroy(new Error("d")); await settle(); s.end(cb); },
  "write, destroy(err), end(cb)": (s, cb) => { s.write("a"); s.destroy(new Error("d")); s.end(cb); },
  "failed write, end(cb)": (s, cb) => { s.write("bad"); s.end(cb); },
  "failed write, later end(cb)": async (s, cb) => { s.write("bad"); await settle(); s.end(cb); },
  "failed write, later end(chunk, cb)": async (s, cb) => { s.write("bad"); await settle(); s.end("x", cb); },
};
async function main(): Promise<void> {
  for (const [kind, create] of Object.entries(kinds)) {
    for (const [name, use] of Object.entries(uses)) {
      const log: string[] = [];
      const s = create(log);
      for (const event of ["error", "finish", "close"]) s.on(event, (e: any) => log.push(event + (e ? " " + e.message : "")));
      await use(s, (e: any) => log.push("callback " + (e ? e.code ?? e.message : "ok")));
      await settle();
      console.log(`${kind}, ${name}: ${log.join(", ")}; writableEnded ${s.writableEnded}`);
    }
  }
}
main();
