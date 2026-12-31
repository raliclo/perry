// Live data (about 260k objects, partly replaced) and 4000 steps of new objects; the longest and the 99th percentile step in ms.
class Node { constructor(l, r) { this.l = l; this.r = r; } }
function build(d) { return d === 0 ? new Node(null, null) : new Node(build(d - 1), build(d - 1)); }
const kept = []; for (let i = 0; i < 128; i++) kept.push(build(10));
const ms = []; let s = 0;
for (let i = 0; i < 4000; i++) {
  const t = Date.now(); const x = build(9); if ((i & 7) === 0) kept[(i >> 3) & 127] = build(10); s += x.l === null ? 0 : 1; ms.push(Date.now() - t);
}
ms.sort((a, b) => a - b);
const out_ = globalThis.print || console.log;
out_("R " + s + " max:" + ms[3999] + " p99:" + ms[3960] + " sum:" + ms.reduce((a, b) => a + b, 0));
