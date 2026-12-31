// A server that is idle for seconds: every PAUSE ms a refresh reads one JSON answer per series, keeps the points of the last
// refreshes and drops everything else; between two refreshes nothing happens. Usage: idle-server REFRESHES PAUSE SERIES
import http from "node:http";

const refreshes = Number(process.argv[2] ?? "450");
const pause = Number(process.argv[3] ?? "4000");
const series = Number(process.argv[4] ?? "8");
const POINTS = 600, KEPT = 3;

type Point = { at: number; value: number; label: string };
const kept: Point[][][] = [];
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

let done = 0, sum = 0, peak = 0;
function refresh(): void {
  const all: Point[][] = [];
  for (let s = 0; s < series; s++) {
    const read = JSON.parse(answer(done * 31 + s)) as { rows: Point[] };
    const points: Point[] = [];
    for (const r of read.rows) {
      sum = (sum + r.value) % 1000003;
      if (r.at % 4 === 0) points.push({ at: r.at, value: r.value, label: r.label });
    }
    all.push(points);
  }
  kept.push(all);
  if (kept.length > KEPT) kept.shift();
  done++;
  const rss = process.memoryUsage().rss / 1048576;
  if (rss > peak) peak = rss;
  if (done % 5 === 0 || done === refreshes) console.log(`refresh ${done} rss ${rss.toFixed(1)} peak ${peak.toFixed(1)} sum ${sum}`);
  if (done < refreshes) setTimeout(refresh, pause);
  else server.close();
}
server.listen(0, "127.0.0.1", refresh);
