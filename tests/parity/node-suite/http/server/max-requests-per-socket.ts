// At `maxRequestsPerSocket` the server says `Connection: close` and leaves the
// socket open; a request past the limit raises 'dropRequest' and gets a 503
// (#17565). Compares the wire text of each connection without its Date lines.
import http from "node:http";
import net from "node:net";

process.on("uncaughtException", (error) => console.log("  uncaught", error.message));

const get = (path: string, headers = "", version = "1.1") =>
  `GET ${path} HTTP/${version}\r\nHost: x\r\n${headers}\r\n`;

/** Sends each entry once the previous one's answer has arrived. */
async function converse(label: string, server: any, writes: string[], answers = writes.length) {
  console.log(label);
  server.on("dropRequest", (req: any, socket: any) =>
    console.log("  dropRequest", req.url, socket === req.socket, socket instanceof net.Socket));
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const socket = net.connect(server.address().port, "127.0.0.1");
  let text = "";
  let closed = false;
  let wake = () => {};
  socket.on("data", (chunk) => {
    text += chunk;
    wake();
  });
  socket.on("close", () => {
    closed = true;
    wake();
  });
  const settled = async (count: number) => {
    const done = () => closed || (text.match(/HTTP\/1\.1 /g) ?? []).length >= count;
    while (!done()) await new Promise<void>((resolve) => (wake = resolve));
    await new Promise((resolve) => setTimeout(resolve, 30));
  };
  for (const [index, data] of writes.entries()) {
    socket.write(data);
    await settled(writes.length === 1 ? answers : index + 1);
    if (closed) break;
  }
  // The order of the headers is not what this case is about.
  const sorted = text.replace(/(HTTP\/1\.1 .*\r\n)((?:.+\r\n)*)/g, (_all, status, headers) => {
    const lines = headers.split(/(?<=\r\n)/).filter((line: string) => !line.startsWith("Date: "));
    return status + lines.sort().join("");
  });
  for (const line of sorted.split("\r\n")) console.log(`  ${line}`);
  console.log("  closed by the server:", closed);
  socket.destroy();
  server.closeAllConnections();
  await new Promise((resolve) => server.close(resolve));
}
const limited = (limit: any, handler?: http.RequestListener) => {
  const server: any = http.createServer(handler ?? ((req, res) => res.end(req.url)));
  server.maxRequestsPerSocket = limit;
  return server;
};

await converse("past the limit", limited(2), [get("/1"), get("/2"), get("/3"), get("/4")]);
await converse("pipelined", limited(1), [get("/1") + get("/2") + get("/3")], 3);
await converse("a body with the dropped request", limited(1), [
  get("/1"),
  "POST /2 HTTP/1.1\r\nHost: x\r\nContent-Length: 5\r\n\r\nhello",
  get("/3"),
]);
await converse("a streamed response", limited(1, (_req, res) => {
  res.write("a");
  res.end("b");
}), [get("/1"), get("/2")]);
await converse("the handler sets Connection", limited(1, (_req, res) => {
  res.setHeader("Connection", "keep-alive");
  res.end("kept");
}), [get("/1"), get("/2")]);
await converse("the client closes", limited(1), [get("/1", "Connection: close\r\n")]);
await converse("a fraction", limited(1.5), [get("/1"), get("/2")]);
// Only a number is a limit; the header advertises any value's integer.
for (const value of ["2", "2.7", "x", true, -1, null])
  await converse(`the limit ${JSON.stringify(value)}`, limited(value), [get("/1"), get("/2"), get("/3")]);

// A limit whose accessor throws leaves its request unanswered.
for (const name of ["maxRequestsPerSocket", "keepAliveTimeout"]) {
  const server: any = http.createServer(() => console.log("  handler"));
  let reads = 0;
  Object.defineProperty(server, name, {
    get() {
      reads += 1;
      throw new Error(name);
    },
  });
  console.log(`${name} throws`);
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const socket = net.connect(server.address().port, "127.0.0.1");
  socket.on("data", () => console.log("  answered"));
  socket.write(get("/"));
  await new Promise((resolve) => setTimeout(resolve, 100));
  console.log("  reads", reads);
  socket.destroy();
  server.closeAllConnections();
  await new Promise((resolve) => server.close(resolve));
}
