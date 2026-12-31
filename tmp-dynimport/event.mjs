
export class A extends Event { own(){} }
export class C extends Event { constructor(...a){ super(...a); this.k=1; } own(){} }
export class D extends A {}
export const K = class extends Event { own(){} };
export default class extends Event { own(){} }
const t=(X)=>typeof new X('m').preventDefault;
console.log('  inside', t(A), t(C), t(D), t(K));
