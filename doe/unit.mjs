import { PassThrough, Readable, Writable, Transform } from 'node:stream';
import { EventEmitter } from 'node:events';
const mode = process.argv[2]; const N = +process.argv[3];
let sink = 0;
const chunk = Buffer.from('hello world');
function born() { for (let i=0;i<N;i++){ const p = new PassThrough(); if (p.readable) sink++; } }
function writable() { for (let i=0;i<N;i++){ const p = new Writable({write(c,e,cb){cb();}}); if (p.writable) sink++; } }
function readable() { for (let i=0;i<N;i++){ const p = new Readable({read(){}}); if (p.readable) sink++; } }
function emitter() { for (let i=0;i<N;i++){ const p = new EventEmitter(); if (p) sink++; } }
async function pipe() { for (let i=0;i<N;i++) await new Promise(r=>{ const a=new PassThrough(), b=new PassThrough(); b.on('data',c=>{sink+=c.length}); b.on('end',r); a.pipe(b); a.write(chunk);a.write(chunk);a.write(chunk);a.end(); }); }
async function one() { for (let i=0;i<N;i++) await new Promise(r=>{ const b=new PassThrough(); b.on('data',c=>{sink+=c.length}); b.on('end',r); b.write(chunk);b.write(chunk);b.write(chunk);b.end(); }); }
async function iter() { for (let i=0;i<N;i++) { const a=new PassThrough(); a.write(chunk);a.write(chunk);a.write(chunk);a.end(); for await (const c of a) sink+=c.length; } }
async function wr() { for (let i=0;i<N;i++) await new Promise(r=>{ const w=new Writable({write(c,e,cb){sink+=c.length;cb();}}); w.on('finish',r); w.write(chunk);w.write(chunk);w.write(chunk);w.end(); }); }
async function rd() { for (let i=0;i<N;i++) await new Promise(r=>{ let k=0; const w=new Readable({read(){ this.push(k++<3?chunk:null);}}); w.on('data',c=>{sink+=c.length}); w.on('end',r); }); }
async function tick() { for (let i=0;i<N;i++) await new Promise(r=>{ setImmediate(r); }); }
async function none() { for (let i=0;i<N;i++) await new Promise(r=>{ process.nextTick(r); }); }
const row = Buffer.from('<div>hello world, one row</div>');
// The stream work of one rendered page: 1 Readable, a PassThrough and 5 Transforms, 5 pipes.
const T = () => new Transform({ transform(c, e, cb) { cb(null, c); }, flush(cb) { cb(); } });
function page() { return new Promise((ok) => {
  const src = new Readable({ read() {} }); const p0 = new PassThrough();
  const a = T(), b = T(), c = T(), d = T(), e = T();
  p0.pipe(a).pipe(b).pipe(c).pipe(d).pipe(e);
  e.on('data', (x) => { sink += x.length; }); e.on('end', ok);
  src.on('readable', () => { let x; while ((x = src.read()) !== null) p0.write(x); });
  src.on('end', () => p0.end());
  src.push(row); src.push(row); setImmediate(() => { src.push(row); src.push(row); src.push(null); });
}); }
async function chain() { for (let i=0;i<N;i++) await page(); }
// No stream and no emitter at all.
class P { constructor(x){ this.x=x; } get(k){ return this.x*k; } }
function plain() { const m=new Map(); for (let i=0;i<N;i++){ const p=new P(i); const o={a:p.get(2),b:'k'+(i%50)}; m.set(o.b,(m.get(o.b)??0)+o.a%7); if (i%1000===0) sink+=JSON.stringify([...m]).length; } }
const m = {plain,chain,born,writable,readable,emitter,pipe,one,iter,wr,rd,tick,none};
await m[mode](); console.log(mode, N, sink);
