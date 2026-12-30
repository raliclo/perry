// unit KIND N: N operations of one kind on `arguments` or private members, for counting. / 重複 N 次同一種操作，用於計數
const what = process.argv[2], n = Number(process.argv[3]);
const keep = new Array(64), bag = {};
// A value no compile-time fact names. / 編譯期無法得知型別的值
function opaque(v) { const k = "k" + process.argv.length; bag.a = 1; bag.b = "s"; bag.c = () => 1; bag[k] = v; return bag[process.argv[9] || k]; }
function mergeArgs() { const obj = arguments.length > 0 && arguments[0] !== undefined ? arguments[0] : {}; const d = arguments.length > 1 ? arguments[1] : undefined; return d ? obj : obj; }
function mergeStrict() { "use strict"; const obj = arguments.length > 0 && arguments[0] !== undefined ? arguments[0] : {}; const d = arguments.length > 1 ? arguments[1] : undefined; return d ? obj : obj; }
function mergeNamed(a, b) { const obj = a !== undefined ? a : {}; return b ? obj : obj; }
function escape(date, c) { c.date = date; c.args = arguments; return c; }
function sumArgs() { let s = 0; for (let i = 0; i < arguments.length; i++) s += arguments[i]; return s; }
class Priv {
  #x = 0; #y = 1;
  inc(d) { this.#x = this.#x + d; return this.#x; }
  get() { return this.#x + this.#y; }
  #m(v) { return v + this.#y; }
  callM(v) { return this.#m(v); }
  get #a() { return this.#x; }
  set #a(v) { this.#x = v; }
  acc(v) { this.#a = v; return this.#a; }
  loop(n) { let s = 0; for (let i = 0; i < n; i++) { this.#x = i; s += this.#x + this.#y; } return s; }
  static has(o) { return #x in o; }
}
class Pub {
  x = 0; y = 1;
  inc(d) { this.x = this.x + d; return this.x; }
  get() { return this.x + this.y; }
  m(v) { return v + this.y; }
  callM(v) { return this.m(v); }
  get a() { return this.x; }
  set a(v) { this.x = v; }
  acc(v) { this.a = v; return this.a; }
  loop(n) { let s = 0; for (let i = 0; i < n; i++) { this.x = i; s += this.x + this.y; } return s; }
}
class PrivF { #x = 0; #y = 1; inc(d) { this.#x = this.#x + d; return this.#x + this.#y; } }
class PubF { x = 0; y = 1; inc(d) { this.x = this.x + d; return this.x + this.y; } }
class Bump { #n = 0; #arr = [1, 2, 3]; #bump(x) { this.#n = this.#n + x; } step(i) { this.#bump(this.#arr[i % 3]); return this.#n; } }
class BumpPub { n = 0; arr = [1, 2, 3]; bump(x) { this.n = this.n + x; } step(i) { this.bump(this.arr[i % 3]); return this.n; } }
const a = new Priv(), b = new Pub(), p = new Bump(), q = new BumpPub(), ao = opaque(new Priv()), bo = opaque(new Pub()), via = opaque(mergeArgs);
let s = 0;
function main() {
  let i = 0;
  switch (what) {
    case "readArgs": for (; i < n; i++) { const o = mergeArgs({ date: i }, keep); s += o.date; } break;
    case "readStrict": for (; i < n; i++) { const o = mergeStrict({ date: i }, keep); s += o.date; } break;
    case "readNamed": for (; i < n; i++) { const o = mergeNamed({ date: i }, keep); s += o.date; } break;
    case "readIndirect": for (; i < n; i++) { const o = via({ date: i }, keep); s += o.date; } break;
    case "readLoop": for (; i < n; i++) s += sumArgs(i, 1, 2); break;
    case "escapeArgs": for (; i < n; i++) { const o = escape(i, { k: 1 }); keep[i & 63] = o; s += o.args.length; } break;
    case "bumpPriv": for (; i < n; i++) s = p.step(i); break;
    case "bumpPub": for (; i < n; i++) s = q.step(i); break;
    case "loopPriv": s = a.loop(n); break;
    case "loopPub": s = b.loop(n); break;
    case "getPriv": for (; i < n; i++) s += a.get(); break;
    case "getPub": for (; i < n; i++) s += b.get(); break;
    case "incPrivOp": for (; i < n; i++) s += ao.inc(1) & 1; break;
    case "incPubOp": for (; i < n; i++) s += bo.inc(1) & 1; break;
    case "callPrivOp": for (; i < n; i++) s += ao.callM(i); break;
    case "callPubOp": for (; i < n; i++) s += bo.callM(i); break;
    case "accPriv": for (; i < n; i++) s += a.acc(i); break;
    case "accPub": for (; i < n; i++) s += b.acc(i); break;
    case "hasPriv": for (; i < n; i++) s += Priv.has(ao) ? 1 : 0; break;
    case "newPriv": for (; i < n; i++) { const o = new Priv(); keep[i & 63] = o; s += o.inc(1); } break;
    case "newPub": for (; i < n; i++) { const o = new Pub(); keep[i & 63] = o; s += o.inc(1); } break;
    case "newPrivF": for (; i < n; i++) { const o = new PrivF(); keep[i & 63] = o; s += o.inc(1); } break;
    case "newPubF": for (; i < n; i++) { const o = new PubF(); keep[i & 63] = o; s += o.inc(1); } break;
    // Uses neither in the loop. / 迴圈內兩者皆不使用
    case "never": { const m = {}; for (; i < n; i++) { const o = { x: i, y: [i] }; m[i & 63] = o; s += o.y[0] + `${i}`.length + (m[i & 31]?.x ?? 0); } break; }
    default: throw new Error(what);
  }
}
main();
console.log(what, s);
