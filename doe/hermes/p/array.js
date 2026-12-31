// size: 200
function main(n) {
  let s = 0;
  for (let r = 0; r < n; r++) {
    const a = []; for (let i = 0; i < 50000; i++) a.push(i ^ r);
    for (let i = 0; i < a.length; i++) { a[i] = a[i] + 1; s = (s + a[i]) | 0; }
    s = (s + a.map((x) => x & 7).filter((x) => x > 3).reduce((p, x) => p + x, 0) + a.indexOf(-1)) | 0;
  }
  return s;
}
