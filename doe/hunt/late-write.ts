// keep: DB $u
const show = (...v: any[]) => console.log(...v.map((x) => (Object.is(x, -0) ? "-0" : String(x))));
class D { a: number; constructor(v: number) { this.a = v; } m() { return 1; } }
const make = (n: number) => { const l: any[] = []; for (let i = 0; i < n; i++) l.push(new D(i)); return l; };
const l = make(4); const read = () => { for (const o of l) show(o.DB, o.$u); };
read(); (D.prototype as any).DB = 26; read(); (D.prototype as any).$u = 5; read();
