// size: 4000000
function main(n) {
  const keys = []; for (let i = 0; i < 512; i++) keys.push("key" + i * 7);
  const d = {}; for (const k of keys) d[k] = 1;
  let s = 0;
  for (let i = 0; i < n; i++) { const k = keys[(i * 31) & 511]; d[k] = d[k] + 1; }
  return s + ":" + d.key7;
}
