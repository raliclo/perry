// keep: DB $u
const show = (...v: any[]) => console.log(...v.map((x) => (Object.is(x, -0) ? "-0" : String(x))));
function D(this: any, v: number) { this.a = v; } (D as any).prototype.DB = 26;
const l: any[] = [new (D as any)(1)]; (D as any).prototype = { DB: 3, $u: 4 }; l.push(new (D as any)(2)); for (const o of l) show(o.DB, o.$u);
