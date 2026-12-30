const variant = process.argv[2]; const N = Number(process.argv[3]);
function W(this: any, t: number) { this.t = t; }
W.prototype.valueOf = function (this: any) { return this.t; };
class K { t: number; constructor(t: number) { this.t = t; } valueOf() { return this.t; } }
class S { t: number; constructor(t: number) { this.t = t; } toString() { return "s" + (this.t & 7); } }
class Y { t: number; constructor(t: number) { this.t = t; } [Symbol.toPrimitive](h: string) { return this.t; } }
const mk = (f: (i: number) => any) => { const r: any[] = []; for (let i = 0; i < 64; i++) r.push(f(i)); return r; };
const ws = mk(i => new (W as any)(i * 1000)), ks = mk(i => new K(i * 1000)), ss = mk(i => new S(i)), ys = mk(i => new Y(i * 1000));
const os = mk(i => ({ t: i * 1000, valueOf() { return this.t; } }));
const ts = mk(i => ({ t: i, toString() { return "s" + (this.t & 7); } }));
const ps = mk(i => ({ t: i }));
const as = mk(i => [i]);
const ds = mk(i => new Date(1700000000000 + i * 1000));
function run(n: number): number {
  let s = 0;
  switch (variant) {
    case "fn_lt_sub": { const b = ws[31]; for (let i = 0; i < n; i++) { const a: any = ws[i & 63]; s += (a < b ? 1 : 0) + (a - b); } break; }
    case "fn_explicit": { const b = ws[31]; for (let i = 0; i < n; i++) { const a: any = ws[i & 63]; s += (a.valueOf() < b.valueOf() ? 1 : 0) + (a.valueOf() - b.valueOf()); } break; }
    case "class_lt_sub": { const b = ks[31]; for (let i = 0; i < n; i++) { const a: any = ks[i & 63]; s += (a < b ? 1 : 0) + (a - b); } break; }
    case "own_lt_sub": { const b = os[31]; for (let i = 0; i < n; i++) { const a: any = os[i & 63]; s += (a < b ? 1 : 0) + (a - b); } break; }
    case "symbol_lt_sub": { const b = ys[31]; for (let i = 0; i < n; i++) { const a: any = ys[i & 63]; s += (a < b ? 1 : 0) + (a - b); } break; }
    case "own_add": for (let i = 0; i < n; i++) { const a: any = os[i & 63]; s += (a + 1) as any; } break;
    case "date_pos": for (let i = 0; i < n; i++) { const d: any = ds[i & 63]; s += +d - 1700000000000; } break;
    case "date_sub": { const e: any = ds[31]; for (let i = 0; i < n; i++) { const d: any = ds[i & 63]; s += d - e; } break; }
    case "date_lt": { const e: any = ds[31]; for (let i = 0; i < n; i++) { const d: any = ds[i & 63]; s += d < e ? 1 : 0; } break; }
    case "date_getTime": for (let i = 0; i < n; i++) { const d: any = ds[i & 63]; s += d.getTime() - 1700000000000; } break;
    case "tpl_class": for (let i = 0; i < n; i++) { const a: any = ss[i & 63]; s += `${a}!`.length; } break;
    case "tpl_own": for (let i = 0; i < n; i++) { const a: any = ts[i & 63]; s += `${a}!`.length; } break;
    case "tpl_plain": for (let i = 0; i < n; i++) { const a: any = ps[i & 63]; s += `${a}!`.length; } break;
    case "string_class": for (let i = 0; i < n; i++) { const a: any = ss[i & 63]; s += String(a).length; } break;
    case "eq_number": for (let i = 0; i < n; i++) { const a: any = ks[i & 63]; s += a == (5000 as any) ? 1 : 0; } break;
    case "number_call": for (let i = 0; i < n; i++) { const a: any = ks[i & 63]; s += Number(a); } break;
    case "array_sub": for (let i = 0; i < n; i++) { const a: any = as[i & 63]; s += a - 1; } break;
    case "num_sub": { const x: any[] = mk(i => i + 0.5); for (let i = 0; i < n; i++) { const a: any = x[i & 63]; s += (a < 9 ? 1 : 0) + (a - 1); } break; }
  }
  return s;
}
run(1000); const t0 = performance.now(); const cs = run(N);
console.log(`${variant} ${cs} ${(performance.now() - t0).toFixed(2)}`);
