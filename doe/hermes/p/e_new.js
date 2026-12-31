// size: 400000
function main(n) {
  let s = 0; for (let i = 0; i < n; i++) { const e = new Error('x'); s = (s + e.message.length) | 0; } return s;
}
