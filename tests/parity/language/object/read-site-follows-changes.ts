// Compiled reads of a key, asked before and after each change that can give
// them another answer, on the main thread and in workers. Every step has its
// own two reads, so no read has seen another step.
import { Worker, isMainThread, parentPort } from "node:worker_threads";

let lines: string[] = [];
const say = (label: string, value: unknown) => lines.push(`${label}: ${String(value)}`);
function step(label: string, change: () => void, ask: (x: any) => string, ...objects: any[]) {
  let last = "";
  for (let i = 0; i < 3; i++) last = objects.map(ask).join(" ");
  say(label + " before", last);
  change();
  for (let i = 0; i < 3; i++) last = objects.map(ask).join(" ");
  say(label + " after", last);
}

function cases() {
  const far: any = { key: "far" };
  const mid: any = Object.create(far);
  const make = () => { const x = Object.create(mid); x.own = 1; return x; };
  const [o, twin] = [make(), make()];
  step("stored", () => { far.key = "stored"; }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, o, twin);
  step("undefined", () => { far.key = undefined; }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, o, twin);
  step("back", () => { far.key = "back"; }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, o, twin);
  step("nearer", () => { mid.key = "mid"; }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, o, twin);
  step("nearer gone", () => { delete mid.key; }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, o, twin);
  step("added", () => { far.lacks = "now here"; }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, o, twin);
  step("removed", () => { delete far.lacks; }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, o, twin);
  step("shadow", () => { o.key = "own"; }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, o, twin);
  step("shadow gone", () => { delete o.key; }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, o, twin);
  step("getter", () => { Object.defineProperty(far, "key", { configurable: true, get(this: any) { return this === o ? "getter o" : "getter"; } }); }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, o, twin);
  step("read-only", () => { Object.defineProperty(far, "key", { configurable: true, writable: false, value: "fixed" }); }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, o, twin);
  step("grown", () => { for (let i = 0; i < 60; i++) far["g" + i] = i; }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, o, twin);

  // The kept place lies in a buffer that grows, and the holder turns into a dictionary.
  const late = Object.create(far);
  step("late stored", () => { far.g59 = "new"; }, (x: any) => String(x.g59), late);
  step("late grown", () => { for (let i = 0; i < 80; i++) far["h" + i] = i; }, (x: any) => String(x.g59), late);
  step("late stored again", () => { far.g59 = "newer"; }, (x: any) => String(x.g59), late);
  step("many removed", () => { for (let i = 0; i < 60; i++) if (i % 3) delete far["g" + i]; }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, o, twin);
  step("late put back", () => { far.g59 = "third"; }, (x: any) => String(x.g59), late);
  step("dictionary", () => { for (let i = 0; i < 1100; i++) far["d" + i] = i; }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, o, twin);
  step("late in it", () => { far.g59 = "fourth"; }, (x: any) => String(x.g59), late);
  step("receiver moved", () => { Object.setPrototypeOf(o, { key: "other", lacks: "other too" }); }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, o, twin);
  step("middle moved", () => { Object.setPrototypeOf(mid, { key: "above" }); }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, o, twin);
  step("middle null", () => { Object.setPrototypeOf(mid, null); }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, o, twin);
  let asked = 0;
  step("proxy above", () => { Object.setPrototypeOf(mid, new Proxy({ key: "target" }, { get: (t: any, k, r) => { asked++; return Reflect.get(t, k, r); } })); }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, o, twin);
  say("asked", asked);

  // A function's prototype object is replaced; older objects keep theirs.
  function F(this: any) { this.f = 1; }
  F.prototype.key = "first";
  const old = new (F as any)();
  const born: any[] = [old, old];
  step("replaced", () => { F.prototype = { key: "second" }; born[1] = new (F as any)(); }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, ...born);
  step("old and fresh", () => { F.prototype.key = "second stored"; }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, old, born[1], old);
  class C { c = 1; }
  const inst = new C();
  step("class", () => { (C.prototype as any).key = "of the class"; }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, inst, new C());

  // The realm's own prototype, and receivers that are no plain objects.
  const kinds = [{}, { a: 1 }, [], () => 1, new Map(), "text", 5, true, Object.create(null), { __proto__: null, key: "k" }];
  step("on Object.prototype", () => { (Object.prototype as any).lacks = "everywhere"; }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, ...kinds);
  step("off again", () => { delete (Object.prototype as any).lacks; }, (x: any) => `${String(x.key)}/${String(x.lacks)}`, ...kinds);

  // Objects and layouts that die, and new ones in their place.
  let sum = 0;
  for (let round = 0; round < 10; round++) {
    const p: any = { key: round };
    const list: any[] = [];
    for (let i = 0; i < 30; i++) { const x = Object.create(p); x["z" + (i % 5)] = i; list.push(x); }
    for (const x of list) sum += x.key + (x.lacks === undefined ? 1 : 100000);
    p.lacks = 1;
    for (const x of list) sum += x.lacks;
  }
  say("rounds", sum);
}

const again = () => { lines = []; cases(); return lines.join("\n"); };
const first = again();
if (isMainThread) {
  console.log(first);
  let left = 2;
  for (let i = 0; i < 2; i++) {
    const w = new Worker(new URL(import.meta.url));
    w.on("message", (text: string) => {
      console.log("worker same:", text === first);
      if (--left === 0) console.log("main again:", again() === first);
    });
  }
  // The main thread goes on reading while the workers do.
  for (let i = 0; i < 2; i++) if (again() !== first) console.log("main differs", i);
} else {
  for (let i = 0; i < 2; i++) if (again() !== first) parentPort!.postMessage("differs " + i);
  parentPort!.postMessage(first);
}
