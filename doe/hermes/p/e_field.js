// size: 200000
function main(n) {
  let s = 0; for (let i = 0; i < n; i++) { const e = new Error('x'); e.code = i; s = (s + e.code) | 0; } return s;
}
