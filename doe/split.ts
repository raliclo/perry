// one read per step, by receiver kind; `any` receivers in an array of 64
const variant = process.argv[2]; const N = Number(process.argv[3] || "5000000");
class D { $L: string; $d: number; $y: number; constructor(v: number) { this.$L = "en"; this.$d = v; this.$y = v % 7; } }
(D.prototype as any).DB = 26; (D.prototype as any).DM = 67108863;
class E extends D { z: number; constructor(v: number) { super(v); this.z = v; } }
function F(this: any, v: number) { this.a = v; this.b = v; this.c = v; } (F as any).prototype.DB = 26;
const base = { DB: 26, m: 1 };
const mk = (f: (i: number) => any) => { const r: any[] = []; for (let i = 0; i < 64; i++) r.push(f(i)); return r; };
const cls = mk(i => new D(i)), sub = mk(i => new E(i)), fn = mk(i => new (F as any)(i)), lit = mk(i => ({ a: i, b: 1, DB: 26 })), cre = mk(i => { const o = Object.create(base); o.a = i; return o; }), nul = mk(i => { const o = Object.create(null); o.a = i; return o; });
// A prototype that got ten keys after its birth: most are kept outside the object.
class G { g = 1; } for (let i = 0; i < 10; i++) (G.prototype as any)["q" + i] = i + 1;
const late = mk(() => new G()), wide = mk(i => { const o: any = {}; for (let j = 0; j < 12; j++) o["w" + j] = i; return o; });
const V: Record<string, (n: number) => number> = {
  empty(n) { let a = 0; for (let i = 0; i < n; i++) { const o = cls[i & 63]; a += o ? 1 : 0; } return a; },
  own_cls(n) { let a = 0; for (let i = 0; i < n; i++) { const o = cls[i & 63]; a += o.$d === undefined ? 1 : 2; } return a; },
  own_lit(n) { let a = 0; for (let i = 0; i < n; i++) { const o = lit[i & 63]; a += o.DB === undefined ? 1 : 2; } return a; },
  abs_cls(n) { let a = 0; for (let i = 0; i < n; i++) { const o = cls[i & 63]; a += o.$u === undefined ? 1 : 2; } return a; },
  abs_sub(n) { let a = 0; for (let i = 0; i < n; i++) { const o = sub[i & 63]; a += o.$u === undefined ? 1 : 2; } return a; },
  abs_fn(n) { let a = 0; for (let i = 0; i < n; i++) { const o = fn[i & 63]; a += o.$u === undefined ? 1 : 2; } return a; },
  abs_lit(n) { let a = 0; for (let i = 0; i < n; i++) { const o = lit[i & 63]; a += o.$u === undefined ? 1 : 2; } return a; },
  abs_cre(n) { let a = 0; for (let i = 0; i < n; i++) { const o = cre[i & 63]; a += o.$u === undefined ? 1 : 2; } return a; },
  abs_nul(n) { let a = 0; for (let i = 0; i < n; i++) { const o = nul[i & 63]; a += o.$u === undefined ? 1 : 2; } return a; },
  inh_cls(n) { let a = 0; for (let i = 0; i < n; i++) { const o = cls[i & 63]; a += o.DB === undefined ? 1 : 2; } return a; },
  inh_sub(n) { let a = 0; for (let i = 0; i < n; i++) { const o = sub[i & 63]; a += o.DB === undefined ? 1 : 2; } return a; },
  inh_fn(n) { let a = 0; for (let i = 0; i < n; i++) { const o = fn[i & 63]; a += o.DB === undefined ? 1 : 2; } return a; },
  inh_cre(n) { let a = 0; for (let i = 0; i < n; i++) { const o = cre[i & 63]; a += o.DB === undefined ? 1 : 2; } return a; },
  inh_late(n) { let a = 0; for (let i = 0; i < n; i++) { const o = late[i & 63]; a += o.q7 === undefined ? 1 : 2; } return a; },
  abs_late(n) { let a = 0; for (let i = 0; i < n; i++) { const o = late[i & 63]; a += o.nope === undefined ? 1 : 2; } return a; },
  own_wide(n) { let a = 0; for (let i = 0; i < n; i++) { const o = wide[i & 63]; a += o.w9 === undefined ? 1 : 2; } return a; },
  abs_wide(n) { let a = 0; for (let i = 0; i < n; i++) { const o = wide[i & 63]; a += o.nope === undefined ? 1 : 2; } return a; },
  arith_own(n) { let a = 0; for (let i = 0; i < n; i++) { const o = lit[i & 63]; a = ((a + o.DB) % 67108864) & 67108863; } return a; },
};
if (variant === "list") console.log(Object.keys(V).join(" ")); else { const t0 = performance.now(); const cs = V[variant](N); console.log(`${variant} ${cs} ms=${(performance.now() - t0).toFixed(1)}`); }
