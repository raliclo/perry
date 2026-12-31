
export class A extends EventTarget { own(){} }
export class C extends EventTarget { constructor(...a){ super(...a); this.k=1; } own(){} }
export class D extends A {}
export const K = class extends EventTarget { own(){} };
export default class extends EventTarget { own(){} }
const t=(X)=>typeof new X().addEventListener;
console.log('  inside', t(A), t(C), t(D), t(K));
