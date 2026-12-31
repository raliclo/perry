const show = (...v: any[]) => console.log(...v.map(String));
class A { a = 1; } class B { b = 1; } (A.prototype as any).DB = 26; (B.prototype as any).DB = 27; const never = process.argv.length > 40; const n = process.argv.length + 1;
const l: any[] = []; for (let i = 0; i < n; i++) l.push(i & 1 ? "text" : new A()); for (const o of l) show(o.DB);
