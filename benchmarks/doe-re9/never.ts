// uses none of the paths: numbers, typed arrays, strings, a Map
const N = Number(process.argv[3]);
const t0 = performance.now();
const f = new Float64Array(4096), m = new Map<string, number>();
let h = 7, s = "";
for (let r = 0; r < N; r++) {
  for (let i = 0; i < f.length; i++) { f[i] = f[i] * 0.5 + i * 1.25; h = (Math.imul(h, 31) + (f[i] | 0)) | 0; }
  s = "k" + (h & 63); m.set(s, (m.get(s) ?? 0) + s.length); h ^= s.charCodeAt(s.length - 1);
}
console.log(`checksum=${h}:${m.size} ms=${(performance.now() - t0).toFixed(3)}`);
