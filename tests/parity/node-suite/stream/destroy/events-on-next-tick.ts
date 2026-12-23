import { Readable, Writable } from "node:stream";
// destroy() emits 'error' and 'close' on the next tick, in order with the
// program's own ticks and, inside a module, after its promise reactions.
const settle = () => new Promise((r) => setTimeout(r, 5));
const watch = (name: string, s: any): any => {
  for (const event of ["error", "close"]) s.on(event, (e: any) => console.log(name, event, e?.message));
  return s;
};
const marks = (name: string): void => {
  process.nextTick(() => console.log(name, "tick"));
  Promise.resolve().then(() => console.log(name, "microtask"));
};
const make: Record<string, () => any> = {
  readable: () => new Readable({ read() {} }),
  writable: () => new Writable({ write(_c, _e, cb) { cb(); } }),
  hook: () => new Writable({ write(_c, _e, cb) { cb(); }, destroy(err, cb) { cb(err); } }),
};
async function main(): Promise<void> {
  for (const [name, create] of Object.entries(make)) {
    const before = watch(name, create());
    process.nextTick(() => console.log(name, "earlier tick"));
    before.destroy(new Error("x"));
    marks(name);
    await settle();
    // From a promise reaction and from a tick.
    const inJob = watch(name + " in job", create());
    await null;
    inJob.destroy(new Error("y"));
    marks(name + " in job");
    await settle();
    const inTick = watch(name + " in tick", create());
    process.nextTick(() => { inTick.destroy(); marks(name + " in tick"); });
    await settle();
  }
  // Buffered writes and a pending end() learn of it first.
  const w = watch("buffered", new Writable({ write() {} }));
  w.write("a", (e: any) => console.log("in flight", e?.code));
  w.write("b", (e: any) => console.log("buffered cb", e?.message));
  w.end((e: any) => console.log("end cb", e?.message));
  w.destroy(new Error("z"));
  marks("buffered");
  await settle();
}
main();
