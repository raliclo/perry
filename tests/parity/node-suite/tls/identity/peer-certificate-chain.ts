// The certificate object of `getPeerCertificate()` and of `checkServerIdentity`
// carries the fingerprints a program pins, and `issuerCertificate` links each
// certificate to its issuer, a root to itself (#17559). Certificates:
// ../fixtures/trust-certs.sh.
import tls from "node:tls";
import https from "node:https";
import { X509Certificate } from "node:crypto";
import { readFileSync } from "node:fs";

const fixture = new URL("../fixtures/", import.meta.url);
const read = (name: string) => readFileSync(new URL(name, fixture), "utf8");
const key = read("localhost-key.pem");
const certificates = new Map<string, string>();
for (const part of read("trust-certs.pem").split("== ").slice(1)) {
  const end = part.indexOf("\n");
  certificates.set(part.slice(0, end), part.slice(end + 1));
}
const pems = (names: string) => names.split(" ").map((name) => certificates.get(name)!);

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
  ["root", "leaf", true],
  ["root", "leaf root", true],
  ["root", "leaf-by-intermediate intermediate", true],
  ["root intermediate", "leaf-by-intermediate", true],
  ["self-signed", "self-signed", true],
  ["new-root", "leaf-by-intermediate intermediate", false],
  ["new-root", "leaf", false],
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

const cert = pems("leaf-by-intermediate intermediate").join("");
const web = https.createServer({ key, cert }, (_req, res) => res.end("ok"));
const port = await listen(web);
const pinned = new X509Certificate(pems("leaf-by-intermediate")[0]).fingerprint256;
for (const pin of [pinned, "00:11"]) {
  const outcome = await new Promise<string>((resolve) => {
    const req = https.get({
      host: "127.0.0.1", port, agent: false, servername: "localhost", ca: pems("root"),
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
