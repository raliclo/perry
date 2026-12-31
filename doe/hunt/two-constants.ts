// keep: DB
const show = (...v: any[]) => console.log(...v.map((x) => (Object.is(x, -0) ? "-0" : String(x))));
class A { a = 1; } class B { b = 1; } (A.prototype as any).DB = 26; (B.prototype as any).DB = 27;
const l: any[] = [new A(), new B()]; for (let i = 0; i < 4; i++) show(l[i & 1].DB);
