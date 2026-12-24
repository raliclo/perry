// #18072: a hook's `options.stylize(text, key)` calls a function the program
// stored on `inspect.styles` and reads what it stored on `inspect.colors`. What
// that code writes must be seen by the program afterwards.
import * as util from "node:util";
import { inspect } from "node:util";

const tables: any = inspect;
const box = (key: string) => ({ [inspect.custom]: (_d: any, o: any) => o.stylize("1", key) });
const show = (key: string) => JSON.stringify(inspect(box(key), { colors: true }));

let a: any = { v: 1 };
let count: any = 1;
tables.styles.member = (text: string) => {
  count = "changed";
  a = [7, 8];
  return "<" + text + ">";
};
console.log("member", show("member"), count + 1, a.v, a.length);

let b: any = { v: 1 };
Object.assign((util.inspect as any).styles, {
  assigned: (text: string) => {
    b = [7, 8];
    return "(" + text + ")";
  },
});
console.log("Object.assign", show("assigned"), b.v, b.length);

let c: any = { v: 1 };
Object.defineProperty(tables.styles, "getter", {
  configurable: true,
  get() {
    c = [7, 8];
    return "red";
  },
});
console.log("getter", show("getter"), c.v, c.length);

let d: any = { v: 1 };
Object.defineProperty(tables.colors, "mine", {
  configurable: true,
  get() {
    d = [7, 8];
    return [1, 2];
  },
});
tables.styles.color = "mine";
console.log("getter of a colour", show("color"), d.v, d.length);

let e: any = { v: 1 };
tables.colors.pair = {
  get 0() {
    e = [7, 8];
    return 3;
  },
  1: 4,
};
tables.styles.pair = "pair";
console.log("getter of a code", show("pair"), e.v, e.length);

let f: any = { v: 1 };
const { styles } = tables;
styles[["com", "puted"].join("")] = function (text: string) {
  f = [7, 8];
  return "[" + text + "]";
};
console.log("computed key", show("computed"), f.v, f.length);

let g: any = { v: 1 };
Object.setPrototypeOf(tables.styles, {
  inherited: (text: string) => {
    g = [7, 8];
    return "{" + text + "}";
  },
});
console.log("prototype of the table", show("inherited"), g.v, g.length);
