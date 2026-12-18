// #17151: an own `[util.inspect.custom]` hook runs with `this` = the value, and a hook on a prototype runs for instances.
import * as util from "node:util";

console.log(util.inspect({ tag: 1, [util.inspect.custom]() { return String((this as any).tag); } }));

class D {
  n = 2;
}
(D.prototype as any)[util.inspect.custom] = function (this: any) { return `DH${this.n}`; };
console.log(util.inspect(new D()));
console.log(util.inspect([new D()]));

const proto = { [util.inspect.custom](this: any) { return `P${this.v}`; } };
const child = Object.create(proto);
child.v = 3;
console.log(util.inspect(child));
console.log(util.inspect(proto));

const params = new URLSearchParams("a=1");
console.log(util.inspect(params));
