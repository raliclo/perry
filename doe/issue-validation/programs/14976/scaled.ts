// Copy of bench.ts with the amount of work multiplied by the first argument; nothing else is changed.
const SCALE = Number(process.argv[2] || "1");
// property-dynamic: name-keyed property access on objects of 12 shape families: computed-key reads and dynamic
// method dispatch (read_dispatch), a reducer that spreads `{ ...state, [key]: value }` (spread_reduce), and
// for-in / Object.keys / `in` (enumerate).
const now = () => performance.now();
const phases: Record<string, number> = {};
function phase(name: string, t0: number): void { phases[name] = Math.round((now() - t0) * 10) / 10; }
function hashNum(n: number, h0?: number): number {
  const s = String(n);
  let h = h0 === undefined ? 0x811c9dc5 : h0;
  for (let i = 0; i < s.length; i++) { h ^= s.charCodeAt(i); h = Math.imul(h, 0x01000193); }
  return h >>> 0;
}
function rng(seed: number): () => number { // mulberry32: same data on every engine
  let a = seed >>> 0;
  return function () {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
function done(bench: string, check: number): void { console.log("BENCH " + JSON.stringify({ bench: bench, phases: phases, check: String(check) })); }

const FIELDS = ["id", "threadId", "role", "text", "createdAt", "updatedAt", "status", "model", "turnId", "seq",
  "parentId", "attachments", "tokens", "approval", "error", "branch"];

function makeShapes(r: () => number, n: number): any[] {
  const out: any[] = [];
  for (let i = 0; i < n; i++) {
    const o: any = { kind: "k" + (i % 12) };
    // 12 shape families with different field orders and subsets
    const fam = i % 12;
    for (let f = 0; f < 6 + (fam % 6); f++) {
      const name = FIELDS[(f * (fam + 1) + fam) % FIELDS.length];
      o[name] = f === 0 ? i : Math.floor(r() * 1000);
    }
    out.push(o);
  }
  return out;
}

class Handler {
  total = 0;
  onMessage(e: any): number { return (this.total += (e.seq ?? 0) + 1); }
  onTurn(e: any): number { return (this.total += (e.turnId ?? 0) + 2); }
  onStatus(e: any): number { return (this.total += (e.status ?? 0) + 3); }
}

function reduce(state: any, e: any): any {
  const key = e.kind;
  const prev = state[key] ?? 0;
  return { ...state, [key]: prev + (e.id & 7), last: e.kind, count: (state.count ?? 0) + 1 };
}

function main() {
  const r = rng(5);
  const N = 4000;
  const objs = makeShapes(r, N);
  const handler: any = new Handler();
  const methods = ["onMessage", "onTurn", "onStatus"];
  let acc = 0;
  let t = now();
  for (let round = 0; round < 400 * SCALE; round++) {
    for (let i = 0; i < objs.length; i++) {
      const o = objs[i];
      // computed-key reads across shapes (megamorphic)
      for (let f = 0; f < FIELDS.length; f += 3) {
        const v = o[FIELDS[f]];
        if (v !== undefined) acc = (acc + v) | 0;
      }
      // dynamic method dispatch by name
      acc = (acc + handler[methods[i % 3]](o)) | 0;
    }
  }
  phase("read_dispatch", t);
  t = now();
  let state: any = {};
  for (let round = 0; round < 80 * SCALE; round++) for (let i = 0; i < objs.length; i++) state = reduce(state, objs[i]);
  phase("spread_reduce", t);
  t = now();
  let keys = 0;
  for (let round = 0; round < 120 * SCALE; round++) {
    for (let i = 0; i < objs.length; i += 2) {
      const o = objs[i];
      for (const k in o) keys += k.length;
      keys += Object.keys(o).length + ("text" in o ? 1 : 0);
    }
  }
  phase("enumerate", t);
  let hh = hashNum(acc);
  hh = hashNum(state.count + keys, hh);
  done("property-dynamic", hh);
}
main();
