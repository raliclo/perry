// `super.tag` as the tag of a template: the parent's method runs with the
// current `this`, in every place and spelling of `super`.

class Parent {
  name: any;
  constructor() {
    this.name = "parent-field";
  }
  tag(s: any, ...v: any[]): any {
    return `${(this as any)?.name} ${s.join("|")} ${s.raw.join("|")} ${v.join("+")}`;
  }
  static tag(s: any, ...v: any[]): any {
    return `${(this as any)?.name} ${s.join("|")} ${v.join("+")}`;
  }
}
const key: any = "tag";
const order: any[] = [];
const step = (v: any) => {
  order.push(v);
  return v;
};

class Child extends Parent {
  field: any = super.tag`field${1}`;
  computed: any = super[key as "tag"]`computed field`;
  late: any = () => super.tag`arrow field`;
  made: any;
  constructor() {
    super();
    this.made = [super.tag`constructor`, super["tag"]`literal key`, super[key as "tag"]`key`];
    this.name = "own";
  }
  tag(s: any): any {
    return "the child's own tag";
  }
  named(): any {
    return super.tag`a${1}b\t${2}`;
  }
  keys(): any {
    return [super["tag"]`x`, super[key as "tag"]`y`];
  }
  wrapped(): any {
    return [(super.tag)`x`, (super.tag as any)`y`, (super.tag!)`z`];
  }
  arrow(): any {
    return [1, 2].map((n) => super.tag`n${n}`);
  }
  get got(): any {
    return super.tag`getter`;
  }
  *gen(): any {
    yield super.tag`generator`;
  }
  async later(): Promise<any> {
    return super.tag`after ${await 5}`;
  }
  ordered(): any {
    return super[step("tag") as "tag"]`${step("one")}${step("two")}`;
  }
  static make(): any {
    return [super.tag`static${3}`, super[key as "tag"]`static key`];
  }
}
const c: any = new Child();
console.log(c.field);
console.log(c.computed);
console.log(c.late());
console.log(c.made.join("\n"));
console.log(c.named());
console.log(c.keys().join("\n"));
console.log(c.wrapped().join("\n"));
console.log(c.arrow().join("\n"));
console.log(c.got);
console.log([...c.gen()][0]);
console.log(c.ordered(), order.join());
console.log(Child.make().join("\n"));

const literal: any = {
  __proto__: { tag(s: any): any { return `${(this as any)?.id} ${s[0]}`; } },
  id: "literal",
  tag(): any {
    return [super.tag`object`, super[key as "tag"]`object key`];
  },
};
console.log(literal.tag().join("\n"));

// One template object per place, as with any tag.
class Same extends Parent {
  tag(s: any): any {
    return s;
  }
}
class Once extends Same {
  tag(): any {
    return super.tag`once`;
  }
}
const once: any = new Once();
console.log(once.tag() === once.tag(), Object.isFrozen(once.tag()), once.tag().raw[0]);

// A parent method that is missing, and one that is no function.
class Bad extends Parent {
  missing(): any {
    return (super.nothing as any)`x`;
  }
}
try {
  (new Bad() as any).missing();
} catch (e: any) {
  console.log(e.name);
}

// An escape that only a tagged template allows has no cooked text.
const parts = (s: any, ...v: any[]) => s;
const bad: any = parts`\unicode and ${1} \xerxes ${2}fine\n`;
console.log(typeof bad[0], bad[1], JSON.stringify(bad[2]), bad.length, bad.raw.join("|"));
console.log(bad[0] === undefined ? "no text" : bad[0].length);
console.log(parts`\u{110000}`[0], parts`\01`[0], parts`\u0041`[0]);
c.later().then((v: any) => console.log(v));
