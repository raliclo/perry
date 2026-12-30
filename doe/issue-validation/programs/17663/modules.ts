import { Derived } from "./m/derived.ts";
import { Plain } from "./m/base.ts";
class LocalBase { a: any; constructor(x: number) { this.a = x; } }
class LocalDerived extends LocalBase { b: any; constructor(x: number) { super(x); this.b = x; } }
class LocalPlain { a: any; b: any; constructor(x: number) { this.a = x; this.b = x; } }
const N = 4000000;
let keep: any = null;
function time(name: string, make: (i: number) => any) {
  let best = Infinity;
  for (let round = 0; round < 7; round++) {
    const t = performance.now();
    for (let i = 0; i < N; i++) { const o = make(i & 1023); if ((i & 4095) === 0) keep = o; }
    best = Math.min(best, performance.now() - t);
  }
  console.log(`${name}: ${((best * 1e6) / N).toFixed(1)} ns`);
}
time("no parent, same module   ", (i) => new LocalPlain(i));
time("no parent, other module  ", (i) => new Plain(i));
time("with parent, same module ", (i) => new LocalDerived(i));
time("with parent, own modules ", (i) => new Derived(i));
if (keep.b === undefined) console.log("bad");
