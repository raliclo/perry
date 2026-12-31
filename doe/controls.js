// Calls and reads that are no Buffer's: they must cost what they did.
class Point { constructor(x) { this.x = x; this.y = 1 } get(n) { return this.x + n } toString(a, b) { return a + b + this.x } slice(a, b) { return a + b } subarray(a, b) { return b - a } }
const p = new Point(3), s = 'a string with some words in it', a = [1, 2, 3, 4, 5, 6, 7, 8], u8 = new Uint8Array(64), any = [p, new Point(4)]
const N = 4000
const loads = {
  props() { let r = 0; for (let i = 0; i < N; i++) { const q = any[i & 1]; r += q.x + q.y } return r },
  userMethod() { let r = 0; for (let i = 0; i < N; i++) r += any[i & 1].get(i); return r },
  userToString() { let r = 0; for (let i = 0; i < N; i++) r += any[i & 1].toString(i, 2); return r },
  userSlice() { let r = 0; for (let i = 0; i < N; i++) r += any[i & 1].slice(i, 2); return r },
  userSubarray() { let r = 0; for (let i = 0; i < N; i++) r += any[i & 1].subarray(i, 2); return r },
  stringSlice() { let r = 0; for (let i = 0; i < N; i++) r += s.slice(i & 7, 12).length; return r },
  stringMethods() { let r = 0; for (let i = 0; i < N; i++) r += s.charCodeAt(i & 15) + s.indexOf('w', i & 3); return r },
  arraySlice() { let r = 0; for (let i = 0; i < N; i++) r += a.slice(i & 3, 6).length; return r },
  arrayMethods() { let r = 0; for (let i = 0; i < N; i++) r += a.indexOf(i & 7) + (a.includes(9) ? 1 : 0); return r },
  numberToString() { let r = 0; for (let i = 0; i < N; i++) r += i.toString(16).length + i.toString().length; return r },
  u8Subarray() { let r = 0; for (let i = 0; i < N; i++) r += u8.subarray(i & 7, 20).length; return r },
}
const [name, count] = process.argv.slice(2)
let out = loads[name]()
const t0 = process.cpuUsage()
for (let i = 0; i < +count; i++) out = loads[name]()
const c = process.cpuUsage(t0)
console.log(out, 'ms=' + ((c.user + c.system) / 1000).toFixed(2))
