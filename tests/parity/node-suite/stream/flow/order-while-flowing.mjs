// The order of events around chunks that a flowing stream hands on at once.
import { Readable, Writable } from 'node:stream';
const log = [];
const say = (...a) => log.push(a.join(' '));
const look = (r) => `${r.readableLength}/${r.readableFlowing}`;
const settle = () => new Promise((ok) => setImmediate(() => setImmediate(ok)));
const flush = async (title) => { await settle(); console.log(`# ${title}`); for (const line of log.splice(0)) console.log(line); };
const source = (options) => new Readable({ read() {}, ...options });
{
  const r = source();
  for (const event of ['readable', 'end', 'close', 'pause']) r.on(event, () => say(event, look(r)));
  r.on('data', (c) => { say('data', c); if (String(c) === 'b') { r.pause(); r.resume(); } });
  await settle();
  for (const c of ['a', 'b', 'c']) { r.push(c); process.nextTick(() => say('tick', c)); Promise.resolve().then(() => say('job', c)); }
  await flush('with a readable listener');
  r.removeAllListeners('readable');
  await settle();
  r.push('d');
  r.push(null);
  await flush('without it');
}
{
  const r = source();
  for (const event of ['end', 'close']) r.on(event, () => say(event, look(r)));
  r.on('data', (c) => say('data', c, look(r)));
  await settle();
  for (const c of ['a', 'b', 'c']) { r.push(c); say('pushed', c, look(r)); process.nextTick(() => say('tick', c)); }
  await flush('ticks behind the chunks');
  r.push(null);
  await flush('the end');
}
{
  const r = source();
  r.on('data', (c) => say('one', c));
  r.on('data', (c) => { say('two', c); if (String(c) === 'a') { r.setEncoding('hex'); r.push('b'); } });
  r.on('data', (c) => say('three', c));
  await settle();
  r.push('a');
  say(look(r));
  await flush('setEncoding and push in a listener');
}
{
  const r = source();
  r.on('data', (c) => { say('data', c); throw new Error(`from ${c}`); });
  await settle();
  for (const c of ['a', 'b']) { try { say(r.push(c)); } catch (error) { say(error.message, look(r)); } }
  r.removeAllListeners('data');
  r.on('data', (c) => say('calm', c));
  r.push('c');
  await flush('a listener that throws');
}
{
  const r = source();
  r.on('data', (c) => say('data', c));
  const loop = (async () => { for await (const c of r) say('loop', c); say('over'); })();
  await settle();
  r.push('a');
  r.push('b');
  await settle();
  r.push(null);
  await loop;
  await flush('a loop and a listener');
}
{
  const r = source();
  const full = new Writable({ highWaterMark: 1, write(c, e, cb) { say('full', c); setImmediate(cb); } });
  const open = new Writable({ write(c, e, cb) { say('open', c); if (String(c) === 'b') r.unpipe(open); cb(); } });
  r.on('data', (c) => say('data', c));
  r.pipe(full);
  r.pipe(open);
  await settle();
  for (const c of ['a', 'b', 'c']) { r.push(c); say(look(r)); }
  for (let i = 0; i < 5; i++) await settle();
  r.push(null);
  await flush('two destinations');
}
{
  class Own extends Readable {
    _read() {}
    read(n) { const c = super.read(n); if (c !== null) say('read', c); return c; }
    push(c, e) { say('push', c); return super.push(c === null ? c : `<${c}>`, e); }
  }
  const r = new Own();
  r.on('data', (c) => say('data', c));
  await settle();
  r.push('a');
  say(look(r));
  r.push(null);
  await flush('own read and push');
}
{
  const r = source();
  r.on('data', (c) => say('data', c));
  await settle();
  r.unshift('front');
  say(look(r));
  r.push('back');
  await flush('unshift');
}
