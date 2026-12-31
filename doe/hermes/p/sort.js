// size: 40
function main(n) {
  let s = 0, x = 12345;
  for (let r = 0; r < n; r++) {
    const a = [], b = [], c = [];
    for (let i = 0; i < 20000; i++) { x = (Math.imul(x, 1103515245) + 12345) & 0x7fffffff; a.push(x); c.push({ k: x % 1000, i }); if (i < 5000) b.push("s" + x); }
    a.sort((p, q) => p - q); b.sort(); c.sort((p, q) => p.k - q.k || p.i - q.i);
    s = (s + a[100] + b[10].length + c[77].i) | 0;
  }
  return s;
}
