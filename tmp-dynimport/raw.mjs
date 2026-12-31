export class B extends Uint8Array {}
export class F extends Float64Array { sum(){ let s=0; for (let i=0;i<this.length;i++) s+=this[i]; return s; } first(){ return this[0]; } }
const b=new B(4); b[1]=300; console.log(b[1], b.length, b instanceof Uint8Array, b.byteLength);
const f=new F([1,2,3]); console.log(f.first(), f[2], f.length);
let t=0; for (let i=0;i<4;i++){ b[i]=i; t+=b[i]; } console.log(t);
