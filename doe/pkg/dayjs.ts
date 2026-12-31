import dayjs from "dayjs";
import utc from "dayjs/plugin/utc.js";
dayjs.extend(utc);
const n = Number(process.argv[2]); let t = 0;
const run = (n: number) => { for (let i = 0; i < n; i++) { const d = dayjs.utc(1.6e12 + i * 86400000); t = (t + d.year() + d.month() + d.add(1, "day").date() + d.startOf("month").valueOf() % 1000 + d.format("YYYY-MM-DD").length) | 0; } };
run(n / 5 | 0); const t0 = performance.now(); run(n); console.log(`sum=${t} ms=${(performance.now() - t0).toFixed(2)}`);
