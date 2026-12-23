// "RefCell already borrowed" (gc/malloc.rs) in a node:http server without
// fetch, promises or files. Every open connection has a native cell in malloc
// space that points to its Socket object. Bursts leave an old generation with
// many almost empty blocks; the loop goes quiet while clients keep their
// connections open; the idle compaction moves the Socket objects, and its
// fix-up walk checks the moved child against the malloc registry while it
// still borrows that registry. Prints "survived" when the fault is absent.
import * as http from "node:http";
import * as net from "node:net";
const dense: any[] = [], sparse: any[] = [], clients: any[] = [];
let live: any[] = [];
let port = 0, served = 0;
function rows(n: number) {
  const a: any[] = [];
  for (let i = 0; i < n; i++) a.push({ i, s: "row-" + i, t: [i, i + 1, i + 2], o: { a: i, b: "x" + i } });
  return a;
}
const srv = http.createServer((req, res) => { served++; res.end("ok"); });
srv.keepAliveTimeout = 120000;
srv.listen(0, "127.0.0.1", () => { port = (srv.address() as any).port; });
let round = 0;
setInterval(() => {
  round++;
  if (round <= 10) {
    live = rows(120000);
    const step = round <= 4 ? 10 : 3000;
    const into = round <= 4 ? dense : sparse;
    for (let i = 0; i < live.length; i += step) into.push(live[i]);
    for (let i = 0; i < 20; i++) {
      const c = net.connect(port, "127.0.0.1", () => c.write("GET / HTTP/1.1\r\nHost: a\r\n\r\n"));
      c.on("data", () => {}); c.on("error", () => {});
      clients.push(c);
    }
  } else live = [];
  if (round % 10 === 0) console.log("tick", round, dense.length, sparse.length, clients.length, served);
  if (round >= 80) { console.log("survived"); process.exit(0); }
}, 500);
