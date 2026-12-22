//! `new.target` and `Reflect.construct` on the web target (#15930). Expected output
//! is Node's.

use super::run_web_source;

#[test]
fn new_target_is_the_constructed_class() {
    assert_eq!(
        run_web_source(
            r#"
class Base { nt: any; constructor() { this.nt = new.target; } }
class Derived extends Base {}
class Explicit extends Base { constructor() { super(); } }
console.log(new Base().nt === Base, new Derived().nt === Derived, new Explicit().nt === Explicit);
class Abstract { constructor() { if (new.target === Abstract) throw new TypeError("abstract"); } }
class Concrete extends Abstract {}
try { new Abstract(); console.log("constructed"); } catch (e: any) { console.log(e.message); }
console.log(new Concrete() instanceof Concrete);
class Arrow { f: any; constructor() { this.f = () => new.target; } }
console.log(new Arrow().f() === Arrow);
function plain(this: any) { return new.target === undefined; }
console.log(plain());
"#
        ),
        "true true true\nabstract\ntrue\ntrue\ntrue"
    );
}

#[test]
fn reflect_construct_honours_new_target() {
    assert_eq!(
        run_web_source(
            r#"
class Base { nt: any; constructor() { this.nt = new.target; } }
class Derived extends Base {}
const c: any = Reflect.construct(Base, [], Derived);
console.log(c instanceof Derived, c.nt === Derived);
console.log((Reflect.construct(Base, []) as any).nt === Base);
console.log((Reflect.construct(Date, [0]) as any).getTime());
class MyArr extends Array {}
const m: any = Reflect.construct(Array, [3], MyArr);
console.log(m instanceof MyArr, m.length);
"#
        ),
        "true true\ntrue\n0\ntrue 3"
    );
}

// A function declaration gets no call receiver and `new F()` does not construct on the
// web target yet, nor does a function expression have its own `prototype` (#15821,
// #15979), so these are function expressions constructed by `Reflect.construct`.
#[test]
fn new_target_in_a_constructed_function() {
    assert_eq!(
        run_web_source(
            r#"
const H: any = function (this: any, a: number) { this.a = a; this.nt = new.target; };
const h: any = Reflect.construct(H, [8]);
console.log(h.a, h.nt === H);
class K {}
const k: any = Reflect.construct(H, [9], K);
console.log(k.a, k.nt === K, k instanceof K);
const plain: any = function () { return new.target === undefined; };
console.log(plain());
try { Reflect.construct(() => 1, []); } catch (e: any) { console.log(e.name); }
"#
        ),
        "8 true\n9 true true\ntrue\nTypeError"
    );
}
