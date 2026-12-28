// an ordinary program that uses the paths lightly: a small word index with classes of other modules, records, for-in and JSON
import { Node2, Item } from "./m/shapes.ts";
import { L3 } from "./m/l3.ts";
const N = Number(process.argv[3]);
const words = "the quick brown fox jumps over the lazy dog while seven small birds sing about rain and wind".split(" ");
let sum = 0;
const t0 = performance.now();
for (let r = 0; r < N; r++) {
  const index: Record<string, number> = {};
  let chain: Node2 | null = null;
  const items: Item[] = [];
  for (let i = 0; i < 60; i++) {
    const w = words[(i * 7 + r) % words.length];
    index[w] = (index[w] ?? 0) + i;
    if (i % 6 === 0) chain = new Node2(w, chain);
    if (i % 10 === 0) items.push(new Item(i, i % 20 === 0 ? { w } : undefined));
  }
  for (const k in index) sum += k.length * index[k];
  const text = JSON.stringify({ r, items, index });
  const back = JSON.parse(text);
  sum = (sum + text.length + back.items.length + chain!.depth() + new L3(r).f0) % 1000003;
  sum += items.map((x) => x.list[1]).filter((x) => x % 2 === 1).sort((a, b) => b - a)[0];
}
console.log(`checksum=${sum} ms=${(performance.now() - t0).toFixed(3)}`);
