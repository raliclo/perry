// The error of a server certificate for another host has a reason, the host and
// the certificate, in tls and https.
import tls from "node:tls";
import https from "node:https";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const at = (name: string) => readFileSync(fileURLToPath(new URL("../fixtures/" + name, import.meta.url)), "utf8");
const cert = at("localhost-cert.pem");
const server = https.createServer({ key: at("localhost-key.pem"), cert }, (_, res) => res.end("unexpected"));
server.on("tlsClientError", () => {});

const show = (label: string, error: any) => {
  console.log(label, error.name, error.code, "|", error.message);
  console.log(" ", error.reason, "|", error.host, "|", Object.keys(error).join());
  console.log(" ", error.cert?.subject?.CN, error.cert?.subjectaltname, error.cert?.raw?.length, error.cert?.issuerCertificate?.fingerprint256 === error.cert?.fingerprint256);
  console.log(" ", error.message.endsWith(error.reason));
};

server.listen(0, "127.0.0.1", async () => {
  const port = (server.address() as any).port;
  const connect = (label: string, options: any) => new Promise<void>((done) => {
    const socket = tls.connect({ host: "127.0.0.1", port, ca: cert, ...options }, () => { console.log(label, "connected"); socket.end(); });
    socket.on("error", (error) => { show(label, error); console.log("  authorized", socket.authorized); });
    socket.on("close", () => done());
  });
  await connect("dns", { servername: "example.com" });
  await connect("dot", { servername: "example.com." });
  await connect("covered", { servername: "localhost" });
  await connect("callback", { servername: "localhost", checkServerIdentity: (host: string, peer: any) => tls.checkServerIdentity("own." + host, peer) });
  await new Promise<void>((done) => {
    https.get({ host: "127.0.0.1", port, ca: cert, servername: "example.org", agent: false }, () => console.log("https answered"))
      .on("error", (error) => show("https", error)).on("close", () => done());
  });
  server.close();
});
