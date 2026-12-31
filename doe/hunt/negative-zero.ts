// keep: Z
const show = (...v: any[]) => console.log(...v.map((x) => (Object.is(x, -0) ? "-0" : String(x))));
class D { a: number; constructor(v: number) { this.a = v; } m() { return 1; } }
const make = (n: number) => { const l: any[] = []; for (let i = 0; i < n; i++) l.push(new D(i)); return l; };
(D.prototype as any).Z = -0; (D.prototype as any).H = 0.5; (D.prototype as any).N = NaN; (D.prototype as any).S = "s"; (D.prototype as any).B = 9007199254740991;
const l = make(2); for (const o of l) show(o.Z, 1 / o.Z, o.H, o.N, o.S, o.B, o.B + 1);
