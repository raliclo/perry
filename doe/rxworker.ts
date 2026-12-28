import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";
// A regular expression literal in a loop inside a worker (#17618).
function count(n: number): number {
  let c = 0;
  for (let i = 0; i < n; i++) {
    if (/a@(\w+)/.test(i % 3 ? "xa@bc" : "zz")) c++;
    if (/^z+$/i.test(i % 5 ? "zZz" : "a")) c++;
  }
  return c;
}
if (isMainThread) {
  const w = new Worker(new URL(import.meta.url), { workerData: Number(process.argv[2] ?? 100000) });
  w.on("message", (m) => console.log("BENCH", m));
} else parentPort!.postMessage(count(workerData));
