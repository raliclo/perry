// server.close() closes the sessions gracefully: an answer that is under way
// arrives whole, and a client in its TLS handshake may finish it or time out.
import * as http2 from "node:http2";
import * as net from "node:net";
import * as tls from "node:tls";
import { readFileSync } from "node:fs";

const fixture = "tests/parity/node-suite/tls/fixtures/localhost-";
const material = { key: readFileSync(fixture + "key.pem"), cert: readFileSync(fixture + "cert.pem") };
const listen = (server: any) =>
  new Promise<number>((done) => server.listen(0, "127.0.0.1", () => done(server.address().port)));

async function answerUnderWay(secure: boolean) {
  const server: any = secure ? http2.createSecureServer(material) : http2.createServer();
  let session: any;
  server.on("session", (it: any) => { session = it; });
  const closed = new Promise<void>((done) => {
    server.on("stream", (stream: any) => {
      stream.respond({ ":status": 200 });
      stream.write("first ");
      setTimeout(() => {
        server.close(() => done());
        console.log("session", session.closed, session.destroyed, "stream", stream.closed, stream.destroyed);
        setTimeout(() => stream.end("last"), 50);
      }, 50);
    });
  });
  const port = await listen(server);
  const client: any = http2.connect(`${secure ? "https" : "http"}://127.0.0.1:${port}`, { rejectUnauthorized: false });
  client.on("error", (error: any) => console.log("client error", error.code));
  const request = client.request({ ":path": "/" });
  let text = "";
  request.setEncoding("utf8");
  request.on("data", (chunk: string) => { text += chunk; });
  request.on("error", (error: any) => console.log("request error", error.code));
  await new Promise<void>((done) => request.on("close", () => done()));
  console.log("answer", text);
  await closed;
  console.log("server closed");
}

async function clientLeavesFirst() {
  const server: any = http2.createServer();
  const events: string[] = [];
  let session: any;
  server.on("session", (it: any) => {
    session = it;
    it.on("close", () => events.push("session closed"));
  });
  const closed = new Promise<void>((done) => {
    server.on("stream", (stream: any) => {
      stream.respond({ ":status": 200 });
      stream.write("first ");
      session.once("goaway", (code: number) => {
        events.push("goaway " + code);
        setTimeout(() => {
          server.close(() => { events.push("server closed"); done(); });
          setTimeout(() => stream.end("last"), 50);
        }, 50);
      });
    });
  });
  const port = await listen(server);
  const client: any = http2.connect("http://127.0.0.1:" + port);
  client.on("error", (error: any) => console.log("client error", error.code));
  const request = client.request({ ":path": "/" });
  let text = "";
  request.setEncoding("utf8");
  request.once("data", () => client.goaway(0));
  request.on("data", (chunk: string) => { text += chunk; });
  request.on("error", (error: any) => console.log("request error", error.code));
  await new Promise<void>((done) => request.on("close", () => done()));
  console.log("answer after goaway", text);
  await closed;
  await new Promise((done) => setTimeout(done, 50));
  console.log(events.sort().join(", "));
}

async function idleSession() {
  const server: any = http2.createServer();
  const port = await listen(server);
  const client: any = http2.connect("http://127.0.0.1:" + port);
  await new Promise<void>((done) => client.on("remoteSettings", () => done()));
  const gone = new Promise<void>((done) => client.on("close", () => done()));
  await new Promise<void>((done) => server.close(() => done()));
  await gone;
  console.log("idle session closed");
}

async function silentClient() {
  const server: any = http2.createSecureServer({ ...material, handshakeTimeout: 400 });
  server.on("tlsClientError", (error: any) => console.log("tlsClientError", error.code));
  const port = await listen(server);
  const client = net.connect(port, "127.0.0.1");
  client.on("error", (error: any) => console.log("client error", error.code));
  await new Promise<void>((done) => client.on("connect", () => setTimeout(done, 100)));
  const from = Date.now();
  await new Promise<void>((done) => server.close(() => done()));
  console.log("server closed", Date.now() - from > 150 ? "after the timeout" : "at once");
}

async function slowClient() {
  const server: any = http2.createSecureServer(material);
  server.on("tlsClientError", (error: any) => console.log("tlsClientError", error.code));
  server.on("stream", (stream: any) => {
    stream.respond({ ":status": 200 });
    stream.end("hello");
  });
  const port = await listen(server);
  const socket = net.connect(port, "127.0.0.1");
  await new Promise<void>((done) => socket.on("connect", () => setTimeout(done, 100)));
  const closed = new Promise<void>((done) => server.close(() => done()));
  const secure = tls.connect({ socket, ALPNProtocols: ["h2"], rejectUnauthorized: false });
  secure.on("error", (error: any) => console.log("client error", error.code));
  await new Promise<void>((done) => secure.on("secureConnect", () => done()));
  console.log("handshake finished", secure.alpnProtocol);
  secure.destroy();
  await closed;
  console.log("server closed");
}

await answerUnderWay(true);
await answerUnderWay(false);
await clientLeavesFirst();
await idleSession();
await silentClient();
await slowClient();
