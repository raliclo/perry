
export class A extends RegExp { own(){} }
export class C extends RegExp { constructor(...a){ super(...a); this.k=1; } own(){} }
export class D extends A {}
export const K = class extends RegExp { own(){} };
export default class extends RegExp { own(){} }
const t=(X)=>typeof new X('a').test;
console.log('  inside', t(A), t(C), t(D), t(K));
