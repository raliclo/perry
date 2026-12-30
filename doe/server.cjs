// The workloads: a small answer, 20 kB, and a chunked answer that ends in the tick of its last write.
"use strict";
const http = require("node:http");
const big = "0123456789abcdef".repeat(1280);
const options = process.env.CHECK ? { connectionsCheckingInterval: +process.env.CHECK } : {};
http.createServer(options, (req, res) => {
  if (req.url === "/hello") return res.end("Hello, World!");
  if (req.url === "/big") { res.setHeader("content-type", "text/plain"); return res.end(big); }
  if (req.url === "/chunked") { res.setHeader("content-type", "text/plain"); res.write("a first piece\n"); setImmediate(() => { res.write("the last piece\n"); res.end(); }); return; }
  if (req.url === "/same") { res.setHeader("content-type", "text/plain"); res.write("a first piece\n"); return res.end("the last piece\n"); }
  res.statusCode = 404; res.end();
}).listen(+process.env.PORT, "127.0.0.1");
