// Removing listeners: the keys that stay, their order, shape mode and the callbacks a transform holds.
import { EventEmitter } from 'node:events';
import { PassThrough, Transform, Readable } from 'node:stream';
const keys = (o) => Reflect.ownKeys(o._events).map((k) => `${String(k)}:${Array.isArray(o._events[k]) ? o._events[k].length : typeof o._events[k]}`).join(' ') + ` | ${o._eventsCount}`;
const f = () => {}, g = () => {};
for (const make of [() => new EventEmitter(), () => new PassThrough(), () => new (class extends Transform {})(), () => new (class extends Readable {})()]) {
  const e = make(); console.log(keys(e));
  e.on('a', f); e.on('b', f); e.on('b', g); e.on('c', f); console.log(keys(e));
  e.off('a', f); console.log(keys(e)); e.off('b', f); console.log(keys(e)); e.on('a', g); console.log(keys(e)); e.removeAllListeners('b'); console.log(keys(e));
  e.on('removeListener', (n, h) => console.log('removed', n, h === g, e.listenerCount(n))); e.off('a', g); e.off('nope', f); console.log(keys(e), e.eventNames().map(String).join());
  const mode = Object.getOwnPropertySymbols(e).find((s) => String(s) === 'Symbol(shapeMode)'); console.log(e[mode]);
  for (const v of [true, false, 1, undefined]) { const m = make(); m[mode] = v; m.on('q', f); m.on('r', f); m.off('q', f); console.log(v, keys(m), 'q' in m._events); }
  const none = make(); delete none[mode]; none.on('q', f); none.on('r', f); none.off('q', f); console.log('deleted', keys(none), 'q' in none._events);
}
const src = new PassThrough(), dst = new PassThrough(); const before = keys(src) + ' / ' + keys(dst);
src.pipe(dst); console.log(keys(dst)); src.unpipe(dst); console.log(keys(src), '/', keys(dst)); console.log(before);
// A held transform callback: pushed past the mark, the next read lets it go on.
const t = new Transform({ readableHighWaterMark: 1, writableHighWaterMark: 1, transform(c, e, cb) { console.log('t', String(c)); cb(null, c); } });
t.write('aa'); t.write('bb'); t.write('cc'); t.end();
for (let i = 0; i < 5; i++) { await new Promise((ok) => setImmediate(ok)); const c = t.read(); if (i > 3) console.log('last read', c, t.writableLength); }
const held = Object.getOwnPropertySymbols(t).find((s) => String(s) === 'Symbol(kCallback)'); console.log(t[held]);
const calls = []; const own = new PassThrough(); own[held] = () => calls.push('mine'); own._read(); console.log(calls.join(), own[held]);
