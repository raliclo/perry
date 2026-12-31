// keep: DB
const show = (...v: any[]) => console.log(...v.map((x) => (Object.is(x, -0) ? "-0" : String(x))));
const l: any[] = []; class D { a: number; constructor(v: number) { this.a = v; l.push(this); show((this as any).DB); } }
new D(1); early(); (D.prototype as any).DB = 26; new D(2); early(); function early() { for (const o of l) show(o.DB); }
