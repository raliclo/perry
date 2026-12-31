// size: 400000
class Bad extends Error { constructor(m, c) { super(m); this.code = c; } }
function f(i) { if (i & 1) throw new Bad("odd", i & 7); return i; }
function g(i) { try { return f(i); } finally { calls++; } }
let calls = 0;
function main(n) {
  let s = 0;
  for (let i = 0; i < n; i++) { try { s = (s + g(i)) | 0; } catch (e) { if (e instanceof Bad) s = (s + e.code) | 0; } }
  return s + ":" + calls;
}
