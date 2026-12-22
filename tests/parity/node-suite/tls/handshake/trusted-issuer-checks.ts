// A trusted certificate ends a chain only when it is self-signed (or with
// `allowPartialTrustChain`), and issues one only when it is valid, a CA, and
// may sign certificates for servers. `ca` with an untrusted issuer must refuse
// on `tls.connect` and HTTPS alike; ordinary chains must still pass (#17559).
// Certificates: fixtures/trust-certs.sh.
import tls from "node:tls";
import https from "node:https";
import { readFileSync } from "node:fs";

const fixture = new URL("../fixtures/", import.meta.url);
const read = (name: string) => readFileSync(new URL(name, fixture), "utf8");
const key = read("localhost-key.pem");
const certificates = new Map<string, string>();
for (const part of read("trust-certs.pem").split("== ").slice(1)) {
  const end = part.indexOf("\n");
  certificates.set(part.slice(0, end), part.slice(end + 1));
}
certificates.set("junk", "not a certificate");
certificates.set("broken", "-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----\n");
const pems = (names: string) =>
  names.split(" ").filter(Boolean).map((name) =>
    name.split("+").map((part) => certificates.get(part)!).join(""));

const partial = { allowPartialTrustChain: true };
const host = (servername: string) => ({ servername });
// The names in `ca` (`+` joins two in one PEM), the chain the server presents, and more client options.
const shapes: [string, string, object?][] = [
  // Ordinary chains.
  ["root", "leaf"],
  ["root", "leaf-by-intermediate intermediate"],
  ["root", "leaf-by-intermediate intermediate root"],
  ["root intermediate", "leaf-by-intermediate"],
  ["intermediate root", "leaf-by-intermediate"],
  ["intermediate root", "leaf-by-intermediate intermediate"],
  ["expired-root root", "leaf"],
  ["leaf root", "leaf"],
  ["self-signed", "self-signed"],
  ["self-signed-ca", "self-signed-ca"],
  // Cross-signed: either root is enough, with or without the other's chain.
  ["new-root", "leaf-by-new-root"],
  ["new-root", "leaf-by-new-root cross"],
  ["root", "leaf-by-new-root cross"],
  ["root new-root", "leaf-by-new-root cross"],
  ["new-root", "leaf-by-new-root cross-by-expired"],
  ["expired-root new-root", "leaf-by-new-root cross-by-expired"],
  ["cross root", "leaf-by-new-root"],
  // Trusted, but issued by a certificate that is not.
  ["intermediate", "leaf-by-intermediate intermediate"],
  ["intermediate", "leaf-by-intermediate"],
  ["intermediate", "leaf-by-intermediate intermediate root"],
  ["cross", "leaf-by-new-root"],
  ["leaf", "leaf"],
  ["intermediate", "leaf-by-intermediate intermediate", partial],
  ["intermediate", "leaf-by-intermediate", partial],
  ["ca-leaf", "ca-leaf", partial],
  ["leaf", "leaf", partial],
  // An issuer that may not issue the leaf.
  ["no-sign-root", "leaf-by-no-sign-root"],
  ["not-ca-root", "leaf-by-not-ca-root"],
  ["expired-root", "leaf-by-expired-root"],
  ["client-root", "leaf-by-client-root"],
  ["critical-root", "leaf-by-critical-root"],
  ["path-root", "leaf-by-path-intermediate path-intermediate"],
  ["expired-root", "leaf-by-new-root cross-by-expired"],
  ["root", "leaf-by-no-sign-intermediate no-sign-intermediate"],
  ["root no-sign-intermediate", "leaf-by-no-sign-intermediate"],
  ["root", "leaf-by-expired-intermediate expired-intermediate"],
  ["root expired-intermediate", "leaf-by-expired-intermediate"],
  ["expired-intermediate", "leaf-by-expired-intermediate", partial],
  ["twin", "leaf"],
  // A leaf that may not serve TLS.
  ["root", "leaf-crl-usage"],
  ["self-signed-ca-usage", "self-signed-ca-usage"],
  ["self-signed-ca-client", "self-signed-ca-client"],
  // `ca` without a usable certificate trusts nothing.
  ["", "leaf"],
  ["junk", "leaf"],
  ["junk root", "leaf"],
  ["root+broken", "leaf"],
  ["broken+root", "leaf"],
  // Wildcards.
  ["root", "wildcard", host("a.example.com")],
  ["root", "wildcard", host("a.b.example.com")],
  ["root", "wildcard-tld", host("example.com")],
  ["root", "wildcard-tld-cn", host("example.com")],
];

const listen = (server: tls.Server | https.Server) =>
  new Promise<number>((resolve) => {
    server.on("tlsClientError", () => {});
    server.listen(0, "127.0.0.1", () => resolve((server.address() as any).port));
  });
const verdict = (socket: tls.TLSSocket) =>
  socket.authorized ? "authorized" : `not authorized, ${socket.authorizationError}`;

for (const [ca, chain, extra] of shapes) {
  const cert = pems(chain).join("");
  const server = tls.createServer({ key, cert }, (socket) => {
    socket.on("error", () => {});
    socket.end();
  });
  const web = https.createServer({ key, cert }, (_req, res) => res.end("ok"));
  const port = await listen(server);
  const webPort = await listen(web);
  console.log(`${chain} trusting ${ca}${extra ? ` with ${JSON.stringify(extra)}` : ""}`);
  for (const rejectUnauthorized of [true, false]) {
    const options = {
      host: "127.0.0.1", servername: "localhost", ca: pems(ca), rejectUnauthorized, ...extra,
    };
    const viaTls = await new Promise<string>((resolve) => {
      const socket = tls.connect({ ...options, port }, () => {
        resolve(verdict(socket));
        socket.destroy();
      });
      socket.on("error", (e: any) => resolve(`refused, ${e.code}`));
    });
    const viaHttps = await new Promise<string>((resolve) => {
      const req = https.get({ ...options, port: webPort, agent: false }, (res) => {
        resolve(verdict(res.socket as tls.TLSSocket));
        res.resume();
      });
      req.on("error", (e: any) => resolve(`refused, ${e.code}`));
    });
    console.log(`  ${rejectUnauthorized ? "strict" : "lax"}: tls ${viaTls}; https ${viaHttps}`);
  }
  server.close();
  web.close();
}
