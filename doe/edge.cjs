// What the three switches could break: framing at the end of a body, and every time limit of a connection.
"use strict";
const http = require("node:http");
const server = http.createServer({ connectionsCheckingInterval: 100 }, (req, res) => {
  const url = new URL(req.url, "http://a"), q = url.searchParams, set = (k) => { if (q.has(k)) server[k] = +q.get(k); };
  set("keepAliveTimeout"); set("keepAliveTimeoutBuffer"); set("headersTimeout"); set("requestTimeout"); set("timeout");
  const again = (n, f) => { let i = 0; const step = () => (++i < n ? Promise.resolve().then(step) : f()); step(); };
  switch (url.pathname) {
    case "/plain": return res.end("ok");
    case "/slow": return setTimeout(() => res.end("slow"), +q.get("ms"));
    case "/block": { const t = Date.now(); while (Date.now() - t < +q.get("ms")); return res.end("blocked"); }
    case "/sync": res.write("abc"); return res.end();
    case "/endchunk": res.write("abc"); return res.end("def");
    case "/endonly": res.flushHeaders(); return res.end("def");
    case "/empty": res.flushHeaders(); return res.end();
    case "/head": res.write("abc"); return res.end("def");
    case "/length": res.setHeader("content-length", 6); res.write("abc"); return res.end("def");
    case "/trailer": res.setHeader("trailer", "x-t"); res.write("abc"); res.addTrailers({ "x-t": "1" }); return res.end();
    case "/binary": res.write(Buffer.from([0, 255, 13, 10])); return res.end(Buffer.from([13, 10, 48]));
    case "/large": res.write("x".repeat(300000)); return res.end("y".repeat(300000));
    case "/corked": res.cork(); res.write("a"); res.write("b"); res.uncork(); res.write("c"); return res.end("d");
    case "/micro": res.write("abc"); return again(20, () => res.end("z"));
    case "/tick": res.write("abc"); return process.nextTick(() => res.end("z"));
    case "/immediate": res.write("abc"); return setImmediate(() => res.end("z"));
    case "/three": res.write("a"); return setImmediate(() => { res.write("b"); setImmediate(() => { res.write("c"); res.end("d"); }); });
    case "/nocontent": res.statusCode = 204; return res.end();
    case "/order": {
      const log = []; res.on("finish", () => log.push("finish")); res.on("close", () => { log.push("close"); server.last = log.join(); });
      res.write("a", () => log.push("w1")); res.write("b", () => log.push("w2")); process.nextTick(() => log.push("tick")); Promise.resolve().then(() => log.push("micro"));
      res.end("c", () => log.push("end")); log.push("sync"); return;
    }
    case "/last": return res.end(server.last);
    case "/pipe": return new Response(q.get("t")).body.pipeTo(new WritableStream({ write(c) { res.write(c); }, close() { res.end(); } }));
    case "/post": { let n = 0; req.on("data", (d) => (n += d.length)); return req.on("end", () => res.end("got " + n)); }
    case "/quit": res.end(); return setImmediate(() => process.exit(0));
  }
  res.statusCode = 404; res.end();
});
server.listen(+process.env.PORT, "127.0.0.1");
