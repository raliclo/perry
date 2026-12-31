import Stream from 'node:stream';
export class A extends Stream { own(){} }
export class C extends Stream { constructor(...a){ super(...a); this.k=1; } own(){} }
export class D extends A {}
export const K = class extends Stream { own(){} };
export default class extends Stream { own(){} }
const t=(X)=>typeof new X().pipe;
console.log('  inside', t(A), t(C), t(D), t(K));
