// fold: DB $u
const show = (...v: any[]) => console.log(...v.map((x) => (Object.is(x, -0) ? "-0" : String(x))));
class D { a: number; constructor(v: number) { this.a = v; } m() { return 1; } }
const make = (n: number) => { const l: any[] = []; for (let i = 0; i < n; i++) l.push(new D(i)); return l; };
(D.prototype as any).DB = 26; const l = make(4);
for (let i = 0; i < 6; i++) { const o = l[i]; try { show(o.$u); } catch (e: any) { show(e.name); } try { show(o.DB + 1); } catch (e: any) { show(e.name); } }
let n = 0; const next = () => { n++; return l[n]; };
try { for (;;) { next().DB; } } catch (e: any) { show(e.name, n); }
