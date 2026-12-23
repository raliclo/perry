// A class declared in a block, function or switch has the name of an imported
// node: class. Inside, the name is the program's class; outside, the import.
import { EventEmitter } from "node:events";
import * as events from "node:events";
import { Readable, Writable } from "node:stream";
import { URL, URLSearchParams as Params } from "node:url";

{ class EventEmitter { inner = true; } console.log("block", Object.keys(new EventEmitter()), new EventEmitter() instanceof EventEmitter, EventEmitter.name); }
{ const e: any = new EventEmitter(); console.log("after", typeof e.on, e.inner, e instanceof EventEmitter); }

function f() { class EventEmitter { fn = 1; } return Object.keys(new EventEmitter()); }
console.log("function", f(), typeof (new EventEmitter() as any).on);

// Declared before the first use of the import.
{ class Readable { read() { return "mine"; } } console.log("method", new Readable().read()); }
console.log("import after", typeof (new Readable({ read() {} }) as any).pipe);
switch (1) { case 1: class Writable { w = 1; } console.log("switch", Object.keys(new Writable())); }
console.log("import after switch", typeof (new Writable({ write() {} }) as any).end);

{ class URL { x: string; constructor(x: string) { this.x = x; } } console.log("arguments", new URL("a").x); }
console.log("import", new URL("http://a/b").pathname);
{ class Params { get() { return "mine"; } } console.log("alias", new Params().get()); }
console.log("import alias", new Params("a=1").get("a"));

{ class Sub extends EventEmitter {} console.log("extends import", typeof new Sub().on); }
{ class EventEmitter { p() { return "p"; } } class Sub extends EventEmitter {} console.log("extends block", new Sub().p(), typeof (new Sub() as any).on, new Sub() instanceof EventEmitter); }
console.log("not an instance", new EventEmitter() instanceof events.EventEmitter);

{ class EventEmitter { static tag = "t"; static make() { return new EventEmitter(); } z = 1; } console.log("static", EventEmitter.tag, Object.keys(EventEmitter.make())); }
const outer = () => typeof (new EventEmitter() as any).on;
{ class EventEmitter { k = 1; } const inner = () => Object.keys(new EventEmitter()); console.log("closures", outer(), inner()); }
{ class EventEmitter { a = 1; } { class EventEmitter { b = 1; } console.log("nested", Object.keys(new EventEmitter())); } console.log("nested after", Object.keys(new EventEmitter())); }
for (let i = 0; i < 2; i++) { class EventEmitter { n = i; } console.log("loop", new EventEmitter().n); }
console.log("last", typeof (new EventEmitter() as any).on, typeof new events.EventEmitter().on);
