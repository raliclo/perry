// Copy of bench.ts with the amount of work multiplied by the first argument; nothing else is changed.
const SCALE = Number(process.argv[2] || "1");
// map-set-store: Map/Set-heavy client store code: entities in Maps keyed by string id, copy-on-write entries,
// an occasional `new Map(map)` copy, a WeakMap memo, and derived Sets recomputed per round.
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

interface Thread { id: string; projectId: string; messageIds: string[]; updatedAt: number }

function main() {
  const r = rng(3);
  const S = SCALE;
  const NT = Math.floor(2000 * S);
  let threads = new Map<string, Thread>();
  const messages = new Map<string, { id: string; threadId: string; len: number }>();
  let t = now();
  for (let i = 0; i < NT; i++) {
    const id = "thread-" + i;
    const ids: string[] = [];
    for (let k = 0; k < 20; k++) {
      const mid = id + ":m" + k;
      ids.push(mid);
      messages.set(mid, { id: mid, threadId: id, len: Math.floor(r() * 500) });
    }
    threads.set(id, { id: id, projectId: "p" + (i % 17), messageIds: ids, updatedAt: i });
  }
  phase("build", t);
  t = now();
  let acc = 0;
  const memo = new WeakMap<Thread, number>();
  for (let ev = 0; ev < Math.floor(200000 * S); ev++) {
    const id = "thread-" + Math.floor(r() * NT);
    const th = threads.get(id)!;
    if ((ev & 3) === 0) {
      // structural sharing: copy-on-write of the map entry (and every 64th event, the whole map)
      const next: Thread = { id: th.id, projectId: th.projectId, messageIds: th.messageIds, updatedAt: th.updatedAt + 1 };
      if ((ev & 255) === 0) threads = new Map(threads);
      threads.set(id, next);
    }
    let m = memo.get(th);
    if (m === undefined) {
      m = 0;
      for (const mid of th.messageIds) m += messages.get(mid)!.len;
      memo.set(th, m);
    }
    acc = (acc + m) | 0;
  }
  phase("events", t);
  t = now();
  for (let round = 0; round < Math.floor(120 * S); round++) {
    const visible = new Set<string>();
    const byProject = new Map<string, number>();
    for (const [id, th] of threads) {
      if ((th.updatedAt + round) % 3 !== 0) visible.add(id);
      byProject.set(th.projectId, (byProject.get(th.projectId) ?? 0) + 1);
    }
    let removed = 0;
    for (const id of visible) if (id.length % 2 === 0 && visible.delete(id)) removed++;
    acc = (acc + visible.size + removed + byProject.size) | 0;
  }
  phase("derive_sets", t);
  done("map-set-store", hashNum(acc));
}
main();
