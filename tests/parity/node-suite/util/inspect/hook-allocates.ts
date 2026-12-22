// A nested custom inspect hook that allocates does not disturb the properties printed after it.
import { inspect } from "node:util";

class Churn {
  id: number;
  constructor(id: number) {
    this.id = id;
  }
  [inspect.custom]() {
    let kept: any[] = [];
    for (let i = 0; i < 200_000; i++) kept = i % 1000 ? kept.concat({ i }).slice(-4) : [];
    return `Churn ${this.id} ${kept.length}`;
  }
}

function build() {
  const o: any = {};
  for (let i = 0; i < 4; i++) {
    o["churn" + i] = new Churn(i);
    o["text" + i] = "value " + i;
    o["nested" + i] = { list: [i, i + 1], name: "n" + i };
  }
  o[2] = new Churn(20);
  o[7] = "seven" + o.text1;
  Object.defineProperty(o, "getter", { get: () => 1, enumerable: true });
  o[Symbol("churn")] = new Churn(30);
  o[Symbol("last")] = { last: "last " + o.text0 };
  return o;
}

for (let round = 0; round < 3; round++) console.log(inspect(build()));
console.log({ outer: build() });
