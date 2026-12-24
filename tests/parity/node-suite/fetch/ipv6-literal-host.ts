// fetch() of a URL with an IPv6 address: the lookup and the certificate check
// get the address, the Host header and `response.url` keep the brackets.
import http from "node:http";
import https from "node:https";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";

const marker = "__fetch_ipv6_child__";
const file = (name: string) => `tests/parity/node-suite/tls/fixtures/ipv6-loopback-${name}.pem`;
const pem = (name: string) => readFileSync(file(name));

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
if (process.argv.includes(marker)) {
  await run("http", http.createServer(handler));
  await run("https", https.createServer({ key: pem("key"), cert: pem("cert") }, handler));
} else {
  // The child trusts the certificate; NODE_EXTRA_CA_CERTS is read at start-up.
  const script = process.argv[1];
  const self = typeof script === "string" && script.endsWith(".ts") ? [script] : [];
  const child = spawnSync(process.execPath, [...self, marker], {
    encoding: "utf8",
    env: { ...process.env, NODE_EXTRA_CA_CERTS: file("cert") },
    timeout: 20000,
  });
  console.log(child.status, child.stdout.trim());
}
