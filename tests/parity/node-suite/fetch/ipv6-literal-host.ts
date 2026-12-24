// parity-env: NODE_EXTRA_CA_CERTS=tests/parity/node-suite/tls/fixtures/ipv6-loopback-cert.pem
// fetch() of a URL with an IPv6 address: the lookup and the certificate check
// get the address, the Host header and `response.url` keep the brackets.
import http from "node:http";
import https from "node:https";
import { readFileSync } from "node:fs";

const pem = (name: string) =>
  readFileSync(`tests/parity/node-suite/tls/fixtures/ipv6-loopback-${name}.pem`);

async function run(scheme: string, server: http.Server | https.Server) {
  await new Promise<void>((done) => server.listen(0, "::1", done));
  const port = String((server.address() as any).port);
  const hide = (text: string) => text.replace(port, "PORT");
  try {
    const response = await fetch(`${scheme}://[::1]:${port}/path`);
    console.log(scheme, response.status, hide(await response.text()), hide(response.url));
  } catch (error: any) {
    console.log(scheme, error.message, error.cause?.code, hide(String(error.cause?.message)));
  }
  server.close();
  server.closeAllConnections();
}

const handler: http.RequestListener = (req, res) => { res.end(`${req.headers.host} ${req.url}`); };
await run("http", http.createServer(handler));
await run("https", https.createServer({ key: pem("key"), cert: pem("cert") }, handler));
