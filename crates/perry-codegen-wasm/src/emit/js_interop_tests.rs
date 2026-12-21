//! A program on the web target using a plain JS library the page loaded.

use super::{run_web_source_with_dom, STUB_DOM};

/// A library in the shape of GSAP: it keeps the options object, calls the closures in
/// it later with its own `this` and arguments, uses their return values, and compares a
/// stored callback by identity.
const TWEEN_LIB: &str = r#"
globalThis.tweens = [];
globalThis.lib = {
  to(target, vars) {
    const tween = {name: "tween", target, vars, seen: vars.onUpdate};
    tweens.push(tween);
    return tween;
  },
  run() {
    for (const t of tweens) {
      const r = t.vars.onUpdate.call(t, 1, 2);
      console.log("host got " + r + " same=" + (t.vars.onUpdate === t.seen));
      t.vars.steps[0](3);
      t.vars.nested.deep.onDone.apply({name: "scope"}, ["a", "b"]);
      t.vars.x = 100;
    }
  },
  keep(o) { this.kept = o; return o; },
};
"#;

// A closure held in an object or array literal passed to a library function is
// callable by the library, with its `this`, arguments and return value, and keeps one
// identity. The program still sees its own object and closures.
#[test]
fn closures_nested_in_objects_are_callable_by_the_host() {
    assert_eq!(
        run_web_source_with_dom(
            r#"
const lib: any = (globalThis as any).lib;
const onUpdate = function (this: any, a: number, b: number) { console.log("update " + this.name + " " + a + " " + b); return a + b; };
const vars: any = {
  x: 0,
  onUpdate,
  steps: [(n: number) => console.log("step " + n)],
  nested: {deep: {onDone(this: any, p: string, q: string) { console.log("done " + this.name + " " + p + q); }}},
};
const tween = lib.to({}, vars);
console.log(tween.vars === vars, vars.onUpdate === onUpdate, typeof vars.onUpdate);
const plain = {n: 1};
console.log(lib.keep(plain) === plain, lib.kept === plain);
lib.run();
console.log("x " + vars.x);
"#,
            &format!("{STUB_DOM}{TWEEN_LIB}"),
            "",
        ),
        "true true function\ntrue true\nupdate tween 1 2\nhost got 3 same=true\nstep 3\ndone scope ab\nx 100"
    );
}

// The language's own functions see the program's closures, not host functions.
#[test]
fn intrinsics_keep_closures_in_objects() {
    assert_eq!(
        run_web_source_with_dom(
            r#"
const f = () => 1;
const copy: any = Object.assign({}, {f});
const m = new Map<string, any>();
m.set("k", {f});
console.log(copy.f === f, m.get("k").f === f, JSON.stringify({f, n: 1}));
"#,
            STUB_DOM,
            "",
        ),
        "true true {\"n\":1}"
    );
}

/// A host event target that, like the DOM's, takes only a real `Event`.
const EVENT_TARGET: &str = r#"
globalThis.target = {
  listeners: [],
  addEventListener(type, fn) { this.listeners.push(fn); },
  dispatchEvent(ev) {
    if (!(ev instanceof Event)) throw new TypeError("parameter 1 is not of type 'Event'");
    for (const fn of this.listeners) fn(ev);
    return true;
  },
};
"#;

// `new Event(...)` and the other built-in constructors the program does not define
// construct the host's own object, which the host's APIs accept.
#[test]
fn bare_builtin_constructors_construct_host_objects() {
    assert_eq!(
        run_web_source_with_dom(
            r#"
const target: any = (globalThis as any).target;
target.addEventListener("ping", (e: any) => console.log("got " + e.type + " " + (e.detail ?? "-")));
console.log(target.dispatchEvent(new Event("ping")));
target.dispatchEvent(new CustomEvent("ping", {detail: 5}));
const et = new EventTarget();
et.addEventListener("x", () => console.log("own target"));
et.dispatchEvent(new Event("x"));
const err = new DOMException("stop", "AbortError");
console.log(err.name, err.message, err instanceof DOMException);
"#,
            &format!("{STUB_DOM}{EVENT_TARGET}"),
            "",
        ),
        "got ping -\ntrue\ngot ping 5\nown target\nAbortError stop true"
    );
}

// A class the module imports is that class, not the host global of the same name.
#[test]
fn imported_classes_are_not_host_globals() {
    assert_eq!(
        run_web_source_with_dom(
            r#"
import { StringDecoder } from "node:string_decoder";
const d: any = new StringDecoder("utf8");
const wm = new WeakMap<object, number>();
wm.set(d, 1);
console.log(typeof d, wm.get(d));
"#,
            STUB_DOM,
            "",
        ),
        "object 1"
    );
}

/// A library object that calls a hook the program stores on it, as three.js calls
/// `object.onBeforeRender`.
const HOOK_LIB: &str = r#"
class Obj3D { constructor() { this.name = "mesh"; } onBeforeRender() {} }
globalThis.makeMesh = () => new Obj3D();
globalThis.render = (o) => { const r = o.onBeforeRender(1, 2); console.log("render got " + r); };
"#;

// A closure stored on a host object is callable by the host, and reads back as the
// closure itself.
#[test]
fn closures_stored_on_host_objects_are_callable_by_the_host() {
    assert_eq!(
        run_web_source_with_dom(
            r#"
const makeMesh: any = (globalThis as any).makeMesh;
const render: any = (globalThis as any).render;
const mesh = makeMesh();
const hook = function (this: any, a: number, b: number) { console.log("hook " + this.name + " " + a + " " + b); return "ok"; };
mesh.onBeforeRender = hook;
render(mesh);
console.log(mesh.onBeforeRender === hook, typeof mesh.onBeforeRender);
"#,
            &format!("{STUB_DOM}{HOOK_LIB}"),
            "",
        ),
        "hook mesh 1 2\nrender got ok\ntrue function"
    );
}

/// A library that keeps what a callback returns and calls it later, as React keeps the
/// cleanup a `useEffect` setup returns and calls it on unmount.
const EFFECT_LIB: &str = r#"
globalThis.effects = {
  list: [],
  use(setup) { this.list.push(setup()); },
  unmount() {
    for (const c of this.list) { console.log("host " + typeof c); console.log("host got " + c.call({name: "scope"}, 7)); }
  },
  same(f) { console.log("same " + (f() === f())); },
};
"#;

// A closure a host-called callback returns is a function to the host, called with the
// host's `this` and arguments, and the same function each time it is returned.
#[test]
fn closures_returned_to_the_host_are_callable_by_it() {
    assert_eq!(
        run_web_source_with_dom(
            r#"
const effects: any = (globalThis as any).effects;
const cleanup = function (this: any, n: number) { console.log("cleanup " + this.name + " " + n); return "done"; };
effects.use(() => { console.log("setup"); return cleanup; });
effects.use(() => () => "arrow");
effects.unmount();
effects.same(() => cleanup);
"#,
            &format!("{STUB_DOM}{EFFECT_LIB}"),
            "",
        ),
        "setup\nhost function\ncleanup scope 7\nhost got done\nhost function\nhost got arrow\nsame true"
    );
}

// A closure stored on the global object is a function to the host; the program reads
// back its own closure, which it still calls and compares.
#[test]
fn closures_stored_on_the_global_object_are_callable_by_the_host() {
    assert_eq!(
        run_web_source_with_dom(
            r#"
const make = () => () => "called";
const f = make();
(globalThis as any).__returned = f;
const g: any = globalThis;
console.log(typeof g.__returned, g.__returned === f, g.__returned());
"#,
            STUB_DOM,
            r#"console.log("host " + typeof globalThis.__returned + " " + globalThis.__returned());"#,
        ),
        "function true called\nhost function called"
    );
}

/// A library in the shape of React: `h` returns a fresh plain object (an element), and
/// `fire` calls the handlers it finds on what it is given.
const ELEMENT_LIB: &str = r#"
globalThis.ui = {
  made: [],
  h(type, props) { const el = {type, props}; this.made.push(el); return el; },
  defaults() { const o = {callbacks: {}}; this.made.push(o); return o; },
  fire(x) {
    if (x.onClick) console.log("host click " + x.onClick(1));
    if (x.callbacks && x.callbacks.onDone) console.log("host done " + x.callbacks.onDone(2));
    if (x.props && x.props.onTap) console.log("host tap " + x.props.onTap(3));
    if (x.kids) console.log("host kid same=" + (x.kids[0] === this.made[0]) + " " + x.kids[0].props.label);
  },
};
"#;

// An object a library returns is passed back to it as it is, and a closure the program
// stores on it, directly, in an object it reads out of it, or with `Object.assign`, is
// callable by the library.
#[test]
fn closures_stored_on_objects_a_library_returned_are_callable_by_it() {
    assert_eq!(
        run_web_source_with_dom(
            r#"
const ui: any = (globalThis as any).ui;
const el = ui.h("li", {label: "a", onTap: (n: number) => "tap" + n});
ui.fire({kids: [el], onClick: (n: number) => "click" + n});
ui.fire(el);
const click = (n: number) => "late" + n;
el.onClick = click;
ui.fire(el);
console.log(el.onClick === click);
const opts = ui.defaults();
opts.callbacks.onDone = (n: number) => "done" + n;
ui.fire(opts);
const other = ui.h("p", {label: "b"});
Object.assign(other, {onClick: (n: number) => "assigned" + n});
ui.fire(other);
"#,
            &format!("{STUB_DOM}{ELEMENT_LIB}"),
            "",
        ),
        "host click click1\nhost kid same=true a\nhost tap tap3\nhost click late1\nhost tap tap3\ntrue\nhost done done2\nhost click assigned1"
    );
}
