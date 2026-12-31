// size: 60000000
function main(n) {
  let h = 2166136261 | 0, x = 88172645;
  for (let i = 0; i < n; i++) { x ^= x << 13; x ^= x >>> 17; x ^= x << 5; h = Math.imul(h ^ (x & 255), 16777619); }
  return h >>> 0;
}
