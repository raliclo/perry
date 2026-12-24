// `destroy()` ends the reading, not the delivery: once a stream flows, what was
// pushed before is still handed out, before 'error' and 'close'. A `push()`
// after it adds nothing.
import { Readable, Writable, PassThrough } from "node:stream";
const tick = () => new Promise((r) => setTimeout(r, 5));
const mk = () => { const f = new Readable({ read() {} }); for (const e of ["data", "end", "error", "close"]) f.on(e, (d: any) => console.log("  ", e, d instanceof Error ? d.message : d === undefined ? "" : String(d))); return f; };
const cases: any = {
  "destroy()": (f: any) => { f.push("a"); f.push("b"); f.destroy(); },
  "destroy(err)": (f: any) => { f.push("a"); f.destroy(new Error("x")); },
  "push after destroy": (f: any) => { f.push("a"); f.destroy(); console.log("   ret", f.push("b")); },
  "null then destroy": (f: any) => { f.push("a"); f.push(null); f.destroy(); },
  "destroy next tick": (f: any) => { f.push("a"); process.nextTick(() => f.destroy()); },
  "destroy microtask": async (f: any) => { f.push("a"); await null; f.destroy(); },
  "microtask err": async (f: any) => { f.push("a"); await null; f.destroy(new Error("m")); },
  "async _destroy": (f: any) => { f._destroy = (e: any, cb: any) => setTimeout(() => cb(e), 1); f.push("a"); f.destroy(); },
  "destroy in data": (f: any) => { f.push("a"); f.push("b"); f.once("data", () => f.destroy()); },
};
for (const [n, run] of Object.entries(cases) as any) { console.log(n); run(mk()); await tick(); }
console.log("passthrough"); const p = new PassThrough(); p.on("data", (d) => console.log("   data", String(d))); p.write("a"); p.destroy(); await tick();
const piped = new Readable({ read() {} });
const sink = new Writable({ write(chunk, _encoding, callback) { console.log("   write", String(chunk)); callback(); } });
sink.on("close", () => console.log("   sink closed"));
piped.on("close", () => console.log("   source closed"));
console.log("piped");
piped.push("a");
piped.pipe(sink);
piped.destroy();
await tick();
console.log("  ", sink.writableEnded, piped.readableEnded, piped.readableLength);
