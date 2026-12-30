// The order and the public numbers around a chunk that a flowing stream is given.
import { PassThrough, Readable, Transform, Writable } from 'node:stream';
const log = []; const say = (...a) => log.push(a.join(' '));
const look = (r) => `${r.readableLength}/${r._readableState.length}/${r._readableState.buffer.length}/${r.readableFlowing}`;
const settle = () => new Promise((ok) => setImmediate(() => setImmediate(ok)));
const flush = async (t) => { await settle(); console.log(`# ${t}`); for (const l of log.splice(0)) console.log(l); };

{ const r = new Readable({ read() { say('_read'); } });
  r.on('data', (c) => { say('data', c, look(r)); if (String(c) === 'b') { r.push('nested'); say('after nested', look(r)); } });
  await settle(); say('push', r.push('a'), look(r)); say('push', r.push('b'), look(r)); say('push', r.push('c'), look(r)); r.push(null);
  r.on('end', () => say('end')); await flush('asynchronous pushes'); }

{ const r = new Readable({ highWaterMark: 3, read() {} }); r.on('data', (c) => { say('data', c, look(r)); if (String(c) === '2') r.pause(); });
  await settle(); for (const x of ['1', '2', '3']) say('push', x, r.push(x), look(r));
  await flush('pause inside data'); r.resume(); await flush('resumed'); }

{ const r = new Readable({ read() {} }); r.on('data', (c) => say('data', c)); r.on('readable', () => { let c; while ((c = r.read()) !== null) say('read', c); });
  r.push('x'); r.push('y'); await flush('data and readable'); r.push('z'); await flush('one more'); r.push(null); r.on('end', () => say('end')); await flush('end'); }

{ const r = new Readable({ objectMode: true, highWaterMark: 2, read() {} }); r.on('data', (c) => say('data', JSON.stringify(c), look(r)));
  await settle(); for (const x of [0, '', false, { a: 1 }]) say('push', r.push(x), look(r)); await flush('object mode'); }

{ const r = new Readable({ encoding: 'utf8', read() {} }); r.on('data', (c) => say('data', typeof c, c, look(r))); await settle();
  const e = Buffer.from('é'); say(r.push(e.subarray(0, 1)), look(r)); say(r.push(e.subarray(1)), look(r)); say(r.push(''), look(r)); await flush('split character'); }

{ const r = new Readable({ read() {} }); r.on('data', (c) => { say('data', c); r.destroy(new Error('stop')); }); r.on('error', (e) => say('error', e.message)); r.on('close', () => say('close'));
  await settle(); say(r.push('a'), look(r)); say(r.push('b'), look(r)); await flush('destroy inside data'); }

{ const r = new Readable({ read() {} }); r.on('data', (c) => { say('data', c); if (String(c) === 'a') throw new Error('from the listener'); }); await settle();
  try { r.push('a'); } catch (e) { say('thrown', e.message, look(r)); } say(r.push('b'), look(r)); await flush('a listener throws'); }

{ // State data replaced, frozen or described by the program.
  const r = new Readable({ read() {} }); r.on('data', (c) => say('data', c)); await settle(); let sets = 0, n = 0;
  Object.defineProperty(r._readableState, 'length', { get() { return n; }, set(v) { sets++; n = v; }, configurable: true });
  r.pause(); r.push('ab'); r.push('c'); say('length', n, sets > 0); await flush('a length accessor');
  const w = new Writable({ write(c, e, cb) { cb(); } }); w._writableState.extra = 1; delete w._writableState.extra; w.write('a'); say(w.writableLength, w._writableState.length); await flush('a state of another shape'); }

{ const a = new PassThrough({ highWaterMark: 2 }), slow = new Writable({ highWaterMark: 1, write(c, e, cb) { say('slow', c); setImmediate(cb); } });
  a.on('pause', () => say('pause')); slow.on('drain', () => say('drain')); slow.on('finish', () => say('finish'));
  a.pipe(slow); for (const x of ['a', 'bb', 'c']) say('write', a.write(x), look(a), a.writableLength); a.end(); await flush('backpressure 1'); for (let i = 0; i < 6; i++) await settle(); await flush('backpressure 2'); }

{ const a = new PassThrough(), b = new PassThrough(), c = new PassThrough(); const write = b.write; b.write = function (x) { say('own write', x); if (String(x) === '2') a.unpipe(c); return write.call(this, x); };
  c.on('data', (x) => say('c', x)); b.on('data', (x) => say('b', x)); a.pipe(b); a.write('1'); await settle(); a.pipe(c); a.write('2'); a.write('3'); await flush('two destinations');
  a.unpipe(); a.write('4'); say(look(a), a.listenerCount('data'), b.listenerCount('unpipe')); await flush('none'); }

{ class Up extends Transform { _transform(c, e, cb) { say('t', c); this.push(String(c).toUpperCase()); cb(null, '!'); } _flush(cb) { say('flush'); cb(null, 'last'); } }
  const u = new Up(); const out = u.pipe(new PassThrough()); out.on('data', (c) => say('out', c, look(out))); out.on('end', () => say('end')); u.write('a'); u.write('b'); u.end('c'); await flush('transform'); }

{ const src = new Readable({ objectMode: true, read() {} }), dst = new Writable({ write(c, e, cb) { cb(); } }); dst.on('error', (e) => say('error', e.code)); src.pipe(dst); await settle(); src.push({}); src.push('after'); await flush('a chunk the destination refuses'); }
