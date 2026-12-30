const holds: any = { p: 0, q: 0, r: 0 };
class K { a = 1; put(v: any) { const s: any = this; s.p = [v]; s.q = `q${v}`; s.r = v; return s; } }
const keep: any[] = []; let bad = 0;
const old: any[] = []; for (let i = 0; i < 2000; i++) old.push(i & 1 ? new K() : {} as any);
for (let i = 0; i < 400000; i++) { const g = { i, s: "x" + i }; if (i % 200 === 0) keep.push(g); }
function put(o: any, v: number) { o.p = [v]; o.q = `q${v}`; o.r = v; }
for (let i = 0; i < old.length; i++) { if (i & 1) old[i].put(i); else put(old[i], i); for (let j = 0; j < 200; j++) keep[j % keep.length] = { j: [j] }; }
for (let i = 0; i < old.length; i++) if (old[i].p[0] !== i || old[i].q !== "q" + i || old[i].r !== i) bad++;
console.log("bad", bad);
console.log(Object.keys(holds).length);
