// releaseLock(): closed and the parked reads reject, and the next chunk is the
// next reader's. What the source answers to a released BYOB request is, too.
const t = () => new Promise<void>((r) => setTimeout(r, 5));
const tell = (n: string, p: Promise<any>) => p.then((v) => console.log(n, "resolved", JSON.stringify(v)), (e) => console.log(n, "rejected", e.name, e.code, e.message));
for (const mode of ["default", "bytes", "byob"]) {
  let c: any;
  const s: any = new ReadableStream({ type: mode === "default" ? undefined : "bytes", start(x: any) { c = x; } } as any);
  const get = () => (mode === "byob" ? s.getReader({ mode: "byob" }) : s.getReader());
  const read = (r: any) => (mode === "byob" ? r.read(new Uint8Array(4)) : r.read());
  const r = get();
  const before = r.closed;
  tell(mode + " read 1", read(r)); tell(mode + " read 2", read(r)); tell(mode + " closed", r.closed);
  await t();
  const request = c.byobRequest;
  r.releaseLock();
  console.log(mode, "locked", s.locked, "same closed", before === r.closed, "request", request === c.byobRequest, c.byobRequest === null);
  await t();
  tell(mode + " after", read(r));
  await t();
  const r2 = get();
  tell(mode + " second reader", read(r2));
  await t();
  if (c.byobRequest && mode === "byob") { c.byobRequest.view.set([7, 8]); c.byobRequest.respond(2); } else c.enqueue(new Uint8Array([1, 2]));
  await t();
  c.enqueue(new Uint8Array([3, 4]));
  tell(mode + " next", read(r2));
  await t();
  c.close(); if (c.byobRequest) c.byobRequest.respond(0);
  await t();
  tell(mode + " closed 2", r2.closed);
  await t();
  const old = r2.closed; r2.releaseLock();
  console.log(mode, "same closed after close", old === r2.closed);
  tell(mode + " closed after release", r2.closed);
  await t();
}
{ const s: any = new ReadableStream({ start(c: any) { c.error(new Error("boom")); } }); const r = s.getReader(); r.closed.catch(() => {}); r.releaseLock(); tell("errored", r.closed); await t(); }
{ // a reader released without a look at closed is no unhandled rejection
  const r = new ReadableStream().getReader(); r.releaseLock(); await t(); console.log("quiet"); }
{ const s: any = new ReadableStream({ start(c: any) { c.enqueue(1); c.enqueue(2); c.close(); } }); for await (const v of s.values({ preventCancel: true })) { console.log("it", v); break; } const r = s.getReader(); tell("rest", r.read()); await t(); }
