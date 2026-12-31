// size: 360
class Node { constructor(l, r) { this.l = l; this.r = r; } }
function build(d) { return d === 0 ? new Node(null, null) : new Node(build(d - 1), build(d - 1)); }
function check(t) { return t.l === null ? 1 : 1 + check(t.l) + check(t.r); }
function main(n) {
  const kept = build(16); let s = 0;
  for (let i = 0; i < n; i++) s += check(build(14));
  return s + check(kept);
}
