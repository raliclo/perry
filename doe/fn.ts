const variant = process.argv[2]; const N = Number(process.argv[3]);
function E(this: any) { }
class KE { }
function P(this: any, a: number, b: number) { this.a = a; this.b = b; }
P.prototype.sum = function (this: any) { return this.a + this.b; };
class KP { a: number; b: number; constructor(a: number, b: number) { this.a = a; this.b = b; } sum() { return this.a + this.b; } }
function clone() {
  function Dec(this: any, v: number): any { const x = this; if (!(x instanceof Dec)) return new (Dec as any)(v); x.constructor = Dec; x.d = v; }
  Dec.prototype.plus = function (this: any, y: number) { const Ctor = this.constructor; return new Ctor((this.d + y) % 1000003); };
  return Dec;
}
const D: any = clone();
class C { d: number; constructor(v: number) { this.d = v; } plus(y: number) { return new C((this.d + y) % 1000003); } }
const fe: any = new (E as any)(); const ke: any = new KE(); const keep: any[] = new Array(1024);
const table: any = { E, P, KE, KP };
function run(n: number): number {
  let s = 0;
  switch (variant) {
    case "new_fn_empty": for (let i = 0; i < n; i++) { keep[i & 1023] = new (E as any)(); s += 1; } break;
    case "new_class_empty": for (let i = 0; i < n; i++) { keep[i & 1023] = new KE(); s += 1; } break;
    case "new_fn_two": for (let i = 0; i < n; i++) { const o = new (P as any)(i, 1); keep[i & 1023] = o; s += o.a; } break;
    case "new_class_two": for (let i = 0; i < n; i++) { const o = new KP(i, 1); keep[i & 1023] = o; s += o.a; } break;
    case "new_fn_value": { const F = table["P" + (n > 0 ? "" : "x")]; for (let i = 0; i < n; i++) { const o = new F(i, 1); keep[i & 1023] = o; s += o.a; } break; }
    case "instanceof_fn": for (let i = 0; i < n; i++) s += fe instanceof E ? 1 : 0; break;
    case "instanceof_fn_miss": for (let i = 0; i < n; i++) s += fe instanceof P ? 1 : 2; break;
    case "instanceof_fn_value": { const F = table["E" + (n > 0 ? "" : "x")]; for (let i = 0; i < n; i++) s += fe instanceof F ? 1 : 0; break; }
    case "instanceof_class": for (let i = 0; i < n; i++) s += ke instanceof KE ? 1 : 0; break;
    case "method_fn": { const o = new (P as any)(1, 2); keep[0] = o; for (let i = 0; i < n; i++) s += keep[0].sum(); break; }
    case "decimal_fn": { let x = new D(1); for (let i = 0; i < n; i++) x = x.plus(i); s = x.d; break; }
    case "decimal_class": { let x = new C(1); for (let i = 0; i < n; i++) x = x.plus(i); s = x.d; break; }
    case "issue_mix": for (let i = 0; i < n; i++) { const o = new (P as any)(i, 1); if (o instanceof (P as any)) s += o.sum(); } break;
  }
  return s;
}
run(1000); const t0 = performance.now(); const cs = run(N);
console.log(`${variant} ${cs} ${(performance.now() - t0).toFixed(2)}`);
