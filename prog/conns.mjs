// conns.mjs PORT SECONDS CONCURRENCY : steady load; a new connection every 60 requests, old ones stay open.
import net from "node:net";
const [port, secs, conc] = process.argv.slice(2).map(Number);
let ok = 0, bad = 0; const open = [];
const connect = () => {
  const c = net.connect(port, "127.0.0.1"); if (open.length < 400) open.push(c);
  let left = 60, buf = "", failed = false;
  const ask = () => c.write("GET /p" + (ok % 50) + " HTTP/1.1\r\nHost: a\r\n\r\n");
  c.on("connect", ask);
  c.on("error", () => { if (!failed) { failed = true; bad++; setTimeout(connect, 200); } });
  c.on("data", (d) => {
    buf += d.toString("latin1");
    const h = buf.indexOf("\r\n\r\n"); if (h < 0) return;
    const m = /content-length: (\d+)/i.exec(buf.slice(0, h));
    if (!m || buf.length < h + 4 + Number(m[1])) return;
    buf = ""; ok++;
    if (--left > 0) ask(); else connect();
  });
};
for (let i = 0; i < conc; i++) connect();
setTimeout(() => { console.log("answered", ok, "connection errors", bad, "connections", open.length); process.exit(0); }, secs * 1000);
