// Random reads of strings of mixed widths; the units array is the reference.
let seed = 12345;
function rnd(n: number): number { seed = (Math.imul(seed, 1103515245) + 12345) & 0x7fffffff; return Math.floor((seed / 0x80000000) * n); }
const H = (h: number, c: number) => (Math.imul(h, 31) + c) | 0;
let bad = 0;
function fail(what: string, n: number, i: any, got: any, want: any) { if (bad++ < 30) console.log("BAD", what, "len", n, "at", i, "got", got, "want", want); }
function makeUnits(n: number, kind: number): number[] {
  const u: number[] = [];
  while (u.length < n) {
    const k = kind === 9 ? rnd(8) : kind === 8 ? (rnd(200) === 0 ? 1 + rnd(7) : 0) : kind;
    if (k === 0) u.push(97 + rnd(26));
    else if (k === 1) u.push([0x80, 0xe9, 0x7ff][rnd(3)]);
    else if (k === 2) u.push([0x800, 0x8fb2, 0xffff, 0xd7ff, 0xe000][rnd(5)]);
    else if (k === 3) { const c = [0x10000, 0x1f600, 0x10ffff, 0x3ffff, 0x40000][rnd(5)] - 0x10000; u.push(0xd800 + (c >> 10), 0xdc00 + (c & 0x3ff)); }
    else if (k === 4) u.push(0xd800 + rnd(1024));
    else if (k === 5) u.push(0xdc00 + rnd(1024));
    else u.push(0x4e00 + rnd(2000));
  }
  return u;
}
function build(u: number[], how: number): string {
  if (how === 0) { let s = ""; for (let i = 0; i < u.length; i++) s += String.fromCharCode(u[i]); return s; }
  const parts: string[] = [];
  for (let i = 0; i < u.length; i += 700) parts.push(String.fromCharCode(...u.slice(i, i + 700)));
  return how === 1 ? parts.join("") : JSON.parse(JSON.stringify(parts.join("")));
}
function order(n: number, which: number): number[] {
  const o: number[] = [];
  const m = Math.min(n, 3000);
  if (which === 0) for (let i = 0; i < n; i++) o.push(i);
  else if (which === 1) for (let i = n - 1; i >= 0; i--) o.push(i);
  else if (which === 2) for (let i = 0; i < m; i++) o.push(rnd(n));
  else if (which === 3) for (let i = 0; i < n; i++) o.push(i & 1 ? n - 1 - (i >> 1) : i >> 1);
  else if (which === 4) { let p = rnd(n); for (let i = 0; i < m; i++) { p += rnd(25) - 12; if (rnd(40) === 0) p = rnd(n); p = Math.max(-2, Math.min(n + 1, p)); o.push(p); } }
  else { const d = [7, 8, 9, 127, 128, 129, 130][rnd(7)]; let p = rnd(n); for (let i = 0; i < m; i++) { p = (p + (rnd(2) ? d : n - (d % n))) % n; o.push(p); } }
  return o;
}
const same = (a: number, b: number) => a === b || (a !== a && b !== b);
function cca(s: any, u: number[], o: number[]) { for (const i of o) { const w = i >= 0 && i < u.length ? u[i] : NaN; const g = s.charCodeAt(i); if (!same(g, w)) fail("charCodeAt", u.length, i, g, w); } }
function ccaTyped(s: string, u: number[], o: number[]) { for (let k = 0; k < o.length; k++) { const i = o[k]; const w = i >= 0 && i < u.length ? u[i] : NaN; const g = s.charCodeAt(i); if (!same(g, w)) fail("typed charCodeAt", u.length, i, g, w); } }
function point(u: number[], i: number): number | undefined {
  if (i < 0 || i >= u.length) return undefined;
  const a = u[i], b = u[i + 1];
  return a >= 0xd800 && a < 0xdc00 && b >= 0xdc00 && b < 0xe000 ? (a - 0xd800) * 1024 + (b - 0xdc00) + 0x10000 : a;
}
function others(s: any, u: number[], o: number[]) {
  const n = u.length;
  for (const i of o) {
    const inside = i >= 0 && i < n;
    const p = s.codePointAt(i); if (p !== point(u, i)) fail("codePointAt", n, i, p, point(u, i));
    const c = s.charAt(i); if (c.length !== (inside ? 1 : 0) || (inside && c.charCodeAt(0) !== u[i])) fail("charAt", n, i, c.charCodeAt(0), u[i]);
    const x = s[i]; if (inside ? x.charCodeAt(0) !== u[i] : x !== undefined) fail("[i]", n, i, x, u[i]);
    const a = s.at(i - n); if (i - n < 0 && i >= 0 ? a.charCodeAt(0) !== u[i] : i < 0 ? a !== undefined : false) fail("at", n, i - n, a, u[i]);
    if (!same(s.charCodeAt(i), inside ? u[i] : NaN)) fail("mixed charCodeAt", n, i, s.charCodeAt(i), u[i]);
  }
}
function cuts(s: any, u: number[], o: number[]): number {
  const n = u.length; let h = 0;
  for (let k = 0; k < o.length; k += 1 + (o.length >> 8)) {
    const i = Math.max(0, o[k]), j = Math.min(n, i + rnd(k & 1 ? 12 : 300));
    const a = s.slice(i, j), b = s.substring(j, i);
    if (a !== b || a.length !== Math.max(0, Math.min(j, n) - i)) fail("slice", n, i, a.length, j);
    for (let q = a.length - 1; q >= 0; q--) { if (a.charCodeAt(q) !== u[i + q]) { fail("slice unit", n, i + q, a.charCodeAt(q), u[i + q]); break; } }
    h = H(h, s.indexOf(a, rnd(n))); h = H(h, s.lastIndexOf(a)); h = H(h, s.charCodeAt(i));
  }
  let at = 0;
  for (const ch of s) { const w = point(u, at); if (ch.codePointAt(0) !== w) { fail("iterate", n, at, ch.codePointAt(0), w); break; } at += ch.length; h = H(h, ch.length); }
  return h;
}
// integer loops (the integer copy)
function fwd(s: string): number { let h = 0; for (let i = 0; i < s.length; i++) h = (Math.imul(h, 31) + s.charCodeAt(i)) | 0; return h; }
function back(s: string): number { let h = 0; for (let i = s.length - 1; i >= 0; i--) h = (Math.imul(h, 31) + s.charCodeAt(i)) | 0; return h; }
function ends(s: string): number { let h = 0; for (let i = 0, j = s.length - 1; i <= j; i++, j--) h = (Math.imul(h, 31) + s.charCodeAt(i) * 3 + s.charCodeAt(j)) | 0; return h; }
function gap(s: string, d: number): number { let h = 0; const n = s.length - d; for (let i = 0; i < n; i++) h = (Math.imul(h, 31) + s.charCodeAt(i) + s.charCodeAt(i + d) * 7) | 0; return h; }
function refs(u: number[], d: number): number[] {
  let a = 0, b = 0, c = 0, e = 0; const n = u.length;
  for (let i = 0; i < n; i++) a = H(a, u[i]);
  for (let i = n - 1; i >= 0; i--) b = H(b, u[i]);
  for (let i = 0, j = n - 1; i <= j; i++, j--) c = H(c, u[i] * 3 + u[j]);
  for (let i = 0; i < n - d; i++) e = H(e, u[i] + u[i + d] * 7);
  return [a, b, c, e];
}
// one address range used again by many strings of the same lengths, far reads
function reuse(rounds: number): number {
  let h = 0;
  for (let r = 0; r < rounds; r++) {
    const c = String.fromCharCode(0x4e00 + (r % 900));
    const lead = r % 400;
    const s = "a".repeat(lead) + c.repeat(300) + "b".repeat(400 - lead) + "\u{1f600}";
    const m = (r * 131) % s.length;
    const want = m < lead ? 97 : m < lead + 300 ? 0x4e00 + (r % 900) : m < 700 ? 98 : m === 700 ? 0xd83d : 0xde00;
    const g = s.charCodeAt(m); if (g !== want) fail("reuse", s.length, m, g, want);
    h = H(h, g + s.charCodeAt((m + 350) % s.length));
  }
  return h;
}
// a string parameter while its caller appends in place between the reads
function grow(u: number[]): number {
  let s = "", h = 0; const read = (t: any, i: number) => t.charCodeAt(i) + t.charCodeAt(t.length - 1) * 3 + t.charCodeAt(t.length >> 1) * 5;
  for (let i = 0; i < u.length; i++) {
    s += String.fromCharCode(u[i]);
    if (s.length !== i + 1) fail("grow length", i, i, s.length, i + 1);
    const g = read(s, i >> 2), w = u[i >> 2] + u[i] * 3 + u[(i + 1) >> 1] * 5;
    if (g !== w) fail("grow", i + 1, i >> 2, g, w);
    h = H(h, g);
  }
  return h;
}
function odd(s: any) { const r: any[] = []; for (const i of [NaN, -1, -0, 0.9, -0.5, "3", undefined, null, 1e9, 4294967296, 4294967297, 2147483648, -4294967295, Infinity, -Infinity, s.length, s.length - 1, s.length - 0.5]) r.push(s.charCodeAt(i as any), s.codePointAt(i as any), s.charAt(i as any).length, s.at(i as any)?.charCodeAt(0)); return r.join(); }
let total = 0;
const sizes = [1, 2, 3, 7, 40, 127, 128, 129, 200, 256, 257, 258, 400, 1000, 3000];
for (let round = 0; round < 40; round++) for (const size of sizes) {
  const u = makeUnits(size, round % 10), s = build(u, rnd(3));
  if (s.length !== u.length) fail("length", u.length, 0, s.length, u.length);
  for (let w = 0; w < 6; w++) { const o = order(u.length, w); cca(s, u, o); ccaTyped(s, u, o); others(s, u, o); total = H(total, cuts(s, u, o)); }
  const d = rnd(Math.min(u.length, 400)), r = refs(u, d), g = [fwd(s), back(s), ends(s), gap(s, d)];
  for (let k = 0; k < 4; k++) if (r[k] !== g[k]) fail("loop" + k, u.length, d, g[k], r[k]);
  total = H(total, g[1]);
  if (round < 10 && size > 100 && size < 300) console.log(round, size, odd(s));
}
console.log("random", total, "bad", bad);
console.log("reuse", reuse(60000), "bad", bad);
console.log("grow", grow(makeUnits(3000, 9)), grow(makeUnits(3000, 3)), "bad", bad);
const big = makeUnits(200000, 9), bs = build(big, 1);
for (let w = 0; w < 6; w++) { const o = order(big.length, w); cca(bs, big, o); ccaTyped(bs, big, o); }
const br = refs(big, 70001); console.log("big", fwd(bs) === br[0], back(bs) === br[1], ends(bs) === br[2], gap(bs, 70001) === br[3], "bad", bad);
