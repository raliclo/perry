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
