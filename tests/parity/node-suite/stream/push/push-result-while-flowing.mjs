// What `push()` answers and what stays buffered, for a chunk that a flowing
// stream hands to its listener at once and for one that nobody listens for.
import { Readable, Writable } from 'node:stream';
const log = [];
const say = (...a) => log.push(a.join(' '));
const look = (r) => `${r.readableLength}/${r.readableFlowing}`;
const settle = () => new Promise((ok) => setImmediate(() => setImmediate(ok)));
const flush = async (title) => { await settle(); console.log(`# ${title}`); for (const line of log.splice(0)) console.log(line); };
const source = (options) => new Readable({ read() {}, ...options });
for (const [title, options, chunks] of [
  ['bytes', { highWaterMark: 4 }, ['abc', 'abcd', 'abcdefgh', '']],
  ['mark 0', { highWaterMark: 0 }, ['a', '']],
  ['objects', { objectMode: true, highWaterMark: 1 }, [1, 'two', {}]],
  ['text', { encoding: 'utf8', highWaterMark: 2 }, ['é', 'abc']],
]) {
  const heard = source(options);
  heard.on('data', (c) => say('data', c, look(heard)));
  await settle();
  for (const c of chunks) say('push', heard.push(c), look(heard));
  await flush(`${title}, a listener`);

  const unheard = source(options);
  unheard.resume();
  await settle();
  for (const c of chunks) say('push', unheard.push(c), look(unheard));
  await settle();
  say('later', look(unheard));
  await flush(`${title}, no listener`);

  const paused = source(options);
  paused.on('data', (c) => say('data', c));
  paused.pause();
  await settle();
  for (const c of chunks) say('push', paused.push(c), look(paused));
  await flush(`${title}, paused`);
}
{
  const r = source({ highWaterMark: 2 });
  r.on('data', (c) => {
    say('data', c);
    if (String(c) === 'first') { say('inner', r.push('second'), look(r)); r.pause(); say('inner', r.push('third'), look(r)); }
    if (String(c) === 'last') say('inner', r.push(null), look(r));
  });
  r.on('end', () => say('end'));
  await settle();
  say('push', r.push('first'), look(r));
  await flush('the listener pauses and pushes');
  r.resume();
  await flush('resumed');
  say('push', r.push('last'), look(r));
  await flush('the listener ends the stream');
}
{
  const r = source({ encoding: 'utf8', highWaterMark: 1 });
  const bytes = Buffer.from('é');
  r.on('data', (c) => say('data', c));
  await settle();
  say(r.push(bytes.subarray(0, 1)), look(r));
  say(r.push(bytes.subarray(1)), look(r));
  await flush('a character in two parts');
}
{
  const r = source({ highWaterMark: 1 });
  const slow = new Writable({ highWaterMark: 1, write(c, e, cb) { say('write', c); setImmediate(cb); } });
  r.pipe(slow);
  await settle();
  say(r.push('aa'), look(r));
  say(r.push('bb'), look(r));
  await flush('a destination that is full');
  await settle();
  await flush('and later');
}
