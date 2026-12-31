import http from 'node:http';
export class A extends http.Server { own(){} }
export class C extends http.Server { constructor(...a){ super(...a); this.k=1; } own(){} }
export class D extends A {}
export const K = class extends http.Server { own(){} };
export default class extends http.Server { own(){} }
const t=(X)=>typeof new X().listen;
console.log('  inside', t(A), t(C), t(D), t(K));
