import { Rect, Circle, Tree } from "./shapes.ts";
const N = Number(process.argv[3] || 10); let t = 0, t0 = performance.now();
for (let r = 0; r < N; r++) { const tr = new Tree(); let x = 12345; for (let i = 0; i < 2000; i++) { x = (x * 1103515245 + 12345) % 2147483648; tr.add(x, i % 2 ? new Rect(i, x % 7, 3) : new Circle(i, x % 5)); } t += tr.sum() + tr.size; }
if (process.env.TIMING) console.error("ns", (performance.now() - t0) * 1e6 / N);
console.log("plain", t);
