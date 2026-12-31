import {EventEmitter} from 'node:events';
export class A extends EventEmitter { own(){} }
export class C extends EventEmitter { constructor(...a){ super(...a); this.k=1; } own(){} }
export class D extends A {}
export const K = class extends EventEmitter { own(){} };
export default class extends EventEmitter { own(){} }
const t=(X)=>typeof new X().on;
console.log('  inside', t(A), t(C), t(D), t(K));
