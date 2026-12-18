// #10598: a method call on an untyped receiver whose name resolves to an
// accessor on the class prototype. The getter throws; the caller's `this`
// (and the receiver seen by later calls) must be unchanged after the catch.
// The runtime site the issue asked about (handle_methods' prototype-walk
// accessor dispatch with an IMPLICIT_THIS save/restore) was removed by
// 4bc2690cb3 (#11637) and b267ed1c29; this pins the observable contract.
class Base {}
Object.defineProperty(Base.prototype, "boom", {
  get(): any {
    throw new Error("boom getter threw");
  },
  configurable: true,
});
Object.defineProperty(Base.prototype, "who", {
  get(this: any): any {
    const self = this;
    return () => self.tag;
  },
  configurable: true,
});
class Inner extends Base {
  tag = "INNER";
}
function launder(x: unknown): any {
  return x;
}
const inner: any = launder(new Inner());

class Outer {
  tag: string;
  constructor(tag: string) {
    this.tag = tag;
  }
  run(this: any): string {
    let caught = "none";
    try {
      inner.boom();
    } catch (e) {
      caught = (e as Error).message;
    }
    return this.tag + " " + caught;
  }
  nested(this: any): string {
    const parts: string[] = [];
    for (let i = 0; i < 3; i++) {
      try {
        inner.boom();
      } catch (e) {
        parts.push(this.tag + ":" + inner.who());
      }
    }
    return parts.join(",");
  }
}

const outer = new Outer("OUTER");
console.log(outer.run());
console.log(outer.nested());
for (let i = 0; i < 2000; i++) outer.run();
console.log(outer.run());
console.log(inner.who());
const k = "boom";
try {
  inner[k]();
} catch (e) {
  console.log("computed:", (e as Error).message, outer.tag);
}
