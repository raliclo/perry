function back(s: any) { let h = 0; for (let i = s.length - 1; i >= 0; i--) h = (h * 31 + s.charCodeAt(i)) & 0xffffff; return h; }
function backPoint(s: any) { let h = 0; for (let i = s.length - 1; i >= 0; i--) h = (h * 31 + s.codePointAt(i)) & 0xffffff; return h; }
function backIdx(s: any) { let h = 0; for (let i = s.length - 1; i >= 0; i--) h = (h * 31 + s[i].charCodeAt(0)) & 0xffffff; return h; }
function rand(s: any) { let h = 0; const n = s.length; for (let i = 0; i < n; i++) h = (h * 31 + s.charCodeAt((i * 7919) % n)) & 0xffffff; return h; }
for (const [name, f] of [["back", back], ["codePoint", backPoint], ["[i]", backIdx], ["random", rand]] as [string, (s: any) => number][])
  for (const n of [20, 2000, 20000, 200000]) {
    const s = JSON.parse(JSON.stringify("\u8fb2\u{1f600}x\u00e9z".repeat(n / 5))); const reps = Math.ceil(400000 / n);
    const t = performance.now(); let h = 0; for (let r = 0; r < reps; r++) h += f(s);
    console.log(name, n, ((performance.now() - t) * 1e6 / (reps * s.length)).toFixed(1), "ns/char", h);
  }
