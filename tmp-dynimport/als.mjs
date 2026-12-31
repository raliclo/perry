import {AsyncLocalStorage} from 'node:async_hooks';
export class A extends AsyncLocalStorage { own(){} }
export class C extends AsyncLocalStorage { constructor(...a){ super(...a); this.k=1; } own(){} }
export class D extends A {}
export const K = class extends AsyncLocalStorage { own(){} };
export default class extends AsyncLocalStorage { own(){} }
const t=(X)=>typeof new X().run;
console.log('  inside', t(A), t(C), t(D), t(K));
