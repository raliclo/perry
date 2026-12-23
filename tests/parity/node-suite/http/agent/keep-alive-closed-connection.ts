// The server reads a request on a reused keep-alive connection and closes it
// without an answer: the request fails, and is not sent a second time.
import http from "node:http";
import net from "node:net";

let connections = 0;
const seen: string[] = [];
const server = net.createServer((socket) => {
  const connection = ++connections;
  socket.on("error", () => {});
  socket.on("data", (data) => {
    const [method, path] = data.toString("latin1").split(" ");
    seen.push(`${connection} ${method} ${path}`);
    if (path === "/destroy") socket.destroy();
    else if (path === "/end") socket.end();
    else if (path === "/reset") socket.resetAndDestroy();
    else if (path === "/head") socket.end("HTTP/1.1 200 OK\r\nConte");
    else if (path === "/body") socket.end("HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nabc");
    else socket.write("HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok");
  });
});

const agent = new http.Agent({ keepAlive: true, maxSockets: 1 });
const send = (port: number, method: string, path: string) =>
  new Promise<string>((resolve) => {
    const timer = setTimeout(() => resolve("no event"), 3000);
    const done = (text: string) => {
      clearTimeout(timer);
      // The agent takes the connection back, or drops it, before the next one.
      setTimeout(() => resolve(`${text}, reused ${request.reusedSocket}`), 30);
    };
    const request = http.request({ host: "127.0.0.1", port, method, path, agent }, (response) => {
      let body = "";
      response.on("data", (chunk) => (body += chunk));
      response.on("error", (error: any) => done(`response ${error.code} ${error.message}`));
      response.on("end", () => done(`${response.statusCode} ${body}`));
    });
    request.on("error", (error: any) => done(`request ${error.code}`));
    request.end(method === "POST" ? "data" : undefined);
  });

server.listen(0, "127.0.0.1", async () => {
  const port = (server.address() as net.AddressInfo).port;
  for (const path of ["/destroy", "/end", "/reset", "/head", "/body"]) {
    for (const method of ["GET", "POST"]) {
      console.log("first:", await send(port, "GET", "/"));
      console.log(method, path, await send(port, method, path));
    }
  }
  console.log("last:", await send(port, "GET", "/"));
  console.log(seen.join("\n"));
  agent.destroy();
  server.close(() => console.log("closed"));
});
