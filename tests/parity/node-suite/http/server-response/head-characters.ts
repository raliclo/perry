// A response refuses a status message, a header or a trailer that would change
// the message it is written into.
import http from "node:http";
import net from "node:net";

const bad = "a\r\nX-Injected: 1";
const acts: Record<string, (res: any) => void> = {
  setHeader: (res) => res.setHeader("X-A", bad),
  setHeaderArray: (res) => res.setHeader("X-A", ["a", bad]),
  appendHeader: (res) => res.appendHeader("X-A", bad),
  setHeaders: (res) => res.setHeaders(new Map([["X-A", bad]])),
  writeHead: (res) => res.writeHead(200, { "X-A": bad }),
  writeHeadPairs: (res) => res.writeHead(200, ["X-A", bad]),
  writeHeadName: (res) => res.writeHead(200, { "X A": "a" }),
  reason: (res) => res.writeHead(200, bad),
  reasonAndHeaders: (res) => res.writeHead(200, bad, { "X-A": "a" }),
  messageThenWriteHead: (res) => { res.statusMessage = bad; res.writeHead(200); },
  messageThenHeaders: (res) => { res.statusMessage = bad; res.writeHead(200, { "Content-Length": 0 }); },
  messageThenEnd: (res) => { res.statusMessage = bad; res.end("body"); },
  messageThenWrite: (res) => { res.statusMessage = bad; res.write("body"); },
  messageThenFlush: (res) => { res.statusMessage = "a\u0100"; res.flushHeaders(); },
  addTrailers: (res) => res.addTrailers({ "X-A": bad }),
  addTrailersArray: (res) => res.addTrailers({ "X-A": ["a", bad] }),
  addTrailersName: (res) => res.addTrailers({ "X A": "a" }),
  goodMessage: (res) => { res.statusMessage = "All\tgood"; res.end("body"); },
  goodReason: (res) => { res.writeHead(200, "Fine", { "X-A": "a" }); res.end("body"); },
  goodTrailers: (res) => { res.write("body"); res.addTrailers({ "X-A": "a" }); res.end(); },
};

const server = http.createServer((req, res) => {
  const name = req.url!.slice(1);
  try {
    acts[name](res);
  } catch (error: any) {
    console.log(name, error instanceof TypeError, error.code, JSON.stringify(error.message));
    for (const key of res.getHeaderNames()) res.removeHeader(key);
    res.statusMessage = "Refused";
    res.end();
  }
});
await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
const port = (server.address() as net.AddressInfo).port;
for (const name of Object.keys(acts)) {
  const text = await new Promise<string>((done) => {
    let all = "";
    const socket = net.connect(port, "127.0.0.1", () =>
      socket.write(`GET /${name} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n`));
    socket.on("data", (data) => (all += data)).on("close", () => done(all));
  });
  console.log(" ", JSON.stringify(text.split("\r\n")[0]), text.includes("X-Injected"));
}
server.close();
