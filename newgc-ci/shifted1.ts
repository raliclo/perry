const out: any[] = [0, 0, 0, 0, 0, 0, 0, 0];
function arr(k: number): number[] { const a = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]; a[3] = k; return a; }
function plain(k: number): number {
  const a = arr(k); let s = 0;
  for (let i = 6000; i < 6016; i++) { out[i & 7] = { x: i, y: s }; s += a[i - 6000]; }
  return s;
}
function objs(k: number): number {
  const a = arr(k).map((v) => ({ v })); let s = 0;
  for (let i = 6000; i < 6016; i++) { out[i & 7] = { x: i, y: s }; s += a[i - 6000].v; }
  return s;
}
function str(k: number): number {
  const a = "abcdefghijklmnopqrstuvwxyz" + k + "z".repeat(k); let s = 0;
  for (let i = 6000; i < 6026; i++) { out[i & 7] = { x: i, y: s }; s += a.charCodeAt(i - 6000); }
  return s;
}
function buf(k: number): number {
  const a = Buffer.alloc(32, k + 1); let s = 0;
  for (let i = 6000; i < 6032; i++) { out[i & 7] = { x: i, y: s }; s += a[i - 6000]; }
  return s;
}
function big(k: number): number {
  let a = new Float64Array(3000); let s = 0;
  for (let n = 0; n < 2; n++) {
    a[3] = k;
    for (let i = 6000; i < 6032; i++) { out[i & 7] = { x: i, y: s }; s += a[i - 6000]; }
    a = new Float64Array(3000);
  }
  return s;
}
const r = [0, 0, 0, 0, 0];
for (let k = 0; k < 10; k++) { r[0] += plain(k); r[1] += objs(k); r[2] += str(k); r[3] += buf(k); r[4] += big(k); }
console.log(r.join(" "));
