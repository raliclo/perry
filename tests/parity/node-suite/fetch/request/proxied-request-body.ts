// A server that forwards its request as the body of `fetch` still answers its
// client when the other server does not wait for that body, or when the call
// is aborted.
import http from "node:http";
import net from "node:net";
import { once } from "node:events";

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
async function listen(handler: http.RequestListener) {
  const server = http.createServer(handler);
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  return (server.address() as net.AddressInfo).port;
}
const target = await listen((request, response) => {
  if (request.url === "/early") return void response.end("early");
  if (request.url === "/303") return void response.writeHead(303, { location: "/to" }).end();
  if (request.url === "/to") return void response.end(request.method);
  let size = 0;
  request.on("data", (chunk) => (size += chunk.length));
  if (request.url === "/all") request.on("end", () => response.end(`got ${size}`));
});
const proxy = await listen(async (request, response) => {
  request.on("error", () => {});
  const controller = new AbortController();
  if (request.url === "/aborted") setTimeout(() => controller.abort(new RangeError("stop")), 60);
  if (request.url === "/aborted-before") controller.abort(new RangeError("stop"));
  let answer: string;
  try {
    const result = await fetch(`http://127.0.0.1:${target}${request.url}`, {
      method: "POST",
      body: request,
      duplex: "half",
      signal: controller.signal,
    } as any);
    answer = `${result.status} ${await result.text()}`;
  } catch (error: any) {
    answer = `${error.name} ${error.message}`;
  }
  response.end(answer);
});

for (const path of ["/all", "/early", "/303", "/aborted", "/aborted-before"]) {
  const socket = net.connect(proxy, "127.0.0.1");
  let received = "";
  let open = true;
  socket.on("data", (chunk) => (received += chunk));
  socket.on("error", (error: any) => (received += error.code));
  socket.on("close", () => (open = false));
  socket.write(`POST ${path} HTTP/1.1\r\nHost: x\r\nContent-Length: 40\r\n\r\n`);
  for (let i = 0; i < 4; i++) {
    if (open) socket.write("0123456789");
    await wait(40);
  }
  await wait(60);
  const [head, body] = received.split("\r\n\r\n");
  console.log(path, head.split("\r\n")[0], JSON.stringify(body));
  socket.destroy();
}
process.exit(0);
