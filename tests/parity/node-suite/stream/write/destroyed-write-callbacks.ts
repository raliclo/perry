import { Duplex, Writable } from "node:stream";
// Writes and an `end()` that wait when `destroy(err)` runs get that error, also
// before its 'error' event, and whatever `_destroy` hands to its callback.
const destroys: Record<string, any> = {
  "no _destroy": undefined,
  "slow _destroy, no error": (_e: any, cb: any) => { setTimeout(cb, 15); },
  "slow _destroy, its own error": (_e: any, cb: any) => { setTimeout(cb, 15, new Error("own")); },
};
async function main(): Promise<void> {
  for (const [kind, Base] of [["writable", Writable], ["duplex", Duplex]] as const) {
    for (const [hook, destroy] of Object.entries(destroys)) {
      for (const where of ["in the callback", "while it runs", "after it succeeded at once"]) {
        for (const error of [new Error("destroyed"), undefined]) {
          const log: string[] = [];
          const atOnce = where === "after it succeeded at once";
          const w: any = new (Base as any)({ read() {}, write(_c: any, _e: any, cb: any) { if (atOnce) cb(); else setTimeout(cb, 3); }, destroy });
          for (const event of ["error", "finish", "close"]) w.on(event, (e: any) => log.push(event + (e ? " " + e.message : "")));
          const cb = (name: string) => (e?: any) => log.push(`${name}: ${e?.message ?? "ok"}`);
          w.write("a", (e: any) => { cb("a")(e); if (where === "in the callback") w.destroy(error); });
          if (atOnce) w.cork();
          w.write("b", cb("b"));
          if (!atOnce) w.end(cb("end"));
          if (where !== "in the callback") w.destroy(error);
          await new Promise((r) => setTimeout(r, 40));
          console.log(`${kind}, ${hook}, ${where}, ${error?.message}\n  ${log.join("\n  ")}`);
        }
      }
    }
  }
}
main();
