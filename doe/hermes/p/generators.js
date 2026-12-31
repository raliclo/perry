// size: 8000000
function* range(a, b) { for (let i = a; i < b; i++) yield i; }
function* evens(it) { for (const x of it) if ((x & 1) === 0) yield x; }
function main(n) {
  let s = 0; for (const x of evens(range(0, n))) s = (s + x) | 0;
  const it = range(0, 10); let r = it.next(); while (!r.done) { s += r.value; r = it.next(); }
  return s;
}
