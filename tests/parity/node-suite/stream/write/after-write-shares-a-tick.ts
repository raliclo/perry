// Writes that complete inside `_write`: those in a row with one callback share a
// tick, and one without a callback still leads to 'drain' and 'finish'.
import { Writable, Transform, PassThrough, Readable, pipeline } from "node:stream";
import { AsyncLocalStorage } from "node:async_hooks";

const log: string[] = [];
const tick = (name: string) => process.nextTick(() => log.push(name));
const wait = () => new Promise((resolve) => setTimeout(resolve, 5));
async function run(name: string, body: () => void) {
  log.length = 0;
  body();
  log.push("sync");
  await wait();
  console.log(`${name}: ${log.join(" ")}`);
}
const sink = (options: any = {}) =>
  new Writable({ write(_chunk, _encoding, callback) { callback(); }, ...options })
    .on("drain", () => log.push("drain"))
    .on("finish", () => log.push("finish"))
    .on("close", () => log.push("close"));

const a = (error?: any) => { log.push(`a:${error}`); };
const b = (error?: any) => { log.push(`b:${error}`); };

await run("one callback", () => { const w = sink(); w.write("1", a); tick("t"); w.write("2", a); w.write("3", a); });
await run("two callbacks", () => { const w = sink(); w.write("1", a); tick("t1"); w.write("2", b); tick("t2"); w.write("3", a); w.write("4", a); });
await run("no callback", () => { const w = sink(); w.write("1"); tick("t"); w.write("2", a); w.write("3"); });
await run("end", () => { const w = sink(); w.write("1"); w.write("2", a); w.end("3", b); tick("t"); });
await run("end without callbacks", () => { const w = sink(); w.write("1"); w.end(); tick("t"); });
await run("cork", () => { const w = sink({ highWaterMark: 2 }); w.cork(); log.push(String(w.write("12"))); w.write("3"); w.uncork(); tick("t"); });
await run("cork and end", () => { const w = sink({ highWaterMark: 2 }); w.cork(); w.write("12"); w.write("3", a); w.end(); tick("t"); });
await run("writev", () => { const w = sink({ highWaterMark: 2, writev(_c: any, done: any) { done(); } }); w.cork(); w.write("12"); w.write("3"); w.uncork(); tick("t"); });
await run("writev and end", () => { const w = sink({ writev(_c: any, done: any) { done(); } }); w.cork(); w.write("1", a); w.write("2", a); w.end(b); tick("t"); });
await run("destroy", () => { const w = sink(); w.write("1", a); w.write("2", a); w.destroy(); w.write("3", a); });
await run("write in the callback", () => {
  const w = sink();
  let left = 2;
  const again = () => { log.push("again"); tick("t"); if (left-- > 0) { w.write("x", again); w.write("y", again); } };
  w.write("1", again);
});
await run("first write is slow", () => {
  let first = true;
  const w = sink({ highWaterMark: 2, write(_c: any, _e: any, done: any) { if (first) { first = false; setTimeout(done, 1); } else done(); } });
  log.push(String(w.write("12")));
  w.write("3");
  w.write("4", a);
  w.write("5", a);
  w.end();
});
await run("slow, no callbacks", () => {
  let first = true;
  const w = sink({ highWaterMark: 2, write(_c: any, _e: any, done: any) { if (first) { first = false; setTimeout(done, 1); } else done(); } });
  w.write("12");
  w.write("3");
});
await run("transform", () => {
  const t = new Transform({ transform(chunk, _e, done) { done(null, chunk); }, flush(done) { log.push("flush"); done(); } });
  t.on("data", (d) => log.push(`data:${d}`)).on("end", () => log.push("end")).on("finish", () => log.push("finish"));
  t.write("1", a); t.write("2", a); t.write("3"); t.end();
  tick("t");
});
await run("pipeline", () => {
  pipeline(Readable.from(["1", "2", "3"]), new PassThrough(), new PassThrough({ highWaterMark: 1 }), sink({ highWaterMark: 1 }), (e) => log.push(`done:${e}`));
});
const store = new AsyncLocalStorage<string>();
await run("context", () => {
  const w = sink();
  const seen = () => { log.push(String(store.getStore())); };
  store.run("one", () => w.write("1", seen));
  store.run("two", () => w.write("2", seen));
});
