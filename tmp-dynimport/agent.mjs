import {Agent} from 'node:http';
export class A extends Agent { own(){} }
export class C extends Agent { constructor(...a){ super(...a); this.k=1; } own(){} }
export class D extends A {}
export const K = class extends Agent { own(){} };
export default class extends Agent { own(){} }
const t=(X)=>typeof new X().destroy;
console.log('  inside', t(A), t(C), t(D), t(K));
