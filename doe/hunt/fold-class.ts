// fold: DB $u
const show = (...v: any[]) => console.log(...v.map((x) => (Object.is(x, -0) ? "-0" : String(x))));
class D { a: number; constructor(v: number) { this.a = v; } m() { return 1; } }
const make = (n: number) => { const l: any[] = []; for (let i = 0; i < n; i++) l.push(new D(i)); return l; };
(D.prototype as any).DB = 26;
const l = make(4); let t = 0;
for (let i = 0; i < 8; i++) { const o = l[i & 3]; t += o.DB + (o.$u === undefined ? 1 : 2); }
show(t);
