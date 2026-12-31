const show = (...v: any[]) => console.log(...v.map(String));
class A { a = 1; } class B { b = 1; } (A.prototype as any).DB = 26; (B.prototype as any).DB = 27; const never = process.argv.length > 40; const n = process.argv.length + 1;
function read(o: any, d: number): any { return d ? read(o, d - 1) : o.DB; } for (let i = 0; i < n; i++) show(read(i & 1 ? new B() : new A(), i));
