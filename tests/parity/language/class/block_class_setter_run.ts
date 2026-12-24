// A function declaration stored through a property can run at once, when the
// property has a setter: the class it constructs is still in its dead zone (#18063).
const T = (n: string, f: () => any) => { try { console.log(n, f()); } catch (e: any) { console.log(n, e.name, e.message); } };
const obj = { set prop(f: () => unknown) { f(); } };
class Host { static set run(f: () => unknown) { f(); } set own(f: () => unknown) { f(); } }
const hooked: any = new Proxy({}, { set(_t, _k, f) { f(); return true; } });
const plain: any = {};
try {
  { obj.prop = make; class P { x = 1 } function make() { return new P(); } }
  console.log("no error");
} catch (e: any) { console.log(e.name, e.message); }
T("block", () => { { obj.prop = make; class P { x = 1 } function make() { return new P(); } } return "no"; });
T("body", () => { obj.prop = make; class P { x = 1 } function make() { return new P(); } return "no"; });
T("computed", () => { const k = "prop"; obj[k] = make; class P { x = 1 } function make() { return new P(); } return "no"; });
T("static setter", () => { Host.run = make; class P { x = 1 } function make() { return new P(); } return "no"; });
T("instance setter", () => { new Host().own = make; class P { x = 1 } function make() { return new P(); } return "no"; });
T("proxy", () => { hooked.a = make; class P { x = 1 } function make() { return new P(); } return "no"; });
T("through another function", () => { obj.prop = outer; class P { x = 1 } function outer() { return make(); } function make() { return new P(); } return "no"; });
T("static read", () => { obj.prop = make; class P { static n = 1 } function make() { return P.n; } return "no"; });
T("kept, run later", () => { plain.make = make; class P { x = 1 } function make() { return new P(); } return plain.make().x + make().x; });
T("identity", () => { plain.make = make; class P { x = 1 } function make() { return new P(); } return make() instanceof P && plain.make().constructor === P && make().constructor.name; });
T("exports", () => { const exports: any = {}, module: any = { exports }; exports.a = make; module.exports.b = make; class P { x = 1 } function make() { return new P(); } return exports.a().x + module.exports.b().x; });
