// forms.ts FORM KIND SIZE ROUNDS: loops over the characters of a page, as web servers run them.
const [form, kind, sizeText, roundsText] = process.argv.slice(2);
const size = Number(sizeText), rounds = Number(roundsText);
const pieces: Record<string, string> = {
  ascii: '<div class="row">text &amp; more</div>\n',
  mixed: '<p class="r">\u8fb2\u5834 caf\u00e9 text and more text</p>\n',
  // One wide character in about 400, as in a built page.
  page: '<div class="row">text &amp; more</div>\n'.repeat(10) + "\u2026",
  latin1: "\u00e9t\u00e9 na\u00efve caf\u00e9 \u00fcber stra\u00dfe ",
  astral: "\ud83d\ude00 ok \u8fb2 ",
  cjk: "\u8fb2\u5834\u7684\u8cc7\u6599\u5f88\u591a\u3002",
};
// A 52-bit FNV-1a style hash in four 16-bit limbs.
const limbs = (text: any) => {
  const n = text.length;
  let p = 0, a = 0x2325, b = 0x8422, c = 0x9ce4, d = 0xcbf2, x = 0, y = 0, z = 0, w = 0;
  while (p < n) {
    a ^= text.charCodeAt(p++);
    x = a * 435; y = b * 435; z = c * 435; w = d * 435;
    z += a << 8; w += b << 8;
    y += x >>> 16; a = x & 65535;
    z += y >>> 16; b = y & 65535;
    d = (w + (z >>> 16)) & 65535; c = z & 65535;
  }
  return (d & 15) * 281474976710656 + c * 4294967296 + b * 65536 + (a ^ (d >> 4));
};
// A cache key: h * 33 + unit, in 32 bits.
const key33 = (text: any) => {
  let h = 5381;
  for (let i = 0; i < text.length; i++) h = ((h << 5) + h + text.charCodeAt(i)) & 0xffffffff;
  return h >>> 0;
};
// A Bloom filter's 32-bit mix.
const mix32 = (text: any) => {
  let h = 0;
  for (let i = 0; i < text.length; i++) { h = Math.imul(h ^ text.charCodeAt(i), 0x5bd1e995); h ^= h >>> 13; h = Math.imul(h, 0x5bd1e995); }
  return h >>> 0;
};
// HTML escaping: a switch on each unit, slices at the few that need it.
const escape = (text: any) => {
  let out = "", last = 0, i = 0;
  for (; i < text.length; i++) {
    let e: string;
    switch (text.charCodeAt(i)) {
      case 34: e = "&quot;"; break;
      case 38: e = "&amp;"; break;
      case 60: e = "&lt;"; break;
      case 62: e = "&gt;"; break;
      default: continue;
    }
    if (last !== i) out += text.slice(last, i);
    last = i + 1; out += e;
  }
  return (last !== i ? out + text.slice(last, i) : out).length;
};
// A binary string to bytes.
const bytes = (text: any) => {
  const out = new Uint8Array(text.length);
  for (let i = 0; i < text.length; i++) out[i] = text.charCodeAt(i);
  return out[0] + out[out.length - 1] + out.length;
};
// One line each: what a loop keeps in its locals decides how it compiles.
const short: Record<string, (s: any) => number> = {
  sum: (s: any) => { let h = 0; for (let i = 0; i < s.length; i++) h = (h + s.charCodeAt(i)) | 0; return h; },
  count: (s: any) => { let h = 0; for (let i = 0; i < s.length; i++) if (s.charCodeAt(i) === 97) h = (h + 1) | 0; return h; },
  shl5: (s: any) => { let h = 5381; for (let i = 0; i < s.length; i++) h = ((h << 5) + h + s.charCodeAt(i)) | 0; return h; },
  mul33: (s: any) => { let h = 5381; for (let i = 0; i < s.length; i++) h = (h * 33 + s.charCodeAt(i)) & 0xffffff; return h; },
  mul33or: (s: any) => { let h = 5381; for (let i = 0; i < s.length; i++) h = (h * 33 + s.charCodeAt(i)) | 0; return h; },
  java: (s: any) => { let h = 0; for (let i = 0; i < s.length; i++) h = (Math.imul(31, h) + s.charCodeAt(i)) | 0; return h; },
  xor: (s: any) => { let h = 0; for (let i = 0; i < s.length; i++) h ^= s.charCodeAt(i); return h; },
  shl5u: (s: any) => { let h = 5381; for (let i = 0; i < s.length; i++) h = ((h << 5) + h + s.charCodeAt(i)) >>> 0; return h; },
  mul33u: (s: any) => { let h = 5381; for (let i = 0; i < s.length; i++) h = (h * 33 + s.charCodeAt(i)) >>> 0; return h; },
  xor33u: (s: any) => { let h = 5381; for (let i = 0; i < s.length; i++) h = ((h * 33) ^ s.charCodeAt(i)) >>> 0; return h; },
  fnvu: (s: any) => { let h = 2166136261; for (let i = 0; i < s.length; i++) h = Math.imul(h ^ s.charCodeAt(i), 16777619) >>> 0; return h; },
  fnv: (s: any) => { let h = 0; for (let i = 0; i < s.length; i++) h = Math.imul(h ^ s.charCodeAt(i), 16777619); return h; },
  // the same unit twice, and from the end
  twice: (s: any) => { let h = 0; for (let i = 0; i < s.length; i++) h = (h * 31 + (s.charCodeAt(i) ^ (s.charCodeAt(i) >> 3))) & 0xffffff; return h; },
  back: (s: any) => { let h = 0; for (let i = s.length - 1; i >= 0; i--) h = (h * 31 + s.charCodeAt(i)) & 0xffffff; return h; },
  // out of order: both ends in turn, 50 apart, half the string apart, anywhere
  ends: (s: any) => { let h = 0; for (let i = 0, j = s.length - 1; i < j; i++, j--) h = (h * 31 + s.charCodeAt(i) * 3 + s.charCodeAt(j)) & 0xffffff; return h; },
  gap: (s: any) => { const n = s.length; let h = 0; for (let i = 0; i < n; i++) h = (h * 31 + s.charCodeAt(i) * 3 + s.charCodeAt((i + 50) % n)) & 0xffffff; return h; },
  halves: (s: any) => { const n = s.length; let h = 0; for (let i = 0; i < n; i++) h = (h * 31 + s.charCodeAt(i) * 3 + s.charCodeAt((i + (n >> 1)) % n)) & 0xffffff; return h; },
  rand: (s: any) => { const n = s.length; let h = 0; for (let i = 0; i < n; i++) h = (h * 31 + s.charCodeAt((i * 7919) % n)) & 0xffffff; return h; },
  cpback: (s: any) => { let h = 0; for (let i = s.length - 1; i >= 0; i--) h = (h * 31 + s.codePointAt(i)) & 0xffffff; return h; },
  // in order, on the ordinary path
  cp: (s: any) => { let h = 0; for (let i = 0; i < s.length; i++) h = (h * 31 + s.codePointAt(i)) & 0xffffff; return h; },
  // a plain product or sum kept in a local
  tmp: (s: any) => { let h = 7, t = 0; for (let i = 0; i < s.length; i++) { t = h * 33 + s.charCodeAt(i); h = t & 0xffffff; } return h; },
  adler: (s: any) => { let a = 1, b = 0; for (let i = 0; i < s.length; i++) { a = (a + s.charCodeAt(i)) & 65535; b = (b + a) & 65535; } return b * 65536 + a; },
  limb2: (s: any) => { let a = 0x9dc5, b = 0x811c, x = 0, y = 0; for (let i = 0; i < s.length; i++) { a ^= s.charCodeAt(i); x = a * 403; y = b * 403; y += a << 8; a = x & 65535; b = (y + (x >>> 16)) & 65535; } return b * 65536 + a; },
  wide: (s: any) => { let h = 7; for (let i = 0; i < s.length; i++) { h += s.charCodeAt(i) * 3; h &= 0xfffff; } return h; },
  // the step in the read, four parts in a counted loop, and values past 2^32
  sumw: (s: any) => { const n = s.length; let p = 0, h = 0; while (p < n) h = (h + s.charCodeAt(p++)) | 0; return h; },
  sumi: (s: any) => { let h = 0; for (let i = 0; i < s.length;) h = (h + s.charCodeAt(i++)) | 0; return h; },
  mul33w: (s: any) => { const n = s.length; let p = 0, h = 5381; while (p < n) h = (h * 33 + s.charCodeAt(p++)) & 0xffffff; return h; },
  tmpw: (s: any) => { const n = s.length; let p = 0, h = 7, t = 0; while (p < n) { t = h * 33 + s.charCodeAt(p++); h = t & 0xffffff; } return h; },
  limb2w: (s: any) => { const n = s.length; let p = 0, a = 0x9dc5, b = 0x811c, x = 0, y = 0; while (p < n) { a ^= s.charCodeAt(p++); x = a * 403; y = b * 403; y += a << 8; a = x & 65535; b = (y + (x >>> 16)) & 65535; } return b * 65536 + a; },
  limbsf: (s: any) => { let a = 0x2325, b = 0x8422, c = 0x9ce4, d = 0xcbf2, x = 0, y = 0, z = 0, w = 0; for (let i = 0; i < s.length; i++) { a ^= s.charCodeAt(i); x = a * 435; y = b * 435; z = c * 435; w = d * 435; z += a << 8; w += b << 8; y += x >>> 16; a = x & 65535; z += y >>> 16; b = y & 65535; d = (w + (z >>> 16)) & 65535; c = z & 65535; } return (d & 15) * 281474976710656 + c * 4294967296 + b * 65536 + (a ^ (d >> 4)); },
  bigf: (s: any) => { let h = 7, t = 0; for (let i = 0; i < s.length; i++) { t = h * 1048576 + s.charCodeAt(i); h = (t >>> 7) & 65535; } return h; },
  bigsum: (s: any) => { let h = 7, t = 0; for (let i = 0; i < s.length; i++) { t = h * 1048576 + s.charCodeAt(i) * 16777216; h = (h + (t >>> 9)) & 65535; } return h; },
  // no string in the loop
  lcg: (s: any) => { const n = s.length; let h = 1; for (let i = 0; i < n; i++) h = (h * 33 + i) & 0xffffff; return h; },
};
// Many short strings.
const list: any = JSON.parse(JSON.stringify(Array.from({ length: 2500 }, (_, i) => "word" + i)));
const words = (_: any) => { let h = 0; for (let k = 0; k < list.length; k++) { const s = list[k]; for (let i = 0; i < s.length; i++) h = (h * 33 + s.charCodeAt(i)) & 0xffffff; } return h; };
const forms: Record<string, (s: any) => number> = { limbs, key33, mix32, escape, bytes, words, ...short };
let text = "";
while (text.length < size) text += pieces[kind];
text = JSON.parse(JSON.stringify(text.slice(0, size)));
const f = forms[form];
let sum = 0;
const start = process.hrtime.bigint();
for (let r = 0; r < rounds; r++) sum = (sum + f(text)) % 1000000007;
const ms = Number(process.hrtime.bigint() - start) / 1e6;
console.log(JSON.stringify({ c: sum, ms }));
