// unit.cjs KIND N: N operations of one kind, for counting. / 重複 N 次同一種操作，用於計數
const { Worker } = require('worker_threads')
const pairs = Array.from({ length: 16 }, (_, i) => [i, i + 1]), objects = pairs.map(([a, b]) => ({ a, b }))
class K { constructor(a) { this.a = a } }
const functions = pairs.map(([a]) => () => a), instances = pairs.map(([a]) => new K(a))
const classes = (() => {
  const d = { k: 1 }, e = [1]
  class C { constructor(x) { this.x = x; this.d = d; this.e = e } }
  class D extends C { constructor(x) { super(x); this.f = d } }
  class G { constructor(x, y = 2, ...z) { this.x = x; this.y = y; this.z = z } }
  class H { constructor(x) { this.x = x; this.n = arguments.length } }
  class I extends C {}
  class J { constructor(x, y = 2) { this.x = x; this.y = y } }
  return { C, D, G, H, I, J }
})()
function make(K, n) { let o; for (let i = 0; i < n; i++) o = new K(i); return o.x }
const give = async v => v
const kinds = {
  pair(n) { let s = 0; for (let i = 0; i < n; i++) { const [a, b] = pairs[i & 15]; s += a - b } return s },
  rest(n) { let s = 0; for (let i = 0; i < n; i++) { const [a, ...r] = pairs[i & 15]; s += a + r.length } return s },
  forof(n) { let s = 0; for (let i = 0; i < n; i++) for (const x of pairs[i & 15]) s += x; return s },
  spread(n) { let s = 0; for (let i = 0; i < n; i++) s += [...pairs[i & 15], i].length; return s },
  entries(n) { let s = 0; const o = objects[3]; for (let i = 0; i < n; i++) for (const [k, v] of Object.entries(o)) s += v + k.length; return s },
  async object(n) { let s = 0; for (let i = 0; i < n; i++) s += (await give(objects[i & 15])).a; return s },
  async literal(n) { let s = 0; for (let i = 0; i < n; i++) s += (await give({ x: i, y: 1 })).y; return s },
  async array(n) { let s = 0; for (let i = 0; i < n; i++) s += (await give(pairs[i & 15]))[0]; return s },
  async fn(n) { let s = 0; for (let i = 0; i < n; i++) s += (await give(functions[i & 15]))(); return s },
  async instance(n) { let s = 0; for (let i = 0; i < n; i++) s += (await give(instances[i & 15])).a; return s },
  async number(n) { let s = 0; for (let i = 0; i < n; i++) s += await give(i & 15); return s },
  async resolve(n) { let p; for (let i = 0; i < n; i++) p = Promise.resolve(objects[i & 15]); return (await p).b },
  env(n) { let s = 0; for (let i = 0; i < n; i++) s += process.env.DOE_SET.length; return s },
  envmiss(n) { let s = 0; for (let i = 0; i < n; i++) if (process.env.DOE_UNSET === undefined) s++; return s },
  strings(n) { const t = {}; let s = 0; for (let i = 0; i < n; i++) { const k = i & 3; t[k === 0 ? 'alpha' : k === 1 ? 'beta' : 'gamma'] = i; if (label(k) === 'second kind') s++ } return s + Object.keys(t).join() },
  newbase(n) { return make(classes.C, n) }, newderived(n) { return make(classes.D, n) }, newrest(n) { return make(classes.G, n) },
  newarguments(n) { return make(classes.H, n) }, newimplicit(n) { return make(classes.I, n) }, newdefault(n) { return make(classes.J, n) },
  // Never uses the paths. / 完全不使用這些路徑
  never(n) { let s = 0; const m = {}; for (let i = 0; i < n; i++) { const o = { x: i, y: [i] }; m[i & 63] = o; s += o.y[0] + `${i}`.length + (m[i & 31]?.x ?? 0) } return s },
  // A program that starts workers keeps its string handles per thread, as the app does. / 會啟動 worker 的程式，字串 handle 以執行緒區分
  worker() { new Worker(__filename, { argv: ['never', '10'] }) },
}
function label(k) { switch (k) { case 0: return 'first kind'; case 1: return 'second kind'; case 2: return 'third kind'; default: return 'other' } }
const kind = process.argv[2]
Promise.resolve(kinds[kind](+process.argv[3])).then(out => console.log(kind, out))
