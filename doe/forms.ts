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
// texts that are cut a few times and then read, and small texts taken apart
const R = n / 100000;
const line = "GET /index.html key=value; other=thing, last one\n";
const big = line.repeat(2000), k1 = line.repeat(20), k06 = line.repeat(12), uniBig = "naïve 界 " + big, uniAll = "naïve 界 text; ".repeat(6000);
class P { s: string; constructor(s: string) { this.s = s; } }
const cut = (p: P, n: number) => { p.s = p.s.slice(n); };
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
  // header taken off in 5 steps, then the body is scanned in place
  scan() { const p = new P(big); for (let i = 0; i < 5; i++) cut(p, 3); const s = p.s; for (let k = 0; k < 10 * R; k++) for (let i = 0; i < s.length; i++) if (s.charCodeAt(i) === 59) c++; },
  scanfield() { const p = new P(big); for (let i = 0; i < 5; i++) cut(p, 3); for (let k = 0; k < 10 * R; k++) for (let i = 0; i < p.s.length; i++) if (p.s.charCodeAt(i) === 59) c++; },
  scanidx() { const p = new P(big); for (let i = 0; i < 5; i++) cut(p, 3); const s = p.s; for (let k = 0; k < 5 * R; k++) for (let i = 0; i < s.length; i++) if (s[i] === ";") c++; },
  scanuni() { const p = new P(uniBig); for (let i = 0; i < 5; i++) cut(p, 3); const s = p.s; for (let k = 0; k < 5 * R; k++) for (let i = 0; i < s.length; i++) if (s.charCodeAt(i) === 59) c++; },
  // token by token on a 1 kB text: the token's end is looked for with charCodeAt
  tok1k() { for (let k = 0; k < 2000 * R; k++) { const p = new P(k1); while (p.s.length) { let i = 0; while (i < p.s.length && p.s.charCodeAt(i) !== 32) i++; c += i; cut(p, i + 1); } } },
  tok600() { for (let k = 0; k < 4000 * R; k++) { const p = new P(k06); while (p.s.length) { const i = p.s.indexOf(" "); if (i < 0) break; c += i; cut(p, i + 1); } } },
  three() { for (let k = 0; k < 40000 * R; k++) { const p = new P(k1); cut(p, 4); cut(p, 12); cut(p, 1 + (k & 7)); c += p.s.length + p.s.charCodeAt(0); } },
  five() { for (let k = 0; k < 40000 * R; k++) { const p = new P(k1); for (let i = 0; i < 5; i++) cut(p, 4 + (k & 3)); c += p.s.length + p.s.charCodeAt(0); } },
  shortfive() { for (let k = 0; k < 60000 * R; k++) { const p = new P(line); for (let i = 0; i < 5; i++) cut(p, 4 + (k & 3)); c += p.s.length; } },
  regexlong() { const p = new P(k1.repeat(20)); while (p.s.length) { const m = /^\S*\s/.exec(p.s)!; c += m[0].length; cut(p, m[0].length); } },
  regex1k() { for (let k = 0; k < 500 * R; k++) { const p = new P(k1); while (p.s.length) { const m = /^\S*\s/.exec(p.s)!; c += m[0].length; cut(p, m[0].length); } } },
  eqscan() { const p = new P(big); for (let i = 0; i < 5; i++) cut(p, 3); const s = p.s; for (let k = 0; k < 100000 * R; k++) if (s === line) c++; else if (s.length === k) c += 2; },
  forof() { const p = new P(k1); for (let k = 0; k < 500 * R; k++) { const q = new P(k1); for (let i = 0; i < 5; i++) cut(q, 3); for (const ch of q.s) if (ch === ";") c++; } },
  uniTwo() { const a = new P(uniAll), b = new P(uniAll + "x"); while (a.s.length && b.s.length) { c += a.s.charCodeAt(0) + b.s.charCodeAt(0); cut(a, 3); cut(b, 3); } },
  notValid() { const b = Buffer.from("é" + big); const p = new P(b.toString()); while (p.s.length) { c += p.s.charCodeAt(0) + p.s.indexOf(" "); cut(p, 3); } },
  keepmany() { const kept: string[] = []; for (let k = 0; k < 3000; k++) { const p = new P(k + k1); for (let i = 0; i < 9; i++) cut(p, 54); kept.push(p.s); } c = kept.length; for (const s of kept) c += s.length; },
  keephalf() { const kept: string[] = []; for (let k = 0; k < 3000; k++) { const p = new P(k + k1.repeat(4)); for (let i = 0; i < 6; i++) cut(p, 320); kept.push(p.s); } c = kept.length; for (const s of kept) c += s.length; },
  // 100 cuts make a cell; then the body is read in place, unit by unit
  scan100() { const p = new P(big); for (let i = 0; i < 100; i++) cut(p, 3); const s = p.s; for (let k = 0; k < 10 * R; k++) for (let i = 0; i < s.length; i++) if (s.charCodeAt(i) === 59) c++; },
  scanidx100() { const p = new P(big); for (let i = 0; i < 100; i++) cut(p, 3); const s = p.s; for (let k = 0; k < 5 * R; k++) for (let i = 0; i < s.length; i++) if (s[i] === ";") c++; },
  // the tokenizer of tok1k on long and middle texts, and one with long tokens
  toklong() { const p = new P(big); while (p.s.length) { let i = 0; while (i < p.s.length && p.s.charCodeAt(i) !== 32) i++; c += i; cut(p, i + 1); } },
  tok4k() { for (let k = 0; k < 300 * R; k++) { const p = new P(k1 + k1 + k1 + k1); while (p.s.length) { let i = 0; while (i < p.s.length && p.s.charCodeAt(i) !== 32) i++; c += i; cut(p, i + 1); } } },
  toklines() { for (let k = 0; k < 10 * R; k++) { const p = new P(k1.repeat(10)); while (p.s.length) { let i = 0; while (i < p.s.length && p.s.charCodeAt(i) !== 10) i++; c += i; cut(p, i + 1); } } },
};
// a warm run, as in the review
if ("scan scanfield scanidx scanuni tok1k tok600 three five shortfive regexlong regex1k eqscan forof uniTwo notValid keepmany keephalf scan100 scanidx100 toklong tok4k toklines".split(" ").includes(name)) forms[name]();
const t0 = performance.now();
forms[name]();
const ms1 = performance.now() - t0;
console.log(JSON.stringify({ form, n, c, ms: +ms1.toFixed(2) }));
