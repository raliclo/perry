export class Plain { a = 1; b = 2; ab() { return this.a + this.b; } }
export class First { [Symbol.toStringTag] = "Tag"; a = 1; b = 2; ab() { return this.a + this.b; } }
export class Mid { a = 1; [Symbol.toStringTag] = "Tag"; b = 2; ab() { return this.a + this.b; } }
export class Last { a = 1; b = 2; [Symbol.toStringTag] = "Tag"; ab() { return this.a + this.b; } }
export class Reg { a = 1; [Symbol.for("re11")] = 7; b = 2; ab() { return this.a + this.b; } }
export class Str { a = 1; ["k" + 1] = "dyn"; b = 2; ab() { return this.a + this.b; } }
export class StrLast { a = 1; b = 2; ["k" + 1] = "dyn"; ab() { return this.a + this.b; } }
export class Sub extends Mid { c = 3; abc() { return this.a + this.b + this.c; } }
