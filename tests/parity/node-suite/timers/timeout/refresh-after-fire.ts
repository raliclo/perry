// `timeout.refresh()` on a timer that has fired starts it again, with the same
// callback, arguments and `this`: inside its own callback or long after it.
// After `clearTimeout`, `close` or dispose it does nothing.
import { AsyncLocalStorage } from "node:async_hooks";

const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));
const log: string[] = [];
const flush = (name: string) => console.log(`${name}:`, log.splice(0).join(" "));

let runs = 0;
const own: any = setTimeout(
  function (this: any, a: string, b: number) {
    log.push(`${a}${b}${this === own}`);
    if (++runs < 4) log.push(String(own.refresh() === own));
  },
  2,
  "x",
  1,
);
await wait(100);
flush("own callback");
own.refresh();
await wait(40);
flush("later");
own.refresh();
own.refresh();
await wait(40);
flush("refreshed twice");

const early: any = setTimeout(() => log.push("early"), 2);
clearTimeout(early);
early.refresh();
const fired: any = setTimeout(() => log.push("fired"), 2);
await wait(30);
clearTimeout(fired);
fired.refresh();
const inside: any = setTimeout(() => {
  log.push("inside");
  clearTimeout(inside);
  inside.refresh();
}, 2);
const undone: any = setTimeout(() => {
  log.push("undone");
  undone.refresh();
  clearTimeout(undone);
  undone.refresh();
}, 2);
const closed: any = setTimeout(() => log.push("closed"), 2);
const disposed: any = setTimeout(() => log.push("disposed"), 2);
await wait(40);
closed.close();
closed.refresh();
disposed[Symbol.dispose]();
disposed.refresh();
await wait(40);
flush("cleared");

const quiet: any = setTimeout(() => log.push("quiet"), 2);
quiet.unref();
await wait(30);
console.log("unref:", quiet.hasRef(), quiet.refresh().hasRef());
await wait(30);
quiet.ref();
console.log("ref:", quiet.hasRef(), quiet.refresh().hasRef());
await wait(30);
flush("quiet");

let ticks = 0;
const interval: any = setInterval(() => {
  log.push(`t${++ticks}`);
  interval.refresh();
  if (ticks === 3) clearInterval(interval);
}, 5);
await wait(100);
interval.refresh();
await wait(40);
flush("interval");

// Among timers of the same delay it goes behind those that are queued and
// ahead of one that is made after it.
let laps = 0;
const one: any = setTimeout(() => {
  log.push("one");
  if (++laps === 2) return;
  setTimeout(() => log.push("before"), 20);
  one.refresh();
  setTimeout(() => log.push("after"), 20);
}, 20);
setTimeout(() => log.push("two"), 20);
await wait(120);
flush("order");

let rounds = 0;
const micro: any = setTimeout(() => {
  log.push("m");
  if (++rounds < 3) queueMicrotask(() => micro.refresh());
}, 2);
await wait(80);
flush("from a microtask");

const store = new AsyncLocalStorage<string>();
let visits = 0;
const scoped: any = store.run("made", () =>
  setTimeout(() => {
    log.push(String(store.getStore()));
    if (++visits < 2) store.run("inner", () => scoped.refresh());
  }, 2),
);
await wait(60);
store.run("later", () => scoped.refresh());
await wait(40);
flush("context");

// It is a new timer after it finished: its old number names nothing.
const numbered: any = setTimeout(() => log.push("numbered"), 2);
const number = +numbered;
await wait(30);
numbered.refresh();
console.log("same number:", +numbered === number);
clearTimeout(number);
await wait(40);
flush("old number");

// The number clears it inside its own callback too.
let again = 0;
const byNumber: any = setTimeout(() => {
  log.push("by number");
  clearTimeout(own2);
  if (++again < 5) byNumber.refresh();
}, 2);
const own2 = +byNumber;
await wait(60);
byNumber.refresh();
await wait(30);
flush("cleared by number inside");

// The timer ends with its callback: a job of the callback starts a new one, in
// the job's context.
const jobs: Record<string, (refresh: () => void) => void> = {
  microtask: (refresh) => queueMicrotask(refresh),
  tick: (refresh) => process.nextTick(refresh),
  await: async (refresh) => {
    await null;
    refresh();
  },
};
for (const [name, queue] of Object.entries(jobs)) {
  let turns = 0;
  const job: any = store.run("made", () =>
    setTimeout(() => {
      log.push(`${store.getStore()} ${+job === jobNumber}`);
      if (++turns < 2) store.run("job", () => queue(() => job.refresh()));
    }, 2),
  );
  const jobNumber = +job;
  await wait(50);
  flush(name);
}
