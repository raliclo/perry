// size: 60000000
function main(n: number): number {
  let h: number = 2166136261 | 0, x: number = 88172645;
  for (let i: number = 0; i < n; i++) { x ^= x << 13; x ^= x >>> 17; x ^= x << 5; h = Math.imul(h ^ (x & 255), 16777619); }
  return h >>> 0;
}
