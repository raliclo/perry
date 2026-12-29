// edge.cjs CASE: what the switched paths must not change; stdout must equal Node's.
// Each case is its own process, since some of them change the realm for good. / 每個案例獨立行程，因為部分案例會永久改變環境
const { A, B, C, D, G } = require('./lib.cjs')
const H = Symbol.hasInstance
const say = (...x) => console.log(...x.map(v => typeof v === 'string' ? v : JSON.stringify(v)))
const attempt = f => { try { return f() } catch (e) { return `${e.constructor.name}` } }
const is = (v, K) => attempt(() => v instanceof K)
const o = { a: 1 }, a = [1, 2], none = Object.create(null)
const all = { Object, Array, Map, Set, WeakMap, WeakSet, WeakRef, Date, RegExp, Error, TypeError, SyntaxError, AggregateError, Promise, Function, String, Number, Boolean, Symbol, BigInt,
  Uint8Array, Int8Array, Float64Array, BigInt64Array, ArrayBuffer, SharedArrayBuffer, DataView, URL, URLSearchParams, Headers, Request, Response, Blob, FormData, AbortController, EventTarget, Event,
  ReadableStream, WritableStream, TransformStream, TextEncoder, FinalizationRegistry, Proxy, Buffer }
const row = v => Object.keys(all).map(k => { const r = is(v, all[k]); return r === true ? k : r === false ? '' : `${k}!${r}` }).filter(Boolean).join(' ')
const cases = {
  table() {
    const left = { o, a, none, map: new Map(), err: new TypeError('x'), date: new Date(0), typed: new Uint8Array(2), buf: Buffer.from('a'), url: new URL('http://a/'), headers: new Headers(), blob: new Blob([]),
      fn: () => 1, cls: A, inst: new A(1), promise: Promise.resolve(), args: (function () { return arguments })(1), re: /x/, match: 'ab'.match(/a/), nul: null, undef: undefined, num: 1, str: 's', sym: Symbol(), big: 1n,
      strobj: Object('s'), json: JSON.parse('{"a":[1]}'), jsonArray: JSON.parse('[1,[2]]'), frozen: Object.freeze({ x: 1 }), frozenArray: Object.freeze([1]), sparse: Object.assign([], { 9: 1 }), dict: Object.fromEntries([['k', 1]]), split: 'a,b'.split(',') }
    for (const k in left) say(k, row(left[k]))
  },
  chains() {
    for (const [n, K] of Object.entries({ Map, Error, Uint8Array, Set, Promise, URL, Blob })) {
      const c = Object.create(K.prototype), s = { a: 1 }, t = [1]; Object.setPrototypeOf(s, K.prototype)
      say(n, is(c, K), is(s, K), is(t, K), is({ __proto__: K.prototype }, K), is(Object.create(c), K), is({ __proto__: null }, K))
      Object.setPrototypeOf(s, Object.prototype); say(is(s, K), is(s, Object))
      Object.setPrototypeOf(t, K.prototype); say(is(t, K), is(t, Array), is([1], K), is([1], Array))
    }
  },
  subclass() {
    class M extends Map { } class E extends Error { } class R extends Array { } class U extends Uint8Array { } class P extends Promise { }
    for (const [v, K, Q] of [[new M(), M, Map], [new E('x'), E, Error], [new R(), R, Array], [new U(1), U, Uint8Array], [P.resolve(1), P, Promise]]) say(is(v, K), is(v, Q), is(o, K), is(a, K), is(o, Q), is(a, Q), is(v, Object))
    M.prototype.__proto__ = Object.prototype; say(is(new M(), Map), is(new M(), M))
  },
  arrayPrototype() { say(is([1], Map)); Object.setPrototypeOf(Array.prototype, Map.prototype); say(is([1], Map), is([1], Set), is([1], Array), is(o, Map)) },
  arrayOther() { const t = [1]; Object.setPrototypeOf(t, Set.prototype); say(is([1], Set), is(t, Set), is([], Array)) },
  hookOwn() { say(is(o, Map), is(a, Map)); Object.defineProperty(Map, H, { value: v => v === o }); say(is(o, Map), is(a, Map), is({}, Map), is(o, Set)) },
  hookGetter() { let n = 0; say(is(o, Set)); Object.defineProperty(Set, H, { get() { n++; return () => 1 }, configurable: true }); say(is(o, Set), is(a, Set), n); delete Set[H]; say(is(o, Set), is(a, Set), n) },
  hookUndefined() { Object.defineProperty(Set, H, { value: undefined }); say(is(o, Set), is(new Set(), Set)); Object.defineProperty(Map, H, { value: 5 }); say(is(o, Map)) },
  hookDefineProperties() { Object.defineProperties(Error, { [H]: { value: () => true } }); say(is(o, Error), is(a, Error), is(o, TypeError), is(a, RangeError)) },
  hookReflect() { say(Reflect.defineProperty(Date, H, { value: () => true })); say(is(o, Date), is(a, Date)) },
  hookTypedArray() { say(is(o, Uint8Array), is(a, Uint8Array)); Object.defineProperty(Object.getPrototypeOf(Uint8Array), H, { value: () => true }); say(is(o, Uint8Array), is(a, Int8Array), is(o, Map)) },
  hookTypedArrayFirst() { Object.defineProperty(Object.getPrototypeOf(Int8Array), H, { value: () => true }); say(is(o, Float32Array), is(a, Float64Array)) },
  hookAssign() { 'use strict'; say(attempt(() => { Map[H] = () => true }), is(o, Map)); (0, eval)('0'); say(attempt(() => Object.defineProperty(Function.prototype, H, { value: () => true })), is(o, Map)); say(attempt(() => { Object.assign(Map, { [H]: () => true }); return 1 }), is(o, Map)) },
  relink() { say(is(o, Map)); Object.setPrototypeOf(Map, { [H]: () => true }); say(is(o, Map), is(a, Map), is(o, Set)); Object.setPrototypeOf(Map, Function.prototype); say(is(o, Map)) },
  relinkReflect() { say(Reflect.setPrototypeOf(Set, { __proto__: Function.prototype, [H]: v => v === a })); say(is(o, Set), is(a, Set)) },
  relinkProto() { Blob.__proto__ = { __proto__: Function.prototype, [H]: () => true }; say(is(o, Blob), is(a, Blob)) },
  relinkClass() { class K { static [H](v) { return true } } Object.setPrototypeOf(Uint8Array, K); say(is(o, Uint8Array), is(a, Uint8Array), is(o, Int8Array)) },
  relinkNull() { Object.setPrototypeOf(Map, null); say(is(o, Map), is(new Set(), Map)) },
  relinkProxy() { let n = 0; Object.setPrototypeOf(Set, new Proxy(Function.prototype, { get(t, k, r) { if (k === H) n++; return Reflect.get(t, k, r) } })); say(is(o, Set), is(a, Set), n) },
  relinkBuiltin() { Object.setPrototypeOf(Map, Set); say(is(o, Map)); Object.defineProperty(Set, H, { value: () => true }); say(is(o, Map), is(a, Map)) },
  prototype() { say(attempt(() => { 'use strict'; Map.prototype = Object.prototype }), is(o, Map)); say(attempt(() => { Object.defineProperty(Map, 'prototype', { value: Object.prototype }); return 1 }), is(o, Map)); SyntaxError.prototype = Object.prototype; say(is(new SyntaxError(''), SyntaxError)) },
  proxies() {
    const log = [], p = new Proxy({}, { getPrototypeOf() { log.push('gpo'); return Map.prototype } }), q = new Proxy(Map, { get(t, k) { log.push(String(k)); return Reflect.get(t, k) } })
    say(is(p, Map), is(p, Set), is(o, q), is(a, q), is(new Map(), q), log.join()); say(is(o, new Proxy({}, {})), is(o, {}), is(o, null), is(a, 1), is(o, () => 1))
  },
  bound() { const m = Map.bind(null), c = A.bind(null, 5); say(is(o, m), is(a, m), is(new Map(), m), is(new A(1), c), new c(), new (c.bind(null, 6))()) },
  names() { const K = globalThis.Map; globalThis.Map = class Map { static [H]() { return true } }; say(is(o, globalThis.Map), is(o, K), is(new K(), K)) },
  modules() {
    const dc = require('diagnostics_channel'), c = require('crypto'), { Readable } = require('stream'), E = require('events')
    say(is(dc.channel('x'), dc.Channel), is(o, dc.Channel), is(o, c.KeyObject), is(c.createSecretKey(Buffer.from('k')), c.KeyObject), is(o, Readable), is(new Readable(), Readable), is(o, E), is(new E(), E), is(a, E))
  },
  classes() {
    const make = (K, ...x) => new K(...x), one = (K, x) => new K(x), zero = K => new K(), three = (K, x, y, z) => new K(x, y, z)
    for (const K of [A, B, C, D, G]) for (let i = 0; i < 3; i++) say(one(K, i), zero(K), three(K, 1, 2, 3), make(K, 1, 2, 3, 4), is(one(K, i), K), Object.getPrototypeOf(one(K, i)) === K.prototype)
  },
  mixed() { const one = (K, x) => new K(x); const ks = [A, B, C, D, G, Array, function Q(x) { this.q = x }, class extends A { }, class extends C { }]; for (let r = 0; r < 3; r++) for (const K of ks) say(K.name, one(K, 3)) },
  returns() {
    const one = (K, x) => new K(x), box = { b: 1 }, cap = [7]
    class R { constructor(x) { this.x = x; if (x === 1) return box; if (x === 2) return cap } }
    class S extends R { constructor(x) { super(x); this.s = cap } }
    class T { constructor(x) { this.x = x; if (x === 1) return 5; if (x === 2) return undefined } }
    class V extends A { constructor(x) { if (x === 1) return box; if (x !== 2) super(x) } }
    class W extends A { constructor(x) { super(x); if (x === 1) return 5 } }
    for (const K of [R, S, T, V, W]) for (let i = 0; i < 4; i++) say(K.name, attempt(() => one(K, i)))
  },
  newTarget() {
    const cap = { c: 1 }, one = (K, x) => new K(x)
    class N { constructor(x) { this.t = new.target.name; this.c = cap; this.i = x > 0 ? one(N, x - 1).t : 'end' } }
    class O extends N { constructor(x) { super(x); this.o = new.target === O } }
    for (let i = 0; i < 3; i++) say(one(N, i), one(O, i), Reflect.construct(N, [i], O), Reflect.construct(N, [i], function Z() { }).t)
    function outer() { const v = one(N, 0); return [v.t, new.target === undefined] } say(outer()); function ctor() { one(N, 1); this.same = new.target === ctor } say(new ctor())
  },
  throws() {
    const one = (K, x) => new K(x)
    class X { #p = 3; constructor(x) { if (x === 1) throw new RangeError('no'); this.v = this.#p + x } }
    for (let i = 0; i < 4; i++) say(attempt(() => one(X, i)))
    function t() { try { one(X, 1) } catch { } return new.target === undefined } say(t()); say(attempt(() => A(1)))
    let d = 0; class Deep { constructor() { d++; one(Deep, 0) } } say(attempt(() => one(Deep, 0)), d > 100, one(X, 5))
  },
  privates() {
    const one = (K, x) => new K(x), mk = t => class Pr { #a; static has(v) { return #a in v } constructor(x) { this.#a = x + t } get a() { return this.#a } }
    const P1 = mk(1), P2 = mk(2); for (let i = 0; i < 3; i++) { const p = one(P1, i), q = one(P2, i); say(p.a, q.a, P1.has(p), P1.has(q), P2.has(q), is(p, P1), is(p, P2)) }
  },
  captures() {
    const one = (K, x) => new K(x), mk = v => { let n = v; class K { constructor(x) { this.n = n++; this.v = v; this.x = x } } return K }
    const K1 = mk(10), K2 = mk(20); for (let i = 0; i < 3; i++) say(one(K1, i), one(K2, i)); say(is(one(K1, 0), K1), is(one(K1, 0), K2))
    const wide = (() => { const c = Array.from({ length: 30 }, (_, i) => i), [a, b, d, e, f, g, h, j, k, l, m, n, p, q, r, s, t, u, v, w, x, y, z, a1, b1] = c; return class W { constructor(o) { this.s = [o, a, b, d, e, f, g, h, j, k, l, m, n, p, q, r, s, t, u, v, w, x, y, z, a1, b1] } } })()
    for (let i = 0; i < 3; i++) say(one(wide, i))
  },
  collector() {
    const one = (K, x) => new K(x), keep = []; let live = 0
    class Q { constructor(x) { const j = []; for (let i = 0; i < 40; i++) j.push({ i, s: `s${i}` }); this.x = x; this.j = j; this.c = keep } }
    for (let i = 0; i < 20000; i++) { const q = one(Q, { i }); if (q.x.i !== i || q.j[39].s !== 's39' || q.c !== keep) throw new Error(`lost at ${i}`); if (i % 500 === 0) keep.push(q); live += is(q, Q) + is(q, Map) }
    say(keep.length, live, keep.every((q, i) => q.x.i === i * 500 && q.j.length === 40))
  },
  dynamicSuper() { let base = A; const one = (K, x) => new K(x); class Y extends A { constructor(x) { super(x); this.y = 1 } } say(one(Y, 1)); Object.setPrototypeOf(Y, class { constructor(x) { this.z = x } }); say(one(Y, 2), one(Y, 3)); Y.prototype = null; say(is(one(Y, 1), Y), is(one(Y, 1), Object)) },
  worker() {
    const { Worker, isMainThread } = require('worker_threads'); say(is(o, Map), is(a, Uint8Array))
    const w = new Worker(__filename, { argv: ['inworker'] }); w.on('message', m => say(m)); w.on('exit', () => say('after', is(o, Map), is(a, Uint8Array), is(o, Set)))
  },
  inworker() {
    const { parentPort } = require('worker_threads'), one = (K, x) => new K(x), r = [is(o, Map), is(a, Uint8Array), one(C, 1), one(C, 2)]
    Object.defineProperty(Map, H, { value: () => true }); parentPort.postMessage([...r, is(o, Map), is(a, Map), is(o, Set)])
  },
}
const name = process.argv[2]
if (name === 'list') console.log(Object.keys(cases).filter(k => k !== 'inworker').join('\n')); else cases[name]()
