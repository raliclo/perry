import { Base } from "./base.ts";
export class Derived extends Base { b: any; constructor(x: number) { super(x); this.b = x; } }
