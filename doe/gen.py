# gen.py: writes lib.ts and slots.ts
T='[Symbol.toStringTag] = "Tag"'
body={'Plain':'a = 1; b = 2;','First':T+'; a = 1; b = 2;','Mid':'a = 1; '+T+'; b = 2;','Last':'a = 1; b = 2; '+T+';',
 'Reg':'a = 1; [Symbol.for("re11")] = 7; b = 2;','Str':'a = 1; ["k" + 1] = "dyn"; b = 2;','StrLast':'a = 1; b = 2; ["k" + 1] = "dyn";'}
M=' ab() { return this.a + this.b; }'
lib=''.join(f'export class {c} {{ {b}{M} }}\n' for c,b in body.items())
lib+='export class Sub extends Mid { c = 3; abc() { return this.a + this.b + this.c; } }\n'
open('lib.ts','w').write(lib)
out='import { '+', '.join(list(body)+['Sub'])+' } from "./lib.ts";\n'
out+=''.join(f'class L{c} {{ {b}{M} }}\n' for c,b in body.items() if c in('Plain','Mid','Last','Str'))
out+='''class P1 { a = 1; b = 2; } class P2 { a = 3; b = 4; } class P3 { a = 3; b = 4; c = 1; }
let pad = 0; for (const p of [new P1(), new P2(), new P3()]) pad += p.a + p.b;
const w = process.argv[2], N = Number(process.argv[3]);
const F: { [k: string]: () => number } = {};
F.none = () => pad;
'''
for c in list(body)+['Sub','LPlain','LMid','LLast','LStr']:
    out+=f'function rw_{c}() {{ const o = new {c}(); for (let i = 0; i < N; i++) o.b += o.a; return o.b; }}\nF.rw_{c} = rw_{c};\n'
    if c[0]!='L' or c=='Last': out+=f'function inc_{c}() {{ const o = new {c}(); for (let i = 0; i < N; i++) o.a++; return o.a; }}\nF.inc_{c} = inc_{c};\n'
    out+=f'function get_{c}(o: {c}, i: number) {{ if (i < 0) throw new Error("x"); return o.b; }}\nfunction site_{c}() {{ const os = [new {c}(), new {c}(), new {c}()]; let t = 0; for (let i = 0; i < N; i++) t += get_{c}(os[i % 3], i); return t; }}\nF.site_{c} = site_{c};\n'
    out+=f'function m_{c}() {{ const o = new {c}(); let t = 0; for (let i = 0; i < N; i++) t += o.ab(); return t; }}\nF.m_{c} = m_{c};\n'
    out+=f'function new_{c}() {{ let t = 0; for (let i = 0; i < N; i++) {{ const o = new {c}(); keep[i & 7] = o; t += o.b; }} return t; }}\nF.new_{c} = new_{c};\n'
out=out.replace('const F:','const keep: any[] = [0, 0, 0, 0, 0, 0, 0, 0];\nconst F:')
out+='''if (w === "list") console.log(Object.keys(F).join(" "));
else { const t0 = performance.now(); const r = F[w](); const t1 = performance.now(); console.log(w, r); if (process.env.TIMING) console.error("ns", (t1 - t0) * 1e6 / N); }
'''
open('slots.ts','w').write(out)
