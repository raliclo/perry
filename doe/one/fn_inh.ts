function D(this: any, v: number) { this.a = v; this.b = v; } (D as any).prototype.m = function () { return 1; }; (D as any).prototype.DB = 26;
const objs: any[] = []; for (let i = 0; i < 64; i++) objs.push(new (D as any)(i));
function run(n: number) { let a = 0; for (let i = 0; i < n; i++) { const o = objs[i & 63]; a += o.DB === undefined ? 1 : 2; } return a; }
const n = Number(process.argv[2]); run(n / 5 | 0); const t0 = performance.now(); const r = run(n); console.log(`sum=${r} ms=${(performance.now() - t0).toFixed(2)}`);
