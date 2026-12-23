import { Duplex, Writable } from "node:stream";
// The order and the error of every callback when a write fails: before or after
// `_write` returns, with writes and `end()` behind it, and around `destroy()`.
type Act = (w: any, cb: (name: string) => (e?: any) => void, log: string[]) => void;
const acts: Record<string, Act> = {
  "writes and end behind it": (w, cb, log) => { w.write("bad", cb("bad")); log.push("returned"); w.write("c", cb("c")); w.end(cb("end")); },
  "corked": (w, cb) => { w.cork(); w.write("bad", cb("bad")); w.write("c", cb("c")); w.write("d", cb("d")); w.uncork(); w.end(cb("end")); },
  "corked until end": (w, cb) => { w.cork(); w.write("bad", cb("bad")); w.write("c", cb("c")); w.end(cb("end")); },
  "behind a slow one": (w, cb) => { w.write("slow", cb("slow")); w.write("bad", cb("bad")); w.write("c", cb("c")); w.write("d", cb("d")); w.end(cb("end")); },
  "a slow one behind it": (w, cb) => { w.cork(); w.write("bad", cb("bad")); w.write("slow", cb("slow")); w.write("d", cb("d")); w.uncork(); },
  "two failures": (w, cb) => { w.cork(); w.write("bad", cb("bad")); w.write("worse", cb("worse")); w.uncork(); },
  "write and end in its callback": (w, cb) => { w.write("bad", (e: any) => { cb("bad")(e); w.write("c", cb("c")); w.end(cb("end")); }); w.write("d", cb("d")); },
  "end in its callback": (w, cb) => { w.write("bad", (e: any) => { cb("bad")(e); w.end(cb("end")); }); },
  "end after it": (w, cb) => { w.write("bad", cb("bad")); w.end(cb("end")); },
  "destroy with an error": (w, cb) => { w.write("bad", cb("bad")); w.write("c", cb("c")); w.destroy(new Error("destroyed")); },
  "destroy without an error": (w, cb) => { w.write("bad", cb("bad")); w.write("c", cb("c")); w.destroy(); },
  "destroy in its callback": (w, cb) => { w.write("bad", (e: any) => { cb("bad")(e); w.destroy(new Error("destroyed")); }); w.write("c", cb("c")); },
  "destroy in _write": (w, cb) => { w.write("quit", cb("quit")); w.write("c", cb("c")); },
};
async function main(): Promise<void> {
  for (const [kind, Base] of [["writable", Writable], ["duplex", Duplex]] as const) {
    for (const sync of [true, false]) {
      for (const [name, act] of Object.entries(acts)) {
        const log: string[] = [];
        const w: any = new (Base as any)({
          read() {},
          write(c: any, _e: any, cb: any) {
            const text = String(c);
            const error = text === "bad" || text === "worse" || text === "quit" ? new Error(text + " failed") : null;
            log.push("_write " + text);
            if (text === "quit") w.destroy(new Error("destroyed"));
            if (sync && text !== "slow") cb(error);
            else setTimeout(cb, text === "slow" ? 3 : 1, error);
          },
        });
        for (const event of ["error", "finish", "close"]) w.on(event, (e: any) => log.push(event + (e ? " " + e.message : "")));
        act(w, (n) => (e) => log.push(`${n}: ${e?.message ?? "ok"}, destroyed ${w.destroyed}, errored ${w.errored?.message}`), log);
        await new Promise((r) => setTimeout(r, 25));
        console.log(`${kind} ${sync ? "sync" : "async"} ${name}\n  ${log.join("\n  ")}\n  length ${w.writableLength}, errored ${w.errored?.message}`);
      }
    }
  }
}
main();
