// A throw from a request handler reaches `uncaughtException`, and the server
// keeps serving: only the request it threw for goes unanswered (#17565).
import http from "node:http";
import https from "node:https";
import net from "node:net";
import { readFileSync } from "node:fs";

process.on("uncaughtException", (error) => console.log("  uncaught", error.message));
const fixture = new URL("../../tls/fixtures/", import.meta.url);
const read = (name: string) => readFileSync(new URL(name, fixture), "utf8");
const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

function listening(server: http.Server | https.Server): Promise<number> {
  return new Promise((resolve) =>
    server.listen(0, "127.0.0.1", () => resolve((server.address() as any).port)),
  );
}
function request(lib: any, port: number, options: any = {}): Promise<string> {
  const { body, ...rest } = options;
  return new Promise((resolve) => {
    const req = lib.request(
      { host: "127.0.0.1", port, agent: false, rejectUnauthorized: false, timeout: 300, ...rest },
      (res: any) => {
        let text = "";
        res.on("data", (chunk: any) => (text += chunk));
        res.on("end", () => resolve(`${res.statusCode} ${text}`));
      },
    );
    req.on("timeout", () => {
      resolve("no answer");
      req.destroy();
    });
    req.on("error", () => {});
    req.end(body);
  });
}
async function check(label: string, server: any, lib: any = http, options: any = {}) {
  console.log(label);
  const port = await listening(server);
  for (let i = 0; i < 2; i++) console.log(" ", await request(lib, port, options));
  server.closeAllConnections();
  await new Promise((resolve) => server.close(resolve));
}

const throwsOnce = () => {
  let thrown = false;
  return (_req: any, res: any) => {
    if (!thrown) {
      thrown = true;
      throw new Error("boom");
    }
    res.end("served");
  };
};
await check("createServer handler", http.createServer(throwsOnce()));
const secure = { key: read("localhost-key.pem"), cert: read("localhost-cert.pem") };
await check("https handler", https.createServer(secure, throwsOnce()), https);
await check(
  "throws after the response",
  http.createServer((_req, res) => {
    res.end("sent");
    throw new Error("after end");
  }),
);

// The listeners after the one that throws are not called.
const several = http.createServer(throwsOnce());
several.prependListener("request", (_req: any, res: any) => res.setHeader("x-first", "1"));
several.on("request", () => console.log("  later listener"));
await check("several listeners", several);

const expecting = http.createServer((_req, res) => res.end("request"));
const listener = throwsOnce();
expecting.on("checkContinue", (req, res) => {
  listener(req, res);
});
await check("checkContinue", expecting, http, {
  method: "POST",
  headers: { expect: "100-continue" },
});

// A connection already open when the handler throws still gets its answer.
const pending: http.ServerResponse[] = [];
const shared = http.createServer((req, res) => {
  if (req.url === "/throw") throw new Error("one of two");
  pending.push(res);
});
console.log("two connections");
const port = await listening(shared);
const waiting = net.connect(port, "127.0.0.1");
let received = "";
waiting.on("data", (chunk) => (received += chunk));
waiting.write("GET /wait HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
while (pending.length === 0) await wait(5);
console.log(" ", await request(http, port, { path: "/throw" }));
pending[0].end("answered");
await new Promise((resolve) => waiting.on("close", resolve));
console.log(" ", received.split("\r\n")[0], received.endsWith("answered"));
shared.closeAllConnections();
shared.close();
