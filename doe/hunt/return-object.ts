// keep: DB $u
const show = (...v: any[]) => console.log(...v.map((x) => (Object.is(x, -0) ? "-0" : String(x))));
class D { a = 1; constructor(o?: any) { if (o) return o; } } (D.prototype as any).DB = 26;
const l: any[] = [new D(), new D({ DB: 2, $u: 3 }), JSON.parse('{"DB":4,"$u":5}')]; for (const o of l) show(o.DB, o.$u);
