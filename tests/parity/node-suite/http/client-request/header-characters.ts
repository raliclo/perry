// A client request refuses a header name or value that would change the
// message, before it sends anything.
import http from "node:http";
import https from "node:https";
import net from "node:net";

const wire: string[] = [];
let connections = 0;
const server = net.createServer((socket) => {
  connections++;
  let text = "";
  socket.on("error", () => {});
  socket.on("data", (data) => {
    text += data.toString("latin1");
    if (!text.endsWith("\r\n\r\n")) return;
    wire.push(...text.split("\r\n").filter((line) => line.startsWith("X-")));
    socket.end("HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
  });
});
await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
const port = (server.address() as net.AddressInfo).port;
const base = { host: "127.0.0.1", port, agent: false as const };

function refused(label: string, start: () => unknown) {
  try {
    start();
    console.log(label, "accepted");
  } catch (error: any) {
    console.log(label, error instanceof TypeError, error.code, JSON.stringify(error.message));
  }
}

const bad = "a\r\nX-Injected: 1";
const values: [string, string][] = [
  ["CRLF", bad],
  ["LF", "a\nb"],
  ["CR", "a\rb"],
  ["NUL", "a\0b"],
  ["DEL", "a\x7fb"],
  ["U+0100", "\u0100"],
];
const agent = { addRequest() {} } as any;
const idle = http.request({ host: "example.test", agent });
idle.on("error", () => {});
const untyped: any = idle;
const secure = https.request({ host: "example.test", agent: { ...agent, protocol: "https:" } });
secure.on("error", () => {});
for (const [name, value] of values) {
  refused(`option ${name}`, () => http.request({ ...base, headers: { "X-A": value } }));
  refused(`setHeader ${name}`, () => idle.setHeader("X-A", value));
  refused(`untyped setHeader ${name}`, () => untyped["set" + "Header"]("X-A", value));
  refused(`validateHeaderValue ${name}`, () => http.validateHeaderValue("X-A", value));
}
refused("https option", () => https.request({ ...base, headers: { "X-A": bad } }));
refused("https setHeader", () => secure.setHeader("X-A", bad));
refused("get with a URL", () => http.get(`http://127.0.0.1:${port}/`, { headers: { "X-A": bad } }));
refused("CONNECT", () => http.request({ ...base, method: "CONNECT", path: "h:1", headers: { "X-A": bad } }));
const local = "local\r\nhost";
const ported: any = new http.Agent();
ported.defaultPort = port;
refused("host option", () => http.request({ ...base, host: "127.0.0.1\r\nX-Injected" }));
refused("hostname option", () => http.request({ ...base, hostname: "127.0.0.1\r\nX-Injected: 1" }));
refused("host option, defaultPort", () => http.request({ ...base, host: local, defaultPort: port }));
refused("host option, agent's defaultPort", () => http.request({ host: local, port, agent: ported }));
refused("host option, https", () => https.request({ ...base, host: local }));
refused("host option, U+0100", () => http.request({ ...base, host: "\u0100" }));
refused("host option, bad header", () => http.request({ ...base, host: local, headers: { "X-A": bad } }));
refused("Host", () => http.request({ ...base, headers: { Host: bad } }));
refused("Cookie", () => http.request({ ...base, headers: { Cookie: ["a=1", bad] as any } }));
refused("array", () => http.request({ ...base, headers: { "X-A": ["a", bad] } }));
refused("pairs", () => http.request({ ...base, headers: [["X-A", bad]] as any }));
refused("pairs, name", () => http.request({ ...base, headers: [["X A", "a"]] as any }));
refused("option name", () => http.request({ ...base, headers: { "X-A\r\nX-Injected": "a" } }));
refused("setHeader name", () => idle.setHeader("X-A\r\nX-Injected", "a"));
refused("untyped setHeader name, undefined", () => untyped["set" + "Header"]("X A", undefined));
refused("untyped setHeader undefined", () => untyped["set" + "Header"]("X-A", undefined));
refused("untyped setHeader array", () => untyped["set" + "Header"]("X-A", ["a", bad]));
idle.destroy();
secure.destroy();

await new Promise((done) => setTimeout(done, 30));
console.log("connections", connections);
await new Promise<void>((done) => {
  const req = http.request({ ...base, headers: { "X-Tab": "a\tb", "X-Empty": "", "X-Number": 5 } });
  req.setHeader("X-Set", "~ !");
  const loose: any = req;
  loose["set" + "Header"]("X-Loose", 7);
  loose["set" + "Header"]("X-Null", null);
  req.on("response", (res) => res.resume().on("end", done)).end();
});
console.log("sent", wire.sort());
server.close();
