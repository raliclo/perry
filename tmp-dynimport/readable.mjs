import {Readable} from 'node:stream';
export class A extends Readable { own(){} }
export class C extends Readable { constructor(...a){ super(...a); this.k=1; } own(){} }
export class D extends A {}
export const K = class extends Readable { own(){} };
export default class extends Readable { own(){} }
const t=(X)=>typeof new X({read(){}}).read;
console.log('  inside', t(A), t(C), t(D), t(K));
