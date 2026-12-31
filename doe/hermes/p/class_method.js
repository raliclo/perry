// size: 16000000
class A { constructor(v) { this.v = v; } get val() { return this.v; } add(x) { return this.v + x; } }
class B extends A { add(x) { return super.add(x) + 1; } }
class C extends B { constructor(v) { super(v); this.w = 2; } add(x) { return super.add(x) + this.w; } }
function main(n) {
  const os = [new A(1), new B(2), new C(3), new C(4)]; let s = 0;
  for (let i = 0; i < n; i++) { const o = os[i & 3]; s = (s + o.add(i & 7) + o.val) | 0; }
  return s;
}
