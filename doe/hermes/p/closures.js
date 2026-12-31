// size: 12000000
function counter(step) { let c = 0; return { inc: () => (c = (c + step) | 0), get: () => c }; }
function apply(f, x) { return f(x); }
function main(n) {
  const cs = [counter(1), counter(2), counter(3)]; let s = 0;
  for (let i = 0; i < n; i++) { cs[i % 3].inc(); const k = i & 15; s = (s + apply((x) => x * 2 + k, i & 255)) | 0; }
  return s + ":" + cs.map((c) => c.get()).join();
}
