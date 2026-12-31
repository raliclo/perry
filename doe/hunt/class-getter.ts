// keep: DB
const show = (...v: any[]) => console.log(...v.map((x) => (Object.is(x, -0) ? "-0" : String(x))));
let n = 0; class D { a: number; constructor(v: number) { this.a = v; } get DB() { return ++n; } }
const l: any[] = [new D(1), new D(2)]; for (const o of l) show(o.DB, o.DB);
