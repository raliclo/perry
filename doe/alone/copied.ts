const o: any = { n: 1, l: [1, 2] };
function work() { return (() => { const p: any = [o.n, o.l.length]; const q: any = p[0] + o.n; return q + o.l[1]; })(); }
const first = work(); let t = 0;
for (let i = 0; i < 3e7; i++) t += work();
console.log(first, t);
