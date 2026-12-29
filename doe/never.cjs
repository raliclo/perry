// A program without a server: must cost the same in every arm.
const n = +process.argv[2]; const m = new Map(); let s = 0;
for (let i = 0; i < n; i++) { const k = "k" + (i % 997); m.set(k, (m.get(k) ?? 0) + i); s = (s + k.length * m.size) % 1000003; }
console.log(s, m.size);
