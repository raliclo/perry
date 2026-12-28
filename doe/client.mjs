// node client.mjs PORT KIND PATH N: N units of one path; prints what the server
// chose. PATH: full12, full13 (a new handshake each), resumed (TLS 1.3 with a
// session), requests (all on one connection). Always the same bytes for each arm.
import tls from "node:tls";
const [port, kind, path, n] = [Number(process.argv[2]), process.argv[3], process.argv[4], Number(process.argv[5])];
const version = path === "full12" ? "TLSv1.2" : "TLSv1.3";
const seen = new Map();
const request = (close) => kind === "tls" ? "ping" : `GET / HTTP/1.1\r\nHost: a.test\r\n${close ? "Connection: close\r\n" : ""}\r\n`;
const count = (text) => text.length >= 1000 && text.endsWith("x");
function connect(units, session, wantSession) {
  return new Promise((done, failed) => {
    let left = units, got = "", next, ready = false;
    const socket = tls.connect({ host: "127.0.0.1", port, servername: "a.test", rejectUnauthorized: false, minVersion: version, maxVersion: version, ALPNProtocols: ["http/1.0", "http/1.1"], session });
    socket.setNoDelay(true);
    const finish = () => { if (ready && (!wantSession || next)) socket.end(); };
    socket.on("session", (it) => { next = it; finish(); });
    socket.on("secureConnect", () => {
      const what = `${socket.getPeerCertificate().subject?.CN ?? "-"} ${socket.alpnProtocol} resumed=${socket.isSessionReused()}`;
      seen.set(what, (seen.get(what) ?? 0) + 1);
      socket.write(request(false));
    });
    socket.on("data", (chunk) => {
      got += chunk.toString("latin1");
      if (!count(got)) return;
      got = "";
      if (--left) socket.write(request(false));
      else { ready = true; finish(); }
    });
    socket.on("error", failed);
    socket.on("close", () => (left ? failed(new Error(`closed with ${left} left`)) : done(next)));
  });
}
if (path === "requests") await connect(n);
else if (path === "resumed") {
  // The first connection only fetches a session; it is there for each length.
  const session = await connect(1, undefined, true);
  seen.clear();
  for (let i = 0; i < n; i++) await connect(1, session);
} else for (let i = 0; i < n; i++) await connect(1);
console.log([...seen].map(([what, times]) => `${what} x${path === "requests" ? 1 : times === n ? "all" : times}`).sort().join("; "));
