// A worker learns its own prototypes: a method written there is not seen here.
import { Worker, isMainThread, parentPort } from "node:worker_threads";
const any = (x) => [x][0];
const run = (n) => { const u = any(new Uint8Array(8)), b = any(Buffer.from("worker")); let s = 0; for (let i = 0; i < n; i++) { u.set([i], i % 8); s += u.subarray(i % 8).length + b.indexOf("k"); } return [s, u.join(), String(u.set([1]))].join(" "); };
if (isMainThread) {
  console.log(run(3000));
  const w = new Worker(new URL(import.meta.url));
  w.on("message", (m) => console.log("worker", m)); w.on("error", (e) => console.log("error", e.message));
  w.on("exit", (c) => console.log("exit", c, run(10)));
} else {
  const first = run(3000);
  Object.getPrototypeOf(Uint8Array.prototype).set = () => "patched in the worker";
  parentPort.postMessage([first, run(10)]);
}
