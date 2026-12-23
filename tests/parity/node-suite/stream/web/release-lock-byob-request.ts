// A BYOB request whose reader was released: the source still answers it, and the
// bytes go to the next reader, a default or a BYOB one.
const t = () => new Promise<void>((r) => setTimeout(r, 5));
const tell = (n: string, p: Promise<any>) => p.then((v) => console.log(n, "resolved", JSON.stringify(v)), (e) => console.log(n, "rejected", e.name, e.code, e.message));
const make = (o: any = {}) => { let c: any; const s: any = new ReadableStream({ type: "bytes", start(x: any) { c = x; }, ...o } as any); return { s, get c() { return c; } }; };
for (const next of ["default", "byob"]) {
  const get = (s: any) => (next === "byob" ? s.getReader({ mode: "byob" }) : s.getReader());
  const read = (r: any, n = 4) => (next === "byob" ? r.read(new Uint8Array(n)) : r.read());
  { // respond() after the release: the bytes are the next reader's
    const m = make(); const r = m.s.getReader({ mode: "byob" }); tell(next + " a old", r.read(new Uint16Array(2))); await t();
    const q = m.c.byobRequest; r.releaseLock(); await t();
    const r2 = get(m.s); tell(next + " a new", read(r2)); await t();
    q.view.set([1, 2, 3]); q.respond(3); console.log(next, "a request", m.c.byobRequest === null, "size", m.c.desiredSize); await t();
    m.c.enqueue(new Uint8Array([9])); await t(); tell(next + " a third", read(r2)); await t(); }
  { // respond() with nobody reading
    const m = make(); const r = m.s.getReader({ mode: "byob" }); tell(next + " b old", r.read(new Uint8Array(4))); await t();
    const q = m.c.byobRequest; r.releaseLock(); await t(); q.view[0] = 5; q.respond(1); console.log(next, "b size", m.c.desiredSize);
    const r2 = get(m.s); tell(next + " b new", read(r2)); await t(); }
  { // half an element filled, then enqueue
    const m = make(); const r = m.s.getReader({ mode: "byob" }); tell(next + " c old", r.read(new Uint16Array(2))); await t();
    m.c.byobRequest.view[0] = 1; m.c.byobRequest.respond(1); await t();
    r.releaseLock(); await t(); const r2 = get(m.s); tell(next + " c new", read(r2)); await t();
    m.c.enqueue(new Uint8Array([2, 3])); console.log(next, "c request", m.c.byobRequest === null); await t(); tell(next + " c new 2", read(r2)); await t(); m.c.enqueue(new Uint8Array([4])); await t(); }
  { // enqueue with an unanswered request
    const m = make(); const r = m.s.getReader({ mode: "byob" }); tell(next + " d old", r.read(new Uint8Array(4))); await t();
    const q = m.c.byobRequest; r.releaseLock(); await t(); m.c.enqueue(new Uint8Array([6, 7])); console.log(next, "d view", q.view, m.c.byobRequest === null);
    try { q.respond(1); } catch (e: any) { console.log(next, "d", e.code); }
    const r2 = get(m.s); tell(next + " d new", read(r2)); await t(); }
  { // close, cancel and error after a release
    for (const end of ["close", "error", "cancel", "respondWithNewView"]) {
      const m = make({ cancel(e: any) { console.log("cancel", e); } }); const r = m.s.getReader({ mode: "byob" }); tell(`${next} ${end} old`, r.read(new Uint8Array(4))); await t();
      const q = m.c.byobRequest; r.releaseLock(); await t(); const r2 = get(m.s); r2.closed.catch(() => {});
      if (end !== "cancel") tell(`${next} ${end} new`, read(r2)); await t();
      try {
        if (end === "close") { m.c.close(); await t(); console.log("request", m.c.byobRequest === null); m.c.byobRequest?.respond(0); }
        else if (end === "error") m.c.error(new Error("boom"));
        else if (end === "cancel") await r2.cancel("why");
        else { const v = new Uint8Array(q.view.buffer, q.view.byteOffset, 2); v.set([4, 5]); q.respondWithNewView(v); }
      } catch (e: any) { console.log(next, end, e.code, e.message); }
      await t(); } }
}
{ // the released read asks for nothing more: pull() runs for the new reader only
  let n = 0; const s: any = new ReadableStream({ type: "bytes", pull() { console.log("pull", ++n); return t(); } } as any);
  const r = s.getReader({ mode: "byob" }); tell("pull old", r.read(new Uint8Array(1))); await t(); await t(); r.releaseLock(); await t(); await t(); console.log("pulls", n);
  const r2 = s.getReader({ mode: "byob" }); tell("pull new", r2.read(new Uint8Array(1))); await t(); await t(); console.log("pulls", n); r2.cancel(); await t(); }
{ // a pipe that a signal stopped
  let c: any; const s: any = new ReadableStream({ start(x: any) { c = x; } }); const a = new AbortController(); const got: any[] = [];
  const p = s.pipeTo(new WritableStream({ write(v) { got.push(v); } }), { signal: a.signal, preventCancel: true, preventAbort: true }); tell("pipe", p); await t(); a.abort(new Error("stop")); await t();
  const r = s.getReader(); tell("after pipe", r.read()); await t(); c.enqueue(1); await t(); console.log("sink", got.length); }
{ // an iterator that keeps the stream
  let c: any; const s: any = new ReadableStream({ start(x: any) { c = x; } }); const it = s.values({ preventCancel: true }); tell("next", it.next()); const returned = it.return("v"); await t(); c.enqueue(1); await t(); tell("return", returned); await t(); c.enqueue(2); await t(); console.log("locked", s.locked); tell("rest", s.getReader().read()); await t(); }
{ const r: any = new ReadableStream().getReader(); r.releaseLock(); r.releaseLock(); tell("cancel", r.cancel("x")); await t(); }
