
export class A extends Uint8Array { own(){} }
export class C extends Uint8Array { constructor(...a){ super(...a); this.k=1; } own(){} }
export class D extends A {}
export const K = class extends Uint8Array { own(){} };
export default class extends Uint8Array { own(){} }
const t=(X)=>typeof new X(2).fill;
console.log('  inside', t(A), t(C), t(D), t(K));
