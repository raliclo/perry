const out: any[] = [0, 0, 0, 0, 0, 0, 0, 0];
function arr(k: number): number[] { const a = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]; a[3] = k; return a; }
function plain(k: number): number {
  const a = arr(k); let s = 0;
  for (let i = 300000000; i < 300000000 + 16; i++) { out[i & 7] = { x: i, y: s }; s += a[i - 300000000]; }
  return s;
}
let t = 0;
for (let k = 0; k < 20; k++) t += plain(k);
console.log(t);
