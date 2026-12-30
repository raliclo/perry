// A class member keyed by a constant string is the member that string names.
const Id = "~lib/Thing";
const Plain = "ctx";
const Hash = "#x";
const Num = "7";
const Proto = "__proto__";
const Iter = "@@iterator";
export const Tag = "tag" as const;

class Thing {
  constructor(c: number) {
    (this as any).ctx = c;
    (this as any).n = 1;
  }
  get [Id]() { return "id" + (this as any).n; }
  static get [Id]() { return "static"; }
  [Hash]() { return "hash"; }
  [Num]() { return "seven"; }
  [Iter]() { return "iter"; }
  bump() { return ++(this as any).n; }
}
const t: any = new Thing(4);
console.log(t[Id], (Thing as any)[Id], t["#x"](), t[7](), t["@@iterator"](), t.bump(), t[Id], t.ctx);
console.log(Object.keys(t), Object.getOwnPropertyNames(Thing.prototype));
const got = Object.getOwnPropertyDescriptor(Thing.prototype, Id)!;
console.log(got.get!.name, got.set, got.enumerable, got.configurable, t[Num].name);

// The key names a property the constructor stores: the accessor answers.
const seen: any[] = [];
class Trap {
  constructor() { (this as any).ctx = 5; }
  get [Plain]() { return "got"; }
  set [Plain](v: any) { seen.push(v); }
  read() { return (this as any).ctx; }
}
const trap: any = new Trap();
console.log(trap.read(), trap.ctx, seen, Object.keys(trap));
class NoSetter {
  constructor() { (this as any).ctx = 5; }
  get [Plain]() { return 1; }
}
try { new NoSetter(); console.log("no error"); } catch (e: any) { console.log(e.constructor.name); }

// Fields keep the order of the text, and a repeated key its first place.
class Fields {
  a = 1;
  [Id] = "f";
  [Tag] = 2;
  b = 3;
  static [Tag] = "st";
  [Proto] = 9;
}
const f: any = new Fields();
console.log(Object.keys(f), f[Id], f.tag, (Fields as any).tag, Object.getPrototypeOf(f) === Fields.prototype);
class Again {
  tag() { return 1; }
  other() { return 2; }
  [Tag]() { return 3; }
}
console.log(Object.getOwnPropertyNames(Again.prototype), new Again().tag());

// `[K]` with these names is an ordinary member, or no member at all.
const Ctor = "constructor";
const Prototype = "prototype";
class Named { [Ctor]() { return "called"; } }
console.log((new Named() as any).constructor());
try { class Bad { static [Prototype]() {} } console.log("no error", Bad.name); } catch (e: any) { console.log(e.constructor.name); }

// Not the constant of the list: evaluated where it stands.
{
  const Id = "inner";
  class Inner { get [Id]() { return "in"; } }
  console.log(Object.getOwnPropertyNames(Inner.prototype), (new Inner() as any).inner);
}
function shadow(Id: string) {
  class S { get [Id]() { return "s"; } }
  return Object.getOwnPropertyNames(S.prototype);
}
console.log(shadow("param"));
const self = class Tag2 { static k = 1; get [Id]() { return "self"; } };
console.log((new self() as any)[Id]);
const own = class Own { static [Symbol.toPrimitive]() { return "prim"; } };
console.log(String(own));
try { early(); console.log("no error"); } catch (e: any) { console.log(e.constructor.name); }
function early() { class E { get [Late]() { return 1; } } return new E(); }
const Late = "late";
console.log((early() as any).late);
switch (Number("1")) {
  case 0:
    const InCase = "c";
    console.log(InCase);
  case 1:
    try { class W { [InCase]() {} } console.log("no error", W.name); } catch (e: any) { console.log(e.constructor.name); }
}
class Base { get [Id]() { return "base"; } }
class Sub extends Base { x = 1; get [Id]() { return "sub>" + super[Id]; } }
console.log((new Sub() as any)[Id], Object.keys(new Sub()));
