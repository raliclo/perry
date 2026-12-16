// #11046: undici's own request(), compiled from real source, must complete a
// GET against a local http server.
//
// Pre-fix, `require('undici')` threw at module init with
// "Cannot read properties of undefined (reading 'length')": undici's
// subresource-integrity module calls crypto.getHashes() on a receiver the
// compiler cannot prove is node:crypto, js_crypto_native_dispatch had no arm
// for it and answered undefined. Fixed by 6b433df59dd.
//
// Needs `undici` (8.9.0 when filed) in the root devDependencies, or Node
// cannot load it. CommonJS (.cts) like the issue fixture: the root is ESM.
const http = require("http");
const { request } = require("undici");

const server = http.createServer((req: any, res: any) => {
  if (req.method === "GET" && req.url === "/json") {
    res.setHeader("content-type", "application/json");
    res.end(JSON.stringify({ hello: "world" }));
  }
});

server.listen(0, async () => {
  const port = server.address().port;
  const { statusCode, body } = await request(`http://127.0.0.1:${port}/json`);
  console.log("GET statusCode:", statusCode);
  console.log("GET json:", await body.text());
  server.close();
});
