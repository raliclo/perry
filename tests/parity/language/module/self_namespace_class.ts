import * as self from "./self_namespace_class.ts";
export class K { a = 1; m() { return this.a + 1; } }
export class K2 extends K { b = 2; }
const k = new self.K();
const k2 = new self.K2();
console.log(typeof self.K, self.K === K, k instanceof K, k.m(), Object.keys(k2).join(","), k2 instanceof self.K, new K2().b);
