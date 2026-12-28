// new of classes of this module and of other modules (#17663)
import { Derived } from "./m/derived.ts";
import { Plain } from "./m/base.ts";
import { L3 } from "./m/l3.ts";
import { L7 } from "./m/l7.ts";
class LocalBase { a: any; constructor(x: number) { this.a = x; } }
class LocalDerived extends LocalBase { b: any; constructor(x: number) { super(x); this.b = x; } }
class LocalPlain { a: any; b: any; constructor(x: number) { this.a = x; this.b = x; } }
const v = process.argv[2], N = Number(process.argv[3]);
let keep: any = null, sum = 0;
function time(make: (i: number) => any) { for (let i = 0; i < N; i++) { const o = make(i & 1023); if ((i & 255) === 0) { keep = o; for (const k of Object.keys(o)) sum += o[k]; } } }
const t0 = performance.now();
if (v === "lp") time((i) => new LocalPlain(i));
if (v === "ip") time((i) => new Plain(i));
if (v === "ld") time((i) => new LocalDerived(i));
if (v === "id") time((i) => new Derived(i));
if (v === "i4") time((i) => new L3(i));
if (v === "i8") time((i) => new L7(i));
console.log(`checksum=${v}:${sum}:${JSON.stringify(keep)}:${keep.constructor.name} ms=${(performance.now() - t0).toFixed(3)}`);
