// Sites that see several layouts, and prototypes that change: one read per step.
const variant = process.argv[2]; const N = Number(process.argv[3] || "3000000");
const proto: any = { up: 7 };
const born = (shapes: number) => { const r: any[] = []; for (let i = 0; i < 64; i++) { const o = Object.create(proto); o["s" + (i % shapes)] = i; o.own = 1; r.push(o); } return r; };
const two = born(2), four = born(4), many = born(64);
const churn: any = { up: 1 }; const under: any[] = []; for (let i = 0; i < 64; i++) { const o = Object.create(churn); o.a = i; under.push(o); }
class P { x: number; constructor(x: number) { this.x = x; } } (P.prototype as any).up = 3;
let sink: any = null;
const V: Record<string, (n: number) => number> = {
  own_two(n) { let a = 0; for (let i = 0; i < n; i++) { const o = two[i & 63]; a += o.own === undefined ? 1 : 2; } return a; },
  abs_two(n) { let a = 0; for (let i = 0; i < n; i++) { const o = two[i & 63]; a += o.nope === undefined ? 1 : 2; } return a; },
  inh_two(n) { let a = 0; for (let i = 0; i < n; i++) { const o = two[i & 63]; a += o.up === undefined ? 1 : 2; } return a; },
  own_four(n) { let a = 0; for (let i = 0; i < n; i++) { const o = four[i & 63]; a += o.own === undefined ? 1 : 2; } return a; },
  inh_four(n) { let a = 0; for (let i = 0; i < n; i++) { const o = four[i & 63]; a += o.up === undefined ? 1 : 2; } return a; },
  own_many(n) { let a = 0; for (let i = 0; i < n; i++) { const o = many[i & 63]; a += o.own === undefined ? 1 : 2; } return a; },
  abs_many(n) { let a = 0; for (let i = 0; i < n; i++) { const o = many[i & 63]; a += o.nope === undefined ? 1 : 2; } return a; },
  inh_many(n) { let a = 0; for (let i = 0; i < n; i++) { const o = many[i & 63]; a += o.up === undefined ? 1 : 2; } return a; },
  // The prototype's value is stored before each read.
  stored(n) { let a = 0; for (let i = 0; i < n; i++) { churn.up = i & 7; a += under[i & 63].up; } return a; },
  // The prototype gets and loses a key every 16 reads: each change voids what was kept.
  changed(n) { let a = 0; for (let i = 0; i < n; i++) { if ((i & 15) === 0) { if (i & 16) delete churn.t; else churn.t = 1; } a += under[i & 63].up; } return a; },
  // Each step makes objects, so collections run between the reads.
  garbage(n) { let a = 0; for (let i = 0; i < n; i++) { const o: any = new P(i); sink = [o, i]; a += o.up + (o.nope === undefined ? 1 : 0); } return a + (sink ? 1 : 0); },
};
const t0 = performance.now(); const cs = V[variant](N); console.log(`${variant} ${cs} ms=${(performance.now() - t0).toFixed(1)}`);
