// With a `secureContext`, tls.connect() takes the trusted certificates, its own
// certificate and the TLS versions from the context alone. `ALPNProtocols` and
// `checkServerIdentity` are the connection's alone.
import tls from "node:tls";
import { readFileSync } from "node:fs";

const read = (name: string) =>
  readFileSync(new URL(`../fixtures/${name}.pem`, import.meta.url), "utf8");
const key = read("localhost-key");
const cert = read("trust-leaf-by-intermediate") + read("trust-intermediate");
const ca = read("trust-ca");
const other = read("cause-leaf");

const server = tls.createServer({
  key,
  cert,
  ca,
  requestCert: true,
  rejectUnauthorized: false,
  ALPNProtocols: ["a", "b"],
});
server.on("tlsClientError", () => {});
await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", () => resolve()));
const port = (server.address() as any).port;

const connect = (options: object) =>
  new Promise<string>((resolve) => {
    server.once("secureConnection", (peer) => {
      peer.on("error", () => {});
      const subject = (peer.getPeerCertificate() as any)?.subject;
      peer.end(`client certificate ${subject !== undefined}`);
    });
    const base = { host: "127.0.0.1", port, servername: "localhost" };
    const socket = tls.connect({ ...base, ...options } as any, () => {
      const protocol = socket.getProtocol();
      let peer = "";
      socket.setEncoding("utf8");
      socket.on("data", (text) => (peer += text));
      socket.on("close", () =>
        resolve(`${protocol} alpn ${socket.alpnProtocol}, ${peer}`));
    });
    socket.on("error", (error: any) => {
      server.removeAllListeners("secureConnection");
      resolve(`refused, ${error.code}`);
    });
  });
const context = (options: object) => tls.createSecureContext(options as any);
const anyName = { servername: "nope.test" };
const accept = { checkServerIdentity: () => undefined };

const connections: [string, object][] = [
  ["ca in the context", { secureContext: context({ ca }) }],
  ["ca beside", { secureContext: context({}), ca }],
  ["another ca beside", { secureContext: context({ ca }), ca: other }],
  ["certificate in the context", { secureContext: context({ ca, key, cert }) }],
  ["certificate beside", { secureContext: context({ ca }), key, cert }],
  ["version in the context", { secureContext: context({ ca, maxVersion: "TLSv1.2" }) }],
  ["version beside", { secureContext: context({ ca }), maxVersion: "TLSv1.2" }],
  ["ALPN in the context", { secureContext: context({ ca, ALPNProtocols: ["a"] }) }],
  ["ALPN beside", { secureContext: context({ ca }), ALPNProtocols: ["b"] }],
  ["identity in the context", { ...anyName, secureContext: context({ ca, ...accept }) }],
  ["identity beside", { ...anyName, ...accept, secureContext: context({ ca }) }],
  ["no context", { ca, key, cert, maxVersion: "TLSv1.2", ALPNProtocols: ["b"] }],
  ["null context", { secureContext: null, ca, key, cert }],
];
for (const [name, options] of connections) console.log(`${name}: ${await connect(options)}`);
server.close();
