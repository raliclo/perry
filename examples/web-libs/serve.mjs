// Static file server for the examples: node serve.mjs [dir] [port] [--csp "<policy>"]
// Sends .wasm as application/wasm (WebAssembly.instantiateStreaming refuses any other
// type) and every response with the Content-Security-Policy given, so a page that
// works here works under that policy. The default policy is the strictest one a
// split-layout Perry page runs under.
import { createServer } from "node:http";
import { readFile, stat } from "node:fs/promises";
import { extname, join, resolve, sep } from "node:path";

const args = process.argv.slice(2);
const cspAt = args.indexOf("--csp");
const csp = cspAt >= 0
  ? args.splice(cspAt, 2)[1]
  : "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'";
const root = resolve(args[0] ?? ".");
const port = Number(args[1] ?? 8000);
const types = {
  ".html": "text/html; charset=utf-8", ".js": "text/javascript", ".mjs": "text/javascript",
  ".css": "text/css", ".wasm": "application/wasm", ".json": "application/json",
};

createServer(async (req, res) => {
  const path = decodeURIComponent(new URL(req.url, "http://x").pathname);
  let file = join(root, path);
  if (file !== root && !file.startsWith(root + sep)) { res.writeHead(403).end(); return; }
  try {
    if ((await stat(file)).isDirectory()) file = join(file, "index.html");
    const body = await readFile(file);
    res.writeHead(200, {
      "Content-Type": types[extname(file)] ?? "application/octet-stream",
      "Content-Security-Policy": csp,
      "Cache-Control": "no-cache",
    });
    res.end(body);
  } catch {
    res.writeHead(404, { "Content-Security-Policy": csp }).end("not found");
  }
}).listen(port, "127.0.0.1", () => {
  console.log(`serving ${root} at http://127.0.0.1:${port}/`);
  console.log(`Content-Security-Policy: ${csp}`);
});
