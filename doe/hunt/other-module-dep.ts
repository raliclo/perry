export class D { a: number; constructor(v: number) { this.a = v; } m() { return 1; } }
(D.prototype as any).DB = 26;
export function change(v: number) { (D.prototype as any).DB = v; (D.prototype as any).$u = v; }
