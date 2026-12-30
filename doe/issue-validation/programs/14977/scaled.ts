// Copy of bench.ts with the amount of work multiplied by the first argument; nothing else is changed.
const SCALE = Number(process.argv[2] || "1");
// alloc-churn: a large long-lived object graph (120 K messages with parts, tags and a closure each) plus heavy
// short-lived allocation (900 K events: an object, a small array, a string and a closure), replacing one live
// message every 8 events (old objects die, new ones survive).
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

interface Part { kind: string; text: string; n: number }
interface Message { id: number; parts: Part[]; tags: string[]; onChange: () => number }

function makeMessage(r: () => number, id: number): Message {
  const parts: Part[] = [];
  const k = 2 + Math.floor(r() * 6);
  for (let i = 0; i < k; i++) parts.push({ kind: i % 2 ? "text" : "code", text: "part-" + id + "-" + i, n: i });
  const tags = ["t" + (id % 13), "u" + (id % 7)];
  return { id: id, parts: parts, tags: tags, onChange: () => id + parts.length };
}

function main() {
  const r = rng(7);
  const LIVE = 120000;
  const EVENTS = 900000 * SCALE;
  let t = now();
  const live: Message[] = [];
  for (let i = 0; i < LIVE; i++) live.push(makeMessage(r, i));
  phase("build_live", t);
  t = now();
  let acc = 0;
  for (let e = 0; e < EVENTS; e++) {
    // short-lived: an event object, a small array, a string and a closure
    const ev = { type: "delta", seq: e, payload: [e & 255, (e >> 8) & 255, e & 7], label: "ev" + (e & 1023) };
    const f = () => ev.seq + ev.payload.length;
    acc = (acc + f() + ev.label.length) | 0;
    // replace one live message every 8 events (old ones die, new ones survive)
    if ((e & 7) === 0) {
      const j = Math.floor(r() * LIVE);
      acc = (acc + live[j].onChange()) | 0;
      live[j] = makeMessage(r, LIVE + e);
    }
  }
  phase("churn", t);
  let h = hashNum(acc);
  let s = 0;
  for (let i = 0; i < live.length; i += 101) s += live[i].parts.length + live[i].tags.length;
  h = hashNum(s, h);
  done("alloc-churn", h);
}
main();
