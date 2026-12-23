// The same crash in a plain node:http server: no fetch, no promise, no file.
// Every open connection has a native cell in malloc space that points to its
// Socket object. The request handler leaves an old generation with many almost
// empty blocks; when requests stop and clients keep their connections open, the
// idle compaction moves the Socket objects and the fix-up walk panics.
// The program is its own client: `node sock.ts` / `./sock` prints "survived".
import * as http from "node:http";
import * as net from "node:net";
const dense: any[] = [], sparse: any[] = [];
const cache = new Map<string, string>();
let n = 0;
function rows(k: number) {
  const a: any[] = [];
  for (let i = 0; i < k; i++) a.push({ i, s: "row-" + i, t: [i, i + 1, i + 2], o: { a: i, b: "x" + i } });
  return a;
}
const srv = http.createServer((req, res) => {
  n++;
  const a = rows(2000);
  if (n <= 240) { for (let i = 0; i < a.length; i += 10) dense.push(a[i]); }
  else if (n % 4 === 0) sparse.push(a[0]);
  let page = "<ul>";
  for (let i = 0; i < 400; i++) page += "<li>" + a[i].s + "</li>";
  cache.set("/p" + (n % 50), page);
  res.setHeader("content-type", "text/html");
  res.end(page);
});
srv.keepAliveTimeout = 120000;
const TOTAL = 3000, PER_CONN = 60;
if (process.env.PORT) srv.listen(Number(process.env.PORT));
else srv.listen(0, "127.0.0.1", () => {
  const port = (srv.address() as any).port;
  let sent = 0;
  const open: any[] = [];
  const connect = () => {
    const c = net.connect(port, "127.0.0.1");
    open.push(c);                       // stays open after its last request
    let left = PER_CONN, buf = "";
    const ask = () => { sent++; c.write("GET /p" + (sent % 50) + " HTTP/1.1\r\nHost: a\r\n\r\n"); };
    c.on("connect", ask);
    c.on("error", () => {});
    c.on("data", (d: any) => {
      buf += d.toString("latin1");
      if (buf.indexOf("</ul>") < 0 && buf.indexOf("\r\n0\r\n") < 0) { const h = buf.indexOf("\r\n\r\n"); if (h < 0) return; }
      const h = buf.indexOf("\r\n\r\n"); if (h < 0) return;
      const m = /content-length: (\d+)/i.exec(buf.slice(0, h));
      if (!m || buf.length < h + 4 + Number(m[1])) return;
      buf = "";
      if (--left > 0) ask(); else if (sent < TOTAL) connect(); else console.log("load done", n, "requests,", open.length, "open connections");
    });
  };
  connect();
  setTimeout(() => { console.log("survived"); process.exit(0); }, Number(process.env.RUN_MS || 45000));
});
setInterval(() => { if (sparse.length > 5000) sparse.length = 0; }, 4000);
