// The listener map a stream is born with, and the state of its async iterator.
import { EventEmitter } from "node:events";
import { Duplex, PassThrough, Readable, Transform, Writable } from "node:stream";

const own = (o: any) => Object.prototype.hasOwnProperty.call(o, "_events");

function report(label: string, make: () => any) {
  const a = make();
  const b = make();
  a.on("x", () => {});
  console.log(
    label,
    own(a),
    a._events === b._events,
    a.listenerCount("x"),
    b.listenerCount("x"),
    a._eventsCount - b._eventsCount,
  );
}

class Sub extends Transform {}
class Early extends Readable {
  constructor() {
    super();
    this.on("made", () => {});
  }
}

const makers: [string, () => any][] = [
  ["Readable", () => new Readable({ read() {} })],
  ["Writable", () => new Writable({ write(_c, _e, cb) { cb(); } })],
  ["Duplex", () => new Duplex({ read() {}, write(_c, _e, cb) { cb(); } })],
  ["Transform", () => new Transform()],
  ["PassThrough", () => new PassThrough()],
  ["Sub", () => new Sub()],
  ["Early", () => new Early()],
];
for (const [name, make] of makers) report(name, make);

// A second EventEmitter call keeps the listeners.
const twice: any = new PassThrough();
twice.on("x", () => {});
(EventEmitter as any).call(twice);
console.log("twice", twice.listenerCount("x"));

async function main() {
  const seen: string[] = [];
  const from = new Readable({ read() {} });
  from.push("a");
  from.push("b");
  setTimeout(() => { from.push("c"); from.push(null); }, 5);
  for await (const c of from) seen.push(String(c));
  console.log("live", seen.join(), from.destroyed, from.listenerCount("data"));

  const pass = new PassThrough({ objectMode: true });
  const it = pass[Symbol.asyncIterator]();
  const pulls = [it.next(), it.next(), it.next()];
  pass.write(1);
  pass.write(2);
  pass.end();
  console.log("pulls", (await Promise.all(pulls)).map((r) => `${r.value}:${r.done}`).join());
  const after = await it.next();
  console.log("after", after.value, after.done);

  const other = new PassThrough();
  other.end("whole");
  let whole = "";
  for await (const c of other) whole += c;
  console.log("other", whole);

  const bad = new Readable({ read() {} });
  setTimeout(() => bad.destroy(new Error("cut")), 5);
  try {
    for await (const _ of bad) console.log("never");
  } catch (e: any) {
    console.log("error", e.message);
  }

  const left = new Readable({ read() {} });
  left.push("one");
  left.push("two");
  for await (const c of left) {
    console.log("break", String(c));
    break;
  }
  console.log("left", left.destroyed);

  const kept = new Readable({ read() {} });
  kept.push("one");
  kept.push("two");
  for await (const c of kept.iterator({ destroyOnReturn: false })) {
    console.log("keep", String(c));
    break;
  }
  console.log("kept", kept.destroyed);

  // Two iterators do not share their state.
  const p = new PassThrough();
  const q = new PassThrough();
  const both = [p, q].map(async (s) => {
    let text = "";
    for await (const c of s) text += c;
    return text;
  });
  p.write("p1");
  q.write("q1");
  p.end("p2");
  q.end("q2");
  console.log("both", (await Promise.all(both)).join());

  const back = new Readable({ read() {} });
  back.push("yz");
  back.unshift("x");
  console.log("length", back.readableLength);
  back.push(null);
  let text = "";
  for await (const c of back) text += c;
  console.log("back", text, back.readableLength);

  // A frozen iterator goes on.
  const cold = Readable.from(["a", "b"]);
  const ice = Object.freeze(cold[Symbol.asyncIterator]());
  console.log("frozen", (await ice.next()).value, (await ice.next()).value, (await ice.next()).done, cold.destroyed);

  // An error while a pull waits, one before the first pull, and pulls after it.
  const late = new PassThrough();
  const waits = late[Symbol.asyncIterator]();
  const first = waits.next().then((r) => String(r.done), (e) => e.message);
  late.destroy(new Error("late"));
  console.log("late", await first, (await waits.next()).done, late.listenerCount("data"));
  const early = new PassThrough();
  early.on("error", () => {});
  early.destroy(new Error("early"));
  try { for await (const _ of early) console.log("never"); } catch (e: any) { console.log("early", e.message); }
  const quiet = new PassThrough();
  quiet.destroy();
  try { for await (const _ of quiet) console.log("never"); } catch (e: any) { console.log("quiet", e.code); }

  // return() and two iterators of one stream.
  const half = Readable.from([1, 2, 3, 4]);
  const one = half[Symbol.asyncIterator]();
  console.log("return", (await one.next()).value, JSON.stringify(await one.return!()), (await one.next()).done, half.destroyed);
  const many = new PassThrough({ objectMode: true });
  for (let i = 0; i < 300; i++) many.write({ i });
  many.end();
  let sum = 0;
  for await (const { i } of many) sum += i;
  console.log("many", sum, many.readableEnded, many.writableFinished);

  // An iterator as the source of another stream, and in a pipeline.
  const inner = new PassThrough();
  inner.end("nested");
  let nested = "";
  for await (const c of Readable.from(inner[Symbol.asyncIterator]())) nested += c;
  console.log("nested", nested);

  // The object of the listeners, taken away or replaced before a second init.
  const reset: any = new PassThrough();
  reset.on("x", () => {});
  reset._events = undefined;
  (EventEmitter as any).call(reset);
  console.log("taken away", reset.listenerCount("x"), typeof reset._events, reset._eventsCount);
  const moved: any = new PassThrough();
  moved.on("x", () => {});
  Object.setPrototypeOf(moved, Object.create(PassThrough.prototype, { _events: { value: moved._events, writable: true } }));
  (EventEmitter as any).call(moved);
  console.log("inherited", moved.listenerCount("x"));

  // A prototype that holds a map: the stream gets one of its own.
  const shared: any = Object.create(null);
  (EventEmitter.prototype as any)._events = shared;
  report("written", () => new PassThrough());
  (EventEmitter.prototype as any)._events = undefined;
  report("restored", () => new PassThrough());
}
main();
