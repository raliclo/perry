// The result and code of a certificate check, on `tls.connect` and HTTPS, with
// and without `rejectUnauthorized` (#17559). Certificates:
// fixtures/trust-certs.sh.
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
const pems = (names: string) => names.split(" ").map((name) => certificates.get(name)!);

let asked: string[] = [];
const callback = (verdict: Error | undefined) => (host: string, cert: tls.PeerCertificate) => {
  asked.push(`asked about ${JSON.stringify(host)} ${cert.subject.CN}`);
  return verdict;
};
const refuses = {
  checkServerIdentity: callback(Object.assign(new Error("refused"), { code: "E_REFUSED" })),
};
const accepts = { checkServerIdentity: callback(undefined) };
const host = (servername: string) => ({ servername });
const noSni = { host: "localhost", family: 4, servername: "" };
// The names in `ca` (none: the default roots), the presented chain, options.
const shapes: [string, string, object?][] = [
  // Names.
  ["root", "cn-only"],
  ["root", "cn-only", host("example.com")],
  ["root", "cn-wildcard", host("a.example.com")],
  ["root", "cn-wildcard", host("a.b.example.com")],
  ["root", "cn-with-ip"],
  ["root", "cn-with-ip", host("example.com")],
  ["root", "cn-with-email"],
  ["root", "ip-only"],
  ["root", "partial-wildcard", host("foo.example.com")],
  ["root", "partial-wildcard", host("goo.example.com")],
  ["root", "leaf", noSni],
  ["root", "cn-other", noSni],
  ["root", "leaf", { ...noSni, host: "127.0.0.1" }],
  ["root", "leaf", { ...noSni, ...accepts }],
  // A CA as the server's own certificate.
  ["root", "ca-leaf"],
  ["root", "ca-leaf", host("example.com")],
  ["root", "ca-leaf-by-intermediate intermediate"],
  ["root intermediate", "ca-leaf-by-intermediate"],
  ["root", "ca-leaf-by-intermediate"],
  ["root", "expired-ca-leaf"],
  ["root", "ca-leaf-by-no-sign-intermediate no-sign-intermediate"],
  ["root", "ca-leaf-by-constrained-intermediate constrained-intermediate"],
  ["expired-root", "ca-leaf"],
  ["ca-leaf", "ca-leaf"],
  // Trusted chains with another fault.
  ["root", "client-leaf"],
  ["root", "critical-leaf"],
  ["root", "leaf-by-constrained-intermediate constrained-intermediate"],
  ["root", "leaf-by-not-ca-root not-ca-root"],
  // The same faults without a trusted issuer.
  ["", "leaf"],
  ["", "leaf root"],
  ["", "self-signed"],
  ["", "self-signed-ca"],
  ["", "client-leaf"],
  ["", "ca-leaf"],
  ["", "leaf-by-intermediate intermediate"],
  ["", "leaf-by-expired-intermediate expired-intermediate"],
  ["", "leaf-by-no-sign-intermediate no-sign-intermediate"],
  ["new-root", "leaf-by-expired-intermediate expired-intermediate"],
  // Several faults: OpenSSL reports the last it meets, and it meets the signature
  // and the dates after the issuer and the purposes, from the root downwards.
  ["", "expired-leaf"],
  ["", "expired-leaf root"],
  ["", "expired-self-signed"],
  ["", "expired-leaf-by-intermediate intermediate"],
  ["", "client-leaf root"],
  ["", "client-leaf-by-intermediate intermediate"],
  ["", "client-leaf-by-expired-intermediate expired-intermediate"],
  ["", "client-leaf-by-no-sign-intermediate no-sign-intermediate"],
  ["", "leaf-by-expired-root expired-root"],
  ["", "leaf-by-no-sign-root no-sign-root"],
  ["", "leaf-by-path-intermediate path-intermediate path-root"],
  ["root", "expired-leaf"],
  ["root", "expired-client-leaf"],
  ["root", "expired-leaf-by-intermediate intermediate"],
  ["root", "client-leaf-by-expired-intermediate expired-intermediate"],
  ["root", "client-leaf-by-no-sign-intermediate no-sign-intermediate"],
  ["intermediate", "expired-leaf-by-intermediate"],
  ["intermediate", "client-leaf-by-intermediate"],
  ["expired-root", "leaf-by-expired-root"],
  ["no-sign-root", "leaf-by-no-sign-root"],
  ["twin", "leaf"],
  // The callback is asked about a chain that verified, and only then.
  ["", "leaf-by-intermediate intermediate", refuses],
  ["", "self-signed", accepts],
  ["root", "leaf", refuses],
  ["root", "cn-other", accepts],
];

const listen = (server: tls.Server | https.Server) =>
  new Promise<number>((resolve) => {
    server.on("tlsClientError", () => {});
    server.listen(0, "127.0.0.1", () => resolve((server.address() as any).port));
  });
const verdict = (socket: tls.TLSSocket) =>
  socket.authorized ? "authorized" : `not authorized, ${socket.authorizationError}`;
// Node's hint about its own command line option.
const text = (e: any) => `refused, ${e.code}: ${e.message.replace(/; if the root CA .*/, "")}`;

for (const [ca, chain, extra] of shapes) {
  const cert = pems(chain).join("");
  const server = tls.createServer({ key, cert }, (socket) => {
    socket.on("error", () => {});
    socket.end();
  });
  const web = https.createServer({ key, cert }, (_req, res) => res.end("ok"));
  const port = await listen(server);
  const webPort = await listen(web);
  console.log(`${chain} trusting ${ca || "the default roots"}, ${JSON.stringify(extra ?? {})}`);
  for (const rejectUnauthorized of [true, false]) {
    const options: any = {
      host: "127.0.0.1", servername: "localhost", rejectUnauthorized, ...extra,
    };
    if (ca) options.ca = pems(ca);
    asked = [];
    const viaTls = await new Promise<string>((resolve) => {
      const socket = tls.connect({ ...options, port }, () => {
        resolve(verdict(socket));
        socket.destroy();
      });
      socket.on("error", (e) => resolve(text(e)));
    });
    const viaHttps = await new Promise<string>((resolve) => {
      const req = https.get({ ...options, port: webPort, agent: false }, (res) => {
        resolve(verdict(res.socket as tls.TLSSocket));
        res.resume();
      });
      req.on("error", (e) => resolve(text(e)));
    });
    const mode = rejectUnauthorized ? "strict" : "lax";
    console.log(`  ${[`${mode} tls: ${viaTls}`, `${mode} https: ${viaHttps}`, ...asked].join("\n  ")}`);
  }
  server.close();
  web.close();
}
