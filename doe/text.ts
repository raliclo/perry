// Sum of charCodeAt over one text, N times: argv[2] = kind, argv[3] = N.
const texts: Record<string, string> = {
  cjk80: "農場需要幫忙搬運物資請帶手套與雨鞋集合地點在村口的廟前面謝謝大家".repeat(3).slice(0, 80),
  alternating: "a中b文".repeat(20),
  cyrillic: "Нужнапомощьнаферме".repeat(5).slice(0, 80),
  emoji: "🌾🚜🌧️🙏".repeat(10),
  issue: "Hello, wörld! 農場 request from Taipei, please bring gloves – thanks. 謝謝 0912345678",
  mostlyascii: "The quick brown fox jumps over the lazy dog, the quick brown fox — jumps again.",
  mixedzh: "請到 No. 12 集合, 帶 gloves 2 副; 電話 0912-345-678 (LINE: farm01) 謝謝。",
  tiny1: "中", tiny2: "é1", tiny3: "農a場",
  ascii: "The quick brown fox jumps over the lazy dog and then it runs to the other farm..",
};
function sum(s: string): number { let h = 0; for (let i = 0; i < s.length; i++) h = (Math.imul(h, 31) + s.charCodeAt(i)) | 0; return h; }
const s = texts[process.argv[2]] ; const n = Number(process.argv[3]);
let r = 0;
for (let k = 0; k < n; k++) r = (r + sum(s)) | 0;
console.log(process.argv[2], s.length, r);
