// size: 3000000
function main(n) {
  const keys = []; for (let i = 0; i < 512; i++) keys.push("key" + i * 7);
  const d = {}; for (const k of keys) d[k] = 1;
  let s = 0; const no = keys.map((k) => "no" + k);
  for (let i = 0; i < n; i++) if (d[no[(i * 31) & 511]] === undefined) s++;
  return s + ":" + d.key7;
}
