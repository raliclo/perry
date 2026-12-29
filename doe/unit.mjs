// unit.mjs MODE N: N calls of one kind; prints a result that Node prints too.
const [mode, count] = [process.argv[2], +process.argv[3]];
const any = (x) => [x][0];
class Plain { constructor(k) { this.k = k; } step(x) { return this.k + x; } match(x) { return this.k === x ? 1 : 0; } }
const u = any(new Uint8Array(64)), src = new Uint8Array(16).fill(3), buf = any(Buffer.from("hello world, this is a small buffer")), needle = Buffer.from("small");
const own = any({ k: 1, match(x) { return this.k === x ? 1 : 0; }, two(a, b) { return this.k + a + b; } }), inst = any(new Plain(2)), list = any([1, 2]), map = any(new Map([[1, 2]])), set = any(new Set([1]));
const modes = {
  // never uses a changed path
  plain(n) { let s = 0; for (let i = 0; i < n; i++) s = (s + inst.step(i) + map.get(1) + (set.has(i) ? 1 : 0)) % 1000003; return s; },
  set(n) { for (let i = 0; i < n; i++) u.set(src, i & 31); return u.join(); },
  sub(n) { let s = 0; for (let i = 0; i < n; i++) s += u.subarray(i & 31).length; return s; },
  // the method is read before the arguments
  subsplit(n) { const at = any((i) => i & 31); let s = 0; for (let i = 0; i < n; i++) s += u.subarray(at(i)).length; return s; },
  bufindex(n) { let s = 0; for (let i = 0; i < n; i++) s += buf.indexOf(needle); return s; },
  buftext(n) { let s = 0; for (let i = 0; i < n; i++) s += buf.toString("latin1", 0, 5).length; return s; },
  shared(n) { let s = 0; for (let i = 0; i < n; i++) s += own.match(1) + inst.match(2); return s; },
  // a name shared with String that is a String's here: the probe is never asked
  text(n) { const t = any("abcabc"); let s = 0; for (let i = 0; i < n; i++) s += t.substring(i & 3).length; return s; },
  spread(n) { let s = 0; for (let i = 0; i < n; i++) s = (s + own.two(...list)) % 1000003; return s; },
};
console.log(mode, modes[mode](count));
