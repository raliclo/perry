// size: 200000
class Bad extends Error { constructor(m) { super(m); } }
function main(n) {
  let s = 0; for (let i = 0; i < n; i++) { const e = new Bad('x'); s = (s + e.message.length) | 0; } return s;
}
