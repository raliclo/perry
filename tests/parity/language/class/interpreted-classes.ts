// Classes in source text that is compiled at run time: constructors with
// `super`, fields, accessors, private members, `new.target`.
const cases: Record<string, string> = {
  "super_binds_this_and_passes_arguments": "class P { constructor(a, b) { this.sum = a + b; } } class A extends P { constructor(...n) { super(...n, 4); this.own = this.sum + 1; } } const x = new A(1); return [x.sum, x.own, x instanceof A, x instanceof P, x.constructor.name].join();",
  "this_before_super_throws": "class A extends Object { constructor() { this.x = 1; } } return new A();",
  "missing_super_throws": "class A extends Object { constructor() {} } return new A();",
  "this_stays_unbound_after_a_caught_read": "class A extends Object { constructor() { let seen; try { this.x; } catch (e) { seen = e.name; } super(); this.seen = seen; } } return new A().seen;",
  "super_twice_throws": "let made = 0; class P { constructor() { made++; } } class A extends P { constructor() { super(); try { super(); } catch (e) { this.error = e.name + \": \" + e.message; } } } return made + new A().error + made;",
  "super_in_an_arrow_function": "class P { constructor(a) { this.a = a; } } class A extends P { constructor() { const early = () => this.a; const call = () => super(5); call(); this.b = early() + (() => this.a)(); } } const x = new A(); return x.a + \",\" + x.b;",
  "this_in_a_direct_eval": "class P { constructor(a) { this.a = a; } m() { return \"P\" + this.a; } } class A extends P { constructor() { (() => super(7))(); this.b = eval(\"this.a + 1\"); } } const x = new A(); return x.a + \",\" + x.b;",
  "returned_object_replaces_this": "class A extends Object { constructor() { return { own: 1 }; } } const x = new A(); return x.own + \",\" + (x instanceof A);",
  "returned_primitive_throws": "class A extends Object { constructor() { super(); return 1; } } return new A();",
  "base_ignores_a_returned_primitive": "class A { constructor() { this.v = 1; return 5; } } return new A().v + \"\";",
  "parent_returns_an_object_that_gets_the_fields": "const o = { p: 1 }; class P { constructor() { return o; } } class A extends P { f = this.p + 1; constructor() { super(); this.g = this === o; } } new A(); return JSON.stringify(o);",
  "implicit_constructor_passes_arguments": "class P { constructor(...a) { this.n = a.length; } } class A extends P {} class B extends A { f = this.n * 2; } return new B(1, 2, 3).f + \"\";",
  "fields_run_after_super_in_order": "const log = []; class P { a = log.push(\"P.a\"); constructor() { log.push(\"P\"); } } class A extends P { b = log.push(\"A.b\"); constructor(x = log.push(\"param\")) { log.push(\"before\"); super(); log.push(\"after\"); } c = log.push(\"A.c\"); } new A(); return log.join();",
  "base_fields_run_before_the_parameters": "const log = []; class A { a = log.push(\"field\"); constructor(x = log.push(\"param\")) { log.push(\"body\"); } } new A(); return log.join();",
  "fields_are_defined_not_assigned": "let set = 0; class P { set x(v) { set++; } } class A extends P { x = 1; [\"y\" + 1] = 2; \"z z\" = 3; 4 = 5; empty; } return JSON.stringify(new A()) + Object.keys(new A()) + set;",
  "computed_keys_run_once_in_order": "const log = []; const k = (n) => (log.push(n), n); class A { [k(\"a\")] = 1; static [k(\"b\")] = 2; [k(\"c\")]() {} static { log.push(\"block\"); } } new A(); new A(); return log.join() + Object.keys(A) + Object.keys(new A());",
  "new_target": "function f() { return new.target === undefined ? \"none\" : new.target.name; } class P { constructor() { this.nt = new.target.name; this.arrow = (() => new.target.name)(); } } class A extends P { t = typeof new.target; } function F() { this.v = new.target === F; } const r = Reflect.construct(P, [], A); return [f(), new A().nt, new A().arrow, new A().t, new P().nt, new F().v, r.nt, r instanceof A].join();",
  "super_method_and_property": "class P { m(x) { return \"P.m\" + this.id + x; } get g() { return \"g\" + this.id; } static s() { return \"s\" + this.name; } } class A extends P { constructor() { super(); this.id = 1; } m(x) { return \"A>\" + super.m(x) + super[\"g\"]; } static s() { return super.s() + \"!\"; } late() { return [1].map(() => super.m(2))[0]; } } const a = new A(); return [a.m(3), a.late(), A.s()].join();",
  "super_property_assignment_sets_this": "class P { set v(x) { this.got = x; } } class A extends P { set() { super.v = 5; super.w = 6; super.w += 1; super.w++; return this.got + \",\" + Object.getOwnPropertyDescriptor(this, \"w\").value; } } return new A().set();",
  "super_in_an_object_literal": "const base = { m() { return \"base \" + this.id; }, get g() { return this.id * 2; } }; const o = { id: 4, m() { return super.m() + super.g; }, get g() { return super.g + 1; }, __proto__: base }; return o.m() + \",\" + o.g;",
  "super_method_that_is_missing": "class A { m() { return super.nope(); } } return new A().m();",
  "delete_super_property": "class A { m() { delete super.x; } } return new A().m();",
  "extends_error": "class E extends Error { constructor(m, code) { super(m); this.code = code; this.name = \"E\"; } } const e = new E(\"text\", 5); return [e.message, e.code, String(e), e instanceof E, e instanceof Error, Object.prototype.toString.call(e), typeof e.stack, Object.keys(e)].join();",
  "extends_array": "class L extends Array { constructor(...a) { super(...a); this.tag = \"t\"; } last() { return this[this.length - 1]; } } const l = new L(1, 2, 3); l.push(4); return [l.length, l.last(), Array.isArray(l), l instanceof L, l.map((x) => x * 2) instanceof L, l.tag, new L(3).length].join();",
  "extends_map": "class M extends Map { constructor(e) { super(e); this.extra = 1; } get(k) { return super.get(k) ?? \"none\"; } } const m = new M([[\"a\", 1]]); m.set(\"b\", 2); return [m.size, m.get(\"a\"), m.get(\"z\"), m.extra, m instanceof M, m instanceof Map].join();",
  "extends_promise": "class Q extends Promise { constructor(run) { super(run); this.mine = true; } } const q = new Q((r) => r(1)); return [q instanceof Q, q instanceof Promise, q.mine].join();",
  "extends_null": "class N extends null { constructor() { return Object.create(new.target.prototype); } m() { return \"m\"; } } const n = new N(); return n.m() + (Object.getPrototypeOf(N.prototype) === null) + (Object.getPrototypeOf(N) === Function.prototype);",
  "extends_null_has_no_parent_to_call": "class N extends null { constructor() { super(); } } return new N();",
  "implicit_constructor_of_extends_null": "return new (class N extends null {})();",
  "parent_is_read_when_super_runs": "class P { constructor() { this.v = \"P\"; } } class O { constructor() { this.v = \"O\"; } } class A extends P { constructor() { super(); } } Object.setPrototypeOf(A, O); return new A().v;",
  "parent_is_no_constructor": "class A extends Object { constructor() { super(); } } Object.setPrototypeOf(A, Math.max); return new A();",
  "call_without_new": "class A extends Object { constructor() { super(); } } return A.call({});",
  "anonymous_call_without_new": "return (class { constructor() {} })();",
  "accessors_and_statics": "class A { #n = 1; get n() { return this.#n; } set n(v) { this.#n = v * 2; } static get s() { return \"s\"; } static set s(v) { A.last = v; } static f = this.name + \"!\"; } const a = new A(); a.n = 5; A.s = 9; const d = Object.getOwnPropertyDescriptor(A.prototype, \"n\"); return [a.n, A.s, A.last, A.f, d.enumerable, d.get.name, d.set.name, Object.keys(a).length].join();",
  "static_blocks": "class A { static a = 1; static { var local = this.a + 1; this.b = local; } static c = A.b + 1; } return [A.a, A.b, A.c].join();",
  "private_fields_and_methods": "class A { #v; #count = 0; constructor(v) { this.#v = v; } #bump(by) { this.#count += by; return this.#count++; } get #double() { return this.#v * 2; } set #double(v) { this.#v = v / 2; } run() { this.#bump(2); this.#double = 20; this.#v ??= 5; return [this.#v, this.#count, this.#double, this?.#v].join(); } static has(o) { return #v in o; } static read(o) { return o.#v; } } return new A(1).run() + A.has(new A()) + A.has({});",
  "private_read_of_another_object": "class A { #x = 1; static read(o) { return o.#x; } } return A.read({});",
  "private_write_to_another_object": "class A { #x = 1; static write(o) { o.#x = 1; } } A.write({});",
  "private_method_of_another_object": "class A { #m() {} static run(o) { o.#m(); } } A.run({});",
  "private_method_is_not_writable": "class A { #m() {} run() { this.#m = 1; } } new A().run();",
  "private_accessor_without_a_getter": "class A { set #x(v) {} run() { return this.#x; } } new A().run();",
  "private_accessor_without_a_setter": "class A { get #x() { return 1; } run() { this.#x = 1; } } new A().run();",
  "private_in_a_primitive": "class A { #x; static has(o) { return #x in o; } } return A.has(5);",
  "private_names_of_nested_classes": "class A { #x = \"outer\"; make() { const outer = this; return new (class { #x = \"inner\"; read() { return this.#x + \",\" + outer.#x; } })().read(); } } return \"\" + (() => { try { return new A().make(); } catch (e) { return e.name; } })();",
  "private_names_of_two_evaluations": "const make = () => class A { #x = 1; static read(o) { return o.#x; } }; const A1 = make(), A2 = make(); let r = A1.read(new A1()) + \",\"; try { A1.read(new A2()); } catch (e) { r += e.name; } return r;",
  "private_static_members": "class A { static #n = 1; static #next() { return ++A.#n; } static run() { return A.#next() + A.#next(); } } class B extends A {} let r = B.run() + \",\"; return r + A.run();",
  "private_methods_twice": "class P { constructor(o) { return o; } } class A extends P { #m() {} } const o = {}; new A(o); new A(o);",
  "private_field_twice": "class P { constructor(o) { return o; } } class A extends P { #f = 1; } const o = {}; new A(o); new A(o);",
  "class_names": "const A = class {}; class B { static name = \"q\"; } const o = { x: class {}, y() {}, z: () => 1 }; let { d = class {} } = {}; let e; e = class {}; class F { static g = class {}; } return [A.name, B.name, o.x.name, o.y.name, o.z.name, d.name, e.name, F.g.name, (class {}).name].join();",
  "own_keys": "class A { static s = 1; static t() {} m() {} get g() { return 1; } constructor(a, b, c = 1) {} } return [Object.getOwnPropertyNames(A), Object.getOwnPropertyNames(A.prototype), A.length].join(\";\");",
  "name_is_unbound_until_the_members_are_defined": "class A { [A.name]() {} }",
  "static_prototype_member": "class A { static [\"proto\" + \"type\"]() {} }",
  "bad_parent_prototype": "function P() {} P.prototype = 5; class A extends P {}",
  "class_body_is_strict": "class A { m() { undeclared = 1; } } new A().m();",
  "methods_are_no_constructors": "class A { m() {} } const a = new A(); try { new a.m(); } catch (e) { return e.name; }",
  "class_declaration_in_a_block": "{ class A { v() { return 1; } } var r = new A().v(); } return r + typeof A;",
  "compound_target_is_evaluated_once": "let n = 0; const o = { a: [1, 2] }; const f = () => (n++, o); f().a[0]++; f().a[1] += 5; return JSON.stringify(o) + n;",
  "target_is_evaluated_before_the_value": "const log = []; const o = {}; const at = (k) => (log.push(k), o); at(\"target\").x = (log.push(\"value\"), 1); return log.join();",
  "accessors_of_an_error_subclass": "class H extends Error { get status() { return 404; } set code(v) { this.c = v; } } const e = new H(\"x\"); e.code = 5; e.own = 1; return [e.status, e[\"status\"], e.c, \"status\" in e, \"code\" in e, \"none\" in e, Object.keys(e)].join();",
  "accessors_of_a_date_subclass": "class D extends Date { #p = 1; get k() { return this.#p; } set k(v) { this.#p = v; } get self() { return this; } } const d = new D(5); d.k = 3; return [d.k, d[\"k\"], d.self === d, \"k\" in d, Object.keys(d).length, d.getTime(), d.constructor === D].join();",
  "accessors_of_a_promise_subclass": "class P extends Promise { #p = 1; get tag() { return this.#p; } set tag(v) { this.#p = v; } } const p = new P(() => {}); p.tag = 2; return [p.tag, p[\"tag\"], Reflect.get(p, \"tag\"), \"tag\" in p, Object.keys(p).length, p.constructor === P, typeof p.then].join();",
  "a_getter_does_not_run_for_in": "let runs = 0; const make = (B, ...a) => { class X extends B { get k() { runs++; return undefined; } } return new X(...a); }; return [\"k\" in make(Error, \"m\"), \"k\" in make(Date, 0), \"k\" in make(Promise, () => {}), runs].join();",
  "a_getter_without_a_setter_refuses": "class E extends Error { get k() { return 1; } } const e = new E(\"m\"); e.k = 2; let r = \"\"; try { (function () { \"use strict\"; e.k = 3; })(); } catch (x) { r = x.name; } return [e.k, r, Object.keys(e).length].join();",
  "a_prototype_cycle_through_a_proxy_ends": "const names = []; for (const make of [() => new Map(), () => new Error(\"q\"), () => new Date(1), () => Promise.resolve(1)]) { const o = make(); Object.setPrototypeOf(o, new Proxy(o, {})); for (const f of [() => \"zz\" in o, () => { o.zz = 1; }]) { try { f(); names.push(\"none\"); } catch (e) { names.push(e.name); } } } return names.join();"
};

// The text is only known when the program runs.
const suffix = process.argv.length > 100 ? "x" : "";
for (const [name, body] of Object.entries(cases)) {
  try {
    console.log(name, String(new Function(body + suffix)()));
  } catch (error: any) {
    console.log(name, `${error.name}: ${error.message}`);
  }
}

// A compiled class can extend an interpreted one, and the other way round.
const Interpreted = new Function(`return class Interpreted {
  field = "field of " + new.target;
  constructor(value) { this.value = value; this.target = new.target.name; }
  describe() { return this.value + " " + this.field; }
}` + suffix)();
class Compiled extends Interpreted {
  own = 1;
  constructor() {
    super("compiled");
  }
  describe(): string {
    return "own " + (this as any).own + " " + super.describe();
  }
}
const compiled = new Compiled() as any;
console.log(compiled.describe(), compiled.target, compiled instanceof Interpreted);

class Base {
  tag = "base";
  first: number;
  rest: number[];
  constructor(first: number, rest: number[] = []) {
    this.first = first;
    this.rest = rest;
  }
  sum() {
    return this.first + this.rest.length;
  }
  get kind() {
    return this.constructor.name;
  }
}
const Derived = new Function("Base", `return class Derived extends Base {
  #extra = 10;
  constructor(...args) { super(...args); this.after = this.tag; }
  sum() { return super.sum() + this.#extra; }
  get kind() { return super.kind + "!"; }
}` + suffix)(Base);
const derived = new Derived(5, [1, 2]);
console.log(derived.sum(), derived.kind, derived.after, derived instanceof Base, JSON.stringify(derived));
