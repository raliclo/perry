// The server reads a request on a reused connection and closes it without an
// answer: fetch() rejects, and does not send the request a second time. When
// the close arrived before the request was written, it takes a new connection.
import { spawn } from "node:child_process";
import net from "node:net";

// A second process, whose close arrives while this one is busy.
if (process.env.PERRY_CLOSING_SERVER) {
  const closing = net.createServer((socket) => {
    socket.on("error", () => {});
    socket.on("data", (data) => {
      const [method, path] = data.toString("latin1").split(" ");
      console.log(`${method} ${path}`);
      socket.write("HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok");
      if (path === "/?") setTimeout(() => socket.destroy(), 100);
    });
  });
  closing.listen(0, "127.0.0.1", () => console.log((closing.address() as net.AddressInfo).port));
  await new Promise(() => {});
}

let connections = 0;
let seen: string[] = [];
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
    else {
      // A server that closes idle connections after 2 seconds or less gets a
      // new one each time.
      const hint = path === "/short" ? "Keep-Alive: timeout=2\r\n" : "";
      socket.write(`HTTP/1.1 200 OK\r\nContent-Length: 2\r\n${hint}\r\nok`);
    }
  });
});

server.listen(0, "127.0.0.1", async () => {
  const own = `http://127.0.0.1:${(server.address() as net.AddressInfo).port}`;
  const send = async (method: string, path: string, base = own) => {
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
  const child = spawn(process.execPath, [...process.execArgv, ...process.argv.slice(1)], {
    env: { ...process.env, PERRY_CLOSING_SERVER: "1" },
    stdio: ["ignore", "pipe", "inherit"],
  });
  let output = "";
  await new Promise<void>((resolve) => {
    child.stdout.on("data", (data) => {
      output += data;
      if (output.includes("\n")) resolve();
    });
  });
  const [port] = output.split("\n");
  const other = `http://127.0.0.1:${port}`;
  for (const method of ["GET", "POST"]) {
    await send("GET", "/?", other);
    for (const end = Date.now() + 300; Date.now() < end; );
    console.log("closed while busy:", method, await send(method, "/", other));
  }
  console.log(" ", output.trim().split("\n").slice(1).join(", "));
  child.kill();
  process.exit(0);
});
