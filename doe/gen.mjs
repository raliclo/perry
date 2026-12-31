// gen.mjs SEED COUNT OUTDIR: random stream programs, COUNT files of CASES programs each.
// A program logs what a program can see: events, values, state, errors. Same seed, same files.
import fs from 'node:fs';
const [seed, files, dir, per = '25'] = process.argv.slice(2);
let s = (Number(seed) * 2654435761 + 1) >>> 0;
const rnd = () => { s = (s + 0x6D2B79F5) >>> 0; let t = s; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
const int = (a, b) => a + Math.floor(rnd() * (b - a + 1)), pick = (...a) => a[int(0, a.length - 1)], maybe = p => rnd() < p;
const HEAD = `import { Readable, Writable, Transform, Duplex, PassThrough, pipeline, finished } from 'node:stream';
let out: string[] = [];
const show = (v: any): string => v === null ? 'null' : v === undefined ? 'undefined' : Buffer.isBuffer(v) ? 'B' + v.length + ':' + v.subarray(0, 4).toString('hex') : v instanceof Uint8Array ? 'U' + v.length : v instanceof Error ? 'E(' + ((v as any).code ?? v.name) + ':' + v.message + ')' : typeof v === 'object' ? JSON.stringify(v) : typeof v + ':' + String(v);
// A loop that allocates: a forced collection can come at every log line.
let kept: { k: number, next: any } | null = null;
const churn = () => { let left = 3; kept = null; while (left > 0) { kept = { k: left, next: kept }; left -= 1; } };
const log = (...a: any[]) => { churn(); if (out.length < 400) out.push(a.map(x => typeof x === 'string' ? x : show(x)).join(' ')); };
const st = (x: any) => 'r=' + x.readableLength + '/' + x.readableFlowing + '/' + x.readableEnded + ' w=' + x.writableLength + '/' + x.writableNeedDrain + '/' + x.writableFinished + ' d=' + x.destroyed;
const watch = (n: string, x: any, ...ev: string[]) => { for (const e of ev) x.on(e, (v: any) => log(n, e, v instanceof Error ? v : '', st(x))); x.on('error', (e: any) => log(n, 'error', e, st(x))); };
const buf = (n: number, k: number) => Buffer.alloc(n, k);
const later = (how: number, f: () => void) => { if (how === 0) f(); else if (how === 1) process.nextTick(f); else if (how === 2) Promise.resolve().then(f); else if (how === 3) setImmediate(f); else queueMicrotask(f); };
process.on('uncaughtException', (e: any) => log('UNCAUGHT', e));
const cases: (() => void)[] = [];
`;
const TAIL = `
let at = 0;
const next = () => {
  if (at > 0) { console.log('#' + (at - 1)); for (const l of out) console.log(l); }
  out = [];
  if (at >= cases.length) { process.exit(0); }
  const run = cases[at++];
  try { run(); } catch (e) { log('THROW', e); }
  let n = 0; const wait = () => { if (++n < 40) setImmediate(wait); else next(); }; setImmediate(wait);
};
next();
`;
const HWM = () => pick('', '', '', 'highWaterMark: 0, ', 'highWaterMark: 1, ', 'highWaterMark: 2, ', 'highWaterMark: 5, ', 'highWaterMark: 64, ', 'highWaterMark: 3000, ');
const how = () => maybe(0.7) ? 0 : int(1, 4);
const auto = () => maybe(0.12) ? `autoDestroy: false, ` : '';
const chunk = (obj, i) => obj ? pick(`{ i: ${i} }`, `{ i: ${i} }`, `${i}`, `'o' + ${i}`, `buf(3, ${i})`, 'undefined', `''`) : maybe(0.72) ? `buf(${pick(1, 2, 3, 7, 16, 64, 700, 1024)}, ${i})` : pick(`'s' + ${i}`, `'é' + ${i}`, `new Uint8Array(3)`, `buf(0, 0)`, `''`, maybe(0.3) ? '7' : `buf(2, ${i})`);
function mode() { const r = rnd(); return r < 0.42; }
// something done to one of the streams, inside a callback or beside it
function act(names, k) {
  const a = pick(...names), b = pick(...names);
  return pick(
    `${a.n}.destroy();`, `${a.n}.destroy(new Error('x${k}'));`,
    a.r ? `${a.n}.pause(); later(${int(1, 4)}, () => ${a.n}.resume());` : `${a.n}.cork(); later(${int(1, 4)}, () => ${a.n}.uncork());`,
    a.r ? `${a.n}.unpipe();` : `${a.n}.cork(); ${a.n}.uncork();`,
    a.r && b.w && a !== b ? `${a.n}.unpipe(${b.n}); later(${int(0, 4)}, () => ${a.n}.pipe(${b.n}));` : `log('${a.n}', st(${a.n}));`,
    a.r ? `${a.n}.once('data', (d: any) => log('${a.n} once', d));` : `${a.n}.once('drain', () => log('${a.n} once drain'));`,
    a.r ? `{ const f = (d: any) => { log('${a.n} self', d); ${a.n}.removeListener('data', f); }; ${a.n}.on('data', f); }` : `${a.n}.once('finish', () => log('${a.n} once finish'));`,
    a.r ? `${a.n}.unshift(${chunk(a.ro, 90 + k)});` : `log('${a.n}', st(${a.n}));`,
    a.r ? `log('${a.n} read', ${a.n}.read(${pick('', '0', '1', '3')}));` : `log('${a.n}', st(${a.n}));`,
    a.r ? `${a.n}.push(${pick('null', chunk(a.ro, 80 + k))});` : `${a.n}.end();`,
    a.w ? `log('${a.n} w', ${a.n}.write(${chunk(a.wo, 70 + k)}));` : `${a.n}.removeAllListeners('data');`,
    a.w ? `${a.n}.end(${pick('', chunk(a.wo, 60 + k))});` : `${a.n}.resume();`,
    a.w ? `${a.n}.write(${chunk(a.wo, 50 + k)}, () => log('${a.n} cb'));` : `${a.n}.setEncoding('utf8');`,
    `log('${a.n}', st(${a.n}));`, `log('${a.n}', st(${a.n}));`,
  );
}
const at = (names, k, p = 0.1) => maybe(p) ? ` if (n === ${int(0, 6)}) { ${act(names, k)} }` : '';
function program(k) {
  const L = [], total = pick(0, 1, 2, 5, 9, 20), so = mode(), stages = pick(0, 1, 1, 1, 2), srcKind = pick('read', 'read', 'read', 'late', 'push', 'from', 'write', 'class');
  const names = [{ n: 'src', r: 1, w: srcKind === 'write', ro: so, wo: so }]; let o = so;
  const spec = [];
  for (let i = 0; i < stages; i++) { const kind = pick('t', 't', 't', 'pass', 'duplex', 'tclass'); const wo = maybe(0.88) ? o : !o; const ro = kind === 'pass' ? wo : maybe(0.8) ? wo : !wo; spec.push({ kind, wo, ro }); names.push({ n: 't' + i, r: 1, w: 1, wo, ro }); o = ro; }
  const sinks = pick(1, 1, 1, 1, 2, 0);
  for (let i = 0; i < sinks; i++) names.push({ n: 'w' + i, r: 0, w: 1, wo: maybe(0.88) ? o : !o });
  const N = names, om = b => b ? 'objectMode: true, ' : '';
  const give = i => `(${so ? pick(`{ i: ${i} }`, `{ i: ${i} }`, `${i}`, `'q' + ${i}`) : pick(`buf(${pick(1, 5, 16, 700, 1024)}, ${i})`, `buf(${pick(3, 64)}, ${i})`, `buf(1 + ${i} % 3, ${i})`, `'s' + ${i}`)})`;
  const err = maybe(0.06) ? ` if (n === ${int(1, 5)}) { throw new Error('read'); }` : '';
  // sources
  if (srcKind === 'read' || srcKind === 'late' || srcKind === 'class') {
    const h = srcKind === 'late' ? int(1, 4) : 0, many = pick(1, 1, 1, 2, 3);
    const body = `{ const n = i;${err}${at(N, k, 0.12)} ${h ? `later(${h}, () => { ` : ''}for (let j = 0; j < ${many}; j++) { if (i >= ${total}) { this.push(null); break; } const c = ${give('i')}; i++; ${maybe(0.15) ? `log('push', this.push(c));` : `if (!this.push(c)) break;`} }${h ? ' });' : ''} }`;
    if (srcKind === 'class') L.push(`let i = 0; class S extends Readable { _read(this: any) ${body} } const src: any = new S({ ${om(so)}${HWM()}${auto()}});`);
    else L.push(`let i = 0; const src: any = new Readable({ ${om(so)}${HWM()}${auto()}read(this: any) ${body} });`);
  } else if (srcKind === 'push') {
    L.push(`const src: any = new Readable({ ${om(so)}${HWM()}${auto()}read() {} });`);
  } else if (srcKind === 'from') L.push(`const src: any = Readable.from([${Array.from({ length: total }, (_, i) => give(i)).join(', ')}], { objectMode: ${so} });`);
  else L.push(`const src: any = new PassThrough({ ${om(so)}${HWM()}${auto()}});`);
  spec.forEach(({ kind, wo, ro }, i) => {
    const h = how(), modes = `${wo ? 'writableObjectMode: true, ' : ''}${ro ? 'readableObjectMode: true, ' : ''}${HWM()}${auto()}`;
    const res = pick('done(null, c);', 'done(null, c);', ro ? `done(null, { t: n });` : `done(null, Buffer.isBuffer(c) ? c.subarray(${int(0, 1)}) : buf(2, n));`, 'this.push(c); done();', `this.push(${chunk(ro, 7)}); this.push(${chunk(ro, 8)}); done();`, 'done();', `if (n % 3 === 1) done(); else done(null, c);`, maybe(0.3) ? `done(n === 3 ? new Error('t') : null, c);` : 'done(null, c);', maybe(0.15) ? 'done(null, c); done(null, c);' : 'done(null, c);', maybe(0.2) ? `if (n === 2) throw new Error('thrown'); done(null, c);` : 'done(null, c);');
    const body = `{ const n = c${i}++; log('t${i}', c, enc);${at(N, k, 0.12)} later(${h}, () => { ${res} }); }`;
    const fl = maybe(0.25) ? `flush(this: any, done: any) { log('flush${i}'); ${pick('done();', `done(null, ${chunk(ro, 9)});`, `this.push(${chunk(ro, 9)}); done();`)} }, ` : '';
    if (kind === 'pass') L.push(`const t${i}: any = new PassThrough({ ${modes}});`);
    else if (kind === 'tclass') L.push(`let c${i} = 0; class T${i} extends Transform { _transform(this: any, c: any, enc: any, done: any) ${body} } const t${i}: any = new T${i}({ ${modes}});`);
    else if (kind === 't') L.push(`let c${i} = 0; const t${i}: any = new Transform({ ${modes}${fl}transform(this: any, c: any, enc: any, done: any) ${body} });`);
    else L.push(`let c${i} = 0; const t${i}: any = new Duplex({ ${modes}read(this: any) {}, write(this: any, c: any, enc: any, done: any) { const n = c${i}++; log('d${i}', c, enc);${at(N, k)} this.push(${ro === wo ? 'c' : chunk(ro, 5)}); later(${h}, () => done()); }, final(this: any, done: any) { this.push(null); done(); } });`);
  });
  for (let i = 0; i < sinks; i++) {
    const w = names.find(x => x.n === 'w' + i), h = how(), W = `W${i}`;
    const dn = pick('done();', 'done();', 'done();', 'done();', maybe(0.3) ? `done(n === ${int(1, 4)} ? new Error('w') : null);` : 'done();', maybe(0.15) ? 'done(); done();' : 'done(null);', maybe(0.2) ? `if (n === 3) throw new Error('w thrown'); done();` : 'done();');
    const body = `{ const n = ${W}++; log('w${i}', c, enc${maybe(0.4) ? `, st(this)` : ''});${at(N, k, 0.15)} later(${h}, () => { ${dn} }); }`;
    const wv = maybe(0.12) ? `writev(this: any, all: any, done: any) { log('writev', all.length, all[0].encoding); later(${how()}, () => done()); }, ` : '';
    const fin = maybe(0.2) ? `final(this: any, done: any) { log('final${i}', st(this)); later(${how()}, () => done(${maybe(0.2) ? `new Error('fin')` : ''})); }, ` : '';
    const ds = maybe(0.1) ? 'decodeStrings: false, ' : '';
    if (maybe(0.15)) L.push(`let ${W} = 0; class K${i} extends Writable { _write(this: any, c: any, enc: any, done: any) ${body} } const w${i}: any = new K${i}({ ${om(w.wo)}${HWM()}${auto()}${ds}});`);
    else L.push(`let ${W} = 0; const w${i}: any = new Writable({ ${om(w.wo)}${HWM()}${auto()}${ds}${wv}${fin}write(this: any, c: any, enc: any, done: any) ${body} });`);
  }
  for (const x of names) L.push(`watch('${x.n}', ${x.n}, ${[...(x.r ? [`'end'`, ...(maybe(0.25) ? [`'pause'`, `'resume'`] : []), ...(maybe(0.08) ? [`'readable'`] : [])] : []), ...(x.w ? [`'finish'`, ...(maybe(0.6) ? [`'drain'`] : []), ...(maybe(0.15) ? [`'pipe'`, `'unpipe'`] : [])] : []), `'close'`].join(', ')});`);
  // own or replaced methods
  if (maybe(0.22)) {
    const x = pick(...names);
    L.push(pick(
      x.w ? `{ const o = ${x.n}.write; ${x.n}.write = function (this: any, ...a: any[]) { log('own write', a.length, a[0]); return o.apply(this, a); }; }` : `{ const o = ${x.n}.push; ${x.n}.push = function (this: any, ...a: any[]) { log('own push', a[0]); return o.apply(this, a); }; }`,
      x.r ? `{ const o = ${x.n}.push; ${x.n}.push = function (this: any, ...a: any[]) { log('own push', a[0]); return o.apply(this, a); }; }` : `${x.n}._write = function (this: any, c: any, e: any, d: any) { log('own _write', c, e); d(); };`,
      `{ const o = ${x.n}.emit; ${x.n}.emit = function (this: any, ...a: any[]) { log('own emit', a[0]); return o.apply(this, a); }; }`,
      x.r && !x.w ? `{ const o = ${x.n}._read; ${x.n}._read = function (this: any, z: any) { log('own _read', z); return o.call(this, z); }; }` : `${x.n}._write = function (this: any, c: any, e: any, d: any) { log('own _write', c, e); d(); };`,
      x.n[0] === 't' ? `${x.n}._transform = function (this: any, c: any, e: any, d: any) { log('own _transform', c, e); d(null, c); };` : `log('names', Object.keys(${x.n}).length > 0);`,
      x.w ? `Object.defineProperty(${x.n}, '_write', { configurable: true, get() { log('get _write', st(this)); return (c: any, e: any, d: any) => { log('got', c); d(); }; } });` : `log(${x.n}.readableHighWaterMark);`,
      x.w ? `${x.n}._writableState.extra = 1;` : `${x.n}._readableState.extra = 1;`,
      x.r ? `log('state', ${x.n}._readableState.objectMode, ${x.n}._readableState.sync, ${x.n}._readableState.reading);` : `log('state', ${x.n}._writableState.objectMode, ${x.n}._writableState.sync, ${x.n}._writableState.writing);`,
    ));
  }
  // wiring
  const chain = names.filter(x => x.n[0] !== 'w' || x.n === 'w0').map(x => x.n), last = names.filter(x => x.r).at(-1);
  const wire = pick('pipe', 'pipe', 'pipeline', 'pipeline', 'data');
  if (chain.length > 1 && wire === 'pipeline') L.push(`pipeline(${chain.join(', ')}, (e: any) => log('pipeline', e));`);
  else if (chain.length > 1 && wire === 'pipe') L.push(chain.slice(1).map((n, i) => `${chain[i]}.pipe(${n}${maybe(0.08) ? ', { end: false }' : ''});`).join(' '));
  else if (chain.length > 1) L.push(chain.slice(1, -1).map((n, i) => `${chain[i]}.pipe(${n});`).join(' ') + ` ${chain.at(-2)}.on('data', (c: any) => { if (!${chain.at(-1)}.write(c)) log('full'); }); ${chain.at(-2)}.on('end', () => ${chain.at(-1)}.end());`);
  if (sinks === 2) L.push(`${last.n}.pipe(w1);`);
  if (sinks === 0) L.push(pick(`{ let n = 0; ${last.n}.on('data', (c: any) => { log('data', c, st(${last.n}));${at(N, k, 0.35)} n++; }); }`, `(async () => { let n = 0; try { for await (const c of ${last.n}) { log('await', c);${at(N, k, 0.25)} n++; if (n === ${pick(99, 99, 3)}) break; } log('loop end'); } catch (e) { log('caught', e); } })();`, `${last.n}.on('readable', () => { let c: any; while ((c = ${last.n}.read(${pick('', '', '2')})) !== null) log('got', c); log('dry', st(${last.n})); });`));
  if (maybe(0.12)) L.push(`{ let n = 0; ${last.n}.on('data', (c: any) => { log('tap', c);${at(N, k, 0.3)} n++; }); }`);
  if (maybe(0.1)) L.push(`finished(${pick(...names).n}, (e: any) => log('finished', e));`);
  if (srcKind === 'push') { const h = how(); L.push(`{ let i = 0; const go = () => { if (i >= ${total}) { src.push(null); return; } const n = i++; log('push', src.push(${give('n')}));${at(N, k, 0.2)} ${pick(`go();`, `later(${int(1, 4)}, go);`, `if (n % 3) go(); else later(${int(1, 4)}, go);`)} }; later(${h}, go); }`); }
  if (srcKind === 'write') L.push(`{ let i = 0; const go = () => { if (i >= ${total}) { src.end(); return; } const n = i++; ${maybe(0.2) ? 'if (n === 2) src.cork(); if (n === 4) src.uncork(); ' : ''}const ok = src.write(${give('n')}${maybe(0.2) ? `, () => log('wcb', n)` : ''}); log('write', ok);${at(N, k, 0.2)} if (ok) ${pick('go();', `later(${int(1, 4)}, go);`)} else src.once('drain', go); }; go(); }`);
  if (maybe(0.3)) L.push(`later(${int(0, 4)}, () => { const n = 0; ${act(N, k)} });`);
  if (maybe(0.15)) L.push(act(N, k));
  L.push(`log('sync', ${names.map(x => `st(${x.n})`).join(', ')});`);
  return `cases.push(() => { ${L.join('\n  ')}\n});\n`;
}
fs.mkdirSync(dir, { recursive: true });
for (let f = 0; f < Number(files); f++) fs.writeFileSync(`${dir}/r${seed}-${String(f).padStart(3, '0')}.ts`, HEAD + Array.from({ length: Number(per) }, (_, i) => program(i)).join('') + TAIL);
