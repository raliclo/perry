// size: 6000000
function main(n) {
  const keys = []; for (let i = 0; i < 512; i++) keys.push("key" + i * 7);
  const d = {}; let s = 0;
  for (let i = 0; i < n; i++) { const k = keys[(i * 31) & 511]; if (d[k] === undefined) d[k] = i; else d[k] += 1; if ((i & 63) === 0) delete d[k]; }
  for (const k in d) s = (s + d[k]) | 0;
  return s + ":" + Object.keys(d).length;
}
