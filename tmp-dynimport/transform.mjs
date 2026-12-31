import {Transform} from 'node:stream';
export class A extends Transform { own(){} }
export class C extends Transform { constructor(...a){ super(...a); this.k=1; } own(){} }
export class D extends A {}
export const K = class extends Transform { own(){} };
export default class extends Transform { own(){} }
const t=(X)=>typeof new X().on;
console.log('  inside', t(A), t(C), t(D), t(K));
