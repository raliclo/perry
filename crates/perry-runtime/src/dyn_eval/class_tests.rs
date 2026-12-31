//! Classes of interpreted code. The parity case
//! `language/class/interpreted-classes.ts` runs the same bodies against Node.

use super::*;

/// The text a body returns, or the error it throws.
fn run(body: &str) -> String {
    match catch_throw(|| call(dyn_fn(&[body]), &[])) {
        Ok(value) => bridge::to_rust_string(value),
        Err(error) => format!(
            "{}: {}",
            as_str(bridge::get_member(error, "name")),
            error_message(error)
        ),
    }
}

macro_rules! cases_test {
    ($name:ident, $body:expr, $expected:expr) => {
        #[test]
        fn $name() {
            assert_eq!(run($body), $expected);
        }
    };
}

cases_test!(
    super_binds_this_and_passes_arguments,
    r##"class P { constructor(a, b) { this.sum = a + b; } } class A extends P { constructor(...n) { super(...n, 4); this.own = this.sum + 1; } } const x = new A(1); return [x.sum, x.own, x instanceof A, x instanceof P, x.constructor.name].join();"##,
    "5,6,true,true,A"
);
cases_test!(
    this_before_super_throws,
    r##"class A extends Object { constructor() { this.x = 1; } } return new A();"##,
    "ReferenceError: Must call super constructor in derived class before accessing 'this' or returning from derived constructor"
);
cases_test!(
    missing_super_throws,
    r##"class A extends Object { constructor() {} } return new A();"##,
    "ReferenceError: Must call super constructor in derived class before accessing 'this' or returning from derived constructor"
);
cases_test!(
    this_stays_unbound_after_a_caught_read,
    r##"class A extends Object { constructor() { let seen; try { this.x; } catch (e) { seen = e.name; } super(); this.seen = seen; } } return new A().seen;"##,
    "ReferenceError"
);
cases_test!(
    super_twice_throws,
    r##"let made = 0; class P { constructor() { made++; } } class A extends P { constructor() { super(); try { super(); } catch (e) { this.error = e.name + ": " + e.message; } } } return made + new A().error + made;"##,
    "0ReferenceError: Super constructor may only be called once2"
);
cases_test!(
    super_in_an_arrow_function,
    r##"class P { constructor(a) { this.a = a; } } class A extends P { constructor() { const early = () => this.a; const call = () => super(5); call(); this.b = early() + (() => this.a)(); } } const x = new A(); return x.a + "," + x.b;"##,
    "5,10"
);
cases_test!(
    this_in_a_direct_eval,
    r##"class P { constructor(a) { this.a = a; } m() { return "P" + this.a; } } class A extends P { constructor() { (() => super(7))(); this.b = eval("this.a + 1"); } } const x = new A(); return x.a + "," + x.b;"##,
    "7,8"
);
cases_test!(
    returned_object_replaces_this,
    r##"class A extends Object { constructor() { return { own: 1 }; } } const x = new A(); return x.own + "," + (x instanceof A);"##,
    "1,false"
);
cases_test!(
    returned_primitive_throws,
    r##"class A extends Object { constructor() { super(); return 1; } } return new A();"##,
    "TypeError: Derived constructors may only return object or undefined"
);
cases_test!(
    base_ignores_a_returned_primitive,
    r##"class A { constructor() { this.v = 1; return 5; } } return new A().v + "";"##,
    "1"
);
cases_test!(
    parent_returns_an_object_that_gets_the_fields,
    r##"const o = { p: 1 }; class P { constructor() { return o; } } class A extends P { f = this.p + 1; constructor() { super(); this.g = this === o; } } new A(); return JSON.stringify(o);"##,
    "{\"p\":1,\"f\":2,\"g\":true}"
);
cases_test!(
    implicit_constructor_passes_arguments,
    r##"class P { constructor(...a) { this.n = a.length; } } class A extends P {} class B extends A { f = this.n * 2; } return new B(1, 2, 3).f + "";"##,
    "6"
);
cases_test!(
    fields_run_after_super_in_order,
    r##"const log = []; class P { a = log.push("P.a"); constructor() { log.push("P"); } } class A extends P { b = log.push("A.b"); constructor(x = log.push("param")) { log.push("before"); super(); log.push("after"); } c = log.push("A.c"); } new A(); return log.join();"##,
    "param,before,P.a,P,A.b,A.c,after"
);
cases_test!(
    base_fields_run_before_the_parameters,
    r##"const log = []; class A { a = log.push("field"); constructor(x = log.push("param")) { log.push("body"); } } new A(); return log.join();"##,
    "field,param,body"
);
cases_test!(
    fields_are_defined_not_assigned,
    r##"let set = 0; class P { set x(v) { set++; } } class A extends P { x = 1; ["y" + 1] = 2; "z z" = 3; 4 = 5; empty; } return JSON.stringify(new A()) + Object.keys(new A()) + set;"##,
    "{\"4\":5,\"x\":1,\"y1\":2,\"z z\":3}4,x,y1,z z,empty0"
);
cases_test!(
    computed_keys_run_once_in_order,
    r##"const log = []; const k = (n) => (log.push(n), n); class A { [k("a")] = 1; static [k("b")] = 2; [k("c")]() {} static { log.push("block"); } } new A(); new A(); return log.join() + Object.keys(A) + Object.keys(new A());"##,
    "a,b,c,blockba"
);
cases_test!(
    new_target,
    r##"function f() { return new.target === undefined ? "none" : new.target.name; } class P { constructor() { this.nt = new.target.name; this.arrow = (() => new.target.name)(); } } class A extends P { t = typeof new.target; } function F() { this.v = new.target === F; } const r = Reflect.construct(P, [], A); return [f(), new A().nt, new A().arrow, new A().t, new P().nt, new F().v, r.nt, r instanceof A].join();"##,
    "none,A,A,undefined,P,true,A,true"
);
cases_test!(
    super_method_and_property,
    r##"class P { m(x) { return "P.m" + this.id + x; } get g() { return "g" + this.id; } static s() { return "s" + this.name; } } class A extends P { constructor() { super(); this.id = 1; } m(x) { return "A>" + super.m(x) + super["g"]; } static s() { return super.s() + "!"; } late() { return [1].map(() => super.m(2))[0]; } } const a = new A(); return [a.m(3), a.late(), A.s()].join();"##,
    "A>P.m13g1,P.m12,sA!"
);
cases_test!(
    super_property_assignment_sets_this,
    r##"class P { set v(x) { this.got = x; } } class A extends P { set() { super.v = 5; super.w = 6; super.w += 1; super.w++; return this.got + "," + Object.getOwnPropertyDescriptor(this, "w").value; } } return new A().set();"##,
    "5,NaN"
);
cases_test!(
    super_in_an_object_literal,
    r##"const base = { m() { return "base " + this.id; }, get g() { return this.id * 2; } }; const o = { id: 4, m() { return super.m() + super.g; }, get g() { return super.g + 1; }, __proto__: base }; return o.m() + "," + o.g;"##,
    "base 48,9"
);
cases_test!(
    super_method_that_is_missing,
    r##"class A { m() { return super.nope(); } } return new A().m();"##,
    "TypeError: (intermediate value).nope is not a function"
);
cases_test!(
    delete_super_property,
    r##"class A { m() { delete super.x; } } return new A().m();"##,
    "ReferenceError: Unsupported reference to 'super'"
);
cases_test!(
    extends_error,
    r##"class E extends Error { constructor(m, code) { super(m); this.code = code; this.name = "E"; } } const e = new E("text", 5); return [e.message, e.code, String(e), e instanceof E, e instanceof Error, Object.prototype.toString.call(e), typeof e.stack, Object.keys(e)].join();"##,
    "text,5,E: text,true,true,[object Error],string,code,name"
);
cases_test!(
    extends_array,
    r##"class L extends Array { constructor(...a) { super(...a); this.tag = "t"; } last() { return this[this.length - 1]; } } const l = new L(1, 2, 3); l.push(4); return [l.length, l.last(), Array.isArray(l), l instanceof L, l.map((x) => x * 2) instanceof L, l.tag, new L(3).length].join();"##,
    "4,4,true,true,true,t,3"
);
cases_test!(
    extends_map,
    r##"class M extends Map { constructor(e) { super(e); this.extra = 1; } get(k) { return super.get(k) ?? "none"; } } const m = new M([["a", 1]]); m.set("b", 2); return [m.size, m.get("a"), m.get("z"), m.extra, m instanceof M, m instanceof Map].join();"##,
    "2,1,none,1,true,true"
);
cases_test!(
    extends_promise,
    r##"class Q extends Promise { constructor(run) { super(run); this.mine = true; } } const q = new Q((r) => r(1)); return [q instanceof Q, q instanceof Promise, q.mine].join();"##,
    "true,true,true"
);
cases_test!(
    extends_null,
    r##"class N extends null { constructor() { return Object.create(new.target.prototype); } m() { return "m"; } } const n = new N(); return n.m() + (Object.getPrototypeOf(N.prototype) === null) + (Object.getPrototypeOf(N) === Function.prototype);"##,
    "mtruetrue"
);
cases_test!(
    extends_null_has_no_parent_to_call,
    r##"class N extends null { constructor() { super(); } } return new N();"##,
    "TypeError: Super constructor null of N is not a constructor"
);
cases_test!(
    implicit_constructor_of_extends_null,
    r##"return new (class N extends null {})();"##,
    "TypeError: Super constructor null of N is not a constructor"
);
cases_test!(
    parent_is_read_when_super_runs,
    r##"class P { constructor() { this.v = "P"; } } class O { constructor() { this.v = "O"; } } class A extends P { constructor() { super(); } } Object.setPrototypeOf(A, O); return new A().v;"##,
    "O"
);
cases_test!(
    parent_is_no_constructor,
    r##"class A extends Object { constructor() { super(); } } Object.setPrototypeOf(A, Math.max); return new A();"##,
    "TypeError: Super constructor max of A is not a constructor"
);
cases_test!(
    call_without_new,
    r##"class A extends Object { constructor() { super(); } } return A.call({});"##,
    "TypeError: Class constructor A cannot be invoked without 'new'"
);
cases_test!(
    anonymous_call_without_new,
    r##"return (class { constructor() {} })();"##,
    "TypeError: Class constructors cannot be invoked without 'new'"
);
cases_test!(
    accessors_and_statics,
    r##"class A { #n = 1; get n() { return this.#n; } set n(v) { this.#n = v * 2; } static get s() { return "s"; } static set s(v) { A.last = v; } static f = this.name + "!"; } const a = new A(); a.n = 5; A.s = 9; const d = Object.getOwnPropertyDescriptor(A.prototype, "n"); return [a.n, A.s, A.last, A.f, d.enumerable, d.get.name, d.set.name, Object.keys(a).length].join();"##,
    "10,s,9,A!,false,get n,set n,0"
);
cases_test!(
    static_blocks,
    r##"class A { static a = 1; static { var local = this.a + 1; this.b = local; } static c = A.b + 1; } return [A.a, A.b, A.c].join();"##,
    "1,2,3"
);
cases_test!(
    private_fields_and_methods,
    r##"class A { #v; #count = 0; constructor(v) { this.#v = v; } #bump(by) { this.#count += by; return this.#count++; } get #double() { return this.#v * 2; } set #double(v) { this.#v = v / 2; } run() { this.#bump(2); this.#double = 20; this.#v ??= 5; return [this.#v, this.#count, this.#double, this?.#v].join(); } static has(o) { return #v in o; } static read(o) { return o.#v; } } return new A(1).run() + A.has(new A()) + A.has({});"##,
    "10,3,20,10truefalse"
);
cases_test!(
    private_read_of_another_object,
    r##"class A { #x = 1; static read(o) { return o.#x; } } return A.read({});"##,
    "TypeError: Cannot read private member #x from an object whose class did not declare it"
);
cases_test!(
    private_write_to_another_object,
    r##"class A { #x = 1; static write(o) { o.#x = 1; } } A.write({});"##,
    "TypeError: Cannot write private member #x to an object whose class did not declare it"
);
cases_test!(
    private_method_of_another_object,
    r##"class A { #m() {} static run(o) { o.#m(); } } A.run({});"##,
    "TypeError: Receiver must be an instance of class A"
);
cases_test!(
    private_method_is_not_writable,
    r##"class A { #m() {} run() { this.#m = 1; } } new A().run();"##,
    "TypeError: Private method '#m' is not writable"
);
cases_test!(
    private_accessor_without_a_getter,
    r##"class A { set #x(v) {} run() { return this.#x; } } new A().run();"##,
    "TypeError: '#x' was defined without a getter"
);
cases_test!(
    private_accessor_without_a_setter,
    r##"class A { get #x() { return 1; } run() { this.#x = 1; } } new A().run();"##,
    "TypeError: '#x' was defined without a setter"
);
cases_test!(
    private_in_a_primitive,
    r##"class A { #x; static has(o) { return #x in o; } } return A.has(5);"##,
    "TypeError: Cannot use 'in' operator to search for '#x' in 5"
);
cases_test!(
    private_names_of_nested_classes,
    r##"class A { #x = "outer"; make() { const outer = this; return new (class { #x = "inner"; read() { return this.#x + "," + outer.#x; } })().read(); } } return "" + (() => { try { return new A().make(); } catch (e) { return e.name; } })();"##,
    "TypeError"
);
cases_test!(
    private_names_of_two_evaluations,
    r##"const make = () => class A { #x = 1; static read(o) { return o.#x; } }; const A1 = make(), A2 = make(); let r = A1.read(new A1()) + ","; try { A1.read(new A2()); } catch (e) { r += e.name; } return r;"##,
    "1,TypeError"
);
cases_test!(
    private_static_members,
    r##"class A { static #n = 1; static #next() { return ++A.#n; } static run() { return A.#next() + A.#next(); } } class B extends A {} let r = B.run() + ","; return r + A.run();"##,
    "5,9"
);
cases_test!(
    private_methods_twice,
    r##"class P { constructor(o) { return o; } } class A extends P { #m() {} } const o = {}; new A(o); new A(o);"##,
    "TypeError: Cannot initialize private methods of class A twice on the same object"
);
cases_test!(
    private_field_twice,
    r##"class P { constructor(o) { return o; } } class A extends P { #f = 1; } const o = {}; new A(o); new A(o);"##,
    "TypeError: Cannot initialize #f twice on the same object"
);
cases_test!(
    class_names,
    r##"const A = class {}; class B { static name = "q"; } const o = { x: class {}, y() {}, z: () => 1 }; let { d = class {} } = {}; let e; e = class {}; class F { static g = class {}; } return [A.name, B.name, o.x.name, o.y.name, o.z.name, d.name, e.name, F.g.name, (class {}).name].join();"##,
    "A,q,x,y,z,d,e,g,"
);
cases_test!(
    own_keys,
    r##"class A { static s = 1; static t() {} m() {} get g() { return 1; } constructor(a, b, c = 1) {} } return [Object.getOwnPropertyNames(A), Object.getOwnPropertyNames(A.prototype), A.length].join(";");"##,
    "length,name,prototype,t,s;constructor,m,g;2"
);
cases_test!(
    name_is_unbound_until_the_members_are_defined,
    r##"class A { [A.name]() {} }"##,
    "ReferenceError: Cannot access 'A' before initialization"
);
cases_test!(
    static_prototype_member,
    r##"class A { static ["proto" + "type"]() {} }"##,
    "TypeError: Classes may not have a static property named 'prototype'"
);
cases_test!(
    bad_parent_prototype,
    r##"function P() {} P.prototype = 5; class A extends P {}"##,
    "TypeError: Class extends value does not have valid prototype property 5"
);
cases_test!(
    class_body_is_strict,
    r##"class A { m() { undeclared = 1; } } new A().m();"##,
    "ReferenceError: undeclared is not defined"
);
cases_test!(
    methods_are_no_constructors,
    r##"class A { m() {} } const a = new A(); try { new a.m(); } catch (e) { return e.name; }"##,
    "TypeError"
);
cases_test!(
    class_declaration_in_a_block,
    r##"{ class A { v() { return 1; } } var r = new A().v(); } return r + typeof A;"##,
    "1undefined"
);
cases_test!(
    compound_target_is_evaluated_once,
    r##"let n = 0; const o = { a: [1, 2] }; const f = () => (n++, o); f().a[0]++; f().a[1] += 5; return JSON.stringify(o) + n;"##,
    "{\"a\":[2,7]}2"
);
cases_test!(
    target_is_evaluated_before_the_value,
    r##"const log = []; const o = {}; const at = (k) => (log.push(k), o); at("target").x = (log.push("value"), 1); return log.join();"##,
    "target,value"
);
cases_test!(
    accessors_of_an_error_subclass,
    r##"class H extends Error { get status() { return 404; } set code(v) { this.c = v; } } const e = new H("x"); e.code = 5; e.own = 1; return [e.status, e["status"], e.c, "status" in e, "code" in e, "none" in e, Object.keys(e)].join();"##,
    "404,404,5,true,true,false,c,own"
);
cases_test!(
    accessors_of_a_date_subclass,
    r##"class D extends Date { #p = 1; get k() { return this.#p; } set k(v) { this.#p = v; } get self() { return this; } } const d = new D(5); d.k = 3; return [d.k, d["k"], d.self === d, "k" in d, Object.keys(d).length, d.getTime(), d.constructor === D].join();"##,
    "3,3,true,true,0,5,true"
);
cases_test!(
    accessors_of_a_promise_subclass,
    r##"class P extends Promise { #p = 1; get tag() { return this.#p; } set tag(v) { this.#p = v; } } const p = new P(() => {}); p.tag = 2; return [p.tag, p["tag"], Reflect.get(p, "tag"), "tag" in p, Object.keys(p).length, p.constructor === P, typeof p.then].join();"##,
    "2,2,2,true,0,true,function"
);
cases_test!(
    a_getter_does_not_run_for_in,
    r##"let runs = 0; const make = (B, ...a) => { class X extends B { get k() { runs++; return undefined; } } return new X(...a); }; return ["k" in make(Error, "m"), "k" in make(Date, 0), "k" in make(Promise, () => {}), runs].join();"##,
    "true,true,true,0"
);
cases_test!(
    a_getter_without_a_setter_refuses,
    r##"class E extends Error { get k() { return 1; } } const e = new E("m"); e.k = 2; let r = ""; try { (function () { "use strict"; e.k = 3; })(); } catch (x) { r = x.name; } return [e.k, r, Object.keys(e).length].join();"##,
    "1,TypeError,0"
);
cases_test!(
    a_prototype_cycle_through_a_proxy_ends,
    r##"const names = []; for (const make of [() => new Map(), () => new Error("q"), () => new Date(1), () => Promise.resolve(1)]) { const o = make(); Object.setPrototypeOf(o, new Proxy(o, {})); for (const f of [() => "zz" in o, () => { o.zz = 1; }]) { try { f(); names.push("none"); } catch (e) { names.push(e.name); } } } return names.join();"##,
    "RangeError,RangeError,RangeError,RangeError,RangeError,RangeError,RangeError,RangeError"
);
