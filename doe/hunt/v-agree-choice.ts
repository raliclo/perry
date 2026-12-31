const show = (...v: any[]) => console.log(...v.map(String));
class A { a = 1; } class B { b = 1; } (A.prototype as any).DB = 26; (B.prototype as any).DB = 27; const never = process.argv.length > 40; const n = process.argv.length + 1;
const o: any = never ? new A() : new B(), p: any = never ? new B() : new A(); show(o.DB, p.DB);
