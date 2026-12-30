// A flowing stream that never had a 'data' listener keeps a chunk until its next
// flow, so a listener that comes in the same tick still gets it.
import { PassThrough, Readable, Transform } from 'node:stream';
const log = [];
const say = (...a) => log.push(a.join(' '));
const look = (r) => `${r.readableLength}/${r.readableFlowing}`;
const settle = () => new Promise((ok) => setImmediate(() => setImmediate(ok)));
const flush = async (title) => { await settle(); console.log(`# ${title}`); for (const line of log.splice(0)) console.log(line); };
const source = (options) => new Readable({ read() {}, ...options });
{
  const r = source();
  r.resume();
  await settle();
  r.push('a');
  say(look(r));
  r.on('data', (c) => say('data', c, look(r)));
  r.push('b');
  say(look(r));
  await flush('a listener in the same tick');
}
{
  const r = source();
  const listener = (c) => { say('data', c); r.off('data', listener); };
  r.on('data', listener);
  await settle();
  r.push('a');
  say(look(r));
  r.push('b');
  say(look(r));
  await settle();
  say(look(r));
  await flush('a listener that removes itself');
}
{
  const r = source();
  r.on('end', () => say('end', look(r)));
  r.on('resume', () => say('resume'));
  r.resume();
  await settle();
  r.push('a');
  r.push('b');
  r.push(null);
  say(look(r), r.readableEnded);
  process.nextTick(() => say('tick', look(r)));
  await flush('the end behind chunks');
}
{
  const r = source();
  r.resume();
  await settle();
  r.push('a');
  r.pause();
  await settle();
  say(look(r), r.read());
  await flush('paused in the same tick');
}
{
  const r = source();
  r.resume();
  await settle();
  r.push('a');
  const to = new PassThrough();
  to.on('data', (c) => say('piped', c));
  r.pipe(to);
  r.push('b');
  say(look(r));
  await flush('a pipe in the same tick');
  r.unpipe(to);
  r.resume();
  await settle();
  r.push('c');
  say(look(r));
  await settle();
  say(look(r));
  await flush('and without the pipe');
}
{
  const t = new Transform({ transform(c, e, cb) { say('transform', c); cb(null, c); } });
  t.on('finish', () => say('finish'));
  t.on('end', () => say('end'));
  t.resume();
  await settle();
  t.write('a');
  say(look(t));
  t.end('b');
  say(look(t));
  await flush('a transform');
}
