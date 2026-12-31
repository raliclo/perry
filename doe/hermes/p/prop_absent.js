// size: 24000000
class P { constructor(i) { this.x = i; this.y = i; } }
function main(n) {
  const os = []; for (let i = 0; i < 16; i++) os.push(i & 1 ? new P(i) : { x: i, y: i, z: i });
  let s = 0;
  for (let i = 0; i < n; i++) { const o = os[i & 15]; if (o.missing === undefined) s = (s + o.x) | 0; if (o.other !== undefined) s = 0; }
  return s;
}
