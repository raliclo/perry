import { Plain, First, Mid, Last, Reg, Str, StrLast, Sub } from "./lib.ts";
class LPlain { a = 1; b = 2; ab() { return this.a + this.b; } }
class LMid { a = 1; [Symbol.toStringTag] = "Tag"; b = 2; ab() { return this.a + this.b; } }
class LLast { a = 1; b = 2; [Symbol.toStringTag] = "Tag"; ab() { return this.a + this.b; } }
class LStr { a = 1; ["k" + 1] = "dyn"; b = 2; ab() { return this.a + this.b; } }
class P1 { a = 1; b = 2; } class P2 { a = 3; b = 4; } class P3 { a = 3; b = 4; c = 1; }
let pad = 0; for (const p of [new P1(), new P2(), new P3()]) pad += p.a + p.b;
const w = process.argv[2], N = Number(process.argv[3]);
const keep: any[] = [0, 0, 0, 0, 0, 0, 0, 0];
const F: { [k: string]: () => number } = {};
F.none = () => pad;
function rw_Plain() { const o = new Plain(); for (let i = 0; i < N; i++) o.b += o.a; return o.b; }
F.rw_Plain = rw_Plain;
function inc_Plain() { const o = new Plain(); for (let i = 0; i < N; i++) o.a++; return o.a; }
F.inc_Plain = inc_Plain;
function get_Plain(o: Plain, i: number) { if (i < 0) throw new Error("x"); return o.b; }
function site_Plain() { const os = [new Plain(), new Plain(), new Plain()]; let t = 0; for (let i = 0; i < N; i++) t += get_Plain(os[i % 3], i); return t; }
F.site_Plain = site_Plain;
function m_Plain() { const o = new Plain(); let t = 0; for (let i = 0; i < N; i++) t += o.ab(); return t; }
F.m_Plain = m_Plain;
function new_Plain() { let t = 0; for (let i = 0; i < N; i++) { const o = new Plain(); keep[i & 7] = o; t += o.b; } return t; }
F.new_Plain = new_Plain;
function rw_First() { const o = new First(); for (let i = 0; i < N; i++) o.b += o.a; return o.b; }
F.rw_First = rw_First;
function inc_First() { const o = new First(); for (let i = 0; i < N; i++) o.a++; return o.a; }
F.inc_First = inc_First;
function get_First(o: First, i: number) { if (i < 0) throw new Error("x"); return o.b; }
function site_First() { const os = [new First(), new First(), new First()]; let t = 0; for (let i = 0; i < N; i++) t += get_First(os[i % 3], i); return t; }
F.site_First = site_First;
function m_First() { const o = new First(); let t = 0; for (let i = 0; i < N; i++) t += o.ab(); return t; }
F.m_First = m_First;
function new_First() { let t = 0; for (let i = 0; i < N; i++) { const o = new First(); keep[i & 7] = o; t += o.b; } return t; }
F.new_First = new_First;
function rw_Mid() { const o = new Mid(); for (let i = 0; i < N; i++) o.b += o.a; return o.b; }
F.rw_Mid = rw_Mid;
function inc_Mid() { const o = new Mid(); for (let i = 0; i < N; i++) o.a++; return o.a; }
F.inc_Mid = inc_Mid;
function get_Mid(o: Mid, i: number) { if (i < 0) throw new Error("x"); return o.b; }
function site_Mid() { const os = [new Mid(), new Mid(), new Mid()]; let t = 0; for (let i = 0; i < N; i++) t += get_Mid(os[i % 3], i); return t; }
F.site_Mid = site_Mid;
function m_Mid() { const o = new Mid(); let t = 0; for (let i = 0; i < N; i++) t += o.ab(); return t; }
F.m_Mid = m_Mid;
function new_Mid() { let t = 0; for (let i = 0; i < N; i++) { const o = new Mid(); keep[i & 7] = o; t += o.b; } return t; }
F.new_Mid = new_Mid;
function rw_Last() { const o = new Last(); for (let i = 0; i < N; i++) o.b += o.a; return o.b; }
F.rw_Last = rw_Last;
function inc_Last() { const o = new Last(); for (let i = 0; i < N; i++) o.a++; return o.a; }
F.inc_Last = inc_Last;
function get_Last(o: Last, i: number) { if (i < 0) throw new Error("x"); return o.b; }
function site_Last() { const os = [new Last(), new Last(), new Last()]; let t = 0; for (let i = 0; i < N; i++) t += get_Last(os[i % 3], i); return t; }
F.site_Last = site_Last;
function m_Last() { const o = new Last(); let t = 0; for (let i = 0; i < N; i++) t += o.ab(); return t; }
F.m_Last = m_Last;
function new_Last() { let t = 0; for (let i = 0; i < N; i++) { const o = new Last(); keep[i & 7] = o; t += o.b; } return t; }
F.new_Last = new_Last;
function rw_Reg() { const o = new Reg(); for (let i = 0; i < N; i++) o.b += o.a; return o.b; }
F.rw_Reg = rw_Reg;
function inc_Reg() { const o = new Reg(); for (let i = 0; i < N; i++) o.a++; return o.a; }
F.inc_Reg = inc_Reg;
function get_Reg(o: Reg, i: number) { if (i < 0) throw new Error("x"); return o.b; }
function site_Reg() { const os = [new Reg(), new Reg(), new Reg()]; let t = 0; for (let i = 0; i < N; i++) t += get_Reg(os[i % 3], i); return t; }
F.site_Reg = site_Reg;
function m_Reg() { const o = new Reg(); let t = 0; for (let i = 0; i < N; i++) t += o.ab(); return t; }
F.m_Reg = m_Reg;
function new_Reg() { let t = 0; for (let i = 0; i < N; i++) { const o = new Reg(); keep[i & 7] = o; t += o.b; } return t; }
F.new_Reg = new_Reg;
function rw_Str() { const o = new Str(); for (let i = 0; i < N; i++) o.b += o.a; return o.b; }
F.rw_Str = rw_Str;
function inc_Str() { const o = new Str(); for (let i = 0; i < N; i++) o.a++; return o.a; }
F.inc_Str = inc_Str;
function get_Str(o: Str, i: number) { if (i < 0) throw new Error("x"); return o.b; }
function site_Str() { const os = [new Str(), new Str(), new Str()]; let t = 0; for (let i = 0; i < N; i++) t += get_Str(os[i % 3], i); return t; }
F.site_Str = site_Str;
function m_Str() { const o = new Str(); let t = 0; for (let i = 0; i < N; i++) t += o.ab(); return t; }
F.m_Str = m_Str;
function new_Str() { let t = 0; for (let i = 0; i < N; i++) { const o = new Str(); keep[i & 7] = o; t += o.b; } return t; }
F.new_Str = new_Str;
function rw_StrLast() { const o = new StrLast(); for (let i = 0; i < N; i++) o.b += o.a; return o.b; }
F.rw_StrLast = rw_StrLast;
function inc_StrLast() { const o = new StrLast(); for (let i = 0; i < N; i++) o.a++; return o.a; }
F.inc_StrLast = inc_StrLast;
function get_StrLast(o: StrLast, i: number) { if (i < 0) throw new Error("x"); return o.b; }
function site_StrLast() { const os = [new StrLast(), new StrLast(), new StrLast()]; let t = 0; for (let i = 0; i < N; i++) t += get_StrLast(os[i % 3], i); return t; }
F.site_StrLast = site_StrLast;
function m_StrLast() { const o = new StrLast(); let t = 0; for (let i = 0; i < N; i++) t += o.ab(); return t; }
F.m_StrLast = m_StrLast;
function new_StrLast() { let t = 0; for (let i = 0; i < N; i++) { const o = new StrLast(); keep[i & 7] = o; t += o.b; } return t; }
F.new_StrLast = new_StrLast;
function rw_Sub() { const o = new Sub(); for (let i = 0; i < N; i++) o.b += o.a; return o.b; }
F.rw_Sub = rw_Sub;
function inc_Sub() { const o = new Sub(); for (let i = 0; i < N; i++) o.a++; return o.a; }
F.inc_Sub = inc_Sub;
function get_Sub(o: Sub, i: number) { if (i < 0) throw new Error("x"); return o.b; }
function site_Sub() { const os = [new Sub(), new Sub(), new Sub()]; let t = 0; for (let i = 0; i < N; i++) t += get_Sub(os[i % 3], i); return t; }
F.site_Sub = site_Sub;
function m_Sub() { const o = new Sub(); let t = 0; for (let i = 0; i < N; i++) t += o.ab(); return t; }
F.m_Sub = m_Sub;
function new_Sub() { let t = 0; for (let i = 0; i < N; i++) { const o = new Sub(); keep[i & 7] = o; t += o.b; } return t; }
F.new_Sub = new_Sub;
function rw_LPlain() { const o = new LPlain(); for (let i = 0; i < N; i++) o.b += o.a; return o.b; }
F.rw_LPlain = rw_LPlain;
function get_LPlain(o: LPlain, i: number) { if (i < 0) throw new Error("x"); return o.b; }
function site_LPlain() { const os = [new LPlain(), new LPlain(), new LPlain()]; let t = 0; for (let i = 0; i < N; i++) t += get_LPlain(os[i % 3], i); return t; }
F.site_LPlain = site_LPlain;
function m_LPlain() { const o = new LPlain(); let t = 0; for (let i = 0; i < N; i++) t += o.ab(); return t; }
F.m_LPlain = m_LPlain;
function new_LPlain() { let t = 0; for (let i = 0; i < N; i++) { const o = new LPlain(); keep[i & 7] = o; t += o.b; } return t; }
F.new_LPlain = new_LPlain;
function rw_LMid() { const o = new LMid(); for (let i = 0; i < N; i++) o.b += o.a; return o.b; }
F.rw_LMid = rw_LMid;
function get_LMid(o: LMid, i: number) { if (i < 0) throw new Error("x"); return o.b; }
function site_LMid() { const os = [new LMid(), new LMid(), new LMid()]; let t = 0; for (let i = 0; i < N; i++) t += get_LMid(os[i % 3], i); return t; }
F.site_LMid = site_LMid;
function m_LMid() { const o = new LMid(); let t = 0; for (let i = 0; i < N; i++) t += o.ab(); return t; }
F.m_LMid = m_LMid;
function new_LMid() { let t = 0; for (let i = 0; i < N; i++) { const o = new LMid(); keep[i & 7] = o; t += o.b; } return t; }
F.new_LMid = new_LMid;
function rw_LLast() { const o = new LLast(); for (let i = 0; i < N; i++) o.b += o.a; return o.b; }
F.rw_LLast = rw_LLast;
function get_LLast(o: LLast, i: number) { if (i < 0) throw new Error("x"); return o.b; }
function site_LLast() { const os = [new LLast(), new LLast(), new LLast()]; let t = 0; for (let i = 0; i < N; i++) t += get_LLast(os[i % 3], i); return t; }
F.site_LLast = site_LLast;
function m_LLast() { const o = new LLast(); let t = 0; for (let i = 0; i < N; i++) t += o.ab(); return t; }
F.m_LLast = m_LLast;
function new_LLast() { let t = 0; for (let i = 0; i < N; i++) { const o = new LLast(); keep[i & 7] = o; t += o.b; } return t; }
F.new_LLast = new_LLast;
function rw_LStr() { const o = new LStr(); for (let i = 0; i < N; i++) o.b += o.a; return o.b; }
F.rw_LStr = rw_LStr;
function get_LStr(o: LStr, i: number) { if (i < 0) throw new Error("x"); return o.b; }
function site_LStr() { const os = [new LStr(), new LStr(), new LStr()]; let t = 0; for (let i = 0; i < N; i++) t += get_LStr(os[i % 3], i); return t; }
F.site_LStr = site_LStr;
function m_LStr() { const o = new LStr(); let t = 0; for (let i = 0; i < N; i++) t += o.ab(); return t; }
F.m_LStr = m_LStr;
function new_LStr() { let t = 0; for (let i = 0; i < N; i++) { const o = new LStr(); keep[i & 7] = o; t += o.b; } return t; }
F.new_LStr = new_LStr;
if (w === "list") console.log(Object.keys(F).join(" "));
else { const t0 = performance.now(); const r = F[w](); const t1 = performance.now(); console.log(w, r); if (process.env.TIMING) console.error("ns", (t1 - t0) * 1e6 / N); }
