import {AsyncResource} from 'node:async_hooks';
export class A extends AsyncResource { own(){} }
export class C extends AsyncResource { constructor(...a){ super(...a); this.k=1; } own(){} }
export class D extends A {}
export const K = class extends AsyncResource { own(){} };
export default class extends AsyncResource { own(){} }
const t=(X)=>typeof new X('x').runInAsyncScope;
console.log('  inside', t(A), t(C), t(D), t(K));
