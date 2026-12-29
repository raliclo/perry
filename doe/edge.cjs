// edge.cjs CASE: what the switched paths must not change; stdout must equal Node's.
// Each case is its own process, since some of them change the realm for good. / 每個案例獨立行程，因為部分案例會永久改變環境
const { Worker, SHARE_ENV, parentPort } = require('worker_threads')
const { execFileSync, spawnSync } = require('child_process')
const say = (...x) => console.log(...x.map(v => typeof v === 'string' ? v : JSON.stringify(v) ?? String(v)))
const attempt = f => { try { return f() } catch (e) { return `${e.constructor.name}` } }
const give = async v => v
const kindOf = v => typeof v === 'function' ? 'function' : Array.isArray(v) ? 'array' : v
const settle = async v => { const r = []; for (const p of [give(v), Promise.resolve(v), new Promise(f => f(v)), Promise.all([v]).then(x => x[0]), Promise.resolve().then(() => v)]) r.push(await p.then(kindOf, e => `rejected ${kindOf(e)}`)); r.push(await (async () => { try { return kindOf(await v) } catch (e) { return `threw ${kindOf(e)}` } })()); return r }
const thenable = x => ({ then(f) { f(x) } })
const take = p => { const [a, b] = p; return [a, b] }
const heat = p => { let s; for (let i = 0; i < 50; i++) s = take(p); return s }
const all = p => { const out = [take(p)]; for (const x of p) { out.push(x); if (out.length > 3) break } out.push([...p], Array.from(p), Math.max(...p.map(Number))); const [h, ...t] = p; out.push(h, t, [...new Set(p)], [...new Map([p]).keys()]); return out }
const warm = async () => { for (let i = 0; i < 50; i++) { await give({ a: i, b: 1 }); await give([i]); await give(() => i) } }
const AI = Object.getPrototypeOf([][Symbol.iterator]()), IP = Object.getPrototypeOf(AI)
const worker = (name, options) => new Promise((ok, no) => { const out = [], w = new Worker(__filename, { argv: [name], ...options }); w.on('message', m => out.push(m)); w.on('error', no); w.on('exit', () => ok(out)) })
const sh = (...options) => execFileSync('/bin/sh', ['-c', 'echo "$DOE_A|$DOE_SET|$DOE_B"'], ...options).toString().trim()
const cases = {
  // --- then
  async plain() { await warm(); for (const v of [{ a: 1, b: 2 }, [1], () => 1, Object.create(null), Object.freeze({ a: 1 }), Object.create({ a: 1 }), JSON.parse('{"a":[1]}'), new Map(), 1, 's', null, new Date(0), Object.fromEntries([['k', 1]])]) say(await settle(v)) },
  async thenLiteral() { await warm(); say(await settle(thenable(7)), await settle({ a: 1, then(f) { f(8) } }), await settle({ then: 5 }), await settle({ then: undefined }), await settle({ then(f, r) { r('no') } })) },
  async thenAdded() { await warm(); const o = { a: 1, b: 2 }; say(await settle(o)); o.then = f => f('added'); say(await settle(o)); delete o.then; say(await settle(o)); const same = { a: 3, b: 4 }; say(await settle(same)) },
  async thenGetter() { await warm(); let n = 0; const o = { a: 1, b: 2 }; await give(o); Object.defineProperty(o, 'then', { get() { n++; return undefined }, configurable: true, enumerable: false }); say(await settle(o), n); Object.defineProperty(o, 'then', { get() { n++; return f => f('got') } }); say(await settle(o), n); say(await settle({ get then() { throw 'getter' } })) },
  async thenHidden() { await warm(); const o = { a: 1, b: 2 }; Object.defineProperty(o, 'then', { value: f => f('hidden') }); say(await settle(o), await settle({ a: 1, b: 2 })) },
  async thenProto() { await warm(); const o = { a: 1, b: 2 }; say(await settle(o)); Object.setPrototypeOf(o, thenable('proto')); say(await settle(o), await settle({ a: 1, b: 2 })); Object.setPrototypeOf(o, null); say(await settle(o)); const p = { __proto__: thenable('literal'), a: 1 }; say(await settle(p)) },
  async thenProtoLater() { await warm(); const base = { z: 1 }, o = Object.create(base); o.a = 1; say(await settle(o)); base.then = f => f('later'); say(await settle(o)); delete base.then; say(await settle(o)) },
  async thenObjectPrototype() { await warm(); say(attempt(() => { Object.prototype.then = function (f) { delete Object.prototype.then; f('object') }; return 1 })); say(await settle({ a: 1, b: 2 })); delete Object.prototype.then; say(await settle({ a: 1, b: 2 })) },
  async thenObjectPrototypeGetter() { await warm(); let n = 0; say(attempt(() => { Object.defineProperty(Object.prototype, 'then', { get() { n++; return undefined }, configurable: true }); return 1 })); await give({ a: 1, b: 2 }); await give([1]); say(n > 0) },
  async thenFunctionPrototype() { await warm(); say(attempt(() => { Function.prototype.then = function (f) { f('function') }; return 1 })); say(await settle(() => 1)) },
  async thenFunction() { await warm(); const f = () => 1; say(await settle(f)); f.then = g => g('own'); say(await settle(f)); delete f.then; say(await settle(f)); const g = () => 2; Object.setPrototypeOf(g, thenable('linked')); say(await settle(g)); class S { static then(f) { f('static') } } say(await settle(S)); say(await settle(class { }), await settle(async () => 1), await settle((() => 1).bind(null)), await settle(function* () { })) },
  async thenArray() { await warm(); const a = [1, 2]; say(await settle(a)); a.then = f => f('own'); say(await settle(a)); const b = [1]; Object.setPrototypeOf(b, thenable('linked')); say(await settle(b)); class R extends Array { then(f) { f('subclass') } } say(await settle(R.from([1]))); Array.prototype.then = function (f) { f('prototype') }; say(await settle([3])); delete Array.prototype.then; say(await settle([3])) },
  async thenArrayPolyfill() { Object.defineProperty(Array.prototype, 'mine', { value() { return this.length }, configurable: true }); Array.prototype.other = 1; await warm(); say(await settle([1]), [1, 2].mine(), all([1, 2])) },
  async thenClass() { await warm(); class A { constructor() { this.a = 1 } } const a = new A(); say(await settle(a)); A.prototype.then = function (f) { f('class') }; say(await settle(a), await settle(new A())); delete A.prototype.then; say(await settle(a)); class B extends A { then(f) { f('method') } } say(await settle(new B())); class C { get then() { return f => f('getter') } } say(await settle(new C())) },
  async thenProxy() { await warm(); const log = []; const p = new Proxy({ a: 1 }, { get(t, k) { log.push(String(k)); return k === 'then' ? undefined : t[k] } }); await give(p); await Promise.resolve(p); say(log); say(await settle(new Proxy({}, { get: (t, k) => k === 'then' ? f => f('trap') : 1 }))); say(await settle(Object.create(new Proxy({}, { get: (t, k) => k === 'then' ? f => f('chain') : 1 })))) },
  async thenDictionary() { await warm(); const o = {}; for (let i = 0; i < 300; i++) o[`k${i}`] = i; for (let i = 0; i < 290; i++) delete o[`k${i}`]; say(await settle(o)); o.then = f => f('dictionary'); say(await settle(o)); const q = { a: 1, b: 2, c: 3 }; delete q.b; say(await settle(q)); q.then = f => f('hole'); say(await settle(q)) },
  async thenAssign() { await warm(); const o = { a: 1, b: 2 }; await give(o); Object.assign(o, thenable('assigned')); say(await settle(o)); const s = { a: 1, ...thenable('spread') }; say(await settle(s)); const r = { a: 1, b: 2 }; Reflect.set(r, 'then', f => f('reflect')); say(await settle(r)); const c = { a: 1, ['th' + 'en']: f => f('computed') }; say(await settle(c)); const z = { a: 1, b: 2 }; z['the' + 'n'] = f => f('stored'); say(await settle(z)) },
  async thenPromiseSubclass() { await warm(); say(await settle({ a: 1, b: 2 })); class P extends Promise { then(f, r) { return super.then(v => f(`P${v}`), r) } } say(await settle(P.resolve(1)), await settle({ a: 1, b: 2 }), await settle([1])) },
  async order() {
    const log = [], mark = x => () => log.push(x)
    const tick = async (name, v) => { log.push(`${name}0`); await v; log.push(`${name}1`); await v; log.push(`${name}2`) }
    const jobs = [tick('o', { a: 1 }), tick('t', { then(f) { log.push('then'); f() } }), tick('p', Promise.resolve({ a: 1 })), tick('f', () => 1), tick('a', [1]), tick('n', 1), give({ a: 1 }).then(mark('g')), give(Promise.resolve()).then(mark('gp')), Promise.resolve({ b: 1 }).then(mark('r')).then(mark('r2')).then(mark('r3')), new Promise(f => f({ then(f) { f() } })).then(mark('nt'))]
    queueMicrotask(mark('q')); process.nextTick(mark('tick')); await Promise.all(jobs); say(log.join(' '))
  },
  async generators() { async function* g() { yield { a: 1 }; yield thenable(2); yield [3]; return { a: 4 } } const out = []; for await (const x of g()) out.push(x); for await (const x of [{ a: 1 }, thenable(5), Promise.resolve(6)]) out.push(x); say(out); const i = g(); say(await i.next(), await i.return(thenable(9))) },
  // --- the array iterator / 陣列迭代器
  arrays() { heat([1, 2]); for (const p of [[1, 2], [], [1], [, 2], Object.freeze([3, 4]), JSON.parse('[5,[6]]'), 'a,b'.split(','), [undefined, null]]) say(all(p)); say(attempt(() => take(null)), attempt(() => take(undefined)), attempt(() => take(5)), attempt(() => take({}))); say(take('ab'), take(new Set([1, 2])), take(new Map([[1, 2]])), take(new Uint8Array([7, 8]))) },
  iteratorOwn() { heat([1, 2]); const a = [1, 2]; a[Symbol.iterator] = function* () { yield 'x'; yield 'y' }; say(take(a), [...a], take([1, 2])); delete a[Symbol.iterator]; say(take(a)); const b = [1, 2]; let n = 0; Object.defineProperty(b, Symbol.iterator, { get() { n++; return Array.prototype.values } }); say(take(b), n) },
  iteratorPrototype() { heat([1, 2]); const old = Array.prototype[Symbol.iterator]; say(attempt(() => { Array.prototype[Symbol.iterator] = function* () { yield 'p'; yield 'q' }; return 1 })); say(take([1, 2])); say(attempt(() => { Array.prototype[Symbol.iterator] = old; return 1 }), take([1, 2])) },
  iteratorPrototypeDefine() { heat([1, 2]); let n = 0; const old = Array.prototype.values; say(attempt(() => { Object.defineProperty(Array.prototype, Symbol.iterator, { get() { n++; return old }, configurable: true }); return 1 })); say(take([1, 2]), n) },
  iteratorPrototypeDelete() { heat([1, 2]); const old = Array.prototype.values, gone = attempt(() => { 'use strict'; return delete Array.prototype[Symbol.iterator] }), after = attempt(() => take([1, 2])); Object.prototype.hasOwnProperty.call(Array.prototype, Symbol.iterator) || Object.defineProperty(Array.prototype, Symbol.iterator, { value: old, writable: true, configurable: true }); say(gone, after) },
  next() { heat([1, 2]); const old = AI.next; let n = 0; say(attempt(() => { AI.next = function () { n++; return old.call(this) }; return 1 })); say(take([1, 2]), n); for (const x of [1, 2]) say(x); say(n) },
  nextDefine() { heat([1, 2]); let n = 0; const old = AI.next; say(attempt(() => { Object.defineProperty(AI, 'next', { get() { n++; return old }, configurable: true }); return 1 })); say(take([1, 2]), n) },
  return() { heat([1, 2, 3]); let n = 0; say(attempt(() => { AI.return = function () { n++; return {} }; return 1 })); say(take([1, 2, 3]), n); for (const x of [1, 2]) break; say(n); const [a, ...r] = [1, 2]; say(a, r, n) },
  returnIterator() { heat([1, 2, 3]); let n = 0; say(attempt(() => { Object.defineProperty(IP, 'return', { get() { n++; return undefined }, configurable: true }); return 1 })); say(take([1, 2, 3]), n) },
  returnObject() { heat([1, 2, 3]); let n = 0; say(attempt(() => { Object.prototype.return = function () { n++; return {} }; return 1 })); say(take([1, 2, 3]), n); delete Object.prototype.return },
  relink() { heat([1, 2, 3]); let n = 0; say(attempt(() => { Object.setPrototypeOf(AI, { __proto__: IP, return() { n++; return {} } }); return 1 })); say(take([1, 2, 3]), n) },
  relinkArray() { heat([1, 2]); const a = [1, 2]; Object.setPrototypeOf(a, { __proto__: Array.prototype, *[Symbol.iterator]() { yield 'l'; yield 'm' } }); say(take(a), take([1, 2])); const b = [1, 2]; Object.setPrototypeOf(b, null); say(attempt(() => take(b))) },
  open() {
    let n = 0; const install = () => attempt(() => { AI.return = function () { n++; return {} }; return 1 })
    const f = p => { const [a = install(), b] = p; return [a, b] }; say(f([undefined, 2, 3]), n)
    const own = [1, 2, 3], g = p => { const [a, b = (p.push(9), 7), c] = p; return [a, b, c] }; say(g(own), g([1, undefined]), g([1]))
    say(attempt(() => { const [x = (() => { throw new RangeError('mid') })()] = [undefined, 1]; return x }), n)
  },
  openNext() { const old = AI.next; let n = 0; const f = p => { const [a = attempt(() => { AI.next = function () { n++; return old.call(this) }; return 1 }), b, c] = p; return [a, b, c] }; say(f([undefined, 2, 3]), n, take([4, 5]), n) },
  subclass() { heat([1, 2]); class R extends Array { *[Symbol.iterator]() { yield 's'; yield 't' } } class Q extends Array { } const q = Q.from([1, 2]); say(take(R.from([1, 2])), take(q), [...R.of(1)], [...q]); Q.prototype[Symbol.iterator] = function* () { yield 'late' }; say(take(q), take([1, 2])) },
  manual() { const it = [1, 2][Symbol.iterator](); say(it.next(), 'return' in it, [...it]); it.next = () => ({ done: true }); const jt = [1, 2].values(); jt.return = () => { say('closed'); return {} }; const [x] = jt; say(x); for (const y of [3, 4].entries()) { say(y); break } },
  // --- process.env
  env() {
    const e = process.env, r = () => [process.env.DOE_SET, process.env.DOE_A, e.DOE_A, e['DOE_' + 'A'], 'DOE_A' in process.env, Object.keys(e).includes('DOE_A'), { ...e }.DOE_A]
    say(r()); process.env.DOE_A = 'one'; say(r()); e.DOE_A = 2; say(r(), typeof process.env.DOE_A); e['DOE_' + 'A'] = ''; say(r()); delete process.env.DOE_A; say(r()); Object.assign(process.env, { DOE_A: 'three', DOE_SET: 'inner' }); say(r())
    delete e['DOE_A']; say(r()); Reflect.set(e, 'DOE_A', 'four'); say(r()); Reflect.deleteProperty(e, 'DOE_A'); say(r()); Object.defineProperty(e, 'DOE_A', { value: 'five', writable: true, enumerable: true, configurable: true }); say(r())
    process.env.DOE_A = undefined; say(r()); process.env.DOE_A = null; say(r()); process.env.DOE_A = 'é😀'; say(r()); process.env.DOE_A = 'x'.repeat(5000); say(process.env.DOE_A.length)
  },
  envLoop() { let s = ''; for (let i = 0; i < 300; i++) { process.env.DOE_A = `v${i}`; if (process.env.DOE_A !== `v${i}`) throw new Error(`stale ${i}`); if (i % 3 === 0) delete process.env.DOE_A; if ((process.env.DOE_A === undefined) !== (i % 3 === 0)) throw new Error(`kept ${i}`); s = String(process.env.DOE_A) } say(s) },
  envNames() { for (let i = 0; i < 200; i++) process.env[`DOE_N${i}`] = `n${i}`; let bad = 0; for (let k = 0; k < 3; k++) for (let i = 0; i < 200; i++) if (process.env[`DOE_N${i}`] !== `n${i}`) bad++; say(bad, process.env.DOE_N7, process.env.DOE_N77, process.env[''], process.env['a=b'], process.env.toString === undefined, typeof process.env.hasOwnProperty) },
  envValue() { let a = process.env.DOE_SET; const b = a; a += '!'; say(a, b, process.env.DOE_SET); let c = process.env.DOE_SET; for (let i = 0; i < 50; i++) c += i; say(c, process.env.DOE_SET, process.env.DOE_SET === b); const keep = []; for (let i = 0; i < 200000; i++) { const s = process.env.DOE_SET + i; if (i % 50000 === 0) keep.push(s) } say(keep, process.env.DOE_SET) },
  envReplace() { say(process.env.DOE_SET); process.env = { DOE_SET: 'replaced' }; say(process.env.DOE_SET, process.env.DOE_A) },
  envChild() { say(process.env.DOE_A, sh()); process.env.DOE_A = 'parent'; say(process.env.DOE_A, sh(), sh({ env: { DOE_B: 'only' } }), sh({ env: { ...process.env, DOE_B: 'more' } })); delete process.env.DOE_SET; say(process.env.DOE_SET, sh()); say(spawnSync('/bin/sh', ['-c', 'export DOE_A=child; echo $DOE_A']).stdout.toString().trim(), process.env.DOE_A) },
  envZone() { process.env.TZ = 'UTC'; const h = new Date(0).getHours(); process.env.TZ = 'Asia/Taipei'; say(h, new Date(0).getHours(), process.env.TZ) },
  async envWorker() {
    process.env.DOE_A = 'main'; say(process.env.DOE_A, process.env.DOE_SET)
    say(await worker('inEnv'), process.env.DOE_A, process.env.DOE_B); say(await worker('inEnv', { env: { DOE_A: 'given' } }), process.env.DOE_A, process.env.DOE_B)
    say(await worker('inEnv', { env: SHARE_ENV }), process.env.DOE_A, process.env.DOE_B); delete process.env.DOE_B; say(process.env.DOE_B)
  },
  async envShared() {
    process.env.DOE_A = '0'; const w = new Worker(__filename, { argv: ['inEcho'], env: SHARE_ENV }), out = []
    await new Promise(done => { w.on('message', m => { out.push([m, process.env.DOE_A]); if (out.length === 40) { w.postMessage('end'); return } process.env.DOE_A = String(+process.env.DOE_A + 1); w.postMessage('go') }); w.on('exit', done) }); say(out)
  },
  async workers() { heat([1, 2]); await warm(); say(await Promise.all([worker('inRealm'), worker('inRealm')])); say(all([1, 2]), await settle({ a: 1, b: 2 }), await settle([1])) },
  async collect() { let live = 0; const keep = []; for (let i = 0; i < 30000; i++) { const o = await give({ i, s: `s${i}` }), [a, b] = [o, process.env.DOE_SET]; if (a.i !== i || b !== 'outer') throw new Error(`lost ${i}`); if (i % 1000 === 0) keep.push(o); live += process.env.DOE_UNSET === undefined } say(live, keep.every((o, k) => o.i === k * 1000 && o.s === `s${k * 1000}`)) },
}
const inside = {
  inEnv() { const r = () => [process.env.DOE_A, process.env.DOE_B, process.env.DOE_SET]; const a = r(); process.env.DOE_A = 'worker'; process.env.DOE_B = 'new'; const b = r(); delete process.env.DOE_SET; process.env.DOE_SET ??= 'outer'; parentPort.postMessage([a, b, r()]) },
  inEcho() { parentPort.postMessage(process.env.DOE_A); parentPort.on('message', m => { if (m === 'end') return parentPort.close(); process.env.DOE_A = String(+process.env.DOE_A + 1); parentPort.postMessage(process.env.DOE_A) }) },
  async inRealm() {
    const out = [heat([1, 2]), await settle({ a: 1, b: 2 })]; Array.prototype.then = function (f) { f('worker') }; out.push(await settle([1])); delete Array.prototype.then
    const o = { a: 1, b: 2 }; o.then = f => f('worker own'); out.push(await settle(o)); let n = 0; out.push(attempt(() => { AI.return = function () { n++; return {} }; return 1 }), take([1, 2, 3]), n); parentPort.postMessage(out)
  },
}
const name = process.argv[2]
if (name === 'list') console.log(Object.keys(cases).join('\n')); else Promise.resolve((cases[name] ?? inside[name])())
