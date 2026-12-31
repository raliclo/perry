// any: frozen after the stores
const show = (...v: any[]) => console.log(...v.map((x) => (Object.is(x, -0) ? "-0" : String(x))));
class D { a: number; constructor(v: number) { this.a = v; } m() { return 1; } }
const make = (n: number) => { const l: any[] = []; for (let i = 0; i < n; i++) l.push(new D(i)); return l; };
(D.prototype as any).DB = 26; const l = make(4); Object.freeze(D.prototype); for (const o of l) Object.freeze(o);
let t = 0; for (let i = 0; i < 8; i++) { const o = l[i & 3]; t += o.DB + (o.$u === undefined ? 1 : 2); }
show(t);
for (const o of l) { try { o.a = 9; } catch { show("no"); } }
show(l[0].a, l[1].DB, l[2].$u);
