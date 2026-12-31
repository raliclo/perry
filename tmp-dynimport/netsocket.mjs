import {Socket} from 'node:net';
export class A extends Socket { own(){} }
export class C extends Socket { constructor(...a){ super(...a); this.k=1; } own(){} }
export class D extends A {}
export const K = class extends Socket { own(){} };
export default class extends Socket { own(){} }
const t=(X)=>typeof new X().connect;
console.log('  inside', t(A), t(C), t(D), t(K));
