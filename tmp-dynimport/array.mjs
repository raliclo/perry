
export class A extends Array { own(){} }
export class C extends Array { constructor(...a){ super(...a); this.k=1; } own(){} }
export class D extends A {}
export const K = class extends Array { own(){} };
export default class extends Array { own(){} }
const t=(X)=>typeof new X().push;
console.log('  inside', t(A), t(C), t(D), t(K));
