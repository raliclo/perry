import * as tls from "node:tls";
import * as https from "node:https";
import * as http2 from "node:http2";
import { readFileSync } from "node:fs";

// A key encrypted with PBKDF2 HMAC-SHA1, and what a client trusts through its
// `pfx`: the certificates beside its own, and nothing else.

const read = (name: string) => readFileSync(new URL(`../fixtures/${name}`, import.meta.url));
const key = read("localhost-key.pem");
const cert = read("localhost-cert.pem");
const locked = read("client-encrypted-key-sha1.pem");
const passphrase = "secret";
const withCa = { pfx: read("identity-with-ca.pfx"), passphrase };
const withoutCa = { pfx: read("client-identity.pfx"), passphrase };

const listen = async (options: tls.TlsOptions) => {
  const server = tls.createServer({ requestCert: true, rejectUnauthorized: false, ...options }, (socket) => {
    socket.on("error", () => {});
    socket.end(`${socket.getPeerCertificate().subject?.CN}`);
  });
  server.on("tlsClientError", () => {});
  await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
  return { server, port: (server.address() as { port: number }).port };
};
const connect = (options: tls.ConnectionOptions) => new Promise((done) => {
  const socket = tls.connect({ host: "127.0.0.1", ...options });
  let text = "";
  socket.on("data", (chunk) => (text += chunk));
  socket.on("error", (error: any) => done(error.code));
  socket.on("end", () => done(`connects as ${text}`));
});

// The server sends its certificate without the CA.
const issued = await listen({ pfx: read("identity-without-ca.pfx"), passphrase });
const { port } = issued;
console.log("no pfx:", await connect({ port }));
console.log("pfx with its CA:", await connect({ port, ...withCa }));
console.log("in a list:", await connect({ port, pfx: [{ buf: withCa.pfx, passphrase }] }));
console.log("in a context:", await connect({ port, secureContext: tls.createSecureContext(withCa) }));
console.log("beside another ca:", await connect({ port, ...withCa, ca: cert }));
console.log("beside an empty ca:", await connect({ port, ...withCa, ca: [] }));
console.log("pfx without a CA:", await connect({ port, ...withoutCa }));
console.log("another name:", await connect({ port, ...withCa, servername: "other.test" }));
issued.server.close();

// The client's own certificate is no trusted one.
const selfSigned = await listen({ key, cert });
console.log("its own certificate:", await connect({ port: selfSigned.port, ...withoutCa }));
console.log("another issuer:", await connect({ port: selfSigned.port, ...withCa }));
const target = { port: selfSigned.port, ca: cert, cert };
console.log("SHA-1 key:", await connect({ ...target, key: locked, passphrase }));
console.log("SHA-1 key in a list:", await connect({ ...target, key: [{ pem: locked, passphrase }] }));
selfSigned.server.close();
for (const wrong of ["other", undefined]) {
  try {
    tls.createSecureContext({ key: locked, cert, passphrase: wrong });
    console.log("accepted");
  } catch (error: any) {
    console.log("passphrase", wrong, error.code);
  }
}

const web = http2.createSecureServer({ ...withCa, allowHTTP1: true }, (_, response) => response.end("ok"));
web.on("sessionError", () => {});
await new Promise<void>((done) => web.listen(0, "127.0.0.1", done));
const webPort = (web.address() as { port: number }).port;
const get = (options: https.RequestOptions) => new Promise((done) => {
  https.get({ host: "127.0.0.1", port: webPort, agent: false, ...options }, (response) => {
    response.resume();
    done(response.statusCode);
  }).on("error", (error: any) => done(error.code));
});
console.log("https:", await get(withCa), await get(withoutCa));
const session = (options: http2.SecureClientSessionOptions) => new Promise((done) => {
  const client = http2.connect(`https://127.0.0.1:${webPort}`, options, () => {
    client.close();
    done("connects");
  });
  client.on("error", (error: any) => done(error.code));
});
console.log("http2:", await session(withCa), await session(withoutCa));
web.close();
