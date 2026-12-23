// The server reads a request on a reused connection and closes it without an
// answer: fetch() rejects, and does not send the request a second time. When
// the close arrived before the request was written, it takes a new connection.
import net from "node:net";

let connections = 0;
let seen: string[] = [];
let last: net.Socket;
const server = net.createServer((socket) => {
  const connection = ++connections;
  last = socket;
  socket.on("error", () => {});
  socket.on("data", (data) => {
    const [method, path] = data.toString("latin1").split(" ");
    seen.push(`${connection} ${method} ${path}`);
    if (path === "/destroy") socket.destroy();
    else if (path === "/end") socket.end();
    else if (path === "/reset") socket.resetAndDestroy();
    else if (path === "/head") socket.end("HTTP/1.1 200 OK\r\nConte");
    else {
      // A server that closes idle connections after 2 seconds or less gets a
      // new one each time.
      const hint = path === "/short" ? "Keep-Alive: timeout=2\r\n" : "";
      socket.write(`HTTP/1.1 200 OK\r\nContent-Length: 2\r\n${hint}\r\nok`);
    }
  });
});

server.listen(0, "127.0.0.1", async () => {
  const base = `http://127.0.0.1:${(server.address() as net.AddressInfo).port}`;
  const send = async (method: string, path: string) => {
    let result: string;
    try {
      const response = await fetch(base + path, { method, body: method === "POST" ? "data" : undefined });
      result = `${response.status} ${await response.text()}`;
    } catch (error: any) {
      result = `${error.name}: ${error.message}`;
    }
    // The connection is back in the pool, or gone, before the next request.
    await new Promise((resolve) => setTimeout(resolve, 30));
    return result;
  };
  for (const path of ["/destroy", "/end", "/reset", "/head"]) {
    for (const method of ["GET", "POST"]) {
      seen = [];
      connections = 0;
      console.log(await send("GET", "/"), "|", method, path, await send(method, path));
      console.log(" ", seen.join(", "));
    }
  }
  seen = [];
  connections = 0;
  console.log(await send("GET", "/"), await send("GET", "/"), await send("GET", "/short"), await send("GET", "/"));
  console.log(" ", seen.join(", "));
  for (const method of ["GET", "POST"]) {
    seen = [];
    connections = 0;
    await send("GET", "/?");
    last.destroy();
    // The close is on its way while this program is busy.
    for (const end = Date.now() + 50; Date.now() < end; );
    console.log("closed while idle:", method, await send(method, "/"));
    console.log(" ", seen.join(", "));
  }
  process.exit(0);
});
