// one form per process: argv[2] = form, argv[3] = characters
const form = process.argv[2], n = Number(process.argv[3]);
const uni = form.endsWith("-uni");
const name = uni ? form.slice(0, -4) : form;
const unit = uni ? "abcdéghij界" : "abcdefghij ";
const base = unit.repeat(Math.ceil(n / unit.length));
let c = 0;
let ms = base;
class Parser {
  s: string;
  constructor(s: string) { this.s = s; }
  runSlice() { while (this.s.length) { this.s = this.s.slice(5); c++; } }
  runTokens() { while (this.s.length) { const t = this.s.slice(0, 5); c += t.length; this.s = this.s.slice(t.length); } }
  runStarts() { while (this.s.length) { if (this.s.startsWith("abc")) c++; this.s = this.s.substring(3); } }
  runChar() { while (this.s.length) { if (this.s[0] === "a") c++; this.s = this.s.substring(1); } }
  runCode() { while (this.s.length) { if (this.s.charCodeAt(0) === 97) c++; this.s = this.s.substring(1); } }
  runCharAt() { while (this.s.length) { if (this.s.charAt(0) === "a") c++; this.s = this.s.substring(1); } }
  runIndexOf() { while (true) { const i = this.s.indexOf("a", 1); if (i < 0) break; c += i; this.s = this.s.slice(i); } }
  runTrim() { while (this.s.length) { this.s = this.s.slice(3).trimStart(); c++; } }
  runRegex() { while (this.s.length) { const m = /^[a-j]+|^[^a-j]+/.exec(this.s)!; c += m[0].length; this.s = this.s.slice(m[0].length); } }
}
const forms: Record<string, () => void> = {
  local() { let s = base; while (s.length) { s = s.substring(5); c++; } },
  localuse() { let s = base; while (s.length) { if (s.startsWith("zz")) c += 100; s = s.substring(5); c++; } },
  captured() { let s = base; const step = () => { s = s.substring(5); }; while (s.length) { step(); c++; } },
  module() { while (ms.length) { ms = ms.substring(5); c++; } },
  modslice() { while (ms.length) { ms = ms.slice(5); c++; } },
  modsubstr() { while (ms.length) { ms = ms.substr(5); c++; } },
  varn() { let s = base, k = 5; while (s.length) { s = s.slice(k); c++; k = 4 + (c & 3); } },
  any() { const o: any = { s: base }; while (o.s.length) { o.s = o.s.slice(5); c++; } },
  param() { const f = (s: string): string => s.slice(5); let s = base; while (s.length) { s = f(s); c++; } },
  field() { new Parser(base).runSlice(); }, tokens() { new Parser(base).runTokens(); },
  starts() { new Parser(base).runStarts(); }, char() { new Parser(base).runChar(); },
  code() { new Parser(base).runCode(); }, charat() { new Parser(base).runCharAt(); },
  indexof() { new Parser(base).runIndexOf(); }, trim() { new Parser(base).runTrim(); },
  regex() { new Parser(base).runRegex(); },
  queue() { const q = { s: "" }; for (let i = 0; i < n / 20; i++) { q.s += "a line of the text;"; q.s += "x\n"; if (i % 4 === 3) { let k; while ((k = q.s.indexOf("\n")) >= 0 && q.s.length > 2000) { q.s = q.s.slice(k + 1); c++; } } } },
  // a short rest of a long text, kept: how much memory stays
  keep() { const kept: string[] = []; for (let i = 0; i < 60; i++) { let s = base + i; while (s.length > 300) s = s.substring(97); kept.push(s); } c = kept.join("").length; },
  // controls: nothing here is a chain
  flatreads() { let k = 0; const f = (s: string, i: number) => s.indexOf("cde", i) + (s.startsWith("abc") ? 1 : 0) + (s.endsWith("xx") ? 1 : 0) + s.lastIndexOf("j") + s.charAt(i).length + (s.slice(i, i + 3) === "cde" ? 1 : 0) + s.at(-1)!.length; const t = base.slice(0, 200); for (let i = 0; i < 200000; i++) k += f(t, i % 90); c = k; },
  slices() { let k = 0; const t = base.slice(0, 600); for (let i = 0; i < 300000; i++) k += t.slice(i % 200).length + t.substring(3, 60).length + t.trim().length; c = k; },
  // control: one slice each, never a chain
  once() { let k = 0; for (let i = 0; i < 20000; i++) { const t = base.slice(i % 7, 1000); k += t.length; } c = k; },
  short() { let k = 0; for (let i = 0; i < 300000; i++) { let s = "GET /index.html"; s = s.slice(4); k += s.length; } c = k; },
};
const t0 = performance.now();
forms[name]();
const ms1 = performance.now() - t0;
console.log(JSON.stringify({ form, n, c, ms: +ms1.toFixed(2) }));
