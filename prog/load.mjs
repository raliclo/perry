// load.mjs PORT REQUESTS CONCURRENCY : keep-alive load, prints ok / failed
import http from "node:http";
const [port, total, conc] = process.argv.slice(2).map(Number);
const agent = new http.Agent({ keepAlive: true, maxSockets: conc });
let sent = 0, ok = 0, bad = 0;
const one = () => new Promise((done) => {
  const go = () => {
    if (sent >= total) return done();
    sent++;
    const r = http.request({ port, path: "/p" + (sent % 50), agent }, (res) => { res.resume(); res.on("end", () => { ok++; go(); }); });
    r.on("error", () => { bad++; setTimeout(go, 20); }); r.end();
  };
  go();
});
await Promise.all(Array.from({ length: conc }, one));
console.log("ok", ok, "failed", bad); process.exit(0);
