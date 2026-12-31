// size: 60
function main(n) {
  let s = 0;
  for (let r = 0; r < n; r++) {
    const m = new Map(), t = new Set();
    for (let i = 0; i < 20000; i++) { m.set(i * 3, i); m.set("k" + (i & 1023), i); t.add(i % 5000); }
    for (let i = 0; i < 20000; i++) { if (m.has(i)) s = (s + m.get(i)) | 0; if (t.has(i)) s++; }
    for (const [k, v] of m) if (typeof k === "string") s = (s + v) | 0;
    for (let i = 0; i < 5000; i += 2) t.delete(i); s += t.size;
  }
  return s;
}
