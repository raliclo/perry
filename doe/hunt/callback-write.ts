// keep: DB $u
const show = (...v: any[]) => console.log(...v.map((x) => (Object.is(x, -0) ? "-0" : String(x))));
class D { a: number; constructor(v: number) { this.a = v; } m() { return 1; } }
const make = (n: number) => { const l: any[] = []; for (let i = 0; i < n; i++) l.push(new D(i)); return l; };
(D.prototype as any).DB = 26; const l = make(3); const read = () => { for (const o of l) show(o.DB, o.$u); };
read(); [1, 2].forEach((v) => { (D.prototype as any).DB = v; (D.prototype as any).$u = v; read(); });
setTimeout(() => { (D.prototype as any).DB = 40; read(); }, 1);
