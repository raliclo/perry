// size: 600000
function f(i) { if (i >= 0) throw i; return 1; }
function main(n) {
  let s = 0; for (let i = 0; i < n; i++) { try { f(i); } catch (e) { s = (s + e) | 0; } } return s;
}
