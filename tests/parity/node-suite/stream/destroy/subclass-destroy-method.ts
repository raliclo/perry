import { Readable, Writable, Duplex, Transform, PassThrough } from "node:stream";
// destroy() calls `this._destroy(err, cb)`: a subclass's method, which may
// hand over to `super._destroy`, or one assigned after construction.
const settle = () => new Promise((r) => setTimeout(r, 5));
const kinds: any = { Readable, Writable, Duplex, Transform, PassThrough };
const watch = (name: string, s: any): any => {
  for (const event of ["error", "finish", "close"]) s.on(event, (e: any) => console.log("  " + name, event, e?.message));
  return s;
};
const own = (Base: any): any =>
  class extends Base {
    _read() {}
    _write(_c: any, _e: any, cb: any) { cb(); }
    _destroy(err: any, cb: any) {
      console.log("  _destroy", err === null, err?.message, this.destroyed);
      cb(err);
    }
  };
const viaSuper = (Base: any): any =>
  class extends own(Base) {
    _destroy(err: any, cb: any) {
      console.log("  before super");
      super._destroy(err, (e: any) => { console.log("  after super"); cb(e); });
    }
  };
const replaced = (Base: any): any =>
  class extends own(Base) {
    _destroy(_err: any, cb: any) { setTimeout(() => cb(new Error("other")), 1); }
  };
const cleared = (Base: any): any =>
  class extends own(Base) {
    _destroy(_err: any, cb: any) { cb(); }
  };

async function main(): Promise<void> {
  for (const [name, Base] of Object.entries(kinds) as any) {
    for (const [how, make] of Object.entries({ own, viaSuper, replaced, cleared }) as any) {
      console.log(name, how);
      watch(name, new (make(Base))()).destroy(new Error("x"));
      await settle();
    }
    console.log(name, "no error");
    watch(name, new (own(Base))()).destroy();
    await settle();
    console.log(name, "assigned later");
    const late = watch(name, new Base({ read() {}, destroy(_e: any, cb: any) { console.log("  option"); cb(); } }));
    late._destroy = function (err: any, cb: any) { console.log("  late", this === late); cb(err); };
    late.destroy(new Error("x"));
    await settle();
  }

  // A throw is the outcome, unless the callback has run; only its first call
  // counts.
  const boom = (): never => { throw new Error("boom"); };
  const outcomes: Record<string, (err: any, cb: any) => void> = {
    throws: () => boom(),
    "calls back, then throws": (_err, cb) => { cb(new Error("first")); boom(); },
    "calls back twice": (_err, cb) => { cb(new Error("first")); cb(new Error("second")); },
    "calls back twice, no error first": (_err, cb) => { cb(); cb(new Error("second")); },
  };
  for (const [how, _destroy] of Object.entries(outcomes)) {
    for (const [name, Base] of Object.entries(kinds) as any) {
      console.log(name, how);
      const s = watch(name, new Base({ read() {}, write(_c: any, _e: any, cb: any) { cb(); } }));
      s._destroy = _destroy;
      try {
        console.log("  returned", s.destroy() === s);
      } catch (e: any) {
        console.log("  thrown to the caller", e.message);
      }
      await settle();
    }
    console.log("autoDestroy", how);
    watch("out", new Writable({ write(_c, _e, cb) { cb(); }, destroy: _destroy })).end("a");
    await settle();
  }
  for (const destroy of [undefined, (err: any, cb: any) => cb(err)]) {
    console.log("destroy(err) in a finish listener", !!destroy);
    const late = new Writable({ write(_c, _e, cb) { cb(); }, destroy });
    late.on("finish", () => late.destroy(new Error("late")));
    watch("out", late).end("a", () => console.log("  end callback"));
    await settle();
  }

  // autoDestroy, and a stream that destroys another one from its own hook, as
  // busboy does when a form ends inside a file.
  console.log("autoDestroy");
  watch("out", new (own(Writable))()).end("a");
  await settle();
  watch("option", new Writable({ write(_c, _e, cb) { cb(); }, destroy(err, cb) { console.log("  option", err); setTimeout(cb, 1); } })).end("a");
  await settle();
  const both = watch("duplex", new (own(Duplex))());
  both.resume().end("a");
  await settle();
  both.push(null);
  await settle();
  const Outer: any = class extends Writable {
    inner: any;
    constructor(inner: any) { super(); this.inner = inner; }
    _write(_c: any, _e: any, cb: any) { cb(); }
    _final(cb: any) { cb(new Error("form")); }
    _destroy(err: any, cb: any) { this.inner.destroy(new Error("file")); cb(err); }
  };
  console.log("nested");
  watch("outer", new Outer(watch("inner", new Readable({ read() {} })))).end("a");
  await settle();
}
main();
