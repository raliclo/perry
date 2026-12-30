// `removeListener` stops the hand-over of chunks, `removeAllListeners` does not:
// node goes on as if somebody listened, and what is pushed then is lost.
import { PassThrough, Readable } from 'node:stream';
const settle = () => new Promise((ok) => setImmediate(() => setImmediate(ok)));
const removals = {
  off: (r, f) => r.off('data', f),
  removeListener: (r, f) => r.removeListener('data', f),
  'one of two by off': (r, f) => { r.on('data', () => {}); r.off('data', f); },
  "removeAllListeners('data')": (r) => r.removeAllListeners('data'),
  'removeAllListeners()': (r) => r.removeAllListeners(),
  "removeAllListeners('end')": (r) => r.removeAllListeners('end'),
  "removeAllListeners('data'), then off": (r, f) => { r.removeAllListeners('data'); r.off('data', f); },
  'removeAllListeners() with a removeListener listener': (r) => { r.on('removeListener', () => {}); r.removeAllListeners(); },
};
for (const [name, remove] of Object.entries(removals)) {
  for (const inside of [false, true]) {
    const r = new Readable({ read() {} });
    const got = [];
    const listener = (c) => { got.push(`first ${c}`); if (inside) remove(r, listener); };
    r.on('data', listener);
    await settle();
    r.push('1');
    if (!inside) remove(r, listener);
    const more = r.push('2');
    const kept = r.readableLength;
    r.on('data', (c) => got.push(`late ${c}`));
    await settle();
    r.push('3');
    await settle();
    console.log(`${name}${inside ? ', in the listener' : ''}:`, more, kept, r.readableLength, r.readableFlowing, got.join(', '));
  }
}
{
  const r = new Readable({ read() {} });
  r.on('data', () => {});
  await settle();
  r.removeAllListeners();
  await settle();
  console.log('a tick later:', r.readableFlowing, r.push('1'), r.readableLength);
}
{
  const r = new Readable({ read() {} });
  r.removeAllListeners('data');
  r.resume();
  await settle();
  console.log('nobody ever listened:', r.push('1'), r.readableLength);
}
{
  const t = new PassThrough();
  t.on('data', () => {});
  await settle();
  t.removeAllListeners('data');
  t.write('1');
  console.log('a transform:', t.readableLength);
}
