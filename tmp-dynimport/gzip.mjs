import {Gzip} from 'node:zlib';
export class A extends Gzip { own(){} }
export class C extends Gzip { constructor(...a){ super(...a); this.k=1; } own(){} }
export class D extends A {}
export const K = class extends Gzip { own(){} };
export default class extends Gzip { own(){} }
const t=(X)=>typeof new X().write;
console.log('  inside', t(A), t(C), t(D), t(K));
