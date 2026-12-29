// What a new emitter or stream looks up while it is born.
import { EventEmitter } from 'node:events';
import { PassThrough, Readable, Writable, Transform, Duplex } from 'node:stream';
const names = (o) => o.listeners('x').length + ' ' + Reflect.ownKeys(o).map(String).join() + ' ' + Object.keys(o._events).join();
for (const C of [EventEmitter, PassThrough, Readable, Writable, Transform, Duplex]) {
  console.log(C.name, names(new C()));
}
// A prototype that is itself an emitter owns an _events the new object must not share.
function Old() {}
Old.prototype = new EventEmitter();
Old.prototype.on('x', () => console.log('on the prototype'));
const o = new Old();
EventEmitter.call(o);
o.on('x', () => console.log('own'));
o.emit('x'); Old.prototype.emit('x');
console.log(Object.hasOwn(o, '_events'), Old.prototype.listenerCount('x'), o.listenerCount('x'));
class OnProto extends PassThrough {}
OnProto.prototype._events = { x: () => console.log('shared') };
const s = new OnProto(); s.on('x', () => console.log('mine')); s.emit('x');
console.log(s._events === OnProto.prototype._events, s.listenerCount('x'));
delete OnProto.prototype._events;
// Calling the constructor again keeps the listeners.
const twice = new EventEmitter(); twice.on('x', () => console.log('kept')); EventEmitter.call(twice); twice.emit('x');
const st = new PassThrough(); st.on('x', () => console.log('stream kept')); EventEmitter.call(st); st.emit('x');
// A replaced _events before the second call.
const swapped = new PassThrough(); swapped._events = { x: () => console.log('swapped') }; EventEmitter.init.call(swapped); swapped.emit('x');
const gone = new PassThrough(); gone.on('x', () => console.log('no')); gone._events = undefined; EventEmitter.init.call(gone); console.log(gone.emit('x'), gone._eventsCount);
// Options.
console.log(new EventEmitter({ captureRejections: true })[Symbol.for('nodejs.rejection')] === undefined, (() => { try { new EventEmitter({ captureRejections: 1 }); } catch (e) { return e.code; } })());
// A replaced init is called, by its own call too.
const init = EventEmitter.init;
EventEmitter.init = function (opts) { console.log('init', opts, this instanceof EventEmitter); return init.call(this, opts); };
new EventEmitter({ captureRejections: false }).on('x', () => {}).emit('x');
new (class extends EventEmitter {})();
EventEmitter.init = init;
init.call = function (self, opts) { console.log('own call', opts); return Function.prototype.call.call(init, self, opts); };
console.log(new EventEmitter().listenerCount('x'));
delete init.call;
// The chain written after streams were born from it.
EventEmitter.prototype._events = { x: () => console.log('from the base') };
const late = new PassThrough(); late.emit('x'); late.on('x', () => console.log('late own')); late.emit('x');
const lateE = new EventEmitter(); console.log(lateE._events === EventEmitter.prototype._events, lateE.listenerCount('x'));
EventEmitter.prototype._events = undefined;
