// The certificate object of `getPeerCertificate()` and of `checkServerIdentity`
// carries the fingerprints a program pins, and `issuerCertificate` links each
// certificate to its issuer, a root to itself (#17559). Certificates:
// ../fixtures/trust-certs.sh and cause-certs.sh.
import tls from "node:tls";
import https from "node:https";
import { X509Certificate } from "node:crypto";
import { readFileSync } from "node:fs";

const fixture = new URL("../fixtures/", import.meta.url);
const read = (name: string) => readFileSync(new URL(`${name}.pem`, fixture), "utf8");
const key = read("localhost-key");
const pems = (names: string) => names.split(" ").map(read);

const describe = (cert: any) =>
  ["ca", "valid_from", "valid_to", "fingerprint", "fingerprint256", "fingerprint512", "serialNumber"]
    .map((name) => `${name} ${cert[name]}`)
    .join("\n    ");
function chain(cert: any): string {
  const names = [];
  for (let at = cert; at; at = at.issuerCertificate) {
    names.push(at.subject.CN);
    if (at.issuerCertificate === at) return `${names.join(" <- ")} <- itself`;
  }
  return names.join(" <- ");
}

const listen = (server: tls.Server | https.Server) =>
  new Promise<number>((resolve) => {
    server.on("tlsClientError", () => {});
    server.listen(0, "127.0.0.1", () => resolve((server.address() as any).port));
  });
const shapes: [string, string, boolean][] = [
  ["cause-ca", "cause-leaf", true],
  ["cause-ca", "cause-leaf cause-ca", true],
  ["trust-ca", "trust-leaf-by-intermediate trust-intermediate", true],
  ["trust-ca trust-intermediate", "trust-leaf-by-intermediate", true],
  ["cause-self-signed-leaf", "cause-self-signed-leaf", true],
  ["cause-ca", "trust-leaf-by-intermediate trust-intermediate", false],
  ["trust-ca", "cause-leaf", false],
];
for (const [ca, sent, rejectUnauthorized] of shapes) {
  const cert = pems(sent).join("");
  const options = { host: "127.0.0.1", servername: "localhost", ca: pems(ca), rejectUnauthorized };
  const server = tls.createServer({ key, cert }, (socket) => socket.end());
  const port = await listen(server);
  await new Promise<void>((resolve, reject) => {
    const socket = tls.connect({ ...options, port }, () => {
      const plain: any = socket.getPeerCertificate();
      console.log(`${sent} trusting ${ca}: ${chain(socket.getPeerCertificate(true))}`);
      console.log(`  issuerCertificate without detail: ${"issuerCertificate" in plain}`);
      console.log(`    ${describe(plain)}`);
      const same = new X509Certificate(pems(sent)[0]);
      console.log(`  as X509Certificate: ${same.fingerprint256 === plain.fingerprint256}`);
      socket.destroy();
      resolve();
    });
    socket.on("error", reject);
  });
  server.close();
}

const cert = pems("trust-leaf-by-intermediate trust-intermediate").join("");
const web = https.createServer({ key, cert }, (_req, res) => res.end("ok"));
const port = await listen(web);
const pinned = new X509Certificate(pems("trust-leaf-by-intermediate")[0]).fingerprint256;
for (const pin of [pinned, "00:11"]) {
  const outcome = await new Promise<string>((resolve) => {
    const req = https.get({
      host: "127.0.0.1", port, agent: false, servername: "localhost", ca: pems("trust-ca"),
      checkServerIdentity: (_host, peer) => {
        console.log(`https: ${chain(peer)}`);
        return peer.fingerprint256 === pin ? undefined : new Error("not the pinned certificate");
      },
    }, (res) => {
      resolve(`status ${res.statusCode}`);
      res.resume();
    });
    req.on("error", (e) => resolve(e.message));
  });
  console.log(`pinned to ${pin === pinned ? "the leaf" : "another"}: ${outcome}`);
}
web.close();
