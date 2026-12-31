
export class A extends Promise { own(){} }
export class C extends Promise { constructor(...a){ super(...a); this.k=1; } own(){} }
export class D extends A {}
export const K = class extends Promise { own(){} };
export default class extends Promise { own(){} }
const t=(X)=>typeof new X(()=>{}).then;
console.log('  inside', t(A), t(C), t(D), t(K));
