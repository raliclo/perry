class A { constructor(x) { this.x = x } }
class B extends A { constructor(x) { super(x); this.y = 1 } }
function F(x) { this.x = x }
module.exports = { A, B, F };
// As a bundle holds its classes: inside a function, using that function's locals. / 如同打包檔：類別放在函式內並使用其區域變數
;(function (m) {
  const d = { k: 1 }, e = [1], f = function () { return 7 }
  class C { constructor(x) { this.x = x; this.d = d; this.e = e } }
  class D extends C { constructor(x) { super(x); this.f = f } }
  class G { constructor(x, y = 2, ...z) { this.x = x; this.y = y; this.z = z; this.d = d } }
  Object.assign(m.exports, { C, D, G })
})(module)
