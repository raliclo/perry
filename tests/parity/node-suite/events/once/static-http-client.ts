// events.once and events.on take an http client request, its response and an
// Agent, and leave no listener behind.
import { getEventListeners, listenerCount, on, once } from "node:events";
import * as http from "node:http";

const counts = (emitter: any, ...names: string[]) => names.map((name) => `${name}=${emitter.listenerCount(name)}`).join(" ");

const server = http.createServer((request, response) => response.end(request.url));
server.listen(0, "127.0.0.1");
await once(server, "listening");
const port = (server.address() as any).port;

const request = http.get({ port, host: "127.0.0.1", path: "/a", agent: false });
const pending = once(request, "response");
console.log("waiting", counts(request, "response", "error"));
const [response] = await pending;
console.log("status", response.statusCode, response instanceof http.IncomingMessage);
console.log("settled", counts(request, "response", "error"));
let body = "";
response.on("data", (chunk: any) => { body += chunk; });
console.log("end", (await once(response, "end")).length, body);

const iterated = http.get({ port, host: "127.0.0.1", path: "/b", agent: false });
for await (const [incoming] of on(iterated, "response")) {
  console.log("iterated", incoming.statusCode);
  incoming.resume();
  break;
}
console.log("after break", counts(iterated, "response", "error"));

const controller = new AbortController();
const aborted = http.get({ port, host: "127.0.0.1", path: "/c", agent: false });
const waiting = once(aborted, "never", { signal: controller.signal });
controller.abort();
await waiting.catch((error: any) => console.log(error.name, counts(aborted, "never", "error")));
const [last] = await once(aborted, "response");
last.resume();
await once(last, "end");

const agent = new http.Agent();
const free = once(agent, "custom");
console.log("agent", listenerCount(agent, "custom"), getEventListeners(agent, "custom").length);
agent.emit("custom", 1, 2);
console.log("agent", await free, listenerCount(agent, "custom"));

server.close();
await once(server, "close");
const refused = http.get({ port, host: "127.0.0.1", agent: false });
await once(refused, "response").catch((error: any) => console.log("refused", error.code, counts(refused, "response")));

for (const value of [new Response("x"), new Headers(), {}, 5] as any[]) {
  await once(value, "x").catch((error: any) => console.log(error.name, error.code));
}
