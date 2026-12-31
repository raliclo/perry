// keep: DB $u
const show = (...v: any[]) => console.log(...v.map((x) => (Object.is(x, -0) ? "-0" : String(x))));
class D { a: number; constructor(v: number) { this.a = v; } m() { return 1; } }
const make = (n: number) => { const l: any[] = []; for (let i = 0; i < n; i++) l.push(new D(i)); return l; };
(D.prototype as any).DB = 26; const l = make(3); const read = () => { for (const o of l) show(o.DB, o.$u); };
read(); Reflect.set(D.prototype, "$u", 2); Reflect.defineProperty(D.prototype, "DB", { value: 3 }); read();
