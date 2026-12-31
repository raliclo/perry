import {EventEmitterAsyncResource} from 'node:events';
export class A extends EventEmitterAsyncResource { own(){} }
export class C extends EventEmitterAsyncResource { constructor(...a){ super(...a); this.k=1; } own(){} }
export class D extends A {}
export const K = class extends EventEmitterAsyncResource { own(){} };
export default class extends EventEmitterAsyncResource { own(){} }
const t=(X)=>typeof new X({name:'x'}).on;
console.log('  inside', t(A), t(C), t(D), t(K));
