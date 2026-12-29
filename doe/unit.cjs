// unit.cjs KIND N: N operations of one kind, for counting. / 重複 N 次同一種操作，用於計數
const { A, B, F, C, D, G } = require('./lib.cjs')
const kind = process.argv[2], n = +process.argv[3]
const left = { o: { a: 1, b: 2 }, a: [1, 2], u: undefined, m: new Map(), A: new A(1), d: new Uint8Array(4) }
const right = { Uint8Array, Map, Set, Blob, Error, Promise, Headers, Object, Array, A, B, F, C, D, G }
const pick = (o, k) => o[k]
function test(l, r, n) { let c = 0; for (let i = 0; i < n; i++) if (l instanceof r) c++; return c }
function make(K, n, x) { let o; for (let i = 0; i < n; i++) o = new K(x); return o }
// Never uses the path. / 完全不使用這些路徑
function never(n) { let s = 0, m = {}; for (let i = 0; i < n; i++) { const o = { x: i, y: [i] }; m[i & 63] = o; s += o.y[0] + `${i}`.length + (m[i & 31]?.x ?? 0) } return s }
let out
if (kind === 'never') out = never(n)
else if (kind[0] === '+') out = JSON.stringify(make(pick(right, kind.slice(1)), n, kind === '+Map' ? undefined : 7))
else { const [l, r] = kind.split(':'); out = test(pick(left, l), pick(right, r), n) }
console.log(kind, out)
