
export class A extends Error { own(){} }
export class C extends Error { constructor(...a){ super(...a); this.k=1; } own(){} }
export class D extends A {}
export const K = class extends Error { own(){} };
export default class extends Error { own(){} }
const t=(X)=>typeof new X('m').stack;
console.log('  inside', t(A), t(C), t(D), t(K));
