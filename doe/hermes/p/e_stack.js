// size: 200000
function main(n) {
  let s = 0; for (let i = 0; i < n; i++) { const e = new Error('x'); s = (s + (e.stack.length > 0 ? 1 : 0)) | 0; } return s;
}
