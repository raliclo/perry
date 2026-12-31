// fold: DB $u
const show = (...v: any[]) => console.log(...v.map((x) => (Object.is(x, -0) ? "-0" : String(x))));
function D(this: any, v: number) { this.a = v; } (D as any).prototype.m = function () { return 1; }; (D as any).prototype.DB = 26;
const l: any[] = []; for (let i = 0; i < 4; i++) l.push(new (D as any)(i));
let t = 0; for (let i = 0; i < 8; i++) { const o = l[i & 3]; t += o.DB + (o.$u === undefined ? 1 : 2); }
show(t);
