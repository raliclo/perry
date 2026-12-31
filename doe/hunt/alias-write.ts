// keep: DB $u
const show = (...v: any[]) => console.log(...v.map((x) => (Object.is(x, -0) ? "-0" : String(x))));
class D { a: number; constructor(v: number) { this.a = v; } m() { return 1; } }
const make = (n: number) => { const l: any[] = []; for (let i = 0; i < n; i++) l.push(new D(i)); return l; };
const p: any = D.prototype; const box = { p }; const l = make(3); const read = () => { for (const o of l) show(o.DB, o.$u); };
p.DB = 26; read(); box.p.DB = 27; Object.getPrototypeOf(l[0]).$u = 1; read(); l[1].constructor.prototype.DB = 28; read();
