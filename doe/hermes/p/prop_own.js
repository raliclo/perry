// size: 24000000
function make(i) { return { a: i, b: i + 1, c: i + 2, d: 0 }; }
function main(n) {
  const os = []; for (let i = 0; i < 16; i++) os.push(make(i));
  let s = 0;
  for (let i = 0; i < n; i++) { const o = os[i & 15]; o.d = o.a + o.b; s = (s + o.c + o.d) | 0; }
  return s;
}
