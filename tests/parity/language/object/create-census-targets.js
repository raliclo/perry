"use strict";
// Which freezes, definitions and relinks an add to a new object can meet:
// adds that a prototype intercepts must still throw or run the setter.
const log = [];
const attempt = (name, f) => {
  try {
    log.push(name + " " + JSON.stringify(f()));
  } catch (e) {
    log.push(name + " " + e.constructor.name);
  }
};
const build = () => {
  const o = {};
  o.red = 1;
  o.hook = 2;
  return o;
};

const COLORS = Object.freeze({ red: 1, green: 2 });
const hooked = { seen: [] };
Object.defineProperty(hooked, "hook", { set(v) { this.seen.push(v); }, get() { return "hook"; } });
class Frozen {
  constructor() {
    this.red = 3;
    Object.freeze(this);
  }
}
class Late extends Frozen {
  constructor() {
    super();
    this.hook = 4;
  }
}
Object.defineProperty(Frozen.prototype, Symbol.toStringTag, { value: "Frozen" });

attempt("build", build);
attempt("frozen literal", () => { COLORS.blue = 3; });
attempt("child of a frozen literal", () => {
  const o = Object.create(COLORS);
  o.blue = 1;
  o.red = 2;
  return o;
});
attempt("assign on a child of a frozen literal", () => Object.assign(Object.create(COLORS), { green: 5 }));
attempt("child of a hooked object", () => {
  const o = Object.create(hooked);
  o.red = 1;
  o.hook = 2;
  return [Object.keys(o), hooked.seen, o.hook];
});
attempt("child of a frozen instance", () => {
  const p = new Frozen();
  const o = Object.create(p);
  o.hook = 1;
  o.red = 2;
  return o;
});
attempt("add after a freezing super", () => new Late());
attempt("tag", () => String(new Frozen()));

const late = { a: 1 };
const child = () => {
  const o = Object.create(late);
  o.b = 1;
  o.a = 2;
  return o;
};
attempt("before the freeze", child);
Object.freeze(late);
attempt("after the freeze", child);

console.log(log.join("\n"));
