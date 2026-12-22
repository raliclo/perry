// A spread or native call evaluates its callee, receiver and `super` key before its
// arguments, also when an argument suspends. A spread that cannot be iterated throws
// before the arguments after it run.
const log: string[] = [];
function mark(name: string, value: any = name): any {
  log.push(name);
  return value;
}
function show(name: string, ...values: any[]): void {
  console.log(name, JSON.stringify(values), log.join(","));
  log.length = 0;
}
const list = (...items: any[]): any[] => items;
const holder: any = {
  tag: "holder",
  own(...items: any[]): any[] {
    return [this.tag, ...items];
  },
};
const getList = (): any => mark("getList", list);
const getHolder = (): any => mark("getHolder", holder);
const getArray = (): any[] => mark("getArray", [3]);
const getMap = (): Map<any, any> => mark("getMap", new Map());
const getText = (): string => mark("getText", "t-t");
class Base {
  static make(...items: any[]): any[] {
    return items;
  }
  join(...items: any[]): string {
    return items.join("+");
  }
}
class Derived extends Base {
  async spread(): Promise<string> {
    return super.join(...[mark("a")], await mark("b"));
  }
}
const base: any = { m(...items: any[]) { return items; } };
const object: any = {
  __proto__: base,
  async plain() { return super[mark("key", "m")](mark("a"), await mark("b")); },
  async spread() { return super[mark("key", "m")](...[mark("a")], await mark("b")); },
};

async function main(): Promise<void> {
  // `await 0`: nothing after the suspension is observable but the order before it.
  show("spread, callee call", getList()(...[mark("a")], await 0));
  show("spread, callee member", getHolder().own(...[mark("a")], await 0));
  show("spread, computed member", getHolder()[mark("key", "own")](...[mark("a")], await 0));
  show("native array", getArray().concat(mark("a"), await 0));
  show("native push", getArray().push(mark("a"), await 0));
  show("native map", getMap().set(mark("a"), await 0).size);
  show("native string", getText().replace(mark("a", "t"), await "u"));
  show("native spread", getArray().concat(...[mark("a")], await 0));
  show("callee and operand", getList()(...[mark("a")], await mark("b")));
  show("static", Base.make(mark("a"), await mark("b")));
  show("super spread", await new Derived().spread());
  show("object super", await object.plain());
  show("object super spread", await object.spread());

  // A spread that cannot be iterated throws where it stands.
  for (const [name, run] of [
    ["null call", async () => list(...(null as any), mark("after"), await 0)],
    ["null array", async () => [...(null as any), mark("after"), await 0]],
    ["undefined new", async () => new Base(...(undefined as any), mark("after"), await 0)],
    ["number call", async () => list(...(5 as any), mark("after"), await 0)],
    ["string call", async () => list(...("ab" as any), mark("after"), await 0)],
    ["array literal", async () => list(...[1, 2], mark("after"), await 0)],
  ] as [string, () => Promise<any>][]) {
    try {
      show(name, await run());
    } catch (error: any) {
      show(name, error.name);
    }
  }
}
main();
