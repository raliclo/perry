// A server that is idle for seconds: it reads JSON answers, keeps one point in EVERY of the last SERIES of them and drops the rest;
// after every collection it rests PAUSE ms. Usage: idle-server RESTS PAUSE SERIES EVERY
import http from "node:http";

const limit = Number(process.argv[2] ?? "60");
const pause = Number(process.argv[3] ?? "3600");
const series = Number(process.argv[4] ?? "12");
const every = Number(process.argv[5] ?? "4");
const POINTS = 600;

type Point = { at: number; value: number; label: string };
const kept: Point[][] = [];
let served = 0;
const server = http.createServer((req, res) => {
  served++;
  res.end(JSON.stringify({ series: kept.length, served }));
});

function answer(seed: number): string {
  const rows: string[] = [];
  for (let i = 0; i < POINTS; i++) rows.push(`{"at":${seed + i},"value":${(seed * 7 + i * 13) % 1000},"label":"p${(seed + i) % 5000}","note":"unused text ${i}"}`);
  return `{"rows":[${rows.join(",")}]}`;
}

let done = 0, rests = 0, sum = 0, peak = 0, used = 0;
function refresh(): void {
  const read = JSON.parse(answer(done * 31)) as { rows: Point[] };
  const points: Point[] = [];
  for (const r of read.rows) {
    sum = (sum + r.value) % 1000003;
    if (r.at % every === 0) points.push({ at: r.at, value: r.value, label: r.label });
  }
  kept.push(points);
  if (kept.length > series) kept.shift();
  done++;
}
// Works until memory was collected, then rests: the idle collection finds a nursery with survivors only.
function work(): void {
  const now = process.memoryUsage();
  const rss = now.rss / 1048576;
  if (rss > peak) peak = rss;
  if (now.heapUsed < used) {
    used = now.heapUsed;
    rests++;
    console.log(`rest ${rests} rss ${rss.toFixed(1)} peak ${peak.toFixed(1)}`);
    if (rests >= limit) { server.close(); return; }
    setTimeout(work, pause);
    return;
  }
  refresh();
  used = process.memoryUsage().heapUsed;
  setTimeout(work, 20);
}
server.listen(0, "127.0.0.1", work);
