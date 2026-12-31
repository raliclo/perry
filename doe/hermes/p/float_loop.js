// size: 200
function main(n) {
  let count = 0;
  for (let y = 0; y < n * 4; y++) for (let x = 0; x < 240; x++) {
    const cr = x / 120 - 1.5, ci = y / (n * 2) - 1; let a = 0, b = 0, i = 0;
    while (i < 200 && a * a + b * b < 4) { const t = a * a - b * b + cr; b = 2 * a * b + ci; a = t; i++; }
    count += i;
  }
  return count;
}
