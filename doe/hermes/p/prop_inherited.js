// size: 24000000
class Base {} Base.prototype.kind = 3; Base.prototype.step = 5;
class Mid extends Base { constructor(i) { super(); this.x = i; } }
class Leaf extends Mid { constructor(i) { super(i); this.y = i * 2; } }
function main(n) {
  const os = []; for (let i = 0; i < 16; i++) os.push(new Leaf(i));
  let s = 0;
  for (let i = 0; i < n; i++) { const o = os[i & 15]; s = (s + o.kind + o.step + o.y) | 0; }
  return s;
}
