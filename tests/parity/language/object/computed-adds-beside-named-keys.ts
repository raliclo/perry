// Keys added by computed name to a literal that also gets keys by plain name,
// as createElement of React builds its props.
function build(config: any, children: any, reserved: string[]): any {
  const props: any = {};
  for (const name in config) {
    if (reserved.includes(name)) continue;
    props[name] = config[name];
  }
  if (children !== undefined) props.children = children;
  return props;
}
const show = (value: any) => console.log(JSON.stringify(value), Object.keys(value).join());

show(build({ id: "a", className: "b" }, "text", []));
show(build({ children: 1, id: "a" }, 2, []));
show(build({ id: "a", children: 1, title: "t" }, undefined, []));
show(build({ id: "a", children: 1, title: "t" }, [3], ["children"]));
show(build({}, "only", []));
show(build({ 2: "two", b: 1, 1: "one" }, "c", []));
show(build({ _internal: 1, "#hash": 2, "data-x": 3 }, "c", []));

// Every object keeps its own values.
const many: any[] = [];
for (let i = 0; i < 300; i++) many.push(build({ id: i, ["k" + (i % 7)]: i, title: "t" + i }, i, []));
console.log(many.reduce((sum, p, i) => sum + (p.id === i && p["k" + (i % 7)] === i && p.children === i ? 1 : 0), 0));

// Deleted, read-only, frozen and inherited cases.
const dropped = build({ id: 1, title: 2 }, 3, []);
const key: string = ["id"][0];
delete dropped[key];
delete dropped.children;
dropped[key] = "again";
dropped.children = "last";
show(dropped);

for (const seal of [Object.freeze, Object.seal, Object.preventExtensions]) {
  const closed = seal(build({ id: 1 }, 2, []));
  try {
    closed["added" + seal.name.length] = 1;
    console.log("stored");
  } catch (error: any) {
    console.log(error.name, Object.keys(closed).join());
  }
}

const log: string[] = [];
const base = Object.defineProperty({}, "watched", { set(v) { log.push("set " + v); }, configurable: true });
const child: any = {};
Object.setPrototypeOf(child, base);
child["watch" + "ed"] = 5;
child["other" + ""] = 6;
child.children = 7;
console.log(log.join(), Object.keys(child).join());

const proto: any = {};
proto["__pro" + "to__"] = { inherited: 1 };
proto.children = 2;
console.log(proto.inherited, Object.keys(proto).join());
