// getConnections() of the servers of node:tls and node:http2 counts the open
// connections, also those that never start their TLS handshake.
import * as http2 from "node:http2";
import * as net from "node:net";
import * as tls from "node:tls";
import { readFileSync } from "node:fs";

const fixture = "tests/parity/node-suite/tls/fixtures/localhost-";
const material = { key: readFileSync(fixture + "key.pem"), cert: readFileSync(fixture + "cert.pem") };
const pause = () => new Promise<void>((done) => setTimeout(done, 100));

async function check(name: string, server: any) {
  const count = () =>
    new Promise<string>((done) => {
      const returned = server.getConnections((error: any, n: any) => done(`${error} ${n}`));
      if (returned !== server) console.log("returned", returned);
    });
  console.log(name, typeof server.getConnections, await count());
  for (const callback of [undefined, 5]) {
    try {
      server.getConnections(callback);
      console.log("no error");
    } catch (error: any) {
      console.log(error.name, error.code, error.message);
    }
  }
  let returned = false;
  await new Promise<void>((done) => {
    server.getConnections(() => {
      console.log("called", returned ? "later" : "at once");
      done();
    });
    returned = true;
  });

  await new Promise<void>((done) => server.listen(0, "127.0.0.1", () => done()));
  const connect = () =>
    new Promise<any>((done) => {
      const client = net.connect(server.address().port, "127.0.0.1", () => done(client));
      client.on("error", () => {});
    });
  const clients = [await connect(), await connect()];
  await pause();
  console.log("two clients", await count());
  clients[0].destroy();
  await pause();
  console.log("one client", await count());
  clients[1].destroy();
  await pause();
  console.log("no client", await count());
  await new Promise<void>((done) => server.close(() => done()));
  console.log("closed", await count());
}

const quiet = (server: any) => server.on("tlsClientError", () => {});
await check("tls", quiet(tls.createServer(material)));
await check("http2 secure", quiet(http2.createSecureServer(material)));
await check("http2", http2.createServer());

// The same calls on servers whose type the compiler knows.
const secure = tls.createServer(material);
const secure2 = http2.createSecureServer(material);
const plain2 = http2.createServer();
await new Promise<void>((done) => {
  console.log("tls", secure.getConnections((error, n) => { console.log("tls", error, n); done(); }) === secure);
});
await new Promise<void>((done) => {
  console.log("http2 secure", secure2.getConnections((error, n) => { console.log("http2 secure", error, n); done(); }) === secure2);
});
await new Promise<void>((done) => {
  console.log("http2", plain2.getConnections((error, n) => { console.log("http2", error, n); done(); }) === plain2);
});
for (const call of [
  // @ts-expect-error: the callback is missing
  () => secure.getConnections(),
  // @ts-expect-error: the callback is missing
  () => secure2.getConnections(),
  // @ts-expect-error: the callback is missing
  () => plain2.getConnections(),
]) {
  try {
    call();
    console.log("no error");
  } catch (error: any) {
    console.log(error.name, error.code, error.message);
  }
}
