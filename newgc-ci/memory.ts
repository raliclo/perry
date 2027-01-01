// Fills about 1 GB, drops it, stays alive for 30 seconds. A 10 ms interval timer measures the delays.
const kind = process.argv[2];
let last = performance.now(), worst = 0, over50 = 0, over100 = 0;
setInterval(() => {
  const now = performance.now(), d = now - last;
  last = now;
  if (d > worst) worst = d;
  if (d > 50) over50++;
  if (d > 100) over100++;
}, 10);
function phase(name: string): void {
  console.log(`PHASE ${name} worst=${worst.toFixed(1)} over50=${over50} over100=${over100}`);
  worst = 0; over50 = 0; over100 = 0;
}
let keep: any[] | null = [];
let made = 0;
const total = kind === "buffers" ? 16384 : 8000000;
const step = kind === "buffers" ? 64 : 20000;
function fill(): void {
  const list = keep as any[];
  for (let i = 0; i < step; i++, made++) {
    if (kind === "buffers") list.push(Buffer.alloc(65536, 1));
    else list.push({ id: made, name: "n" + made, next: null });
  }
  if (made < total) { setTimeout(fill, 0); return; }
  phase("filled");
  setTimeout(() => {
    phase("held");
    keep = null;
    setTimeout(() => {
      phase("dropped1s");
      setTimeout(() => { phase("end"); setTimeout(() => process.exit(0), 1000); }, 29000);
    }, 1000);
  }, 2000);
}
setTimeout(() => { phase("start"); fill(); }, 1000);
