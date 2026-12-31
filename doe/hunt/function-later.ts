// keep: DB $u
const show = (...v: any[]) => console.log(...v.map((x) => (Object.is(x, -0) ? "-0" : String(x))));
function D(this: any, v: number) { this.a = v; if (v > 1) (D as any).prototype.$u = v; } (D as any).prototype.DB = 26;
const l: any[] = []; for (let i = 0; i < 4; i++) { l.push(new (D as any)(i)); for (const o of l) show(o.DB, o.$u); } (D as any).prototype.DB++; show(l[0].DB);
