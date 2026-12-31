// Loops at the top level, and code around them that runs once.
const N = Number(process.argv[2] ?? 1);
const only = process.argv[3] ?? "";
const out: string[] = [];
function lap(name: string, from: bigint, value: unknown): void {
  if (process.argv[4] === "time") out.push(`${name} ${Number(process.hrtime.bigint() - from) / 1e6}`);
  else out.push(`${name} ${value}`);
}
const on = (name: string): boolean => only === "" || only === name;
let t = process.hrtime.bigint();

let sum = 0;
if (on("number")) { t = process.hrtime.bigint(); for (let i = 0; i < 4e6 * N; i++) { sum = (sum + i * 3) % 1000003; } lap("number", t, sum); }

const list: number[] = [];
if (on("array")) { t = process.hrtime.bigint(); for (let i = 0; i < 1e6 * N; i++) list.push(i & 255); let s = 0; for (const v of list) s += v; for (let i = 0; i < list.length; i++) s -= list[i] >> 1; lap("array", t, s); }

const bytes = new Uint8Array(4096);
if (on("bytes")) { t = process.hrtime.bigint(); let s = 0; for (let r = 0; r < 400 * N; r++) for (let i = 0; i < bytes.length; i++) { bytes[i] = (bytes[i] + i + r) & 255; s = (s + bytes[i]) | 0; } lap("bytes", t, s); }

class P { x: number; y: number; constructor(x: number, y: number) { this.x = x; this.y = y; } add(o: P): P { return new P(this.x + o.x, this.y + o.y); } }
let p = new P(0, 0);
const step = new P(1, 2);
if (on("object")) { t = process.hrtime.bigint(); for (let i = 0; i < 1e6 * N; i++) p = p.add(step); lap("object", t, p.x + p.y); }

const bag: any = { a: 1, b: 2, c: { d: 3 } };
if (on("property")) { t = process.hrtime.bigint(); let s = 0; for (let i = 0; i < 2e6 * N; i++) { s += bag.a + bag.c.d; bag.b = s & 7; } lap("property", t, s + bag.b); }

const words = ["alpha", "beta", "gamma", "delta"];
if (on("text")) { t = process.hrtime.bigint(); let n = 0; let i = 0; while (i < 3e5 * N) { const w = words[i & 3]; n += (w + i).length; if (w.startsWith("be")) n++; i++; } lap("text", t, n); }

const map = new Map<string, number>();
if (on("map")) { t = process.hrtime.bigint(); let i = 0; do { const k = words[i & 3]; map.set(k, (map.get(k) ?? 0) + 1); i++; } while (i < 4e5 * N); lap("map", t, [...map.values()].join()); }

const table = Array.from({ length: 1000 }, (_, i) => ({ id: i, v: i % 7 }));
if (on("callback")) { t = process.hrtime.bigint(); let s = 0; for (let r = 0; r < 300 * N; r++) { table.forEach((e) => { s += e.v; }); s += table.map((e) => e.id).length; } lap("callback", t, s); }

// The callback alone, with no loop around it in the source.
const big = Array.from({ length: 200000 * N }, (_, i) => ({ v: i % 5 }));
if (on("one-callback")) { t = process.hrtime.bigint(); let s = 0; big.forEach((e) => { s += e.v * e.v; }); lap("one-callback", t, s + big.reduce((a, e) => a + e.v, 0)); }

if (on("caught")) { t = process.hrtime.bigint(); let s = 0; try { for (let i = 0; i < 1e6 * N; i++) { s += list.length + bag.a; if (i === 1e6 * N - 1) throw new Error("end"); } } catch (e) { s += (e as Error).message.length; } lap("caught", t, s); }

console.log(out.join("\n"));
