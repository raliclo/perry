// the read of #17617 and the v4() of uuid
const v = process.argv[2], N = Number(process.argv[3]);
const ops: Record<string, () => number> = { uuid_v4: () => (crypto.randomUUID ? crypto.randomUUID().length : 0), read_only: () => (crypto.randomUUID ? 36 : 0) };
const op = ops[v]; let acc = 0;
const t0 = performance.now();
for (let i = 0; i < N; i++) acc += op();
console.log(`checksum=${acc} ms=${(performance.now() - t0).toFixed(3)}`);
