// keep: DB $u
const show = (...v: any[]) => console.log(...v.map((x) => (Object.is(x, -0) ? "-0" : String(x))));
class D { a: number; constructor(v: number) { this.a = v; } m() { return 1; } }
const make = (n: number) => { const l: any[] = []; for (let i = 0; i < n; i++) l.push(new D(i)); return l; };
class E extends D { z = 1; } class F extends E { $u = 7; }
(D.prototype as any).DB = 26; const l: any[] = [new D(1), new E(2), new F(3)]; const read = () => { for (const o of l) show(o.DB, o.$u); };
read(); (E.prototype as any).DB = 30; read();
