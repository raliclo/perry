// keep: DB
const show = (...v: any[]) => console.log(...v.map((x) => (Object.is(x, -0) ? "-0" : String(x))));
class D { a: number; constructor(v: number) { this.a = v; } m() { return 1; } }
const make = (n: number) => { const l: any[] = []; for (let i = 0; i < n; i++) l.push(new D(i)); return l; };
const l = make(2); Object.freeze(D.prototype); try { (D.prototype as any).DB = 26; } catch (e: any) { show(e.name); }
for (const o of l) show(o.DB);
