
export class A extends Map { own(){} }
export class C extends Map { constructor(...a){ super(...a); this.k=1; } own(){} }
export class D extends A {}
export const K = class extends Map { own(){} };
export default class extends Map { own(){} }
const t=(X)=>typeof new X().set;
console.log('  inside', t(A), t(C), t(D), t(K));
