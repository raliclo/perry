// Element stores and number[] parameters among collections: every array is
// young when its loop starts, the loops allocate, and some values are objects.
let bad = 0, churned = 0;
function churn(n: number): void { for (let i = 0; i < n; i++) churned += [i, { i }].length; }
function fill(d: any, n: number): void { for (let j = 0; j < n; j++) d[j] = (j * 7) & 1023; }
function put(d: any, n: number, v: any): void { for (let j = 0; j < n; j++) d[j] = v; }
function pick(d: any, from: any, n: number): void { for (let j = 0; j < n; j++) d[j] = from[j]; }
function born(d: any, n: number): void { for (let j = 0; j < n; j++) d[j] = { at: j }; }
const kept: any[] = [];
for (let i = 0; i < 300; i++) {
  const n = 5 + i % 60;
  const d: any = i % 3 === 0 ? [] : i % 3 === 1 ? new Array(80).fill(0) : Array.from({ length: n }, (_, k) => k / 2);
  fill(d, n); churn(3);
  for (let j = 0; j < n; j++) if (d[j] !== ((j * 7) & 1023)) bad++;
  const mixed: any[] = []; for (let j = 0; j < n; j++) mixed.push(j === n - 2 ? { last: i } : j + 0.5);
  pick(d, mixed, n); churn(3);
  if (d[n - 2].last !== i || d[n - 1] !== n - 0.5) bad++;
  fill(d, n); put(d, n, { of: i }); churn(3);
  if (d[0].of !== i || d[n - 1].of !== i) bad++;
  if (i % 2) born(d, n);
  kept.push([d, n, i]);
}
churn(100);
for (const [d, n, i] of kept) for (let j = 0; j < n; j++) if (i % 2 ? d[j].at !== j : d[j].of !== i) bad++;
function mix(a: number[], off: number, P: Int32Array, S: Int32Array): number {
  let l = a[off]; for (let i = 0; i < 4; i++) l = (l ^ P[i]) + S[i]; a[off] = l; return l;
}
const P = new Int32Array([1, 2, 3, 4]), S = new Int32Array([5, 6, 7, 8]); let got = 0;
for (let i = 0; i < 300; i++) {
  const a: number[] = []; for (let j = 0; j < 40; j++) a.push(j / 4);
  churn(2); got += mix(a, 0, P, S);
  (a as any)[5] = { deep: i }; churn(2); got += mix(a, 0, P, S);
  if ((a as any)[5].deep !== i || a[6] !== 1.5) bad++;
}
console.log("bad", bad, "churned", churned, "sum", got);
