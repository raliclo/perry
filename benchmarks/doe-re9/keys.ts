// the enumerate phase of #14976, one operation at a time
const F = ["id", "threadId", "role", "text", "createdAt", "updatedAt", "status", "model", "turnId", "seq", "parentId", "attachments", "tokens", "approval", "error", "branch"];
const v = process.argv[2], R = Number(process.argv[3]);
const objs: any[] = [];
for (let i = 0; i < 4000; i++) { const o: any = { kind: "k" + (i % 12) }; const fam = i % 12; for (let f = 0; f < 6 + (fam % 6); f++) o[F[(f * (fam + 1) + fam) % 16]] = i; objs.push(o); }
function forin() { let k = 0; for (let r = 0; r < R; r++) for (let i = 0; i < objs.length; i++) { const o = objs[i]; for (const q in o) k += q.length; } return k; }
function keys() { let k = 0; for (let r = 0; r < R; r++) for (let i = 0; i < objs.length; i++) k += Object.keys(objs[i]).length; return k; }
const t0 = performance.now();
const k = v === "forin" ? forin() : keys();
console.log(`checksum=${k} ms=${(performance.now() - t0).toFixed(3)}`);
