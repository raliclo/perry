// `Reflect.construct(C, [...])` constructs the class that `C` names at the
// call, also when another scope has a class of the same name.
const first = () => {
  class P {
    from = "first";
    target: boolean;
    constructor() {
      this.target = new.target === P;
    }
  }
  return Reflect.construct(P, []);
};
const second = (...values: number[]) => {
  class P {
    values: number[];
    constructor(...values: number[]) {
      this.values = values;
    }
  }
  return [Reflect.construct(P, [1, 2]), Reflect.construct(P, [0, ...values]), Reflect.construct(P, [, 3] as any)];
};
const captured = (from: string) => {
  class P {
    from: string;
    constructor() {
      this.from = from;
    }
  }
  return () => Reflect.construct(P, []);
};
const parameter = (P: any) => Reflect.construct(P, ["x"]);
class Q {
  own = true;
}

console.log(first());
console.log(...second(5, 6));
console.log(captured("a")(), captured("b")());
console.log(Reflect.construct(Q, []));
const shadow = (Q: any) => Reflect.construct(Q, ["x"]);
console.log(shadow(String) instanceof String, parameter(Array));
